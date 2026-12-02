---
title: Crate architecture
created: 2026-12-01
updated: 2026-12-01
type: concept
tags: [architecture, plugin]
sources: [raw/notes/claude-handoff-2026-12-01.md, raw/notes/repo-snapshot-2026-12-01.md]
confidence: high
---

# Crate architecture

How the workspace is split: one shared backend, two thin SolidCraft plugin crates.

- [slicer-backend](../entities/slicer-backend.md): settings model, presets, SolidCraft mesh collection, `SlicerBackend` trait over sx-core ([repo snapshot](../raw/notes/repo-snapshot-2026-12-01.md)).
- `solidcraft-slicer-exporter` (77 lines) -> plugin `slicerx-gcode`: File > Export G-code exporter.
- `solidcraft-slicer-studio` (279 lines) -> plugin `slicerx-studio`: docked panel with configure / import_profile / slice / refresh.
- Both plugin crates have a `wit/plugin.wit` for [SolidCraft](../entities/solidcraft.md) `craft:plugin@0.2.0`.
- `slicerx/` and `solidcraft/` are cloned repos, path deps only, excluded and git-ignored ([hand-off](../raw/notes/claude-handoff-2026-12-01.md)).
- Release profile is size-tuned (`opt-level="s"`, LTO, strip, 1 codegen unit, abort) for the 16 MiB cap.

Data flow: SolidCraft `document.inspect` / `model.mesh` -> `collect_meshes` -> `SliceJob` -> sx-core -> G-code.
