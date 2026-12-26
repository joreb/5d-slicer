# 2. slicer-backend builds for wasm32-unknown-unknown

Status: accepted, 2026-12-02

## Context
Both plugins run as SolidCraft WebAssembly components on `wasm32-unknown-unknown`: no threads and
no operating system. `sx-core`'s default features pull in rayon and sx-geom.

## Decision
Depend on `sx-core` with `default-features = false` (no rayon, no sx-geom).

## Consequences
Slicing is single-threaded inside the plugins.

## Note: the getrandom custom backend
slicer-backend still pins `getrandom = "=0.3.4"`, selects its `custom` backend for wasm32 in
`.cargo/config.toml`, and defines `__getrandom_v03_custom` (a fixed xorshift sequence) in `lib.rs`,
copied from `sx-wasm`. The removed comments said `sx-core`'s Voronoi builder needs it. On 2026-12-02
that was no longer true: `cargo tree --target wasm32-unknown-unknown -i getrandom` shows only
slicer-backend itself depending on `getrandom`, because sx-boostvoronoi now uses the deterministic
`sx-cpp-map`. Removing it is issue #8. If a future dependency needs randomness, a fixed sequence is
acceptable only when the output does not depend on the values; G-code must stay byte-identical
across runs.
