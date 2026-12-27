#!/usr/bin/env bash
# Rebuild everything phase 0 needs and rerun the three differentials (both rent configurations).
#   scripts/phase0.sh            # build Lean ports + harness, run diffs
#   scripts/phase0.sh originals  # also rebuild the original Anchor ELFs (cargo build-sbf, slow)
set -euo pipefail
source "$(dirname "$0")/env.sh"

if [ "${1:-}" = originals ]; then
  CARGO_TARGET_DIR="$S2L_SBF_TARGET" EXTRA="pe/basics/favorites/anchor/programs/favorites/Cargo.toml pe/basics/realloc/anchor/programs/anchor-realloc/Cargo.toml multisig/Cargo.toml" \
    "$ROOT/programs/build-originals.sh" v0
fi

# lean-svm pinned at a49cc65 (143c1ad until phase 3, then 1f8b057, then 67fed83) + local patches
cd "$ROOT/vendor/lean-svm"
if [ "$(git rev-parse HEAD)" != a49cc65f84682eca6c5ddaefc5c22a5a19a55b48 ]; then
  echo "vendor/lean-svm is not at the pinned commit" >&2; exit 1
fi
if git diff --quiet; then git apply "$ROOT/vendor/patches/0001-sol2lean-extra-syscalls.patch"; fi
if ! git diff --quiet -- . && ! diff -q <(git diff) "$ROOT/vendor/patches/0001-sol2lean-extra-syscalls.patch" >/dev/null; then
  echo "vendor/lean-svm has local changes that differ from vendor/patches: run scripts/setup.sh" >&2; exit 1
fi

cd "$ROOT/ports"
lake build
for p in AnchorVault:anchor_vault Escrow:escrow TokenSwap:swap_example Favorites:favorites Realloc:anchor_realloc Multisig:multisig; do
  lake exe lean-svm build "Ports.${p%%:*}" "Ports.${p%%:*}.entrypoint" -o "../programs/elf/lean/${p##*:}.so" | tail -1
done

cd "$ROOT/harness" && cargo build -q
cd "$ROOT"
mkdir -p docs/phase0/runs
status=0
for s in anchor-vault:anchor_vault escrow:escrow token-swap:swap_example favorites:favorites realloc:anchor_realloc multisig:multisig; do
  for rent in default mainnet; do
    "$CARGO_TARGET_DIR/debug/s2l-diff" "${s%%:*}" "programs/elf/v0/${s##*:}.so" "programs/elf/lean/${s##*:}.so" \
      --rent "$rent" --json "docs/phase0/runs/${s%%:*}.$rent-rent.json" | grep -E "steps match|frontier" | sed "s/^/${s%%:*} ($rent rent): /" || status=1
  done
done
exit $status
