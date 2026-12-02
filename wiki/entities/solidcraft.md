---
title: SolidCraft
created: 2026-12-01
updated: 2026-12-01
type: entity
tags: [solidcraft, plugin]
sources: [raw/notes/claude-handoff-2026-12-01.md, raw/notes/repo-snapshot-2026-12-01.md]
confidence: high
---

# SolidCraft

The CAD host app the plugins run in; MIT OR Apache-2.0, cloned at `solidcraft/` (has its own CLAUDE.md, AGENTS.md).

- Plugin interface: WebAssembly component, `craft:plugin@0.2.0`; no WASI linked, so components are built without an adapter ([hand-off](../raw/notes/claude-handoff-2026-12-01.md)).
- Command plugin component capped at **16 MiB**; manifests set limits fuel 5e10, 128 MiB memory, 30 s deadline ([repo snapshot](../raw/notes/repo-snapshot-2026-12-01.md)).
- Host commands the plugins call: `document.inspect`, `model.mesh`.
- Install via "Install plugin..." with the zip from the [build procedure](../procedures/build-solidcraft-plugins.md); layout in [crate architecture](../concepts/crate-architecture.md).
