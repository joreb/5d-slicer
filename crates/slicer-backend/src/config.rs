// SPDX-License-Identifier: Apache-2.0
//! The slicing settings a plugin stores with a design and hands to the backend.

use crate::BackendError;
use crate::presets;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

/// How the machine moves. Only [`AxisMode::ThreeAxis`] slices today.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AxisMode {
    #[default]
    ThreeAxis,
    /// 3+2: the part is indexed to a fixed tilt, then sliced three-axis.
    IndexedFiveAxis,
    /// Simultaneous 5-axis toolpaths.
    ContinuousFiveAxis,
}

impl AxisMode {
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::ThreeAxis => "3-axis",
            Self::IndexedFiveAxis => "indexed 5-axis (3+2)",
            Self::ContinuousFiveAxis => "continuous 5-axis",
        }
    }
}

/// How the two rotary axes are built (phase 2 reads this; phase 1 only stores it).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kinematics {
    /// Both rotary axes move the table.
    #[default]
    TableTable,
    /// One rotary axis moves the head, one the table.
    HeadTable,
    /// Both rotary axes move the head.
    HeadHead,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RotaryAxisConfig {
    #[serde(default)]
    pub kinematics: Kinematics,
    /// Names of the two rotary axes in G-code, for example `A`/`B` or `B`/`C`.
    pub axis_names: [char; 2],
    /// Travel limits in degrees: `[min, max]` for each axis.
    pub limits_deg: [[f64; 2]; 2],
    /// Distance from the pivot to the nozzle tip, mm.
    #[serde(default)]
    pub pivot_offset_mm: f64,
}

impl Default for RotaryAxisConfig {
    fn default() -> Self {
        Self { kinematics: Kinematics::TableTable, axis_names: ['B', 'C'], limits_deg: [[-90.0, 90.0], [-360.0, 360.0]], pivot_offset_mm: 0.0 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BedConfig {
    pub width_mm: f32,
    pub depth_mm: f32,
    pub height_mm: f32,
}

impl Default for BedConfig {
    fn default() -> Self {
        Self { width_mm: 256.0, depth_mm: 256.0, height_mm: 250.0 }
    }
}

fn default_preset() -> String {
    "generic_marlin2".to_owned()
}

/// What to slice with. Every field but the preset and the bed is optional: a missing one keeps
/// the preset's (or the imported profile's, or the engine's) value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SliceSettings {
    pub axis_mode: AxisMode,
    pub preset: String,
    pub gcode_flavor: Option<String>,
    pub layer_height: Option<f64>,
    pub wall_loops: Option<u32>,
    /// `aegis` or `classic`.
    pub wall_generator: Option<String>,
    /// 0 to 100.
    pub sparse_infill_density: Option<f64>,
    /// An OrcaSlicer pattern name such as `gyroid`, `grid` or `crosshatch`.
    pub sparse_infill_pattern: Option<String>,
    pub enable_support: Option<bool>,
    /// `normal(auto)` or `tree(auto)`.
    pub support_type: Option<String>,
    /// `no_brim`, `outer_only`, `inner_only`, `outer_and_inner` or `auto_brim`.
    pub brim_type: Option<String>,
    pub nozzle_diameter: Option<f64>,
    pub nozzle_temperature: Option<f64>,
    pub bed_temperature: Option<f64>,
    pub bed: BedConfig,
    /// A profile imported at run time (OrcaSlicer, Bambu Studio or SlicerX JSON).
    pub imported_profile: Option<Value>,
    /// Raw Orca-key overrides, applied over the imported profile.
    pub extra_config: Option<Value>,
    pub rotary_axes: Option<RotaryAxisConfig>,
}

impl Default for SliceSettings {
    fn default() -> Self {
        Self {
            axis_mode: AxisMode::ThreeAxis,
            preset: default_preset(),
            gcode_flavor: None,
            layer_height: None,
            wall_loops: None,
            wall_generator: None,
            sparse_infill_density: None,
            sparse_infill_pattern: None,
            enable_support: None,
            support_type: None,
            brim_type: None,
            nozzle_diameter: None,
            nozzle_temperature: None,
            bed_temperature: None,
            bed: BedConfig::default(),
            imported_profile: None,
            extra_config: None,
            rotary_axes: None,
        }
    }
}

/// Profile keys that describe the profile, not the print: left out of the engine's config.
const PROFILE_META_KEYS: &[&str] = &["inherits", "from", "version", "name", "type", "setting_id", "base_id", "instantiation", "print_settings_id", "filament_settings_id", "printer_settings_id", "compatible_printers", "compatible_printers_condition", "is_custom_defined", "user_id", "updated_time", "description"];

fn merge_object(target: &mut Map<String, Value>, from: &Value, what: &str, drop_meta: bool) -> Result<(), BackendError> {
    let Some(obj) = from.as_object() else {
        return Err(BackendError::Setting { key: what.to_owned(), reason: "must be a JSON object".to_owned() });
    };
    for (k, v) in obj {
        if drop_meta && PROFILE_META_KEYS.contains(&k.as_str()) {
            continue;
        }
        target.insert(k.clone(), v.clone());
    }
    Ok(())
}

fn form_text(form: &Value, key: &str) -> Result<Option<String>, BackendError> {
    match form.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s.trim().to_owned()).filter(|s| !s.is_empty())),
        Some(_) => Err(BackendError::Setting { key: key.to_owned(), reason: "must be text".to_owned() }),
    }
}

fn form_number(form: &Value, key: &str) -> Result<Option<f64>, BackendError> {
    match form.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v.as_f64().filter(|n| n.is_finite()).map(Some).ok_or_else(|| BackendError::Setting { key: key.to_owned(), reason: "must be a number".to_owned() }),
    }
}

fn form_flag(form: &Value, key: &str) -> Result<Option<bool>, BackendError> {
    match form.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(*b)),
        Some(_) => Err(BackendError::Setting { key: key.to_owned(), reason: "must be true or false".to_owned() }),
    }
}

impl SliceSettings {
    /// Applies the flat fields of a plugin form (the `input_schema` of the entries) over these
    /// settings. A key the form leaves out keeps its value; blank text clears nothing.
    pub fn apply_form(&mut self, form: &Value) -> Result<(), BackendError> {
        if !form.is_object() {
            return Err(BackendError::Setting { key: "params".to_owned(), reason: "must be a JSON object".to_owned() });
        }
        if let Some(v) = form_text(form, "axis_mode")? {
            self.axis_mode = serde_json::from_value(json!(v)).map_err(|_| BackendError::Setting { key: "axis_mode".to_owned(), reason: "expected three_axis, indexed_five_axis or continuous_five_axis".to_owned() })?;
        }
        if let Some(v) = form_text(form, "preset")? {
            self.preset = v;
        }
        macro_rules! text {
            ($($field:ident),*) => {$(if let Some(v) = form_text(form, stringify!($field))? { self.$field = Some(v); })*};
        }
        macro_rules! number {
            ($($field:ident),*) => {$(if let Some(v) = form_number(form, stringify!($field))? { self.$field = Some(v); })*};
        }
        text!(gcode_flavor, wall_generator, sparse_infill_pattern, support_type, brim_type);
        number!(layer_height, sparse_infill_density, nozzle_diameter, nozzle_temperature, bed_temperature);
        if let Some(v) = form_number(form, "wall_loops")? {
            if v < 1.0 || v.fract() != 0.0 || v > 100.0 {
                return Err(BackendError::Setting { key: "wall_loops".to_owned(), reason: "must be a whole number from 1 to 100".to_owned() });
            }
            self.wall_loops = Some(v as u32);
        }
        if let Some(v) = form_flag(form, "enable_support")? {
            self.enable_support = Some(v);
        }
        if let Some(v) = form_number(form, "bed_width_mm")? {
            self.bed.width_mm = v as f32;
        }
        if let Some(v) = form_number(form, "bed_depth_mm")? {
            self.bed.depth_mm = v as f32;
        }
        if let Some(v) = form_number(form, "bed_height_mm")? {
            self.bed.height_mm = v as f32;
        }
        if let Some(text) = form_text(form, "profile_json")? {
            let profile: Value = serde_json::from_str(&text).map_err(|e| BackendError::Setting { key: "profile_json".to_owned(), reason: format!("not valid JSON: {e}") })?;
            if !profile.is_object() {
                return Err(BackendError::Setting { key: "profile_json".to_owned(), reason: "a profile is a JSON object".to_owned() });
            }
            self.imported_profile = Some(profile);
        }
        Ok(())
    }

    /// Parses stored or user-entered settings from JSON. Missing keys keep their defaults and
    /// keys this struct does not know are ignored (a caller's options may carry more).
    pub fn from_json(v: &Value) -> Result<Self, BackendError> {
        serde_json::from_value(v.clone()).map_err(|e| BackendError::Setting { key: "settings".to_owned(), reason: e.to_string() })
    }

    /// The engine's config: the preset, then the imported profile, then `extra_config`, then the
    /// typed fields, then the bed's `printable_area`.
    pub fn resolve_config(&self) -> Result<Value, BackendError> {
        let mut cfg = match presets::preset(&self.preset)? {
            Value::Object(m) => m,
            _ => Map::new(),
        };
        if let Some(p) = &self.imported_profile {
            merge_object(&mut cfg, p, "imported_profile", true)?;
        }
        if let Some(x) = &self.extra_config {
            merge_object(&mut cfg, x, "extra_config", false)?;
        }
        let mut set = |k: &str, v: Value| {
            cfg.insert(k.to_owned(), v);
        };
        if let Some(v) = &self.gcode_flavor {
            set("gcode_flavor", json!(v));
        }
        if let Some(v) = self.layer_height {
            set("layer_height", json!(v));
        }
        if let Some(v) = self.wall_loops {
            set("wall_loops", json!(v));
        }
        if let Some(v) = &self.wall_generator {
            set("wall_generator", json!(v));
        }
        if let Some(v) = self.sparse_infill_density {
            if !(0.0..=100.0).contains(&v) {
                return Err(BackendError::Setting { key: "sparse_infill_density".to_owned(), reason: "must be 0 to 100".to_owned() });
            }
            set("sparse_infill_density", json!(format!("{v}%")));
        }
        if let Some(v) = &self.sparse_infill_pattern {
            set("sparse_infill_pattern", json!(v));
        }
        if let Some(v) = self.enable_support {
            set("enable_support", json!(v));
        }
        if let Some(v) = &self.support_type {
            set("support_type", json!(v));
        }
        if let Some(v) = &self.brim_type {
            set("brim_type", json!(v));
        }
        if let Some(v) = self.nozzle_diameter {
            set("nozzle_diameter", json!([v.to_string()]));
        }
        if let Some(v) = self.nozzle_temperature {
            set("nozzle_temperature", json!([v.to_string()]));
        }
        if let Some(v) = self.bed_temperature {
            set("hot_plate_temp", json!([v.to_string()]));
        }
        let (w, d) = (self.bed.width_mm, self.bed.depth_mm);
        set("printable_area", json!(["0x0", format!("{w}x0"), format!("{w}x{d}"), format!("0x{d}")]));
        set("printable_height", json!(self.bed.height_mm));
        Ok(Value::Object(cfg))
    }
}
