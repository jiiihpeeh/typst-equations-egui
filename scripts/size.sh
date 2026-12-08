#!/usr/bin/env bash
# Build a renderer-only example and report its size.
#
# Usage:
#   scripts/size.sh                                  # default features
#   FEATURES=equations scripts/size.sh               # minimal equation build
#   PROFILE=release FEATURES=equations scripts/size.sh
#   MAX_BYTES=10485760 FEATURES=equations scripts/size.sh  # fail above 10 MiB
#   EXAMPLE=svg scripts/size.sh                       # default build
#   EXAMPLE=svg FEATURES=full scripts/size.sh         # full/SVG-backend build
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"

profile=${PROFILE:-release-size}
example=${EXAMPLE:-measure}

args=(--locked --profile "$profile" --example "$example")
if [ -n "${FEATURES:-}" ]; then
  args+=(--no-default-features --features "$FEATURES")
fi

cargo build "${args[@]}"

bin="target/$profile/examples/$example"
bytes=$(wc -c < "$bin")
human=$(awk -v bytes="$bytes" 'BEGIN { printf "%.1f MiB", bytes / 1048576 }')
printf '\n%-28s %10s (%s bytes)\n' "$example ($profile)" "$human" "$bytes"

if [ -n "${MAX_BYTES:-}" ] && [ "$bytes" -gt "$MAX_BYTES" ]; then
  max_human=$(awk -v bytes="$MAX_BYTES" 'BEGIN { printf "%.1f MiB", bytes / 1048576 }')
  printf 'error: %s exceeds the %s size budget\n' "$human" "$max_human" >&2
  exit 1
fi
