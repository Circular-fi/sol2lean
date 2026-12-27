#!/usr/bin/env bash
# The explorer's detection test (docs/explore/REPORT.md). Bugs go into an agent's port, one at a
# time, each in an instruction the mainnet history never runs (tools/explore_mutants.py): four into
# orrery's run 1 (docs/blind/orrery/Handlers-run1.lean), three into bootstrap-bond's run 1
# (`claim_rewards`), four into holderscan-dca's run 1 (its admin instructions). Each mutant must
# still match the whole history, and the explorer must find a divergence, except for the two it is
# known to miss (holderscan-dca's H1 and H2). Exit 1 if a mutant goes unseen, or if one of those
# two is found (then update UNSEEN in tools/explore_mutants.py and the reports).
set -uo pipefail
source "$(dirname "$0")/env.sh"
cd "$ROOT"
declare -A MODULE=([orrery]=Orrery [bootstrap-bond]=BootstrapBond [holderscan-dca]=HolderScanDca)
declare -A HISTORY=([orrery]=214/214 [bootstrap-bond]=117/129 [holderscan-dca]=3101/3114)
keep=$(mktemp -d)
for t in "${!MODULE[@]}"; do cp "ports/Gen/${MODULE[$t]}/Handlers.lean" "$keep/$t.lean"; done
# the last mutant's ELF goes too: programs/elf/gen/<name>.so is where the port's is looked for
trap 'for t in "${!MODULE[@]}"; do cp "$keep/$t.lean" "ports/Gen/${MODULE[$t]}/Handlers.lean"; rm -f "programs/elf/gen/$t.so"; done; rm -rf "$keep"' EXIT
missed=0
while IFS=$'\t' read -r t m expect what; do
  [ -f "blind/$t.json" ] || { echo "$m: blind/$t.json missing (scripts/blind.sh fetch $t)"; missed=1; continue; }
  H="ports/Gen/${MODULE[$t]}/Handlers.lean"
  python3 -I tools/explore_mutants.py "$m" "docs/blind/$t/Handlers-run1.lean" "$H" || exit 2
  # `text`: these handlers do not say the source line of their errors, which must not count as seen
  out=$(ERRORS=text scripts/blind.sh explore "$t")
  history=$(grep -m1 "^A = B" <<<"$out" | cut -d' ' -f4)
  divergences=$(grep -m1 "^explore: [0-9]" <<<"$out" | sed -E 's/.* compared, ([0-9]+) divergence.*/\1/')
  echo "$m ($t: $what): history $history, explorer $divergences divergence(s) (expected: $expect)"
  grep -m2 "DIVERGE" <<<"$out"
  seen=$([ "${divergences:-0}" = 0 ] && echo unseen || echo seen)
  if [ "$history" != "${HISTORY[$t]}" ] || [ "$seen" != "$expect" ]; then missed=1; fi
  cp "$keep/$t.lean" "$H"
done < <(python3 -I tools/explore_mutants.py --list)
exit "$missed"
