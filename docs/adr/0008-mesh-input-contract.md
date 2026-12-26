# 8. Mesh input contract and the SolidCraft command boundary

Status: accepted, 2026-12-02

## Decision
- `MeshSource::Indexed` triangles are in millimeters, Z up, wound counterclockwise as seen from
  outside: SolidCraft's `model.mesh` output, passed through as is.
- Positions are `f32`. That is plenty for a printed part and is what the slicer holds; `model.mesh`'s
  f64 values are narrowed on read.
- `slicer_backend::solidcraft` takes the command runner as a closure (`RunCommand`). The plugins pass
  `craft::plugin::commands::run`; the tests pass a fake, so the design-reading code is tested without
  a host.

## Consequences
A caller with other units or winding has to convert before building a `MeshSource`.
