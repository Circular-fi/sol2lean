#!/usr/bin/env bash
# Check what the results rest on (README, "Trust model").
#   scripts/verify.sh           offline: the deployed ELFs against their recorded hashes
#                               (programs/elf/deployed.json), and the earlier versions rebuilt from
#                               their loader buffers against theirs (phase1/corpus/*-earlier.json;
#                               `capture.py earlier-elf` rebuilds them from the chain again); every
#                               stored transaction signature of the captures (Ed25519 over the
#                               rebuilt message)
#   scripts/verify.sh --online  also: each deployed ELF read again from the chain ($RPC_URL or the
#                               public endpoint) and compared; OtterSec's verdict on its source; a
#                               random sample of the transactions captured without their signatures,
#                               re-fetched, verified and compared with the stored records
set -euo pipefail
source "$(dirname "$0")/env.sh"
cd "$ROOT"
online=""; [ "${1:-}" = --online ] && online=1
status=0
echo "== deployed ELFs (programs/elf/deployed.json)"
python3 -I - <<'PY' || status=1
import json, os, sys
sys.path.insert(0, "tools")
import capture
bad = 0
for name, d in json.load(open("programs/elf/deployed.json")).items():
    if not os.path.exists(d["file"]):
        print(f"  {name}: not fetched ({d['file']})")
        continue
    h = capture.elf_hash(open(d["file"], "rb").read())
    print(f"  {name}: {'ok' if h == d['elf_sha256'] else 'MISMATCH ' + h}")
    bad += h != d["elf_sha256"]
sys.exit(1 if bad else 0)
PY
echo "== earlier versions of the targets, rebuilt from their loader buffers (phase1/corpus/*-earlier.json)"
python3 -I - <<'PY' || status=1
import glob, json, os, sys
sys.path.insert(0, "tools")
import capture
bad = 0
for f in sorted(glob.glob("phase1/corpus/*-earlier.json")):
    for v in json.load(open(f)):
        if not os.path.exists(v["file"]):
            print(f"  {v['file']}: missing")
            bad += 1
            continue
        h = capture.elf_hash(open(v["file"], "rb").read())
        print(f"  {v['file']}: {'ok' if h == v['sha256'] else 'MISMATCH ' + h}")
        bad += h != v["sha256"]
sys.exit(1 if bad else 0)
PY
echo "== captured transactions"
for f in phase1/corpus/*-transactions.jsonl; do
  [ -e "$f" ] || continue
  echo "  $f"
  python3 -I tools/capture.py verify "$f" ${online:+--sample 50} | sed 's/^/    /' || status=1
done
if [ -n "$online" ]; then
  echo "== deployed ELFs, read again from the chain; OtterSec"
  while read -r name pid sha; do
    echo "  $name"
    python3 -I tools/capture.py elf "$pid" "$S2L_WORK/verify-$name.so" --expect "$sha" || status=1
    python3 -I tools/capture.py ottersec "$pid" || true
  done < <(python3 -I -c "import json; [print(n, d['program_id'], d['elf_sha256']) for n, d in json.load(open('programs/elf/deployed.json')).items()]")
fi
exit $status
