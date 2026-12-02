# 2. slicer-backend builds for wasm32-unknown-unknown

Status: accepted, 2026-12-02

## Context
Both plugins run as SolidCraft WebAssembly components on `wasm32-unknown-unknown`: no threads and
no operating system. `sx-core`'s default features pull in rayon and sx-geom. Its Voronoi builder
links `getrandom` 0.3, and on wasm32 that has no system source of random numbers.

## Decision
- Depend on `sx-core` with `default-features = false` (no rayon, no sx-geom).
- Pin `getrandom = "=0.3.4"`, select its `custom` backend for wasm32 in `.cargo/config.toml`, and
  provide `__getrandom_v03_custom` in `crates/slicer-backend/src/lib.rs`.
- That function returns a fixed xorshift sequence. The only consumer is the wall generator's skip
  list, which uses the numbers to balance itself; its results do not depend on them. A fixed
  sequence keeps every run identical, which the byte-identical G-code rule requires. It is the same
  function `sx-wasm` carries (`slicerx/packages/core/wasm/src/lib.rs`).

## Consequences
The values are not random. Any future `sx-core` code that needs real randomness or secrecy cannot
use this backend. Moving `getrandom` past 0.3.4 means checking the custom-backend symbol name again.
