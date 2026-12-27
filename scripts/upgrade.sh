#!/usr/bin/env bash
# Programs upgraded in place, from the original ELF to its port, by the upgradeable loader
# (docs/upgrade/REPORT.md). After scripts/phase2.sh, which builds six of the ports.
#
#   scripts/upgrade.sh          every scenario, upgraded before each step; every history, upgraded
#                               at ten points; what a cluster refuses. JOBS runs at a time (2).
set -euo pipefail
source "$(dirname "$0")/env.sh"
cd "$ROOT"
OUT="$S2L_WORK/upgrade"
mkdir -p "$OUT"

# the ports of the blind trials, from their published handlers; the templates are put back
declare -A MODULE=([orrery]=Orrery [ncn-snapshot]=NcnSnapshot [truth-net]=TruthNet [bootstrap-bond]=BootstrapBond [holderscan-dca]=HolderScanDca)
keep=$(mktemp -d)
for t in "${!MODULE[@]}"; do cp "ports/Gen/${MODULE[$t]}/Handlers.lean" "$keep/$t.lean"; done
trap 'for t in "${!MODULE[@]}"; do cp "$keep/$t.lean" "ports/Gen/${MODULE[$t]}/Handlers.lean"; done; rm -rf "$keep"' EXIT
for t in "${!MODULE[@]}"; do cp "docs/blind/$t/Handlers-run1.lean" "ports/Gen/${MODULE[$t]}/Handlers.lean"; done
for t in "${!MODULE[@]}"; do
  m="Gen.${MODULE[$t]}.Program"
  (cd ports && lake build "$m" | tail -1 && lake exe lean-svm build "$m" "$m.entrypoint" -o "$OUT/$t.so" > /dev/null)
done
(cd harness && cargo build -q --bin s2l-diff && cargo build -q --release --bin s2l-replay && cargo test -q --test upgrade)

G=programs/elf/gen
O=programs/elf/v0
{
  # `--errors text`: the blind trials' handlers do not say the source line of their errors
  while read -r scenario orig port errors; do
    for rent in default mainnet; do
      echo "$scenario ($rent rent)|$CARGO_TARGET_DIR/debug/s2l-diff $scenario $O/$orig.so $port --rent $rent --errors $errors --upgrade-at each"
    done
  done <<LIST
anchor-vault anchor_vault $G/anchor-vault.so exact
escrow escrow $G/escrow.so exact
token-swap swap_example $G/token-swap.so exact
favorites favorites $G/favorites.so exact
realloc anchor_realloc $G/realloc.so exact
multisig multisig $G/multisig.so exact
orrery orrery $OUT/orrery.so text
ncn-snapshot ncn-snapshot $OUT/ncn-snapshot.so text
LIST
  for n in msig "${!MODULE[@]}"; do
    C="phase1/corpus/$n"
    port="$OUT/$n.so" orig="$O/$n.so" pid=msigmtwzgXJHj2ext4XJjCDmpbcMuufFb5cHuwg6Xdt errors=text
    if [ "$n" = msig ]; then port="$G/serum-multisig.so" orig="$O/msig-mainnet.so" errors=exact
    else pid=$(python3 -I -c "import json,sys; print(json.load(open(sys.argv[1]))['program_id'])" "blind/$n.json"); fi
    limit=$(python3 -I tools/capture.py prefix "$C-signatures.json" "$C-transactions.jsonl")
    args="--program $pid --corpus $C-transactions.jsonl --signatures $C-signatures.json --a $orig --b $port --stub programs/elf/stub/noop.so --limit $limit --errors $errors"
    for f in external others clock earlier; do [ ! -f "$C-$f.json" ] || args+=" --$f $C-$f.json"; done
    [ ! -f "$C-programdata.json" ] || args+=" --program-data $C-programdata.json"
    # ten points of the transactions compared (those of an earlier version are not)
    total=$("$CARGO_TARGET_DIR/release/s2l-replay" $args | sed -nE 's#^A = B: [0-9]+/([0-9]+).*#\1#p')
    for k in 0 1 2 3 4 5 6 7 8 9; do
      echo "$n (after $((total * k / 10)) of $total transactions)|$CARGO_TARGET_DIR/release/s2l-replay $args --upgrade-at $((total * k / 10))"
    done
  done
} > "$OUT/runs.txt"

# one line per run; the whole output of one that fails
one() {
  local out
  if out=$(${1#*|} 2>&1); then echo "ok    ${1%%|*}: $(grep -E '^A = B|upgraded in place before' <<<"$out" | sed -E 's/ +fidelity.*//; s/^[a-z-]+: //')"
  else echo "FAIL  ${1%%|*}"; echo "$out" | tail -40; return 1; fi
}
export -f one
status=0
tr '\n' '\0' < "$OUT/runs.txt" | xargs -0 -n 1 -P "${JOBS:-2}" bash -c 'one "$1"' _ > "$OUT/result.txt" || status=1
sort "$OUT/result.txt"
echo "$(grep -c '^ok' "$OUT/result.txt") of $(wc -l < "$OUT/runs.txt" | tr -d ' ') runs without a divergence"
exit $status
