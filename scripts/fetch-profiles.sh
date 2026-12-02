#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

BASE_slicerx="https://raw.githubusercontent.com/joreb/slicerx/main/packages/profiles"
BASE_orca="https://raw.githubusercontent.com/OrcaSlicer/OrcaSlicer/main/resources/profiles"
BASE_bambu="https://raw.githubusercontent.com/bambulab/BambuStudio/master/resources/profiles"

out="profiles"
[ "$1" = "--out" ] && { out="$2"; shift 2; }
[ $# -ge 2 ] || { echo "usage: fetch-profiles.sh [--out DIR] <slicerx|orca|bambu> <path>...

Examples:
  fetch-profiles.sh slicerx resolved/creality.json
  fetch-profiles.sh slicerx resolved/prusa.json resolved/qidi.json

Paths are relative to the source's profile root:
  slicerx https://github.com/joreb/slicerx/tree/main/packages/profiles
  orca    https://github.com/OrcaSlicer/OrcaSlicer/tree/main/resources/profiles
  bambu   https://github.com/bambulab/BambuStudio/tree/master/resources/profiles" >&2; exit 2; }

src="$1"; shift
base_var="BASE_$src"
case $src in slicerx|orca|bambu) base="${!base_var}";; *) echo "unknown source '$src' (slicerx|orca|bambu)" >&2; exit 2;; esac

man="$out/MANIFEST.md"
if [ ! -f "$man" ]; then
  mkdir -p "$out"
  {
    echo "# Fetched printer profiles"
    echo
    echo "Downloaded by scripts/fetch-profiles.sh for personal import only."
    echo "These are AGPL-3.0-or-later data files (SlicerX: packages/profiles/LICENSE)."
    echo "Do not redistribute or commit them; the plugins never bundle them."
    echo
    echo "| file | source URL |"
    echo "| --- | --- |"
  } > "$man"
fi

for path in "$@"; do
  dest="$out/$src/$path"
  mkdir -p "$(dirname "$dest")"
  url="$base/$path"
  curl -fsSL "$url" -o "$dest"
  echo "| $src/$path | $url |" >> "$man"
  echo "fetched $src/$path"
done

echo
echo "Next: put the JSON in the profiles folder SolidCraft approved for the SlicerX Studio"
echo "plugin (read grant 'profiles'), then open the SlicerX panel and import it by file, or"
echo "paste its text as profile_json in the G-code (SlicerX) exporter."
