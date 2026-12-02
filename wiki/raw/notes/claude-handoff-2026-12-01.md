---
ingested: 2026-12-01
sha256: 9029efa3f496d5b0ae2cb45cbc74a7b7fdb32ef18b1c02e75fb3a490ab8edd00
---

# Claude Code hand-off document (session a8667c54, 2026-12-01)

Verbatim project-relevant part of the hand-off Claude Code wrote when Joseph moved to Rakazo.

## Project: 5d-slicer
- Path: `/mnt/d/GIthub/5d-slicer`. Licence Apache-2.0, copyright 2026 joreb.
- Purpose: slicing plugins for SolidCraft, built on the SlicerX slicing engine (`sx-core`, Apache-2.0). Plugins target SolidCraft's WebAssembly plugin interface `craft:plugin@0.2.0`.
- Rust workspace (`Cargo.toml`): resolver 3, edition 2024, rust-version 1.98, version 0.1.0, `publish = false`. Members:
  - `crates/slicer-backend`
  - `crates/solidcraft-slicer-exporter` (has a `wit` folder)
  - `crates/solidcraft-slicer-studio` (has a `wit` folder)
- `slicerx/` and `solidcraft/` are cloned repositories used as path dependencies only. They are workspaces of their own, excluded from this workspace and git-ignored. `solidcraft/` carries its own `CLAUDE.md` and `AGENTS.md`.
- Release profile is tuned for size (`opt-level = "s"`, LTO, strip, `codegen-units = 1`, `panic = "abort"`) because SolidCraft caps a command plugin's component at 16 MiB.
- Plugin packages:
  - `plugins/slicerx-gcode` (from crate `solidcraft-slicer-exporter`): `plugin.json` plus `slicerx-gcode.wasm`; `plugins/slicerx-gcode.zip` exists.
  - `plugins/slicerx-studio` (from crate `solidcraft-slicer-studio`): only `plugin.json` present, no `.wasm` or zip yet.
- SolidCraft links no WASI: the wasm module is wrapped as a component with no adapter.
- There is also a Python package stub: `pyproject.toml` (name `5d-slicer`, Python >= 3.13, `uv_build` backend, script `5d-slicer = "5d_slicer:main"`), source in `src/5d_slicer`, `.python-version` 3.13. Description is still the placeholder "Add your description here".
- `README.md` is empty.

## Licensing constraints (from NOTICE)
- Keep the line "Made possible by SlicerX" (https://slicerx.app/support) wherever the product shows third-party credits: Apache License section 4(d) passes the SlicerX NOTICE on.
- SlicerX's bundled printer profiles (`packages/profiles`) are AGPL-3.0-or-later and must NOT be linked into the plugins. Users import OrcaSlicer, Bambu Studio or SlicerX profiles at run time as JSON data.
- SolidCraft is MIT OR Apache-2.0.

## Repository state on 2026-12-01
- Branch `master`, no commits yet; everything is untracked (`.cargo/`, `.gitignore`, `.python-version`, `Cargo.lock`, `Cargo.toml`, `NOTICE`, `README.md`, `crates/`, `plugins/`, `pyproject.toml`, `scripts/`, `src/`).
- Pull requests would normally target `main`.
- `.gitignore` excludes `target/`, `plugins/*/*.wasm`, `plugins/*.zip`, `slicerx/`, `solidcraft/`, `.venv` and Python build output.

## Ongoing tasks
- None recorded. No earlier session history or saved memories existed for this project when this was written.

## Environment notes
- The `mem0` and `sourcegraph` servers failed to connect in the last session (sourcegraph is missing the `SOURCEGRAPH_ENDPOINT` environment variable).
- The caveman status line badge is not set up yet in `~/.claude/settings.json`.

# Skills

## build-solidcraft-plugins
Use when the plugins need to be rebuilt and packaged for SolidCraft's "Install plugin...".
1. Make sure the prerequisites exist: `rustup target add wasm32-unknown-unknown` and `cargo install wasm-tools --locked`.
2. From the repository root run `scripts/build-plugins.sh`.
3. For each crate the script runs `cargo build --release --target wasm32-unknown-unknown -p <crate>`, then `wasm-tools component new target/wasm32-unknown-unknown/release/<lib>.wasm -o plugins/<folder>/<module>` (no WASI adapter).
4. It prints the component size and fails if it is over 16 MiB.
5. It zips `plugin.json` and the `.wasm` into `plugins/<folder>.zip`.
6. Mapping: `solidcraft-slicer-exporter` to `plugins/slicerx-gcode/slicerx-gcode.wasm`; `solidcraft-slicer-studio` to `plugins/slicerx-studio/slicerx-studio.wasm`.

