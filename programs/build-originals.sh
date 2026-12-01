#!/usr/bin/env bash
# Build the original (Rust/Anchor) ELFs of the phase-0 programs. Usage: ./build-originals.sh [arch]
set -u
ARCH=${1:-v0}
export CARGO_TARGET_DIR="${S2L_SBF_TARGET:-${XDG_CACHE_HOME:-$HOME/.cache}/sol2lean/sbf-target}"
cd "$(dirname "$0")"
for m in anchor-vault/Cargo.toml pe/tokens/escrow/anchor/programs/escrow/Cargo.toml pe/tokens/token-swap/anchor/programs/token-swap/Cargo.toml ${EXTRA:-}; do
  echo "=== $m ($ARCH)"
  cargo build-sbf --manifest-path "$m" --arch "$ARCH" --sbf-out-dir elf/$ARCH 2>&1 | tail -15
done
ls -la elf/$ARCH
