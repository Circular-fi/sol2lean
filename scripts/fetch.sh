#!/usr/bin/env bash
# Fetch the third-party programs the reproducible experiments port, at the commits the reports
# used (one commit each, no history). They are the subjects of the experiments, not dependencies
# of the tool. Re-running is a no-op.
#
#   solana-developers/program-examples (MIT)  phase 0 (escrow, token-swap), gate 0b (favorites, realloc)
#
# The three small programs this repository carries (programs/anchor-vault, programs/multisig,
# programs/serum-multisig-v070) are copies of permissively licensed sources; see NOTICE.
# The blind-trial targets are fetched on demand only: `scripts/blind.sh fetch <name>`.
set -euo pipefail
source "$(dirname "$0")/env.sh"
fetch_at https://github.com/solana-developers/program-examples "$ROOT/programs/pe" \
  f766367013b1906cb897cdfa90d0b8332db39ae8

# program-examples does not version its Cargo.lock files. programs/locks/pe holds the ones the
# ELFs in programs/elf/v0 were built with (anchor-lang 1.2.2). The model records the version a
# lock pins (gen/models/*.json, `anchor_lock`), so without them a fresh checkout generates
# different models, and `scripts/phase0.sh originals` would resolve newer dependencies.
(cd "$ROOT/programs/locks/pe" && find . -name Cargo.lock) | while read -r lock; do
  cp "$ROOT/programs/locks/pe/$lock" "$ROOT/programs/pe/$lock"
done
