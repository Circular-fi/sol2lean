#!/usr/bin/env bash
# The generator against one small Anchor program per construct (gen/cases): generate each program,
# or record why the generator refuses it, then compare with Anchor's ELFs.
#
#   scripts/gen-cases.sh             # generate, compile, run harness/tests/gen_cases.rs
#   scripts/gen-cases.sh programs    # generate and compile only
#   scripts/gen-cases.sh originals   # rebuild Anchor's ELFs only (cargo-build-sbf 4.4.0)
# S2L_JOBS: programs linked at the same time (default 2).
set -euo pipefail
source "$(dirname "$0")/env.sh"
cd "$ROOT"

if [ "${1:-}" = originals ]; then
  # one crate at a time: built together, they would share the features of anchor-lang
  for dir in gen/cases/*/; do
    [ -f "$dir/Cargo.toml" ] || continue
    CARGO_TARGET_DIR="$S2L_SBF_TARGET" cargo-build-sbf --manifest-path "$dir/Cargo.toml" --arch v0 --sbf-out-dir "$PWD/gen/cases/elf"
  done
  rm -f gen/cases/elf/*-keypair.json
  exit 0
fi

python3 -I tools/test_s2l_gen.py
(cd gen && CARGO_TARGET_DIR="$S2L_GEN_TARGET" cargo build -q --release && CARGO_TARGET_DIR="$S2L_GEN_TARGET" cargo test -q --release)
export OUT="$S2L_WORK/gen-cases"
rm -rf "$OUT" && mkdir -p "$OUT"
trap 'rm -rf "$ROOT"/ports/Gen/Case_*' EXIT

generated=()
for dir in gen/cases/*/; do
  name=$(basename "$dir")
  [ -f "$dir/Cargo.toml" ] || continue
  # a refusal is an error message of the model builder (`Error: …`) or of the generator
  # (`Unsupported: …`, or no profile for the Anchor version); any other failure is a bug
  if "$S2L_GEN_TARGET/release/s2l-model" "$dir" -o "$OUT/$name.model.json" 2> "$OUT/$name.log" &&
     python3 -I tools/s2l_gen.py "$OUT/$name.model.json" "Case_$name" > /dev/null 2>> "$OUT/$name.log"; then
    cp "ports/Gen/Case_$name/Report.json" "$OUT/$name.json"
    # the Rust handlers do nothing: neither do these, unless the case brings its own
    handlers="ports/Gen/Case_$name/Handlers.lean"
    if [ -f "$dir/Handlers.lean" ]; then
      cp "$dir/Handlers.lean" "$handlers"
    else
      sed -i.bak 's/^  SolanaM\.fail (aerr [0-9]*)  -- TODO$/  pure ()/' "$handlers" && rm "$handlers.bak"
    fi
    generated+=("$name")
  elif grep -E '^(Error|Unsupported|Anchor [^ ]*): ' "$OUT/$name.log" | tail -1 > "$OUT/$name.refused" && [ -s "$OUT/$name.refused" ]; then
    echo "$name: refused ($(cat "$OUT/$name.refused"))"
  else
    cat "$OUT/$name.log" >&2; exit 1
  fi
done

if [ ${#generated[@]} -gt 0 ]; then
  cd "$ROOT/ports"
  lake build $(printf 'Gen.Case_%s.Program Gen.Case_%s.Proofs ' $(printf '%s\n' "${generated[@]}" | sed p)) > "$OUT/lake.log" 2>&1 || { cat "$OUT/lake.log" >&2; exit 1; }
  printf '%s\n' "${generated[@]}" | xargs -n 1 -P "${S2L_JOBS:-2}" sh -c \
    'lake exe lean-svm build "Gen.Case_$1.Program" "Gen.Case_$1.Program.entrypoint" -o "$OUT/$1.so" >> "$OUT/$1.log" 2>&1 || { cat "$OUT/$1.log" >&2; exit 1; }' _
  echo "${#generated[@]} programs generated"
  cd "$ROOT"
fi
[ "${1:-}" = programs ] && exit 0
(cd harness && cargo test -q --lib && cargo test -q --test gen_cases -- --nocapture)
