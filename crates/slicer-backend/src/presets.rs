// SPDX-License-Identifier: Apache-2.0
//! Clean, Apache-2.0 starting points. They name only OrcaSlicer-compatible keys that `sx-core`
//! reads; bundled vendor profiles (AGPL) are never linked: users import those as JSON at run time.

use crate::BackendError;
use serde_json::{Value, json};

/// The names of the built-in presets.
pub const PRESET_NAMES: &[&str] = &["generic_marlin2", "generic_klipper", "generic_bambu", "generic_reprap", "generic_voron"];

fn base(flavor: &str) -> Value {
    json!({
        "gcode_flavor": flavor,
        "layer_height": 0.2,
        "wall_loops": 3,
        "sparse_infill_density": "15%",
        "sparse_infill_pattern": "gyroid",
        "nozzle_diameter": ["0.4"],
        "enable_support": false,
        "brim_type": "no_brim"
    })
}

/// The preset's settings as an Orca-key JSON object.
pub fn preset(name: &str) -> Result<Value, BackendError> {
    Ok(match name {
        "generic_marlin2" => base("marlin2"),
        "generic_klipper" => base("klipper"),
        "generic_bambu" => base("bambu"),
        "generic_reprap" => base("reprapfirmware"),
        "generic_voron" => {
            let mut v = base("klipper");
            v["wall_loops"] = json!(4);
            v["sparse_infill_pattern"] = json!("crosshatch");
            v
        }
        other => return Err(BackendError::UnknownPreset(other.to_owned(), PRESET_NAMES.join(", "))),
    })
}
