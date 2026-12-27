#!/usr/bin/env python3
"""Check-removal mutants of a generated skeleton: is every validation error path exercised?

Usage: check_mutants.py <model.json> <Module> <oracle> <out.json> [--program-id <id>] [--only id,…]
                        [--sample <n>:<seed>]
  oracle = scenario:<name>:<original.so>:<profile>   s2l-diff <name> <original.so> <mutant> --skeleton <profile>
                                                     (<name>+<name>: until one catches the mutant)
         | replay:<args.json>:<profile>              s2l-replay <args…> --b <mutant> --variants --skeleton <profile>
                                                     (with `--explore <model.json>` among the args, the explorer's
                                                     calls count too)
  --sample: that many of the program's own checks (not Anchor's IDL instructions'), drawn with the seed

For every check `tools/s2l_gen.py` emitted (Report.json), the skeleton is generated without it
(`--drop <id>`), compiled with lean-svm and run through the oracle. A mutant is killed when the
oracle reports a divergence: the check's error path is exercised and compared. The builds run in a
private copy of the Lake project (`$S2L_WORK/mutants`), so the main tree stays usable.
"""
import json, os, random, shutil, subprocess, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from s2l_paths import DIFF as DIFF0, MUTANTS as WORK, REPLAY as REPLAY0, ROOT  # noqa: E402

ENV = dict(os.environ, PATH=os.path.expanduser("~/.elan/bin") + ":" + os.environ["PATH"])
DIFF = os.path.join(WORK, "s2l-diff")
REPLAY = os.path.join(WORK, "s2l-replay")


def sh(cmd, cwd):
    return subprocess.run(cmd, cwd=cwd, env=ENV, capture_output=True, text=True)


def setup():
    p = os.path.join(WORK, "ports")
    if not os.path.exists(p):
        os.makedirs(os.path.join(WORK, "vendor"), exist_ok=True)
        os.symlink(os.path.join(ROOT, "vendor", "lean-svm"), os.path.join(WORK, "vendor", "lean-svm"))
        os.makedirs(p)
        for f in ("lakefile.toml", "lake-manifest.json", "lean-toolchain"):
            if os.path.exists(os.path.join(ROOT, "ports", f)):
                shutil.copy(os.path.join(ROOT, "ports", f), p)
        shutil.copytree(os.path.join(ROOT, "ports", ".lake"), os.path.join(p, ".lake"), symlinks=True)
    # frozen copies: the generator, the library and the harness as they are now (the main tree
    # can change while a campaign runs)
    # (the generator at tools/, with the IDL instructions' model it reads at ../gen/models)
    os.makedirs(os.path.join(WORK, "tools"), exist_ok=True)
    os.makedirs(os.path.join(WORK, "gen", "models"), exist_ok=True)
    shutil.copy(os.path.join(ROOT, "tools", "s2l_gen.py"), os.path.join(WORK, "tools", "s2l_gen.py"))
    shutil.copy(os.path.join(ROOT, "gen", "models", "_anchor-idl-030.json"), os.path.join(WORK, "gen", "models"))
    for b in (DIFF0, REPLAY0):
        shutil.copy(b, os.path.join(WORK, os.path.basename(b)))
    for f in ("Sol2Lean.lean",):
        shutil.copy(os.path.join(ROOT, "ports", f), p)
    shutil.rmtree(os.path.join(p, "Sol2Lean"), ignore_errors=True)
    shutil.copytree(os.path.join(ROOT, "ports", "Sol2Lean"), os.path.join(p, "Sol2Lean"))
    return p


def main(model, mod, oracle, out, pid=None, only=None, sample=None):
    p = setup()
    gen = [sys.executable, "-I", os.path.join(WORK, "tools", "s2l_gen.py"), model, mod, "--out", os.path.join(p, "Gen")]
    if pid:
        gen += ["--program-id", pid]
    holes = os.path.join(ROOT, "ports", "Gen", mod, "Holes.lean")
    os.makedirs(os.path.join(p, "Gen", mod), exist_ok=True)
    if os.path.exists(holes):
        shutil.copy(holes, os.path.join(p, "Gen", mod, "Holes.lean"))
    r = sh(gen, ROOT)
    if r.returncode:
        raise SystemExit(r.stderr)
    rep = json.load(open(os.path.join(p, "Gen", mod, "Report.json")))
    checks = rep["checks"]
    vcodes = ["--validation-codes", ",".join(map(str, rep.get("validation_codes", [])))] if rep.get("validation_codes") else []
    if sample:
        n, seed = map(int, sample.split(":"))
        own = [c for c in checks if not c["id"].startswith("Idl")]
        checks = random.Random(seed).sample(own, min(n, len(own)))
    kind, *rest = oracle.split(":")
    results = []
    for c in checks:
        if only and c["id"] not in only:
            continue
        g = sh(gen + ["--drop", c["id"]], ROOT)
        b = sh(["lake", "build", f"Gen.{mod}.Skeleton"], p)
        if g.returncode or b.returncode:
            results.append({**c, "result": "does-not-build", "log": (g.stderr + b.stdout)[-400:]})
            print(f"{c['id']:60} does-not-build", flush=True)
            continue
        so = os.path.join(WORK, "mutant.so")
        e = sh(["lake", "exe", "lean-svm", "build", f"Gen.{mod}.Skeleton", f"Gen.{mod}.Skeleton.entrypoint", "-o", so], p)
        if e.returncode:
            results.append({**c, "result": "does-not-compile", "log": e.stderr[-400:]})
            print(f"{c['id']:60} does-not-compile", flush=True)
            continue
        if kind == "scenario":
            name, orig, prof = rest
            for one in name.split("+"):
                d = sh([DIFF, one, orig, so, "--variants-all", "--skeleton", prof] + vcodes, ROOT)
                if d.returncode:
                    break
            caught = [l.strip()[:160] for l in d.stdout.splitlines() if " diverge " in l or "DIVERGE" in l][:3]
        else:
            args, prof = rest
            d = sh([REPLAY] + json.load(open(args)) + ["--b", so, "--variants-all", "--skeleton", prof] + vcodes, ROOT)
            caught = [l.strip()[:160] for l in d.stdout.splitlines() if l.strip().startswith("DIVERGE")][:3]
        res = "killed" if d.returncode == 1 else ("survived" if d.returncode == 0 else f"oracle-error {d.returncode}")
        results.append({**c, "result": res, "caught_by": caught})
        print(f"{c['id']:60} {res:9} {caught[:1]}", flush=True)
    killed = sum(r["result"] == "killed" for r in results)
    print(f"{killed}/{len(results)} check-removal mutants killed")
    json.dump({"module": mod, "oracle": oracle, "results": results}, open(out, "w"), indent=1)


if __name__ == "__main__":
    a = sys.argv[1:]
    opt = lambda n: a[a.index(n) + 1] if n in a else None
    only = opt("--only")
    main(a[0], a[1], a[2], a[3], opt("--program-id"), set(only.split(",")) if only else None, opt("--sample"))
