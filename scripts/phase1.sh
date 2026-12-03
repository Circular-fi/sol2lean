#!/usr/bin/env bash
# Phase 1: replay the mainnet history of the Serum multisig on its deployed ELF (A) and on the
# Lean port (B). Every step uses public chain data only ($RPC_URL, else the public endpoint).
#
#   scripts/phase1.sh capture   # (re)capture signatures, transactions (resumable), the deployed ELF
#   scripts/phase1.sh           # build the port + harness, replay the captured prefix: A=A, A=B, variants
#   scripts/phase1.sh final     # also compare the replayed program-owned accounts with mainnet now
#                               # (meaningful only once the whole history is captured)
#   scripts/phase1.sh mutants   # mutants of the port against the replay: traffic alone, then the
#                               # survivors with the variants
#   scripts/phase1.sh explore   # the explorer (docs/explore/REPORT.md) after the history: the port,
#                               # then each mutant `mutants` kept (phase1/mutants/<id>.so)
set -euo pipefail
source "$(dirname "$0")/env.sh"
PROGRAM=msigmtwzgXJHj2ext4XJjCDmpbcMuufFb5cHuwg6Xdt
C="$ROOT/phase1/corpus"
SIGS="$C/msig-signatures.json"
TXS="$C/msig-transactions.jsonl"
ORIG="$ROOT/programs/elf/v0/msig-mainnet.so"
LEAN="$ROOT/programs/elf/lean/msig-mainnet.so"
NAMES=create_multisig,create_transaction,approve,set_owners_and_change_threshold,set_owners,change_threshold,execute_transaction
RUNS="$ROOT/docs/phase1/runs"
cd "$ROOT"

if [ "${1:-}" = capture ]; then
  mkdir -p "$C"
  python3 -I tools/capture.py signatures "$PROGRAM" "$SIGS"
  CAPTURE_PACE="${CAPTURE_PACE:-1.0}" python3 -I tools/capture.py transactions "$SIGS" "$TXS" "${WORKERS:-4}"
  python3 -I tools/capture.py elf "$PROGRAM" "$ORIG" --expect \
    "$(python3 -I -c "import json; print(json.load(open('programs/elf/deployed.json'))['msig-mainnet']['elf_sha256'])")"
  python3 -I tools/capture.py external "$SIGS" "$TXS" "$PROGRAM" "$C/msig-external.json"
  exit 0
fi

# the Lean port (lean-svm pinned + patches: see scripts/phase0.sh)
(cd ports && lake build Ports.SerumMultisig && lake exe lean-svm build Ports.SerumMultisig Ports.SerumMultisig.entrypoint -o "$LEAN" | tail -1)
(cd harness && cargo build -q --release --bin s2l-replay)
REPLAY="$CARGO_TARGET_DIR/release/s2l-replay"

N=$(python3 -I tools/capture.py prefix "$SIGS" "$TXS")
TOTAL=$(python3 -I -c "import json,sys; print(len(json.load(open(sys.argv[1]))))" "$SIGS")
echo "captured without a gap: $N / $TOTAL transactions"
# the program's accounts created outside its history (owner and size today): computed by `capture`,
# here only when missing
[ -f "$C/msig-external.json" ] || python3 -I tools/capture.py external "$SIGS" "$TXS" "$PROGRAM" "$C/msig-external.json"
ARGS=(--program "$PROGRAM" --corpus "$TXS" --signatures "$SIGS" --a "$ORIG" --stub programs/elf/stub/noop.so --names "$NAMES" --limit "$N"
      --external "$C/msig-external.json")
python3 -I -c "import json,sys; json.dump(sys.argv[1:], open('phase1/replay-args.json','w'))" "${ARGS[@]}"
mkdir -p "$RUNS"

if [ "${1:-}" = mutants ]; then
  # the real traffic alone (mutants.result.json), then the survivors with the variants
  KEEP_ELF=phase1/mutants python3 -I tools/mutants.py ports/Ports/SerumMultisig.lean Ports.SerumMultisig \
    replay:phase1/replay-args.json "$ORIG" docs/phase1/mutants-serum-multisig.json
  python3 -I tools/phase1_mutants.py phase1/replay-args.json docs/phase1/mutants-serum-multisig.result.json \
    phase1/mutants docs/phase1/mutants-serum-multisig.variants.result.json
  exit 0
fi

if [ "${1:-}" = explore ]; then
  MODEL=gen/models/serum-multisig.json
  status=0
  "$REPLAY" "${ARGS[@]}" --b "$LEAN" --explore "$MODEL" | sed -n -e '/^A = B/p' -e '/^explore: calls/,$p' || status=1
  for so in $(ls phase1/mutants/SM*.so 2>/dev/null | sort -V); do
    out=$("$REPLAY" "${ARGS[@]}" --b "$so" --explore "$MODEL" || true)
    echo "$(basename "$so" .so): history $(grep -m1 '^A = B' <<<"$out" | cut -d' ' -f4)," \
      "explorer $(grep -m1 '^explore: [0-9]' <<<"$out" | sed -E 's/.* compared, ([0-9]+) divergence.*/\1/') divergence(s)"
  done
  exit $status
fi

FINAL=()
if [ "${1:-}" = final ]; then
  [ "$N" = "$TOTAL" ] || echo "warning: history not fully captured ($N / $TOTAL): the final state cannot match" >&2
  "$REPLAY" "${ARGS[@]}" --b "$ORIG" --json "$RUNS/owned.json" > /dev/null || true
  python3 -I tools/capture.py accounts "$RUNS/owned.json.owned.txt" "$C/msig-accounts-now.json"
  FINAL=(--final "$C/msig-accounts-now.json")
fi

status=0
echo "== A = A (deployed ELF against itself: checks the replay)"
"$REPLAY" "${ARGS[@]}" --b "$ORIG" --variants --json "$RUNS/replay-v0.json" "${FINAL[@]}" | grep -E '^A = B|^lamports|^variants|^final|DIVERGE' || status=1
echo "== A = B (deployed ELF against the Lean port)"
"$REPLAY" "${ARGS[@]}" --b "$LEAN" --variants --json "$RUNS/replay-lean.json" "${FINAL[@]}" || status=1
exit $status
