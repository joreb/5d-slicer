---
ingested: 2026-12-02
upstream-licence: AGPL-3.0-or-later
---

# Import vendor printer profiles (RAK-10)

Use when a slice should use real printer profiles (SlicerX, OrcaSlicer or Bambu Studio data)
instead of the Apache-2.0 generic presets. The AGPL profile data is never linked into or
bundled with the plugins; you download it yourself and import it at run time.

## 1. Fetch the profile files you want

1. Prerequisite: `curl`.
2. From the repository root, run `scripts/fetch-profiles.sh <source> <path>...`.
   Sources: `slicerx` (packages/profiles of joreb/slicerx; `resolved/<printer>.json` files are
   ready to import, e.g. `resolved/creality.json`), `orca` (OrcaSlicer resources/profiles),
   `bambu` (Bambu Studio resources/profiles). Each URL is echoed to the terminal and logged in
   `profiles/MANIFEST.md`.
3. Files land in `profiles/` (git-ignored, never packaged or committed).

## 2. Get them into SolidCraft

1. Point SolidCraft's plugin-approval **profiles** folder at a location you control (or use
   where it already points) and copy the fetched JSON there.
2. In the SlicerX Studio panel choose **import_profile** and give `profile_file`
   (e.g. `resolved/creality.json`), or paste the file's text as `profile_json`. Both validate
   the profile by resolving it exactly as a slice would, store it in user storage, and can
   activate it for the design.
3. The G-code (SlicerX) exporter takes the same profile text as its `profile_json` field.

## Licence rules

- The fetched files are AGPL-3.0-or-later (SlicerX: `packages/profiles/LICENSE`; OrcaSlicer
  and Bambu Studio publish the same licence class). Personal import is fine; redistribution or
  committing them here is not.
- The backend merges the import over the preset (`SliceSettings.imported_profile`) and drops
  OrcaSlicer metadata keys such as `inherits`, `from` and `setting_id`.
- Keep "Made possible by SlicerX" (https://slicerx.app/support) wherever third-party credits
  appear (Apache 2.0 s.4(d) passes on the SlicerX NOTICE).
