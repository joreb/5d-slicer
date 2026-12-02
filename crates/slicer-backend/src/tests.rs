// SPDX-License-Identifier: Apache-2.0
use crate::{AxisMode, BackendError, MeshSource, SliceJob, SliceSettings, SlicerBackend, SlicerXBackend};
use serde_json::json;

/// A cube `size` mm on a side, twelve triangles, outward facing.
fn cube(size: f32) -> MeshSource {
    let s = size;
    let positions = vec![
        [0.0, 0.0, 0.0],
        [s, 0.0, 0.0],
        [s, s, 0.0],
        [0.0, s, 0.0],
        [0.0, 0.0, s],
        [s, 0.0, s],
        [s, s, s],
        [0.0, s, s],
    ];
    let triangles = vec![
        [0, 2, 1],
        [0, 3, 2], // bottom
        [4, 5, 6],
        [4, 6, 7], // top
        [0, 1, 5],
        [0, 5, 4], // front
        [1, 2, 6],
        [1, 6, 5], // right
        [2, 3, 7],
        [2, 7, 6], // back
        [3, 0, 4],
        [3, 4, 7], // left
    ];
    MeshSource::Indexed { name: "cube".to_owned(), positions, triangles }
}

fn slice(settings: SliceSettings) -> crate::SliceOutcome {
    SlicerXBackend.slice(&SliceJob::new(vec![cube(20.0)], settings)).expect("the cube slices")
}

#[test]
fn a_cube_slices_with_each_preset() {
    for preset in ["generic_marlin2", "generic_klipper", "generic_bambu"] {
        let out = slice(SliceSettings { preset: preset.to_owned(), ..SliceSettings::default() });
        assert!(out.layer_count >= 95, "{preset}: {} layers", out.layer_count);
        assert!(out.gcode.len() > 500, "{preset}: {} bytes", out.gcode.len());
        assert!(out.time_s > 0.0 && out.filament_mm > 0.0, "{preset}: time {} filament {}", out.time_s, out.filament_mm);
        assert_eq!(out.gcode_sha256.len(), 64);
    }
}

#[test]
fn an_imported_profile_changes_the_slice_and_typed_fields_win() {
    let base = slice(SliceSettings::default());
    let imported = SliceSettings {
        // Orca-style: strings, arrays and profile metadata the engine does not need.
        imported_profile: Some(json!({"name": "My 0.16", "inherits": "x", "layer_height": "0.16", "sparse_infill_pattern": "gyroid", "wall_loops": "4"})),
        ..SliceSettings::default()
    };
    let fine = slice(imported.clone());
    assert!(fine.layer_count > base.layer_count, "{} vs {}", fine.layer_count, base.layer_count);
    assert!(fine.layer_count >= 120, "{} layers", fine.layer_count);
    let typed = slice(SliceSettings { layer_height: Some(0.2), ..imported });
    assert_eq!(typed.layer_count, base.layer_count);
}

#[test]
fn five_axis_modes_are_refused_for_now() {
    for mode in [AxisMode::IndexedFiveAxis, AxisMode::ContinuousFiveAxis] {
        let settings = SliceSettings { axis_mode: mode, ..SliceSettings::default() };
        let err = SlicerXBackend.slice(&SliceJob::new(vec![cube(10.0)], settings)).unwrap_err();
        assert!(matches!(err, BackendError::UnsupportedAxisMode(_)), "{err}");
    }
}

#[test]
fn bad_input_is_an_error_not_a_panic() {
    let broken = MeshSource::Indexed { name: "x".to_owned(), positions: vec![[0.0; 3]], triangles: vec![[0, 1, 2]] };
    let err = SlicerXBackend.slice(&SliceJob::new(vec![broken], SliceSettings::default())).unwrap_err();
    assert!(matches!(err, BackendError::Mesh { .. }), "{err}");
    let err = SlicerXBackend.slice(&SliceJob::new(vec![], SliceSettings::default())).unwrap_err();
    assert!(matches!(err, BackendError::EmptyMesh), "{err}");
    let err = SliceSettings { preset: "nope".to_owned(), ..SliceSettings::default() }.resolve_config().unwrap_err();
    assert!(matches!(err, BackendError::UnknownPreset(..)), "{err}");
}

#[test]
fn settings_round_trip_through_json() {
    let s = SliceSettings { axis_mode: AxisMode::IndexedFiveAxis, rotary_axes: Some(Default::default()), ..SliceSettings::default() };
    let back = SliceSettings::from_json(&serde_json::to_value(&s).unwrap()).unwrap();
    assert_eq!(s, back);
    assert!(SliceSettings::from_json(&json!({"layer_hieght": 0.2})).is_ok(), "unknown keys are ignored by serde default");
}

#[test]
fn cancelling_stops_the_slice() {
    let job = SliceJob::new(vec![cube(20.0)], SliceSettings::default());
    let err = SlicerXBackend.slice_with_hooks(&job, &|_, _| {}, &|| true).unwrap_err();
    assert!(matches!(err, BackendError::Cancelled), "{err}");
}
