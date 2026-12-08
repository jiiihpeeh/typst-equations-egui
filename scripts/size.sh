#!/usr/bin/env bash
# Build a renderer-only example and report its size.
#
# Usage:
#   scripts/size.sh                                  # default features
#   FEATURES=stix scripts/size.sh                    # minimal fork
#   PROFILE=release FEATURES=stix scripts/size.sh    # quality profile
#   EXAMPLE=svg FEATURES=stix scripts/size.sh        # needs svg-backend
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"

profile=${PROFILE:-release-size}
example=${EXAMPLE:-measure}

args=(--profile "$profile" --example "$example")
if [ -n "${FEATURES:-}" ]; then
  args+=(--no-default-features --features "$FEATURES")
fi

cargo build "${args[@]}"

bin="target/$profile/examples/$example"
bytes=$(wc -c < "$bin")
human=$(awk -v bytes="$bytes" 'BEGIN { printf "%.1f MiB", bytes / 1048576 }')
printf '\n%-28s %10s (%s bytes)\n' "$example ($profile)" "$human" "$bytes"
