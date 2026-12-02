// SPDX-License-Identifier: Apache-2.0
//! SolidCraft exporter plugin: File > Export > "G-code (SlicerX)".
//!
//! Reads the visible bodies through `document.inspect` and `model.mesh`, slices them three-axis
//! with SlicerX and returns the G-code bytes. SolidCraft writes the file where the user chose.

wit_bindgen::generate!({ path: "wit", world: "exporter-plugin" });

use craft::plugin::types::{CommandFailure, FieldFailure, PluginError};
use craft::plugin::{commands, control};
use exports::craft::plugin::formats_provider::Guest;
use serde_json::{Value, json};
use slicer_backend::solidcraft::{CollectError, collect_meshes};
use slicer_backend::{BackendError, SliceJob, SliceSettings, SlicerBackend, SlicerXBackend};
use std::sync::atomic::{AtomicU32, Ordering};

struct Plugin;

fn invalid(field: &str, reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure { field: field.into(), reason: reason.to_string() })
}

fn describe(e: &PluginError) -> String {
    match e {
        PluginError::CommandFailed(f) => f.reason.clone(),
        PluginError::PermissionDenied(s) | PluginError::LimitExceeded(s) | PluginError::Trap(s) | PluginError::Unsupported(s) => s.clone(),
        PluginError::InvalidInput(f) | PluginError::InvalidManifest(f) => format!("{}: {}", f.field, f.reason),
        PluginError::Cancelled => "cancelled".to_owned(),
    }
}

fn from_backend(e: BackendError) -> PluginError {
    match e {
        BackendError::UnsupportedAxisMode(_) | BackendError::EmptyMesh => PluginError::Unsupported(e.to_string()),
        BackendError::Setting { key, reason } => invalid(&key, reason),
        BackendError::UnknownPreset(..) => invalid("preset", e),
        BackendError::Cancelled => PluginError::Cancelled,
        BackendError::Mesh { .. } | BackendError::Engine(_) => invalid("slice", e),
    }
}

fn from_collect(e: CollectError) -> PluginError {
    match e {
        CollectError::NoBodies => PluginError::Unsupported(e.to_string()),
        CollectError::NoSuchBody(_) => invalid("body", e),
        CollectError::Command { command, reason } => PluginError::CommandFailed(CommandFailure { command, reason }),
        CollectError::Reply(..) => invalid("design", e),
    }
}

impl Guest for Plugin {
    fn export_file(_slot: String, options: String) -> Result<Vec<u8>, PluginError> {
        let form: Value = if options.trim().is_empty() { json!({}) } else { serde_json::from_str(&options).map_err(|e| invalid("options", e))? };
        let mut settings = SliceSettings::default();
        settings.apply_form(&form).map_err(from_backend)?;
        let tolerance = form["mesh_tolerance"].as_f64().filter(|t| t.is_finite() && *t > 0.0).unwrap_or(0.05);
        let only = form["body"].as_str();

        let run = |command: &str, args: &str| commands::run(command, args).map_err(|e| describe(&e));
        control::progress(0.0, "reading the model");
        let meshes = collect_meshes(&run, tolerance, only).map_err(from_collect)?;

        let last = AtomicU32::new(u32::MAX);
        let progress = |fraction: f32, stage: &str| {
            // One host call per percent at most.
            let percent = (fraction.clamp(0.0, 1.0) * 100.0) as u32;
            if last.swap(percent, Ordering::Relaxed) != percent {
                control::progress(fraction, stage);
            }
        };
        let cancelled = || control::cancelled();
        let outcome = SlicerXBackend.slice_with_hooks(&SliceJob::new(meshes, settings), &progress, &cancelled).map_err(from_backend)?;
        Ok(outcome.gcode)
    }
}

export!(Plugin);
