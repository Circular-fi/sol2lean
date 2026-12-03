#!/usr/bin/env bash
# The explorer's detection test (docs/explore/REPORT.md). Four bugs go into orrery's port from
# agent run 1 (docs/blind/orrery/Handlers-run1.lean), one at a time, each in an instruction the
# mainnet history never runs (tools/explore_mutants.py). Each mutant must still match the whole
# history, and the explorer must find a divergence. Exit 1 if a mutant goes unseen.
set -uo pipefail
source "$(dirname "$0")/env.sh"
cd "$ROOT"
H=ports/Gen/Orrery/Handlers.lean
keep=$(mktemp)
cp "$H" "$keep"
trap 'cp "$keep" "$H"; rm -f "$keep"' EXIT
missed=0
while IFS=$'\t' read -r m what; do
  python3 -I tools/explore_mutants.py "$m" docs/blind/orrery/Handlers-run1.lean "$H" || exit 2
  out=$(scripts/blind.sh explore orrery)
  history=$(grep -m1 "^A = B" <<<"$out" | cut -d' ' -f4)
  divergences=$(grep -m1 "^explore: [0-9]" <<<"$out" | sed -E 's/.* compared, ([0-9]+) divergence.*/\1/')
  echo "$m ($what): history $history, explorer $divergences divergence(s)"
  grep -m2 "DIVERGE" <<<"$out"
  if [ "$history" != "214/214" ] || [ "${divergences:-0}" = 0 ]; then missed=1; fi
done < <(python3 -I tools/explore_mutants.py --list)
exit "$missed"
