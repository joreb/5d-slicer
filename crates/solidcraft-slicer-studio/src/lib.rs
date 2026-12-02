// SPDX-License-Identifier: Apache-2.0
//! SolidCraft panel plugin: a docked "SlicerX" panel.
//!
//! Entries: `configure` (save the slicing settings in the design), `import_profile` (an
//! OrcaSlicer, Bambu Studio or SlicerX JSON profile), `slice` (slice the visible bodies, write
//! G-code to the granted `output` folder, show the numbers in the panel) and `refresh`.

wit_bindgen::generate!({ path: "wit", world: "panel-plugin" });

use craft::plugin::types::{CommandFailure, Datum, FieldFailure, PluginError, Value as Cell};
use craft::plugin::ui::{self, ButtonSpec, Column, Declarations, DockZone, Layout, Node, PanelSpec, SelectionMode, TableSpec, UiEvent, Widget};
use craft::plugin::{commands, control, files, user_storage};
use serde_json::{Value, json};
use slicer_backend::solidcraft::{CollectError, collect_meshes};
use slicer_backend::{BackendError, MeshSource, SliceJob, SliceSettings, SlicerBackend, SlicerXBackend};
use std::sync::atomic::{AtomicU32, Ordering};

const PANEL: &str = "slicerx";
/// Where the STL fallback lands inside the `output` folder grant.
const TEMP_STL: &str = "_slicerx_tmp.stl";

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

/// The design's plugin document: `{settings, profile_name?, last_slice?}`.
fn load_doc() -> Result<Value, PluginError> {
    let text = commands::run("storage.get", "{}")?;
    let reply: Value = serde_json::from_str(&text).map_err(|e| invalid("storage", e))?;
    Ok(match reply.get("document") {
        Some(d) if d.is_object() => d.clone(),
        _ => json!({}),
    })
}

fn save_doc(doc: &Value) -> Result<(), PluginError> {
    commands::run("storage.set", &json!({"document": doc}).to_string()).map(|_| ())
}

fn load_settings(doc: &Value) -> Result<SliceSettings, PluginError> {
    match doc.get("settings") {
        Some(s) => SliceSettings::from_json(s).map_err(from_backend),
        None => Ok(SliceSettings::default()),
    }
}

fn parse_params(params: &str) -> Result<Value, PluginError> {
    if params.trim().is_empty() { Ok(json!({})) } else { serde_json::from_str(params).map_err(|e| invalid("params", e)) }
}

/// A plain file name or relative path inside the granted folder: no root, no `..`.
fn safe_relative(name: &str, field: &str) -> Result<String, PluginError> {
    let name = name.trim();
    let bad = name.is_empty() || name.starts_with(['/', '\\']) || name.contains(':') || name.split(['/', '\\']).any(|p| p.is_empty() || p == "." || p == "..");
    if bad { Err(invalid(field, "must be a file name inside the granted folder (no `..`, no absolute path)")) } else { Ok(name.to_owned()) }
}

fn text(v: &str) -> Cell {
    Cell::Text(v.to_owned())
}

/// The panel's rows: the settings first, then the last slice.
fn show(doc: &Value, settings: &SliceSettings) -> Result<(), PluginError> {
    let mut rows: Vec<(String, String)> = vec![
        ("Axis mode".into(), settings.axis_mode.label().into()),
        ("Preset".into(), settings.preset.clone()),
        ("G-code flavor".into(), settings.gcode_flavor.clone().unwrap_or_else(|| "preset".into())),
        ("Layer height".into(), settings.layer_height.map_or_else(|| "profile".into(), |v| format!("{v} mm"))),
        ("Wall loops".into(), settings.wall_loops.map_or_else(|| "profile".into(), |v| v.to_string())),
        ("Infill".into(), format!("{}{}", settings.sparse_infill_density.map_or_else(|| "profile".into(), |v| format!("{v}%")), settings.sparse_infill_pattern.as_ref().map_or_else(String::new, |p| format!(" {p}")))),
        ("Bed".into(), format!("{} x {} x {} mm", settings.bed.width_mm, settings.bed.depth_mm, settings.bed.height_mm)),
        ("Profile".into(), doc.get("profile_name").and_then(Value::as_str).map_or_else(|| if settings.imported_profile.is_some() { "imported".into() } else { "none".into() }, str::to_owned)),
    ];
    if let Some(last) = doc.get("last_slice") {
        let num = |k: &str| last.get(k).and_then(Value::as_f64).unwrap_or(0.0);
        let time = num("time_s");
        rows.push(("Layers".into(), format!("{}", num("layers"))));
        rows.push(("Print time".into(), format!("{}h {:02}m", (time / 3600.0) as u64, ((time % 3600.0) / 60.0) as u64)));
        rows.push(("Filament".into(), format!("{:.1} m, {:.1} g", num("filament_mm") / 1000.0, num("filament_g"))));
        rows.push(("G-code".into(), format!("{} ({} bytes)", last.get("output_file").and_then(Value::as_str).unwrap_or("not written"), num("gcode_bytes"))));
        rows.push(("Warnings".into(), format!("{}", last.get("warnings").and_then(Value::as_array).map_or(0, Vec::len))));
    }
    let mut cells = Vec::with_capacity(rows.len() * 3);
    for (i, (metric, value)) in rows.iter().enumerate() {
        cells.push(Datum { path: format!("/summary/{i}/id"), value: text(&format!("r{i}")) });
        cells.push(Datum { path: format!("/summary/{i}/metric"), value: text(metric) });
        cells.push(Datum { path: format!("/summary/{i}/value"), value: text(value) });
    }
    ui::clear_data(PANEL)?;
    ui::set_data(PANEL, &cells)?;
    ui::show_panel(PANEL, true)
}

/// Meshes by `model.mesh`, or by an STL export into the granted `output` folder.
fn acquire_meshes(mode: &str, tolerance: f64, only: Option<&str>) -> Result<Vec<MeshSource>, PluginError> {
    let run = |command: &str, args: &str| commands::run(command, args).map_err(|e| describe(&e));
    let via_stl = || -> Result<Vec<MeshSource>, PluginError> {
        commands::run("file.export_stl", &json!({"path": format!("grant:output/{TEMP_STL}")}).to_string())?;
        let data = files::read_file("output", TEMP_STL)?;
        Ok(vec![MeshSource::Bytes { name: "design".to_owned(), file_name: TEMP_STL.to_owned(), data }])
    };
    match mode {
        "stl_export" => via_stl(),
        "model_mesh" => collect_meshes(&run, tolerance, only).map_err(from_collect),
        _ => match collect_meshes(&run, tolerance, only) {
            // Too many triangles for `model.mesh` (it hands over at most 8192 corners): use the file.
            Err(CollectError::Command { reason, .. }) if only.is_none() => via_stl().map_err(|e| invalid("mesh_source", format!("model.mesh failed ({reason}) and the STL fallback failed too: {}", describe(&e)))),
            other => other.map_err(from_collect),
        },
    }
}

fn do_slice(doc: &mut Value, settings: &SliceSettings, params: &Value) -> Result<Value, PluginError> {
    let tolerance = params["mesh_tolerance"].as_f64().filter(|t| t.is_finite() && *t > 0.0).unwrap_or(0.05);
    let only = params["body"].as_str().filter(|s| !s.trim().is_empty());
    let mode = params["mesh_source"].as_str().unwrap_or("auto");
    let output = safe_relative(params["output_file"].as_str().filter(|s| !s.trim().is_empty()).unwrap_or("output.gcode"), "output_file")?;

    control::progress(0.0, "reading the model");
    let meshes = acquire_meshes(mode, tolerance, only)?;
    let last = AtomicU32::new(u32::MAX);
    let progress = |fraction: f32, stage: &str| {
        let percent = (fraction.clamp(0.0, 1.0) * 100.0) as u32;
        if last.swap(percent, Ordering::Relaxed) != percent {
            control::progress(fraction, stage);
        }
    };
    let cancelled = || control::cancelled();
    let outcome = SlicerXBackend.slice_with_hooks(&SliceJob::new(meshes, settings.clone()), &progress, &cancelled).map_err(from_backend)?;

    files::write_file("output", &output, &outcome.gcode)?;
    let summary = json!({
        "layers": outcome.layer_count,
        "time_s": outcome.time_s,
        "filament_mm": outcome.filament_mm,
        "filament_g": outcome.filament_g,
        "gcode_bytes": outcome.gcode.len(),
        "gcode_sha256": outcome.gcode_sha256,
        "warnings": outcome.warnings,
        "output_file": output,
        "axis_mode": settings.axis_mode,
    });
    doc["last_slice"] = summary.clone();
    Ok(summary)
}

fn import_profile(doc: &mut Value, settings: &mut SliceSettings, params: &Value) -> Result<Value, PluginError> {
    let name = params["profile_name"].as_str().map(str::trim).filter(|s| !s.is_empty());
    let raw = match (params["profile_json"].as_str().map(str::trim).filter(|s| !s.is_empty()), params["profile_file"].as_str().map(str::trim).filter(|s| !s.is_empty())) {
        (Some(json_text), _) => json_text.to_owned(),
        (None, Some(file)) => {
            let path = safe_relative(file, "profile_file")?;
            String::from_utf8(files::read_file("profiles", &path)?).map_err(|_| invalid("profile_file", "not UTF-8 text"))?
        }
        (None, None) => return Err(invalid("profile_json", "give the profile as text (profile_json) or as a file in the profiles folder (profile_file)")),
    };
    let profile: Value = serde_json::from_str(&raw).map_err(|e| invalid("profile_json", format!("not valid JSON: {e}")))?;
    let object = profile.as_object().ok_or_else(|| invalid("profile_json", "a profile is a JSON object"))?;
    let name = name.map(str::to_owned).or_else(|| object.get("name").and_then(Value::as_str).map(str::to_owned)).unwrap_or_else(|| "imported".to_owned());
    let keys = object.len();
    // Prove the profile slices-ready: resolving the config applies the same merge a slice does.
    let mut probe = settings.clone();
    probe.imported_profile = Some(profile.clone());
    probe.resolve_config().map_err(from_backend)?;

    user_storage::set(&format!("profile:{name}"), &raw)?;
    let activate = params["activate"].as_bool().unwrap_or(true);
    if activate {
        settings.imported_profile = Some(profile);
        doc["profile_name"] = json!(name);
    }
    Ok(json!({"profile": name, "keys": keys, "active": activate}))
}

impl exports::craft::plugin::entry::Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let params = parse_params(&params)?;
        let mut doc = load_doc()?;
        let mut settings = load_settings(&doc)?;
        let reply = match entry.as_str() {
            "configure" => {
                settings.apply_form(&params).map_err(from_backend)?;
                doc["settings"] = serde_json::to_value(&settings).map_err(|e| invalid("settings", e))?;
                save_doc(&doc)?;
                json!({"settings": doc["settings"]})
            }
            "import_profile" => {
                let reply = import_profile(&mut doc, &mut settings, &params)?;
                doc["settings"] = serde_json::to_value(&settings).map_err(|e| invalid("settings", e))?;
                save_doc(&doc)?;
                reply
            }
            "slice" => {
                // Form values apply to this slice only; `configure` is what saves them.
                let mut run_settings = settings.clone();
                run_settings.apply_form(&params).map_err(from_backend)?;
                let reply = do_slice(&mut doc, &run_settings, &params)?;
                save_doc(&doc)?;
                reply
            }
            "refresh" => json!({"settings": doc.get("settings"), "last_slice": doc.get("last_slice")}),
            _ => return Err(invalid("entry", format!("no entry `{entry}`"))),
        };
        show(&doc, &settings)?;
        Ok(reply.to_string())
    }
}

fn button(label: &str, entry: &str) -> ButtonSpec {
    ButtonSpec { label: label.into(), icon: None, entry: entry.into() }
}

fn column(key: &str, label: &str) -> Column {
    Column { key: key.into(), label: label.into(), unit: None }
}

impl exports::craft::plugin::ui_provider::Guest for Plugin {
    /// The same panel as `runtime.ui` in plugin.json.
    fn describe() -> Declarations {
        let table = TableSpec {
            bind: "/summary".into(),
            row_id: "id".into(),
            columns: vec![column("metric", "Setting"), column("value", "Value")],
            select: SelectionMode::None,
            on_select: None,
            on_edit: None,
        };
        let nodes = vec![
            Node { widget: Widget::Group(vec![1, 2]) },
            Node { widget: Widget::Toolbar(vec![button("Slice", "slice"), button("Configure", "configure"), button("Refresh", "refresh")]) },
            Node { widget: Widget::Table(table) },
        ];
        let panel = PanelSpec { id: PANEL.into(), title: "SlicerX".into(), zones: vec![DockZone::Right, DockZone::Bottom], layout: Layout { root: 0, nodes } };
        Declarations { ui_version: 1, panels: vec![panel], workspaces: vec![] }
    }

    fn on_event(_event: UiEvent) -> Result<(), PluginError> {
        Ok(())
    }

    fn on_enter(_workspace: String) -> Result<(), PluginError> {
        Ok(())
    }

    fn on_exit(_workspace: String) -> Result<(), PluginError> {
        Ok(())
    }
}

export!(Plugin);
