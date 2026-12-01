#!/usr/bin/env python3
"""Evaluate the agents' handlers independently of what they report.

Usage: evaluate.py <workspace label> … [--root $S2L_WORK/agents] [--out docs/phase3/results.json]

For each program:
1. integrity: the agent's workspace differs from a freshly generated one only in Handlers.lean
   (the library, the generated modules and check.sh untouched), and no `sorry` / `axiom`;
2. the agent's Handlers.lean is copied into a fresh workspace and checked again there;
3. metrics: check.sh runs, the first passing run, wall time between the first and the last run,
   handler lines, CU against the original (and against the hand-written handlers of phase 2).
"""
import filecmp, json, os, shutil, statistics, subprocess, sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from s2l_paths import AGENTS, ROOT  # noqa: E402


def tree_diff(a, b, skip=(".lake",)):
    out = []
    for dirpath, dirs, files in os.walk(a):
        dirs[:] = [d for d in dirs if d not in skip]
        for f in files:
            pa = os.path.join(dirpath, f)
            rel = os.path.relpath(pa, a)
            pb = os.path.join(b, rel)
            if not os.path.exists(pb) or not filecmp.cmp(pa, pb, shallow=False):
                out.append(rel)
    return out


def cu_median(paths):
    q = []
    for p in paths:
        if not os.path.exists(p):
            continue
        r = json.load(open(p))
        if "steps" in r:
            q += [s["b"]["cu"] / s["a"]["cu"] for s in r["steps"] if s["a"]["result"] == "ok" and s["b"]["result"] == "ok" and s["a"]["cu"]]
        else:
            q += [b / a for v in r.get("cu", {}).values() for a, b in v if a]
    return round(statistics.median(q), 2) if q else None


def main(progs, root, out):
    sys.path.insert(0, os.path.join(ROOT, "tools", "phase3"))
    import prepare  # noqa
    results = {}
    for p in progs:
        ws = os.path.join(root, p)  # p: the workspace's label (the program's name unless --label was used)
        wcfg = json.load(open(os.path.join(ws, "config.json")))
        mod, name = wcfg["module"], wcfg["name"]
        handlers = os.path.join(ws, "ports", "Gen", mod, "Handlers.lean")
        att = [json.loads(l) for l in open(os.path.join(ws, "attempts.jsonl")) if l.strip()]
        fresh_root = root + "-eval"
        os.makedirs(fresh_root, exist_ok=True)
        prepare.main(name, fresh_root, wcfg.get("strict_logs", False), p)
        fresh = os.path.join(fresh_root, p)
        changed = [c for c in tree_diff(os.path.join(ws, "ports"), os.path.join(fresh, "ports"))
                   if c != f"Gen/{mod}/Handlers.lean"]
        changed += [c for c in ("check.py", "check.sh", "config.json") if not filecmp.cmp(os.path.join(ws, c), os.path.join(fresh, c), shallow=False)]
        # with a manifest (written by prepare.py), what the agent changed is exact: the workspace
        # against the files it received, whatever the tools became since
        manifest = os.path.join(ws, "manifest.json")
        if os.path.exists(manifest):
            import hashlib
            man = json.load(open(manifest))
            changed = []
            for rel, h in man.items():
                full = os.path.join(ws, rel)
                if rel.endswith("/Handlers.lean"):
                    continue
                if not os.path.exists(full) or hashlib.sha256(open(full, "rb").read()).hexdigest() != h:
                    changed.append(rel)
            for dirpath, dirs, files in os.walk(os.path.join(ws, "ports")):
                dirs[:] = [d for d in dirs if d != ".lake"]
                for f in files:
                    rel = os.path.relpath(os.path.join(dirpath, f), ws)
                    if rel not in man:
                        changed.append(rel + " (new)")
        # metadata that moves on its own: the generator's report (new keys) and the replay's corpus
        # length (the capture goes on); the Lean files and the library must be identical
        benign = []
        for c in list(changed):
            if c.endswith("Report.json"):
                a_, b_ = (json.load(open(os.path.join(x, "ports", c))) for x in (ws, fresh))
                if a_["checks"] == b_["checks"] and a_["holes"] == b_["holes"]:
                    changed.remove(c)
                    benign.append(c + " (same checks; generator metadata added since)")
            elif c == "config.json":
                a_, b_ = (json.load(open(os.path.join(x, "config.json"))) for x in (ws, fresh))
                a_.pop("replay_args", None), b_.pop("replay_args", None)
                if a_ == b_:
                    changed.remove(c)
                    benign.append("config.json (replay corpus length)")
        src = open(handlers).read()
        cheats = [w for w in ("sorry", "axiom", "Ports.", ROOT) if w in src]
        shutil.copy(handlers, os.path.join(fresh, "ports", "Gen", mod, "Handlers.lean"))
        r = subprocess.run([os.path.join(fresh, "check.sh")], capture_output=True, text=True)
        last = [l for l in r.stdout.splitlines() if l.startswith("[attempt")]
        passing = [a["attempt"] for a in att if a["passed"]]
        stages = {}
        for a in att:
            stages[a["stage"] + ("✓" if a["passed"] else "✗")] = stages.get(a["stage"] + ("✓" if a["passed"] else "✗"), 0) + 1
        runs = [os.path.join(fresh, f) for f in ("run-default.json", "run-mainnet.json", "run-replay.json")]
        ref = {"favorites": "favorites.full.default-rent.json", "anchor-vault": "anchor-vault.full.default-rent.json",
               "escrow": "escrow.full.default-rent.json", "token-swap": "token-swap.full.default-rent.json",
               "serum-multisig": "serum-multisig.full.json", "realloc": "realloc.full.default-rent.json",
               "multisig": "multisig.full.default-rent.json"}.get(name)
        results[p] = {
            "independent_check_passed": r.returncode == 0,
            "independent_check": last[-1] if last else r.stdout[-400:],
            "files_changed_besides_handlers": changed,
            "benign_differences": benign,
            "suspicious_tokens": cheats,
            "check_runs": len(att),
            "first_passing_run": passing[0] if passing else None,
            "runs_by_stage": stages,

            "handler_lines": sum(1 for l in src.splitlines() if l.strip() and not l.strip().startswith("--")),
            "cu_vs_original_median": cu_median(runs),
            "cu_reference_handlers_median": cu_median([os.path.join(ROOT, "docs", "phase2", "runs", ref)]) if ref else None,
            "times": [att[0]["time"], att[-1]["time"]] if att else None,
        }
        print(p, json.dumps(results[p], ensure_ascii=False))
    if out:
        json.dump(results, open(out, "w"), indent=1, ensure_ascii=False)


if __name__ == "__main__":
    a = sys.argv[1:]
    opt = lambda n, d: a[a.index(n) + 1] if n in a else d
    progs = [x for i, x in enumerate(a) if not x.startswith("--") and (i == 0 or not a[i - 1].startswith("--"))]
    main(progs, opt("--root", AGENTS), opt("--out", None))
