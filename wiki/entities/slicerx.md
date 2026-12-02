---
title: SlicerX
created: 2026-12-01
updated: 2026-12-01
type: entity
tags: [slicerx, licensing]
sources: [raw/notes/claude-handoff-2026-12-01.md, raw/notes/repo-snapshot-2026-12-01.md]
confidence: high
---

# SlicerX

The slicing engine 5d-slicer builds on; github.com/slicerx-oss/slicerx, forked as joreb/slicerx (issues disabled).

- Core `sx-core` (`slicerx/packages/core`) is Apache-2.0 and is a path dependency of [slicer-backend](slicer-backend.md) ([repo snapshot](../raw/notes/repo-snapshot-2026-12-01.md)).
- Bundled profiles `packages/profiles` are AGPL-3.0-or-later and must not be linked, see [licensing constraints](../concepts/licensing-constraints.md).
- Credit line "Made possible by SlicerX" must be kept ([NOTICE](../raw/notes/repo-snapshot-2026-12-01.md)).
