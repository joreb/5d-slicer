---
title: Licensing constraints
created: 2026-12-01
updated: 2026-12-01
type: concept
tags: [licensing, slicerx]
sources: [raw/notes/claude-handoff-2026-12-01.md, raw/notes/repo-snapshot-2026-12-01.md]
confidence: high
---

# Licensing constraints

The licence rules every change must respect; repo is Apache-2.0, (C) 2026 joreb ([NOTICE](../raw/notes/repo-snapshot-2026-12-01.md)).

- Keep "Made possible by SlicerX" (https://slicerx.app/support) wherever third-party credits appear: Apache 2.0 s.4(d) passes on the [SlicerX](../entities/slicerx.md) NOTICE.
- Never link SlicerX `packages/profiles` (AGPL-3.0-or-later). Users import OrcaSlicer / Bambu Studio / SlicerX profiles at run time as JSON.
- [SolidCraft](../entities/solidcraft.md) is MIT OR Apache-2.0: compatible.
