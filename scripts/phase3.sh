#!/usr/bin/env bash
# Phase 3: agents write the handlers of generated skeletons; lean-svm and the differential gate them.
#
#   scripts/phase3.sh prepare [program …]    isolated workspaces in $S2L_WORK/agents/<program>
#                                            (skeleton generated fresh, empty Handlers.lean, the
#                                            Rust sources, BRIEF.md, check.sh). Then give each
#                                            workspace to an agent: "read BRIEF.md, edit only
#                                            Handlers.lean, test with ./check.sh".
#   scripts/phase3.sh reference [program …]  the hand-written handlers of phase 2 in each workspace:
#                                            check.sh must pass (validates the oracle and the brief)
#   scripts/phase3.sh evaluate [program …]   integrity, independent re-check in a fresh workspace
#                                            (the handlers compiled in a sandbox: tools/phase3/sandbox.py),
#                                            metrics → docs/phase3/results.json; exit 1 unless all pass
set -euo pipefail
source "$(dirname "$0")/env.sh"
cd "$ROOT"
cmd="${1:-evaluate}"
shift || true
PROGS=("$@")
[ ${#PROGS[@]} -gt 0 ] || PROGS=(favorites anchor-vault escrow token-swap serum-multisig)

case "$cmd" in
  prepare)
    for p in "${PROGS[@]}"; do python3 -I tools/phase3/prepare.py "$p"; done ;;
  reference)
    for p in "${PROGS[@]}"; do
      ws=$(python3 -I tools/phase3/prepare.py "$p" --root "$S2L_WORK/agents-ref")
      mod=$(python3 -I -c "import json,sys; print(json.load(open(sys.argv[1]))['module'])" "$ws/config.json")
      cp "ports/Gen/$mod/Handlers.lean" "$ws/ports/Gen/$mod/Handlers.lean"
      "$ws/check.sh" | tail -1
    done ;;
  evaluate)
    mkdir -p docs/phase3
    python3 -I tools/phase3/evaluate.py "${PROGS[@]}" --out docs/phase3/results.json ;;
  *) echo "usage: $0 prepare|reference|evaluate [program …]" >&2; exit 2 ;;
esac
