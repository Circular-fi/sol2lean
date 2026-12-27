#!/usr/bin/env bash
# The agents' ports of the blind trials (docs/blind/<name>/Handlers-run1.lean) against the deployed
# programs: the whole history, every variant family, the final state, then the explorer's calls.
# ports/Gen/<Module>/Handlers.lean, a template, is put back afterwards.
#
#   scripts/blind-ports.sh [name …]     default: every trial whose program can be redistributed
set -uo pipefail
source "$(dirname "$0")/env.sh"
cd "$ROOT"
names=("$@")
[ ${#names[@]} -gt 0 ] || names=(truth-net orrery ncn-snapshot bootstrap-bond holderscan-dca)
status=0
for n in "${names[@]}"; do
  mod=$(python3 -I -c "import json,sys; print(json.load(open(sys.argv[1]))['module'])" "blind/$n.json") || exit 2
  h="ports/Gen/$mod/Handlers.lean"
  keep=$(mktemp)
  cp "$h" "$keep"
  trap 'cp "$keep" "$h"; rm -f "$keep"' EXIT
  cp "docs/blind/$n/Handlers-run1.lean" "$h"
  for cmd in check explore; do
    echo "== $n: $cmd"
    # these handlers were written before the ports logged their errors: they do not say the source line
    ERRORS=text KEEP_SNAPSHOT=1 scripts/blind.sh "$cmd" "$n" || { echo "$n: $cmd FAILED"; status=1; }
  done
  cp "$keep" "$h"
  rm -f "$keep"
  trap - EXIT
done
exit $status
