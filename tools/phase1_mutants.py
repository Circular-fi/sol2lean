#!/usr/bin/env python3
"""Phase 1 mutants, second and third columns: the mutants the real traffic did not kill, replayed
with the phase-1 variants (`--variants`), then those still alive with every variant family of
phase 2 (`--variants-all`, including the `cpi-*` and argument families).

Usage: phase1_mutants.py <replay-args.json> <mutants.result.json> <elf dir> <out.json>

<mutants.result.json> is what tools/mutants.py wrote for the traffic alone (KEEP_ELF=<elf dir>
kept each mutant's ELF). A mutant killed by one column is killed by the next (each only adds
runs), so only the survivors are replayed. The replays run in parallel.
"""
import json, os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from s2l_paths import REPLAY, ROOT  # noqa: E402


def replay(args, elf, flag):
    d = subprocess.run([REPLAY] + args + [flag, "--b", elf], cwd=ROOT, capture_output=True, text=True)
    caught = [l.split(None, 4)[4][:90] for l in d.stdout.splitlines() if l.strip().startswith("DIVERGE")][:3]
    return ("killed" if d.returncode == 1 else "survived"), caught


def column(res, args, elf_dir, key, prev, flag):
    todo = [r for r in res if r[prev] == "survived" and os.path.exists(os.path.join(elf_dir, r["id"] + ".so"))]
    for r in res:
        r[key] = r[prev]
    with ThreadPoolExecutor(max_workers=min(6, max(1, len(todo)))) as ex:
        for r, (v, caught) in zip(todo, ex.map(lambda r: replay(args, os.path.join(elf_dir, r["id"] + ".so"), flag), todo)):
            r[key] = v
            if v == "killed":
                r["caught_by"] = caught


def main(args_file, result_file, elf_dir, out):
    args = json.load(open(args_file))
    prefix = args[args.index("--limit") + 1] if "--limit" in args else None
    res = [{"id": m["id"], "what": m["what"], "traffic": m["result"], "caught_by": m.get("caught_by", [])}
           for m in json.load(open(result_file))]
    column(res, args, elf_dir, "traffic_and_variants", "traffic", "--variants")
    column(res, args, elf_dir, "all_variant_families", "traffic_and_variants", "--variants-all")
    for r in res:
        print(f'{r["id"]:4} traffic {r["traffic"]:9} + variants {r["traffic_and_variants"]:9} + all families '
              f'{r["all_variant_families"]:9} {r["what"]}  {r["caught_by"][:2]}', flush=True)
    json.dump({"corpus_prefix": prefix, "mutants": res}, open(out, "w"), indent=1)
    n = len(res)
    t, v, a = (sum(r[k] == "killed" for r in res) for k in ("traffic", "traffic_and_variants", "all_variant_families"))
    print(f"{t}/{n} killed by the traffic alone, {v}/{n} with the phase-1 variants, {a}/{n} with every variant family")


if __name__ == "__main__":
    main(*sys.argv[1:5])
