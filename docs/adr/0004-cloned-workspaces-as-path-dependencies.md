# 4. slicerx and solidcraft are cloned workspaces used only as path dependencies

Status: accepted, 2026-12-02

## Context
`slicerx/` (sx-core) and `solidcraft/` are independent repositories, each a Cargo workspace of its
own.

## Decision
The root workspace lists only the three crates under `crates/`. `slicerx`, `solidcraft` and `src`
are `exclude`d and git-ignored. Crates reach them by relative `path` dependencies.

## Consequences
Building needs both clones next to `crates/`. Their versions are whatever is checked out; this
repository pins nothing.
