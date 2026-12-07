#!/bin/bash
#
# Sanitizer legs. Nightly only (`-Z sanitizer`, and `-Zbuild-std` for memory/thread).
#
# Usage: ci/sanitizer.sh [TARGET] [SANITIZERS]

set -eu

TARGET="${1:-x86_64-unknown-linux-gnu}"
SANITIZERS="${2:-address}"

export ASAN_OPTIONS="detect_odr_violation=0 detect_leaks=0"

for san in $SANITIZERS; do
  echo "=== sanitizer: ${san} on ${TARGET} ==="
  case "$san" in
    memory | thread)
      RUSTFLAGS="-Z sanitizer=${san}" \
        cargo -Zbuild-std test --workspace --lib --tests --target "$TARGET" --all-features
      ;;
    *)
      RUSTFLAGS="-Z sanitizer=${san}" \
        cargo test --workspace --lib --tests --target "$TARGET" --all-features
      ;;
  esac
done
