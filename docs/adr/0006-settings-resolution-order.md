# 6. How slicing settings resolve into the engine config

Status: accepted, 2026-12-02

## Decision
- `SliceSettings::resolve_config` layers, last one winning: the preset, then the imported profile,
  then `extra_config` (raw Orca-key overrides), then the typed fields, then the bed's
  `printable_area` and `printable_height`.
- Profile metadata keys (`PROFILE_META_KEYS`) are dropped from the imported profile.
- Every typed field but `preset` and `bed` is optional. A missing one keeps the value of the layer
  below it: the imported profile, the preset or the engine.
- `from_json` is tolerant: missing keys take defaults and unknown keys are ignored, so stored
  settings and callers' options may carry more.
- `apply_form`: a key the form leaves out keeps its value, and blank text clears nothing.
- The studio's `import_profile` resolves the config with the new profile before saving it, so a
  profile that would fail a slice is refused at import.

## Consequences
A form cannot reset a field back to "use the profile" value; that needs editing the stored settings.
