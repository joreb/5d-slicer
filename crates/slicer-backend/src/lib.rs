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
            sx_core::api::Error::Cancelled => Self::Cancelled,
            other => Self::Engine(other.to_string()),
        }
    }
}

/// The random source `getrandom` asks for when its backend is `custom` (set for wasm32 in
/// `.cargo/config.toml`). The wall generator's skip list asks for random numbers to balance
/// itself; the results do not depend on them, so a fixed sequence keeps every run the same.
/// Same function as `sx-wasm` carries (slicerx/packages/core/wasm/src/lib.rs).
#[cfg(all(target_arch = "wasm32", getrandom_backend = "custom"))]
mod wasm_random {
    #[unsafe(no_mangle)]
    unsafe extern "Rust" fn __getrandom_v03_custom(dest: *mut u8, len: usize) -> Result<(), getrandom::Error> {
        let mut x: u64 = 0x9e37_79b9_7f4a_7c15;
        // SAFETY: `getrandom` hands over `len` writable bytes at `dest`.
        let out = unsafe { std::slice::from_raw_parts_mut(dest, len) };
        for b in out {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            *b = (x & 0xff) as u8;
        }
        Ok(())
    }
}
