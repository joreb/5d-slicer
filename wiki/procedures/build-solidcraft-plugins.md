---
title: Build SolidCraft plugins
created: 2026-12-01
updated: 2026-12-01
type: procedure
tags: [build, plugin]
sources: [raw/notes/claude-handoff-2026-12-01.md, raw/notes/repo-snapshot-2026-12-01.md]
confidence: high
---

# Build SolidCraft plugins

Rebuild and package both plugins as zips for [SolidCraft](../entities/solidcraft.md)'s "Install plugin..." ([hand-off](../raw/notes/claude-handoff-2026-12-01.md), [script](../raw/notes/repo-snapshot-2026-12-01.md)).

## When this applies
After any change to the backend or a plugin crate, or to ship a release.

## The rule
1. Prereqs: `rustup target add wasm32-unknown-unknown`; `cargo install wasm-tools --locked`.
2. From repo root: `scripts/build-plugins.sh`.
3. Per crate it runs `cargo build --release --target wasm32-unknown-unknown -p <crate>`, then `wasm-tools component new` (no WASI adapter).
4. Fails if a component exceeds 16 MiB; then zips `plugin.json` + wasm to `plugins/<folder>.zip`.
5. Mapping: `solidcraft-slicer-exporter` -> `slicerx-gcode`; `solidcraft-slicer-studio` -> `slicerx-studio`.

## Pitfalls
- `.wasm` and zips are git-ignored; rebuild, don't commit them.

## See Also
[crate architecture](../concepts/crate-architecture.md), [project status](../summaries/project-status.md)
