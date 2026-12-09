#!/usr/bin/env bash
# Diff the lean crate copies against their frozen vendor reference.
#
# Usage:
#   scripts/lean-diff.sh            # all crates
#   scripts/lean-diff.sh library    # one crate
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"

pairs=(
  "typst-library typst-lean-library"
  "typst-layout typst-lean-layout"
  "typst-realize typst-lean-realize"
  "typst-eval typst-lean-eval"
  "typst typst-lean"
)

want=${1:-}
for pair in "${pairs[@]}"; do
  read -r vendor lean <<<"$pair"
  if [ -n "$want" ] && [ "$want" != "$vendor" ] && [ "$want" != "$lean" ]; then
    continue
  fi
  echo "=== vendor/$vendor -> crates/$lean"
  diff -ru \
    --exclude Cargo.lock \
    --exclude target \
    "vendor/$vendor" "crates/$lean" || true
done
