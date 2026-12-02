# 7. 5-axis settings are stored now; only 3-axis slices

Status: accepted, 2026-12-02

## Context
5-axis is the next phase. The plugins already save settings with each design.

## Decision
- `AxisMode` names `ThreeAxis`, `IndexedFiveAxis` (3+2: the part is indexed to a fixed tilt and then
  sliced three-axis) and `ContinuousFiveAxis` (simultaneous 5-axis toolpaths).
- `RotaryAxisConfig` (kinematics, axis names, limits, pivot offset) is stored in phase 1 and read in
  phase 2.
- `SlicerXBackend` slices `ThreeAxis` only and refuses the rest with
  `BackendError::UnsupportedAxisMode`.

## Consequences
Designs saved today keep their 5-axis settings when phase 2 lands. Until then, choosing a 5-axis
mode fails the slice with a clear message.
