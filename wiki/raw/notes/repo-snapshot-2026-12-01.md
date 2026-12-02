---
ingested: 2026-12-01
sha256: 27ea4278cdd77f98895c4345c471dea6fcfacffe4c4c341b9f9ec58782b47139
---

# Repo snapshot 2026-12-01

Observed by the 5D Slicer Engineer bot on 2026-12-01 (no git commits exist yet).

## Cargo.toml
```toml
# SPDX-License-Identifier: Apache-2.0
[workspace]
resolver = "3"
members = [
  "crates/slicer-backend",
  "crates/solidcraft-slicer-exporter",
  "crates/solidcraft-slicer-studio",
]
# The two cloned repositories are workspaces of their own; they are used as path dependencies only.
exclude = ["slicerx", "solidcraft", "src"]

[workspace.package]
version = "0.1.0"
edition = "2024"
license = "Apache-2.0"
rust-version = "1.98"
publish = false

# Small components: SolidCraft caps a command plugin's component at 16 MiB.
[profile.release]
opt-level = "s"
lto = true
strip = true
codegen-units = 1
panic = "abort"
```

## NOTICE
```
5d-slicer
Copyright (C) 2026 joreb

Made possible by SlicerX: https://slicerx.app/support

The code in this repository is licensed under the Apache License 2.0.

It builds on SlicerX (https://github.com/slicerx-oss/slicerx), whose slicing engine
(sx-core) is Apache-2.0. Under section 4(d) of the Apache License, the SlicerX NOTICE
passes on to anything built from this repository: keep the line "Made possible by SlicerX"
wherever your product shows third-party credits.

SlicerX's bundled printer profiles (packages/profiles) are AGPL-3.0-or-later and are NOT
linked into these plugins. Users import OrcaSlicer, Bambu Studio or SlicerX profiles at run
time as JSON data.

The plugins target SolidCraft (MIT OR Apache-2.0) through its WebAssembly plugin interface
(craft:plugin@0.2.0).
```

## Line counts
```
  177 crates/slicer-backend/src/backend.rs
  292 crates/slicer-backend/src/config.rs
   66 crates/slicer-backend/src/lib.rs
   39 crates/slicer-backend/src/presets.rs
  147 crates/slicer-backend/src/solidcraft.rs
   98 crates/slicer-backend/src/tests.rs
   77 crates/solidcraft-slicer-exporter/src/lib.rs
  279 crates/solidcraft-slicer-studio/src/lib.rs
 1175 total
```

## crates/slicer-backend/src/lib.rs (head)
```rust
// SPDX-License-Identifier: Apache-2.0
//! A slicing backend over `sx-core` (SlicerX).
//!
//! The settings model ([`config::SliceSettings`]) already names the 5-axis modes and the rotary
//! axes, so SolidCraft plugins can store and show them now; the backend slices three-axis only
//! and refuses the others with [`BackendError::UnsupportedAxisMode`].

pub mod backend;
pub mod config;
pub mod presets;
pub mod solidcraft;

#[cfg(test)]
mod tests;

pub use backend::{MeshSource, SliceJob, SliceOutcome, SlicerBackend, SlicerXBackend};
pub use config::{AxisMode, BedConfig, RotaryAxisConfig, SliceSettings};

/// Everything the backend can refuse or fail at.
#[derive(Debug, thiserror::Error)]
pub enum BackendError {
    #[error("{0} slicing is not available yet: this backend slices three-axis only (5-axis is the next phase)")]
    UnsupportedAxisMode(&'static str),
    #[error("unknown preset `{0}` (have: {1})")]
    UnknownPreset(String, String),
    #[error("setting `{key}`: {reason}")]
    Setting { key: String, reason: String },
    #[error("the model has no triangles to slice")]
    EmptyMesh,
    #[error("mesh `{name}`: {reason}")]
    Mesh { name: String, reason: String },
    #[error("the slice was cancelled")]
    Cancelled,
    #[error("slicer: {0}")]
    Engine(String),
}

impl From<sx_core::api::Error> for BackendError {
    fn from(e: sx_core::api::Error) -> Self {
        match e {
```

## crates/slicer-backend/src/config.rs (axis + kinematics model)
```rust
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

```

## Plugin manifests (name | description | entries)
```
slicerx-gcode | SlicerX G-code Exporter | Slices the visible bodies with SlicerX and writes G-code from File > Export. Three-axis; 5-axis is planned. | ['gcode'] | commands ['document.inspect', 'model.mesh'] | limits {'fuel': 50000000000, 'memory_mib': 128, 'deadline_ms': 30000}
slicerx-studio | SlicerX Studio | A docked SlicerX slicing panel: settings saved in the design, OrcaSlicer/Bambu/SlicerX profile import, G-code to a folder you approve. Three-axis; 5-axis is planned. | ['configure', 'import_profile', 'slice', 'refresh'] | commands ['document.inspect', 'model.mesh', 'file.export_stl', 'storage.get', 'storage.set'] | limits {'fuel': 50000000000, 'memory_mib': 128, 'deadline_ms': 30000}
```

## Presets
pub const PRESET_NAMES: &[&str] = &["generic_marlin2", "generic_klipper", "generic_bambu", "generic_reprap", "generic_voron"];
        other => return Err(BackendError::UnknownPreset(other.to_owned(), PRESET_NAMES.join(", "))),

## scripts/build-plugins.sh
```bash
#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
# Builds both SolidCraft plugins as WebAssembly components and zips them for Install plugin...
# Needs: rustup target wasm32-unknown-unknown, and wasm-tools (cargo install wasm-tools --locked).
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

export PATH="$HOME/.cargo/bin:$PATH"
command -v wasm-tools >/dev/null || { echo "wasm-tools is missing: cargo install wasm-tools --locked" >&2; exit 1; }

# crate (cargo name) -> package folder -> component file name
build() {
  local crate="$1" folder="$2" module="$3"
  local lib="${crate//-/_}"
  echo "==> building $crate"
  cargo build --release --target wasm32-unknown-unknown -p "$crate"
  # SolidCraft links no WASI: the module is wrapped as a component with no adapter.
  wasm-tools component new "target/wasm32-unknown-unknown/release/${lib}.wasm" -o "plugins/${folder}/${module}"
  local size
  size=$(stat -c %s "plugins/${folder}/${module}")
  echo "    plugins/${folder}/${module}: $((size / 1024)) KiB"
  if [ "$size" -gt $((16 * 1024 * 1024)) ]; then
    echo "    over SolidCraft's 16 MiB component cap" >&2
    exit 1
  fi
  rm -f "plugins/${folder}.zip"
  (cd "plugins/${folder}" && zip -q -r "../${folder}.zip" plugin.json "${module}")
  echo "    plugins/${folder}.zip"
}

build solidcraft-slicer-exporter slicerx-gcode slicerx-gcode.wasm
build solidcraft-slicer-studio slicerx-studio slicerx-studio.wasm
```
