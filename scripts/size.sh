#!/usr/bin/env bash
# Build the renderer-only example and report its size.
#
# Usage:
#   scripts/size.sh                 # release-size profile
#   PROFILE=release scripts/size.sh # quality-first release profile
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"

profile=${PROFILE:-release-size}
example=${EXAMPLE:-svg}

cargo build --profile "$profile" --example "$example"

bin="target/$profile/examples/$example"
bytes=$(wc -c < "$bin")
human=$(awk -v bytes="$bytes" 'BEGIN { printf "%.1f MiB", bytes / 1048576 }')
printf '\n%-28s %10s (%s bytes)\n' "$example ($profile)" "$human" "$bytes"
