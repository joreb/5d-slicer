# 5d-slicer

Slicing plugins for [SolidCraft](https://github.com/joreb/solidcraft), built on the
[SlicerX](https://github.com/joreb/slicerx) slicing engine (`sx-core`, Apache-2.0). Three-axis
today; the settings model already stores the 5-axis modes and rotary axes for the next phase.

Made possible by SlicerX (https://slicerx.app/support).

## Workspace

| Crate | What it does |
| --- | --- |
| `crates/slicer-backend` | Slicing backend over `sx-core`: 3-axis slicing, Apache-2.0 presets, profile import |
| `crates/solidcraft-slicer-exporter` | SolidCraft export plugin: `File > Export > G-code (SlicerX)` |
| `crates/solidcraft-slicer-studio` | SolidCraft panel plugin: docked SlicerX panel with per-design settings |

`slicerx/` and `solidcraft/` are local clones used as path dependencies only; they are
git-ignored and excluded from this workspace.

## Build

```
rustup target add wasm32-unknown-unknown
cargo install wasm-tools --locked
./scripts/build-plugins.sh
```

The script builds both plugins to `wasm32-unknown-unknown`, wraps them as components (no WASI
adapter), checks SolidCraft's 16 MiB cap and zips `plugins/<name>/` with its `plugin.json`.
Load the zip through SolidCraft's **Install plugin...**.

## Printer profiles (AGPL — not bundled)

Stock printer/filament/process profiles from SlicerX, OrcaSlicer and Bambu Studio are
AGPL-3.0-or-later data and are deliberately **not** linked into or shipped with the plugins
(`packages/profiles` is never a dependency; no profile files are embedded). You get them
yourself and import them at run time:

1. `./scripts/fetch-profiles.sh slicerx resolved/creality.json`
   (resolves straight into ready profiles; `orca`/`bambu` fetch the raw OrcaSlicer and
   Bambu Studio vendor trees; files land in git-ignored `profiles/` with a source manifest)
2. Put the JSON in the `profiles` folder SolidCraft approved for the SlicerX Studio plugin,
   then use the panel's **import_profile** (`profile_file`), or paste the JSON as
   `profile_json` in the panel or the G-code exporter.

The backend (`SliceSettings.imported_profile`) merges the import over the preset; meta keys
OrcaSlicer uses (`inherits`, `from`, `setting_id`, ...) are dropped on merge.

## Licence

Apache-2.0, (C) 2026 joreb — see `NOTICE`. Keep the "Made possible by SlicerX" credit wherever
third-party credits appear (Apache 2.0 s.4(d) passes on the SlicerX NOTICE).
