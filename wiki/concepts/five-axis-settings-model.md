---
title: 5-axis settings model
created: 2026-12-01
updated: 2026-12-01
type: concept
tags: [kinematics, toolpath, gcode]
sources: [raw/notes/claude-handoff-2026-12-01.md, raw/notes/repo-snapshot-2026-12-01.md]
confidence: high
---

# 5-axis settings model

The 5-axis vocabulary already in `SliceSettings` (phase 1 stores it, phase 2 will read it) in [slicer-backend](../entities/slicer-backend.md) ([repo snapshot](../raw/notes/repo-snapshot-2026-12-01.md)).

## AxisMode
- `three_axis` (default) - only mode the backend slices.
- `indexed_five_axis` - 3+2: part tilted to a fixed orientation, then sliced 3-axis.
- `continuous_five_axis` - simultaneous 5-axis toolpaths.

## Kinematics (RotaryAxisConfig)
- `table_table` (default): both rotaries move the table; `head_table`; `head_head`.
- `axis_names`: G-code letters, default `['B','C']`.
- `limits_deg`: default B [-90, 90], C [-360, 360].
- `pivot_offset_mm`: pivot to nozzle tip, default 0.

## Bed
Default 256 x 256 x 250 mm.

Implementing this is the next phase, see [project status](../summaries/project-status.md).
