#!/usr/bin/env bash
# Build with a rebuilt std and immediate-abort panics for the smallest binary.
#
# Requires a nightly toolchain with the `rust-src` component:
#   rustup toolchain install nightly --component rust-src
#
# Usage:
#   scripts/size-extreme.sh
#   FEATURES=chemformula scripts/size-extreme.sh
#   EXAMPLE=svg FEATURES=full scripts/size-extreme.sh
#   MAX_BYTES=5242880 scripts/size-extreme.sh
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"

toolchain=${TOOLCHAIN:-nightly}
profile=${PROFILE:-release-size}
example=${EXAMPLE:-measure}
target=${TARGET:-x86_64-unknown-linux-gnu}

if ! rustup run "$toolchain" rustc --version >/dev/null 2>&1; then
  printf 'error: toolchain %q is not installed\n' "$toolchain" >&2
  exit 1
fi

if ! rustup component list --toolchain "$toolchain" --installed | grep -qx 'rust-src'; then
  printf 'error: the %s toolchain needs the rust-src component\n' "$toolchain" >&2
  printf '       rustup component add rust-src --toolchain %s\n' "$toolchain" >&2
  exit 1
fi

# Target-specific rustflags keep these unstable flags away from host build
# scripts while rebuilding std for the actual target.
cargo_flags_name="CARGO_TARGET_$(printf '%s' "$target" | tr '[:lower:]-' '[:upper:]_')_RUSTFLAGS"
rustflags="-Zunstable-options -Cpanic=immediate-abort"
rustflags="$rustflags -C relocation-model=static -C link-arg=-no-pie"
rustflags="$rustflags -C link-arg=-Wl,--icf=all"

args=(
  "+$toolchain"
  build
  --offline
  --target "$target"
  --profile "$profile"
  --example "$example"
  -Z build-std=std
)
if [ -n "${FEATURES:-}" ]; then
  args+=(--no-default-features --features "$FEATURES")
fi

env "$cargo_flags_name=$rustflags" cargo "${args[@]}"

bin="target/$target/$profile/examples/$example"

if [ "${STRIP_EH_FRAME:-0}" = "1" ]; then
  if ! command -v objcopy >/dev/null 2>&1; then
    printf 'error: STRIP_EH_FRAME=1 requires objcopy\n' >&2
    exit 1
  fi
  objcopy \
    --remove-section=.eh_frame \
    --remove-section=.eh_frame_hdr \
    --remove-section=.gcc_except_table \
    "$bin"
fi

bytes=$(wc -c < "$bin")
human=$(awk -v bytes="$bytes" 'BEGIN { printf "%.1f MiB", bytes / 1048576 }')
printf '\nextreme %-20s %10s (%s bytes)\n' "$example ($profile)" "$human" "$bytes"

if [ -n "${MAX_BYTES:-}" ] && [ "$bytes" -gt "$MAX_BYTES" ]; then
  max_human=$(awk -v bytes="$MAX_BYTES" 'BEGIN { printf "%.1f MiB", bytes / 1048576 }')
  printf 'error: %s exceeds the %s size budget\n' "$human" "$max_human" >&2
  exit 1
fi
