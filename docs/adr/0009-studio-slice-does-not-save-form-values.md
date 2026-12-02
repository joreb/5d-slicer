# 9. Studio panel: `slice` does not save its form values

Status: accepted, 2026-12-02

## Decision
In the studio panel, values in the `slice` form apply to that slice only. `configure` is the entry
that saves settings into the design.

## Consequences
A user can try a setting once without changing the saved design. To keep it, they run `configure`.
