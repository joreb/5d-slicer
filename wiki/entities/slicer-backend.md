---
title: slicer-backend
created: 2026-12-01
updated: 2026-12-01
type: entity
tags: [architecture, slicerx, toolpath]
sources: [raw/notes/claude-handoff-2026-12-01.md, raw/notes/repo-snapshot-2026-12-01.md]
confidence: high
---

# slicer-backend

The shared Rust crate wrapping [SlicerX](slicerx.md) sx-core; 3-axis now, settings ready for 5-axis.

- Depends on sx-core with no default features (no rayon, no sx-geom) so it builds for wasm32-unknown-unknown; pins `getrandom = 0.3.4` with a custom backend for sx-core's Voronoi builder ([repo snapshot](../raw/notes/repo-snapshot-2026-12-01.md)).
- Modules: `backend` (`SlicerBackend`, `SlicerXBackend`, `SliceJob`, `MeshSource`), `config` (`SliceSettings`, see [5-axis settings model](../concepts/five-axis-settings-model.md)), `presets`, `solidcraft` (mesh collection), `tests`.
- Presets: generic_marlin2 (default), generic_klipper, generic_bambu, generic_reprap, generic_voron.
- Errors: `UnsupportedAxisMode`, `UnknownPreset`, `Setting`, `EmptyMesh`, mesh errors.
- Used by both plugins, see [crate architecture](../concepts/crate-architecture.md).
