#!/usr/bin/env bash
# One-time setup of a fresh clone:
#   1. lean-svm (git submodule) at its pinned commit, with the local patch (vendor/patches/0001);
#   2. the third-party programs the experiments port (scripts/fetch.sh);
#   3. the compressed mainnet captures expanded (phase1/corpus/*.gz);
#   4. the builds: Lean library and ports (lake), harness and model builder (cargo).
# Requirements: git, elan (Lean; the toolchain in ports/lean-toolchain is installed on demand),
# Rust (stable, cargo). `cargo build-sbf` (Solana platform tools) only for `phase0.sh originals`.
set -euo pipefail
source "$(dirname "$0")/env.sh"
cd "$ROOT"
for t in git lake cargo; do
  command -v "$t" >/dev/null || { echo "missing: $t (see README.md, Requirements)" >&2; exit 1; }
done
# When the pin moves, the submodule still holds the previous pin's patch: drop it (its only local
# changes are vendor/patches, re-applied below) so that the new commit can be checked out.
want=$(git ls-tree HEAD vendor/lean-svm | awk '{print $3}')
if [ -e vendor/lean-svm/.git ] && [ "$(git -C vendor/lean-svm rev-parse HEAD)" != "$want" ]; then
  git -C vendor/lean-svm checkout -q -- .
fi
git submodule update --init vendor/lean-svm
# An earlier version of the patch gives way to this one; any other change is not ours to drop.
PATCH=vendor/patches/0001-sol2lean-extra-syscalls.patch
held=$(git -C vendor/lean-svm diff)
if [ -n "$held" ] && [ "$held" != "$(cat "$PATCH")" ]; then
  for c in $(git log --format=%H -- "$PATCH"); do
    if [ "$held" = "$(git show "$c:$PATCH" 2>/dev/null)" ]; then git -C vendor/lean-svm checkout -q -- .; held=""; break; fi
  done
  [ -z "$held" ] || { echo "vendor/lean-svm has local changes that are not $PATCH" >&2; exit 1; }
fi
[ -n "$held" ] || git -C vendor/lean-svm apply "$ROOT/$PATCH"
scripts/fetch.sh
for f in phase1/corpus/*.gz; do
  [ -f "${f%.gz}" ] || gunzip -k "$f"
done
(cd ports && lake build)
(cd harness && cargo build -q && cargo build -q --release --bin s2l-replay)
(cd gen && CARGO_TARGET_DIR="$S2L_GEN_TARGET" cargo build -q --release)
echo "setup done (builds in $S2L_WORK)"
