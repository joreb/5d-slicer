# 3. Plugin components are built small, without a WASI adapter

Status: accepted, 2026-12-02

## Context
SolidCraft caps a command plugin's component at 16 MiB and links no WASI.

## Decision
- Root `[profile.release]`: `opt-level = "s"`, `lto = true`, `strip = true`, `codegen-units = 1`,
  `panic = "abort"`.
- `scripts/build-plugins.sh` wraps the core module with `wasm-tools component new` and no adapter,
  and fails the build if a component exceeds 16 MiB.

## Consequences
A panic aborts the plugin with no unwinding. Release builds are slow (LTO, a single codegen unit).
Components were about 4.3 to 4.4 MiB on 2026-12-02.
