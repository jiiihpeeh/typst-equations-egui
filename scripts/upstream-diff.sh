#!/usr/bin/env bash
# Write diffs of the vendored Typst crates against their registry sources.
# These are working notes for upstreaming, not a standalone patch set: the
# vendored Cargo.toml files also contain local path dependencies.
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
out=${1:-"$root/target/upstream-patches"}
mkdir -p "$out"

src=$(find "$HOME/.cargo/registry/src" -maxdepth 2 -type d -name 'typst-library-0.15.1' | head -1)
if [ -z "$src" ]; then
  echo "error: typst-library-0.15.1 not found in the cargo registry" >&2
  exit 1
fi
registry=$(dirname "$src")

for crate in typst typst-library typst-layout typst-realize typst-eval typst-html typst-svg; do
  from="$registry/$crate-0.15.1"
  to="$root/vendor/$crate"
  echo "diffing $crate"
  diff -ru \
    --exclude=Cargo.lock \
    --exclude=.cargo-ok \
    --exclude=.cargo_vcs_info.json \
    --exclude=Cargo.toml.orig \
    "$from" "$to" > "$out/$crate.patch" || true
done

echo "wrote patches to $out"
