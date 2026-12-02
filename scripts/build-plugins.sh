#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
# Builds both SolidCraft plugins as WebAssembly components and zips them for Install plugin...
# Needs: rustup target wasm32-unknown-unknown, and wasm-tools (cargo install wasm-tools --locked).
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

export PATH="$HOME/.cargo/bin:$PATH"
command -v wasm-tools >/dev/null || { echo "wasm-tools is missing: cargo install wasm-tools --locked" >&2; exit 1; }

# crate (cargo name) -> package folder -> component file name
build() {
  local crate="$1" folder="$2" module="$3"
  local lib="${crate//-/_}"
  echo "==> building $crate"
  cargo build --release --target wasm32-unknown-unknown -p "$crate"
  # SolidCraft links no WASI: the module is wrapped as a component with no adapter.
  wasm-tools component new "target/wasm32-unknown-unknown/release/${lib}.wasm" -o "plugins/${folder}/${module}"
  local size
  size=$(stat -c %s "plugins/${folder}/${module}")
  echo "    plugins/${folder}/${module}: $((size / 1024)) KiB"
  if [ "$size" -gt $((16 * 1024 * 1024)) ]; then
    echo "    over SolidCraft's 16 MiB component cap" >&2
    exit 1
  fi
  rm -f "plugins/${folder}.zip"
  (cd "plugins/${folder}" && zip -q -r "../${folder}.zip" plugin.json "${module}")
  echo "    plugins/${folder}.zip"
}

build solidcraft-slicer-exporter slicerx-gcode slicerx-gcode.wasm
build solidcraft-slicer-studio slicerx-studio slicerx-studio.wasm
