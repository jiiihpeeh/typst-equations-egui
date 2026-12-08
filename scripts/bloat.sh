#!/usr/bin/env bash
# Show the largest crates in the renderer-only example.
#
# Requires `cargo install cargo-bloat`. The `bloat` profile keeps symbols;
# cargo-bloat reports approximate .text sizes.
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"

cargo bloat --profile bloat --example svg --crates -n "${TOP:-60}" "$@"
