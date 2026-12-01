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
