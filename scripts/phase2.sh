#!/usr/bin/env bash
# Phase 2: generate lean-svm skeletons from the Anchor sources, prove what the generated checks
# imply, and run them through the differential.
#
#   scripts/phase2.sh            # models → Lean (Types, Validate, Proofs, Skeleton, Program) → ELFs
#                                # → skeleton differential (all programs) → full differential
#                                # (programs with handlers)
#   scripts/phase2.sh checks     # also the check-removal mutants of every skeleton (about an hour)
set -euo pipefail
source "$(dirname "$0")/env.sh"
cd "$ROOT"

# name : crate dir : Lean module : original ELF : scenario (or "replay") : extra generator args
PROGRAMS=(
  "serum-multisig:programs/serum-multisig-v070/programs/multisig:SerumMultisig:msig-mainnet:replay:--program-id msigmtwzgXJHj2ext4XJjCDmpbcMuufFb5cHuwg6Xdt"
  "multisig:programs/multisig:Multisig:multisig:multisig:"
  "favorites:programs/pe/basics/favorites/anchor/programs/favorites:Favorites:favorites:favorites:"
  "realloc:programs/pe/basics/realloc/anchor/programs/anchor-realloc:Realloc:anchor_realloc:realloc:"
  "anchor-vault:programs/anchor-vault:AnchorVault:anchor_vault:anchor-vault:"
  "escrow:programs/pe/tokens/escrow/anchor/programs/escrow:Escrow:escrow:escrow:"
  "token-swap:programs/pe/tokens/token-swap/anchor/programs/token-swap:TokenSwap:swap_example:token-swap:"
)

(cd gen && CARGO_TARGET_DIR="$S2L_GEN_TARGET" cargo build -q --release)
(cd harness && cargo build -q && cargo build -q --release --bin s2l-replay)
MODEL="$S2L_GEN_TARGET/release/s2l-model"
mkdir -p gen/models programs/elf/gen docs/phase2/runs

status=0
for p in "${PROGRAMS[@]}"; do
  IFS=: read -r name dir mod orig oracle extra <<< "$p"
  echo "== $name"
  "$MODEL" "$dir" -o "gen/models/$name.json"
  # shellcheck disable=SC2086
  python3 -I tools/s2l_gen.py "gen/models/$name.json" "$mod" $extra
  (cd ports && lake build "Gen.$mod.Proofs" "Gen.$mod.Skeleton" 2>&1 | grep -E "error|warning: declaration uses 'sorry'" && exit 1 || true)
  (cd ports && lake exe lean-svm build "Gen.$mod.Skeleton" "Gen.$mod.Skeleton.entrypoint" -o "../programs/elf/gen/$name.skeleton.so" | grep "ELF .so size")
  profile=$(python3 -I -c "import json,sys; print(json.load(open(sys.argv[1]))['profile'])" "ports/Gen/$mod/Report.json")
  vcodes=$(python3 -I -c "import json,sys; c=json.load(open(sys.argv[1])).get('validation_codes',[]); print(','.join(map(str,c)))" "ports/Gen/$mod/Report.json")
  has_handlers=$(grep -q "SolanaM.fail (aerr 999999)  -- TODO" "ports/Gen/$mod/Handlers.lean" && echo no || echo yes)
  if [ "$has_handlers" = yes ]; then
    (cd ports && lake build "Gen.$mod.Program" 2>&1 | grep -E "error" && exit 1 || true)
    (cd ports && lake exe lean-svm build "Gen.$mod.Program" "Gen.$mod.Program.entrypoint" -o "../programs/elf/gen/$name.so" | grep "ELF .so size")
  fi
  if [ "$oracle" = replay ]; then
    N=$(python3 -I tools/capture.py prefix phase1/corpus/msig-signatures.json phase1/corpus/msig-transactions.jsonl)
    ARGS=(--program msigmtwzgXJHj2ext4XJjCDmpbcMuufFb5cHuwg6Xdt --corpus phase1/corpus/msig-transactions.jsonl
          --signatures phase1/corpus/msig-signatures.json --a "programs/elf/v0/$orig.so" --stub programs/elf/stub/noop.so --limit "$N"
          --external phase1/corpus/msig-external.json)
    echo "   skeleton, mainnet history ($N transactions) + every variant family:"
    "$CARGO_TARGET_DIR/release/s2l-replay" "${ARGS[@]}" --b "programs/elf/gen/$name.skeleton.so" --errors exact --variants-all --skeleton "$profile" --validation-codes "$vcodes" \
      --json "docs/phase2/runs/$name.skeleton.json" | grep -E "^A = B|^skeleton|DIVERGE" | sed 's/^/   /' || status=1
    if [ "$has_handlers" = yes ]; then
      echo "   skeleton + handlers:"
      "$CARGO_TARGET_DIR/release/s2l-replay" "${ARGS[@]}" --b "programs/elf/gen/$name.so" --errors exact --variants-all \
        --json "docs/phase2/runs/$name.full.json" | grep -E "^A = B|DIVERGE" | sed 's/^/   /' || status=1
    fi
  else
    for rent in default mainnet; do
      echo "   skeleton ($rent rent) + every variant family:"
      "$CARGO_TARGET_DIR/debug/s2l-diff" "$oracle" "programs/elf/v0/$orig.so" "programs/elf/gen/$name.skeleton.so" --rent "$rent" \
        --errors exact --variants-all --skeleton "$profile" --validation-codes "$vcodes" --json "docs/phase2/runs/$name.skeleton.$rent-rent.json" \
        | grep -E "steps match|^skeleton|DIVERGE" | sed 's/^/   /' || status=1
      if [ "$has_handlers" = yes ]; then
        echo "   skeleton + handlers ($rent rent):"
        "$CARGO_TARGET_DIR/debug/s2l-diff" "$oracle" "programs/elf/v0/$orig.so" "programs/elf/gen/$name.so" --rent "$rent" \
          --errors exact --variants-all --json "docs/phase2/runs/$name.full.$rent-rent.json" | grep -E "steps match|DIVERGE" | sed 's/^/   /' || status=1
        if [ -f "ports/Gen/$mod/Idl.lean" ]; then
          echo "   IDL instructions ($rent rent):"
          "$CARGO_TARGET_DIR/debug/s2l-diff" anchor-idl "programs/elf/v0/$orig.so" "programs/elf/gen/$name.so" --rent "$rent" \
            --errors exact --variants-all --json "docs/phase2/runs/$name.idl.$rent-rent.json" | grep -E "steps match|DIVERGE" | sed 's/^/   /' || status=1
        fi
      fi
    done
  fi
done

echo "== what the theorems of an instruction say, on inputs"
(cd ports && lake build Checks 2>&1 | grep -E "error|warning: declaration uses 'sorry'" && exit 1 || true)

if [ "${1:-}" = checks ]; then
  python3 -I -c "import json,sys; json.dump(sys.argv[1:], open('phase1/replay-args-phase2.json','w'))" \
    --program msigmtwzgXJHj2ext4XJjCDmpbcMuufFb5cHuwg6Xdt --corpus phase1/corpus/msig-transactions.jsonl \
    --signatures phase1/corpus/msig-signatures.json --a programs/elf/v0/msig-mainnet.so --stub programs/elf/stub/noop.so \
    --limit "$(python3 -I tools/capture.py prefix phase1/corpus/msig-signatures.json phase1/corpus/msig-transactions.jsonl)" \
    --external phase1/corpus/msig-external.json
  for p in "${PROGRAMS[@]}"; do
    IFS=: read -r name dir mod orig oracle extra <<< "$p"
    profile=$(python3 -I -c "import json,sys; print(json.load(open(sys.argv[1]))['profile'])" "ports/Gen/$mod/Report.json")
    if [ "$oracle" = replay ]; then o="replay:phase1/replay-args-phase2.json:$profile"; else
      idl=""; [ -f "ports/Gen/$mod/Idl.lean" ] && idl="+anchor-idl"
      o="scenario:$oracle$idl:programs/elf/v0/$orig.so:$profile"
    fi
    # shellcheck disable=SC2086
    python3 -I tools/check_mutants.py "gen/models/$name.json" "$mod" "$o" "docs/phase2/checks-$name.json" $extra | tail -1
  done
fi
exit $status
