# 5. AGPL printer profiles are never linked or bundled

Status: accepted, 2026-12-02

## Context
The vendor printer profiles in `slicerx/packages/profiles` come from OrcaSlicer and Bambu Studio and
are AGPL. Everything here is Apache-2.0.

## Decision
- `crates/slicer-backend/src/presets.rs` ships only clean Apache-2.0 presets that name
  OrcaSlicer-compatible keys `sx-core` reads.
- Vendor profiles are imported at run time as JSON (`SliceSettings.imported_profile`): through the
  studio panel's `import_profile` entry (`profile_file` in the granted `profiles` folder, or
  `profile_json`) or the exporter's `profile_json` field.
- `scripts/fetch-profiles.sh` downloads them on the user's request into `profiles/`, which is
  git-ignored; nothing ships them.

## Consequences
Users fetch and import profiles themselves. A slice from a built-in preset will not match a vendor
profile slice.
