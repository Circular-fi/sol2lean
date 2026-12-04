#!/usr/bin/env bash
# The explorer's detection test (docs/explore/REPORT.md). Bugs go into an agent's port, one at a
# time, each in an instruction the mainnet history never runs (tools/explore_mutants.py): four into
# orrery's run 1 (docs/blind/orrery/Handlers-run1.lean), three into bootstrap-bond's run 1
# (`claim_rewards`). Each mutant must still match the whole history, and the explorer must find a
# divergence. Exit 1 if a mutant goes unseen.
set -uo pipefail
source "$(dirname "$0")/env.sh"
cd "$ROOT"
declare -A MODULE=([orrery]=Orrery [bootstrap-bond]=BootstrapBond)
declare -A HISTORY=([orrery]=214/214 [bootstrap-bond]=117/129)
keep=$(mktemp -d)
for t in "${!MODULE[@]}"; do cp "ports/Gen/${MODULE[$t]}/Handlers.lean" "$keep/$t.lean"; done
trap 'for t in "${!MODULE[@]}"; do cp "$keep/$t.lean" "ports/Gen/${MODULE[$t]}/Handlers.lean"; done; rm -rf "$keep"' EXIT
missed=0
while IFS=$'\t' read -r t m what; do
  [ -f "blind/$t.json" ] || { echo "$m: blind/$t.json missing (scripts/blind.sh fetch $t)"; missed=1; continue; }
  H="ports/Gen/${MODULE[$t]}/Handlers.lean"
  python3 -I tools/explore_mutants.py "$m" "docs/blind/$t/Handlers-run1.lean" "$H" || exit 2
  out=$(scripts/blind.sh explore "$t")
  history=$(grep -m1 "^A = B" <<<"$out" | cut -d' ' -f4)
  divergences=$(grep -m1 "^explore: [0-9]" <<<"$out" | sed -E 's/.* compared, ([0-9]+) divergence.*/\1/')
  echo "$m ($t: $what): history $history, explorer $divergences divergence(s)"
  grep -m2 "DIVERGE" <<<"$out"
  if [ "$history" != "${HISTORY[$t]}" ] || [ "${divergences:-0}" = 0 ]; then missed=1; fi
  cp "$keep/$t.lean" "$H"
done < <(python3 -I tools/explore_mutants.py --list)
exit "$missed"
