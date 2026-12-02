---
title: Project status and open tasks
created: 2026-12-01
updated: 2026-12-01
type: summary
tags: [status, architecture]
sources: [raw/notes/claude-handoff-2026-12-01.md, raw/notes/repo-snapshot-2026-12-01.md]
confidence: high
---

# Project status and open tasks

Where 5d-slicer stands on 2026-12-01: 3-axis slicing plugins for SolidCraft exist; 5-axis is modelled in settings but not implemented. Nothing is committed to git yet.

## What exists
- Rust workspace with three crates, see [crate architecture](../concepts/crate-architecture.md) ([repo snapshot](../raw/notes/repo-snapshot-2026-12-01.md)).
- [slicer-backend](../entities/slicer-backend.md) slices **3-axis only**; `IndexedFiveAxis` and `ContinuousFiveAxis` return `UnsupportedAxisMode` ([repo snapshot](../raw/notes/repo-snapshot-2026-12-01.md)).
- Plugin `slicerx-gcode` is built (.wasm + zip). Plugin `slicerx-studio` is built too (2026-12-02, after a borrow-check fix in `import_profile`): `plugins/slicerx-studio.zip`, 4.4 MiB component.
- Python stub package `5d-slicer` (placeholder description), empty README ([hand-off](../raw/notes/claude-handoff-2026-12-01.md)).

## Where we left off
The last Claude Code session (2026-12-01, a8667c54) only produced a hand-off document; it recorded **no ongoing tasks** ([hand-off](../raw/notes/claude-handoff-2026-12-01.md)). No earlier sessions, `.remember` notes, or GitHub issues exist (`joreb/slicerx` fork has issues disabled).

## Open tasks (Rakazo board)
| Ref | Task | Priority |
|---|---|---|
| ~~RAK-7~~ | Done 2026-12-02: slicerx-studio built and zipped, see [build procedure](../procedures/build-solidcraft-plugins.md) | high |
| ~~RAK-8~~ | Done 2026-12-02: pushed to joreb/5d-slicer on `main` | normal |
| ~~RAK-10~~ | Done 2026-12-02: profiles fetched on demand by `scripts/fetch-profiles.sh`, never bundled, see [licensing](../concepts/licensing-constraints.md) | normal |
| RAK-9 | README + pyproject description, with SlicerX credit | low |

## Next phase (not yet ticketed)
Phase 2 = 5-axis: read [RotaryAxisConfig / kinematics](../concepts/five-axis-settings-model.md), implement 3+2 indexing, then continuous 5-axis toolpaths and rotary G-code.

## Open threads
- Which real machine (kinematics, axis names, limits) is the first 5-axis target?
- Does SolidCraft's 16 MiB cap leave room for 5-axis code in one component?
