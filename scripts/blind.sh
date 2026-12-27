#!/usr/bin/env bash
# Blind trial: agents port a deployed Anchor program that this project never ported; its mainnet
# history (replay + variants) is the only oracle. No hand-written handler or scenario exists.
#
#   scripts/blind.sh setup <name> <program_id> <repo_url> <commit> <crate path in repo> <LeanModule> [workspace dir in repo]
#                                       source at the verified commit → programs/blind/<name>,
#                                       config → blind/<name>.json; the Cargo workspace (its profile:
#                                       `overflow-checks`) defaults to the crate's nearest ancestor
#                                       whose Cargo.toml has `[workspace]`, else the repository root
#   scripts/blind.sh generate <name>    model → generated Lean, without compiling it or reading the
#                                       chain: lists what is refused and what is left to Holes.lean
#   scripts/blind.sh fetch <name>       the source at the recorded commit and the deployed ELF, for a
#                                       target set up before (blind/<name>.json): reproduce its trial
#   scripts/blind.sh capture <name>     signatures, transactions with their token balances (resumable),
#                                       deployed ELF, accounts created outside the history, parent
#                                       block times after Alpenglow, and the versions of the program
#                                       that ran before its last deployment (public RPC, or $RPC_URL)
#   scripts/blind.sh replay <name>      A = A on the deployed ELF with every variant family (checks
#                                       the replay context), then the final state vs mainnet now
#                                       (KEEP_SNAPSHOT=1: vs the snapshot already taken)
#   scripts/blind.sh skeleton <name>    model → generated Lean skeleton → sBPF → skeleton differential
#                                       on the history, then on calls the history never made, guided by
#                                       the original's errors (validates the generator on this program)
#   scripts/blind.sh check <name>       compile ports/Gen/<Module>/Handlers.lean and compare the program
#                                       with the deployed ELF on the whole history, every variant
#                                       family, and the final state
#   scripts/blind.sh explore <name>     after the whole history, calls to every instruction built from
#                                       the model and steered by the original's errors, compared with
#                                       the port (EXPLORE_SELF=1: the original on both sides)
#   scripts/blind.sh circular <name> [replay|skeleton|check] [N]
#                                       the N most recent transactions (default 20), each on the exact
#                                       state it ran against, from Circular Replay (CIRCULAR_API_KEY;
#                                       25 000 credits per transaction, cached; YES=1 above 50;
#                                       N = cached: only the snapshots already fetched), each verified
#                                       against the chain first (tools/circular.py verify)
#   scripts/blind.sh prepare <name> <runs>
#                                       <runs> isolated workspaces $S2L_WORK/agents/<name>-run<i>
#   scripts/blind.sh evaluate <name> <runs>
#                                       integrity + independent re-check (the handlers compiled in a
#                                       sandbox) + final state + explorer → docs/blind/; exit 1
#                                       unless all pass
set -euo pipefail
source "$(dirname "$0")/env.sh"
cd "$ROOT"
cmd="${1:?usage: see the header}"
name="${2:?program name}"
CFG="blind/$name.json"
C="phase1/corpus/$name"
cfg() { python3 -I -c "import json,sys; print(json.load(open(sys.argv[1]))[sys.argv[2]])" "$CFG" "$1"; }

if [ "$cmd" = fetch ]; then
  # the source at the commit recorded by `setup` (blind/<name>.json), without its history, and
  # the deployed ELF read from the chain (one RPC call). The source is never versioned; the ELF only
  # for a target with a license (NOTICE), the others have none.
  fetch_at "$(cfg repo)" "programs/blind/$name" "$(cfg commit)"
  [ -f "programs/elf/v0/$name.so" ] || python3 -I tools/capture.py elf "$(cfg program_id)" "programs/elf/v0/$name.so" \
    --expect "$(cfg elf_sha256)"
  exit 0
fi

if [ "$cmd" = setup ]; then
  pid="$3"; repo="$4"; commit="$5"; crate="$6"; mod="$7"; wsdir="${8:-}"
  mkdir -p blind programs/blind
  fetch_at "$repo" "programs/blind/$name" "$commit"
  python3 -I - "$CFG" "$name" "$pid" "$repo" "$commit" "programs/blind/$name/$crate" "programs/blind/$name" "$mod" "$wsdir" <<'EOF'
import json, os, re, sys
out, name, pid, repo, commit, crate, root, mod, wsdir = sys.argv[1:]
if wsdir:
    ws = os.path.normpath(os.path.join(root, wsdir))
else:  # the nearest ancestor of the crate with a `[workspace]` Cargo.toml, else the repository root
    ws, d = root, os.path.dirname(os.path.normpath(crate))
    while len(d) >= len(root):
        t = os.path.join(d, "Cargo.toml")
        if os.path.exists(t) and re.search(r"^\[workspace\]", open(t).read(), re.M):
            ws = d
            break
        d = os.path.dirname(d)
print(f"Cargo workspace: {ws}")
json.dump({"name": name, "program_id": pid, "repo": repo, "commit": commit, "crate": crate.rstrip("/"),
           "workspace": ws, "module": mod, "elf": name, "oracle": f"replay:{name}:{pid}",
           "gen_args": ["--program-id", pid]}, open(out, "w"), indent=1)
EOF
  cat "$CFG"; echo
  exit 0
fi

pid=$(cfg program_id)
mod=$(cfg module)
ORIG="programs/elf/v0/$name.so"
STUB=programs/elf/stub/noop.so

# The deployed ELF: refused if its hash differs from the one recorded (blind/<name>.json, else
# programs/elf/deployed.json); recorded on first fetch (trust on first use), with OtterSec's verdict
# on the source when it has one.
fetch_elf() {
  local expect
  # the hash the config recorded, else the versioned one (programs/elf/deployed.json)
  expect=$(python3 -I -c "
import json, sys
c, d = json.load(open(sys.argv[1])), json.load(open('programs/elf/deployed.json')).get(sys.argv[2], {})
print(c.get('elf_sha256') or (d.get('elf_sha256', '') if d.get('program_id') == c['program_id'] else ''))" "$CFG" "$name")
  if [ -n "$expect" ]; then
    # a local copy is used only if it still has the recorded hash
    if [ "$(python3 -I -c "import sys; sys.path.insert(0, 'tools'); import capture; print(capture.elf_hash(open(sys.argv[1], 'rb').read()))" "$ORIG" 2>/dev/null)" != "$expect" ]; then
      python3 -I tools/capture.py elf "$pid" "$ORIG" --expect "$expect"
    fi
    return
  fi
  python3 -I tools/capture.py elf "$pid" "$ORIG"
  python3 -I - "$CFG" "$ORIG" <<'PY'
import json, sys
sys.path.insert(0, "tools")
import capture
c = json.load(open(sys.argv[1]))
c["elf_sha256"] = capture.elf_hash(open(sys.argv[2], "rb").read())
json.dump(c, open(sys.argv[1], "w"), indent=1)
print("recorded elf_sha256", c["elf_sha256"])
PY
  python3 -I tools/capture.py ottersec "$pid" || true
}

# model → generated Lean (ports/Gen/<Module>)
generate() {
  (cd gen && CARGO_TARGET_DIR="$S2L_GEN_TARGET" cargo build -q --release)
  # `model_args`: the build's `--features`, when it has other ones than the crate's default
  # shellcheck disable=SC2046
  "$S2L_GEN_TARGET/release/s2l-model" "$(cfg crate)" -o "gen/models/$name.json" $(python3 -I -c "import json,sys; print(' '.join(json.load(open(sys.argv[1])).get('model_args', [])))" "$CFG")
  # shellcheck disable=SC2046
  python3 -I tools/s2l_gen.py "gen/models/$name.json" "$mod" $(python3 -I -c "import json,sys; print(' '.join(json.load(open(sys.argv[1]))['gen_args']))" "$CFG")
}

# … → sBPF: the skeleton (handlers replaced by a sentinel)
build_skeleton() {
  generate
  (cd ports && lake build "Gen.$mod.Proofs" "Gen.$mod.Skeleton" 2>&1 | grep -E "error|warning: declaration uses 'sorry'" && exit 1 || true)
  mkdir -p programs/elf/gen
  (cd ports && lake exe lean-svm build "Gen.$mod.Skeleton" "Gen.$mod.Skeleton.entrypoint" -o "../programs/elf/gen/$name.skeleton.so" | grep "ELF .so size")
  profile=$(python3 -I -c "import json,sys; print(json.load(open(sys.argv[1]))['profile'])" "ports/Gen/$mod/Report.json")
  vcodes=$(python3 -I -c "import json,sys; c=json.load(open(sys.argv[1])).get('validation_codes',[]); print(','.join(map(str,c)))" "ports/Gen/$mod/Report.json")
}

# the whole program: the generated layer and ports/Gen/<Module>/Handlers.lean
build_program() {
  (cd ports && lake build "Gen.$mod.Program" 2>&1 | grep -E "error" -A4 && exit 1 || true)
  mkdir -p programs/elf/gen
  (cd ports && lake exe lean-svm build "Gen.$mod.Program" "Gen.$mod.Program.entrypoint" -o "../programs/elf/gen/$name.so" | grep "ELF .so size")
}

names() {
  [ -f "gen/models/$name.json" ] && python3 -I -c "import json,sys; print(','.join(i['name'] for i in json.load(open(sys.argv[1]))['instructions']))" "gen/models/$name.json"
}

if [ "$cmd" = circular ]; then
  # Circular Replay (https://docs.circular.fi/v2/replay): the program's most recent transactions,
  # each run on the exact state it ran against (no history, no replay-context rule). Needs
  # CIRCULAR_API_KEY; one transaction costs 25 000 credits, fetched once and cached.
  what="${3:-replay}"; recent="${4:-20}"
  D="$S2L_WORK/circular/$name"
  fetch_elf
  # N = cached: the snapshots already fetched, no request to Circular
  [ "$recent" = cached ] || python3 -I tools/circular.py fetch "$pid" "$D" --recent "$recent" ${YES:+--yes}
  # Circular's snapshots against the RPC: signatures, balances, clock, the program's bytecode
  python3 -I tools/circular.py verify "$D" --elf "$ORIG" --program "$pid"
  [ -d "$S2L_WORK/mainnet-programs" ] || python3 -I tools/circular.py programs "$S2L_WORK/mainnet-programs"
  (cd harness && cargo build -q --release --features circular --bin s2l-circular)
  EXTRA=()
  case "$what" in
    replay) B="$ORIG" ;;
    skeleton) build_skeleton; B="programs/elf/gen/$name.skeleton.so"; EXTRA=(--skeleton "$profile" --validation-codes "$vcodes") ;;
    check) build_program; B="programs/elf/gen/$name.so" ;;
    *) echo "circular: replay | skeleton | check" >&2; exit 2 ;;
  esac
  n=$(names || true); [ -n "$n" ] && EXTRA+=(--names "$n")
  mkdir -p "docs/blind/$name"
  REPLAY_PROGRAMS_DIR="$S2L_WORK/mainnet-programs" "$CARGO_TARGET_DIR/release/s2l-circular" --program "$pid" --dir "$D" --b "$B" \
    --variants-all "${EXTRA[@]}" --json "docs/blind/$name/circular-$what.json" | grep -vE "^variants |program override"
  exit "${PIPESTATUS[0]}"
fi

if [ "$cmd" = generate ]; then
  generate
  exit 0
fi

if [ "$cmd" = capture ]; then
  mkdir -p phase1/corpus
  [ -s "$C-signatures.json" ] || python3 -I tools/capture.py signatures "$pid" "$C-signatures.json"
  CAPTURE_PACE="${CAPTURE_PACE:-1.0}" python3 -I tools/capture.py transactions "$C-signatures.json" "$C-transactions.jsonl" "${WORKERS:-4}"
  rm -f "$ORIG"  # read it again from the chain, against the recorded hash when there is one
  fetch_elf
  python3 -I tools/capture.py external "$C-signatures.json" "$C-transactions.jsonl" "$pid" "$C-external.json"
  python3 -I tools/capture.py others "$C-transactions.jsonl" "$pid" "$C-others.json"
  python3 -I tools/capture.py clock "$C-transactions.jsonl" "$C-clock.json"
  python3 -I tools/capture.py programdata "$pid" "$C-programdata.json"
  # the versions that ran before the last deployment, when the history has more than one (rule 29):
  # their ELFs next to the deployed one, listed in $C-earlier.json
  CAPTURE_PACE="${CAPTURE_PACE:-0.3}" python3 -I tools/capture.py earlier-elf "$pid" "$C-signatures.json" "$C-transactions.jsonl" "$S2L_WORK/earlier/$name"
  python3 -I - "$S2L_WORK/earlier/$name/earlier.json" "$name" "$C-earlier.json" <<'PY'
import json, shutil, sys
src, name, out = sys.argv[1:]
v = json.load(open(src))
for x in v:
    dst = f"programs/elf/v0/{name}.earlier-{x['deployed_slot']}.so"
    shutil.copyfile(x["file"], dst)
    x["file"] = dst
if v:
    json.dump(v, open(out, "w"), indent=1)
    print(f"{len(v)} earlier version(s) → {out}")
PY
  exit 0
fi

(cd harness && cargo build -q --release --bin s2l-replay)
REPLAY="$CARGO_TARGET_DIR/release/s2l-replay"
N=$(python3 -I tools/capture.py prefix "$C-signatures.json" "$C-transactions.jsonl")
TOTAL=$(python3 -I -c "import json,sys; print(len(json.load(open(sys.argv[1]))))" "$C-signatures.json")
echo "captured without a gap: $N / $TOTAL transactions"
ARGS=(--program "$pid" --corpus "$C-transactions.jsonl" --signatures "$C-signatures.json" --a "$ORIG" --stub "$STUB" --limit "$N")
[ -f "$C-external.json" ] && ARGS+=(--external "$C-external.json")
[ -f "$C-others.json" ] && ARGS+=(--others "$C-others.json")
[ -f "$C-clock.json" ] && ARGS+=(--clock "$C-clock.json")
[ -f "$C-programdata.json" ] && ARGS+=(--program-data "$C-programdata.json")
[ -f "$C-earlier.json" ] && ARGS+=(--earlier "$C-earlier.json")
if [ -f "gen/models/$name.json" ]; then
  ARGS+=(--names "$(python3 -I -c "import json,sys; print(','.join(i['name'] for i in json.load(open(sys.argv[1]))['instructions']))" "gen/models/$name.json")")
fi
RUNS="docs/blind/$name"
# the lines a failure logs: the same (exact), or but for the source line of the handlers' errors (text)
ERRORS="${ERRORS:-exact}"
mkdir -p "$RUNS"

case "$cmd" in
  replay)
    # (the braces: `grep` may keep nothing, but a divergence of A = A stops here)
    "$REPLAY" "${ARGS[@]}" --b "$ORIG" --variants-all --json "$RUNS/replay-a.json" | { grep -vE "^variants " || true; }
    if [ "$N" = "$TOTAL" ]; then
      # KEEP_SNAPSHOT=1: compare with the snapshot already taken (a regression run), not today's chain
      if [ "${KEEP_SNAPSHOT:-}" != 1 ] || [ ! -f "$C-accounts-now.json" ]; then
        python3 -I tools/capture.py accounts "$RUNS/replay-a.json.owned.txt" "$C-accounts-now.json"
      fi
      "$REPLAY" "${ARGS[@]}" --b "$ORIG" --final "$C-accounts-now.json" --json "$RUNS/replay-a-final.json" | grep -E "^A = B|^fidelity|^lamports|^token|^final|differs"
    fi ;;
  skeleton)
    build_skeleton
    "$REPLAY" "${ARGS[@]}" --b "programs/elf/gen/$name.skeleton.so" --errors exact --variants-all --skeleton "$profile" --validation-codes "$vcodes" \
      --explore "gen/models/$name.json" --explore-json "$RUNS/explore-skeleton.json" \
      --json "$RUNS/skeleton.json" | grep -E "^A = B|^skeleton|DIVERGE|known gap|^explore: ([0-9]|past)" ;;
  check)
    # the handlers (ports/Gen/<Module>/Handlers.lean) against the deployed ELF: the whole history,
    # every variant family, and the final state against mainnet when the history is complete
    build_program
    FINAL=()
    if [ "$N" = "$TOTAL" ] && [ -f "$C-accounts-now.json" ]; then FINAL=(--final "$C-accounts-now.json"); fi
    "$REPLAY" "${ARGS[@]}" --b "programs/elf/gen/$name.so" --errors "$ERRORS" --variants-all "${FINAL[@]}" --json "$RUNS/check.json" \
      | grep -E "^A = B|^final|DIVERGE|known gap|differs" ;;
  explore)
    # calls the history never made (harness/src/explore.rs), from the state the whole history
    # leaves, compared with the port (ports/Gen/<Module>/Handlers.lean); EXPLORE_SELF=1: the
    # original on both sides (the explorer's own determinism); EXPLORE_BUDGET, EXPLORE_ROUNDS
    if [ "${EXPLORE_SELF:-}" = 1 ]; then B="$ORIG"; OUT="$RUNS/explore-self.json"; else build_program; B="programs/elf/gen/$name.so"; OUT="$RUNS/explore.json"; fi
    "$REPLAY" "${ARGS[@]}" --b "$B" --errors "$ERRORS" --explore "gen/models/$name.json" --explore-json "$OUT" \
      ${EXPLORE_BUDGET:+--explore-budget "$EXPLORE_BUDGET"} ${EXPLORE_ROUNDS:+--explore-rounds "$EXPLORE_ROUNDS"} \
      | sed -n -e '/^A = B/p' -e '/^explore: calls/,$p'
    exit "${PIPESTATUS[0]}" ;;
  prepare)
    for i in $(seq 1 "${3:-3}"); do python3 -I tools/phase3/prepare.py "$name" --label "$name-run$i"; done ;;
  evaluate)
    labels=(); for i in $(seq 1 "${3:-3}"); do labels+=("$name-run$i"); done
    status=0
    python3 -I tools/phase3/evaluate.py "${labels[@]}" --out "$RUNS/results.json" || status=1
    # each agent's program after the whole history: its end state against mainnet now, when the
    # history is complete, then the explorer's calls
    FINAL=()
    if [ "$N" = "$TOTAL" ] && [ -f "$C-accounts-now.json" ]; then FINAL=(--final "$C-accounts-now.json"); fi
    for l in "${labels[@]}"; do
      echo "== $l: final state, explorer"
      [ -f "$S2L_WORK/agents-eval/$l/program.so" ] || { echo "no program to run"; continue; }
      "$REPLAY" "${ARGS[@]}" --b "$S2L_WORK/agents-eval/$l/program.so" "${FINAL[@]}" --json "$RUNS/$l.final.json" \
        --explore "gen/models/$name.json" --explore-json "$RUNS/explore-$l.json" \
        | { grep -E "^A = B|^final|differs|^explore: [0-9]|DIVERGE" || true; } \
        || { echo "$l: REFUSED: the history, the final state or the explorer diverges"; status=1; }
    done
    exit $status ;;
  *) echo "unknown command $cmd" >&2; exit 2 ;;
esac
