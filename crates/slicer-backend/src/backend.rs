// SPDX-License-Identifier: Apache-2.0
//! The slicing backend: meshes and settings in, G-code, preview and statistics out.

use crate::config::{AxisMode, SliceSettings};
use crate::BackendError;
use serde_json::json;
use std::collections::HashMap;
use std::sync::Arc;
use sx_core::api::{self, Mesh, MeshPart, Progress, Stage};

/// One model to put on the plate.
#[derive(Debug, Clone)]
pub enum MeshSource {
    /// Triangles in millimeters, Z up, counterclockwise seen from outside (SolidCraft's `model.mesh`).
    Indexed { name: String, positions: Vec<[f32; 3]>, triangles: Vec<[u32; 3]> },
    /// A model file's bytes (STL, 3MF, OBJ), read by the engine.
    Bytes { name: String, file_name: String, data: Vec<u8> },
}

impl MeshSource {
    fn name(&self) -> &str {
        match self {
            Self::Indexed { name, .. } | Self::Bytes { name, .. } => name,
        }
    }

    fn into_mesh(&self) -> Result<Mesh, BackendError> {
        match self {
            Self::Indexed { name, positions, triangles } => {
                if triangles.is_empty() {
                    return Err(BackendError::EmptyMesh);
                }
                let bad = |reason: String| BackendError::Mesh { name: name.clone(), reason };
                if let Some(p) = positions.iter().find(|p| p.iter().any(|c| !c.is_finite())) {
                    return Err(bad(format!("a corner is not a finite number: {p:?}")));
                }
                let n = positions.len();
                if let Some(t) = triangles.iter().find(|t| t.iter().any(|&i| i as usize >= n)) {
                    return Err(bad(format!("a triangle names a corner that does not exist: {t:?} (the mesh has {n})")));
                }
                let part = MeshPart { name: name.clone(), slot: 1, positions: positions.clone(), triangles: triangles.clone(), ..MeshPart::default() };
                Ok(Mesh { name: name.clone(), parts: vec![part], ..Mesh::default() })
            }
            Self::Bytes { name, file_name, data } => {
                let mut mesh = api::load_mesh(data, file_name)?;
                mesh.name.clone_from(name);
                Ok(mesh)
            }
        }
    }
}

/// What to slice and what to produce.
#[derive(Debug, Clone)]
pub struct SliceJob {
    pub meshes: Vec<MeshSource>,
    pub settings: SliceSettings,
    pub emit_gcode: bool,
    pub emit_preview: bool,
}

impl SliceJob {
    #[must_use]
    pub fn new(meshes: Vec<MeshSource>, settings: SliceSettings) -> Self {
        Self { meshes, settings, emit_gcode: true, emit_preview: false }
    }
}

/// The result of a slice.
#[derive(Debug, Clone, Default)]
pub struct SliceOutcome {
    pub gcode: Vec<u8>,
    /// SXPV preview bytes; empty unless asked for.
    pub preview: Vec<u8>,
    pub layer_count: u32,
    pub time_s: f64,
    pub filament_mm: f64,
    pub filament_g: f64,
    pub warnings: Vec<String>,
    pub gcode_sha256: String,
}

type ProgressFn<'a> = &'a (dyn Fn(f32, &str) + Sync);
type CancelFn<'a> = &'a (dyn Fn() -> bool + Sync);

/// Anything that turns a [`SliceJob`] into G-code. A 5-axis engine implements this later.
pub trait SlicerBackend {
    /// Slices; `progress(fraction 0..1, stage)` is called often and `cancelled()` is asked per layer.
    fn slice_with_hooks(&self, job: &SliceJob, progress: ProgressFn<'_>, cancelled: CancelFn<'_>) -> Result<SliceOutcome, BackendError>;

    /// Slices without progress or cancellation.
    fn slice(&self, job: &SliceJob) -> Result<SliceOutcome, BackendError> {
        self.slice_with_hooks(job, &|_, _| {}, &|| false)
    }
}

/// The three-axis backend over `sx-core`.
#[derive(Debug, Clone, Copy, Default)]
pub struct SlicerXBackend;

struct Hooks<'a> {
    progress: ProgressFn<'a>,
    cancelled: CancelFn<'a>,
}

fn stage_label(stage: Stage) -> (&'static str, f32) {
    match stage {
        Stage::Layers => ("planning layers", 0.0),
        Stage::Contours => ("cutting contours", 1.0),
        Stage::Perimeters => ("walls", 2.0),
        Stage::Surfaces => ("surfaces", 3.0),
        Stage::Infill => ("infill", 4.0),
        Stage::Paths => ("toolpaths", 5.0),
        Stage::Gcode => ("writing G-code", 6.0),
        Stage::Preview => ("preview", 7.0),
    }
}

impl Progress for Hooks<'_> {
    fn report(&self, stage: Stage, fraction: f32) {
        let (label, index) = stage_label(stage);
        (self.progress)(((index + fraction.clamp(0.0, 1.0)) / 8.0).clamp(0.0, 1.0), label);
    }

    fn cancelled(&self) -> bool {
        (self.cancelled)()
    }
}

impl SlicerBackend for SlicerXBackend {
    fn slice_with_hooks(&self, job: &SliceJob, progress: ProgressFn<'_>, cancelled: CancelFn<'_>) -> Result<SliceOutcome, BackendError> {
        match job.settings.axis_mode {
            AxisMode::ThreeAxis => {}
            other => return Err(BackendError::UnsupportedAxisMode(other.label())),
        }
        if job.meshes.is_empty() {
            return Err(BackendError::EmptyMesh);
        }
        let config = job.settings.resolve_config()?;

        let mut meshes: HashMap<String, Arc<Mesh>> = HashMap::new();
        let mut objects = Vec::new();
        for (i, source) in job.meshes.iter().enumerate() {
            let id = format!("m{i}");
            meshes.insert(id.clone(), Arc::new(source.into_mesh()?));
            objects.push(json!({"id": id, "name": source.name(), "mesh": id}));
        }
        let bed = job.settings.bed;
        let request: api::SliceRequest = serde_json::from_value(json!({
            "schemaVersion": api::SCHEMA_VERSION,
            "plate": {
                "bed": {"widthMm": bed.width_mm, "depthMm": bed.depth_mm, "heightMm": bed.height_mm},
                "objects": objects,
            },
            "config": config,
            "options": {"emitGcode": job.emit_gcode, "emitPreview": job.emit_preview},
        }))
        .map_err(|e| BackendError::Setting { key: "request".to_owned(), reason: e.to_string() })?;

        let lookup = |id: &str| -> api::Result<Arc<Mesh>> {
            meshes.get(id).cloned().ok_or_else(|| api::Error::Config { key: "plate.objects.mesh", reason: format!("no mesh `{id}`") })
        };
        let run = api::run_request_with(&request, &lookup, &Hooks { progress, cancelled })?;
        progress(1.0, "done");

        Ok(SliceOutcome {
            layer_count: run.report.layer_count,
            time_s: run.report.stats.time_s,
            filament_mm: run.report.stats.filament_mm.iter().sum(),
            filament_g: run.report.stats.filament_g.iter().sum(),
            warnings: run.report.warnings.iter().map(|w| w.message.clone()).collect(),
            gcode_sha256: run.report.gcode_sha256.clone(),
            gcode: run.gcode,
            preview: run.preview,
        })
    }
}
