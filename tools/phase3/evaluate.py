#!/usr/bin/env python3
"""Evaluate the agents' handlers independently of what they report.

Usage: evaluate.py <workspace label> … [--root $S2L_WORK/agents] [--out docs/phase3/results.json]

For each program:
1. integrity: the agent's workspace differs from a freshly generated one only in Handlers.lean
   (the library, the generated modules and check.sh untouched), which holds nothing but
   definitions: no `sorry`, no `axiom`, nothing that runs or changes Lean (`forbidden`);
2. the agent's Handlers.lean is copied into a fresh workspace and compiled there in a sandbox
   (sandbox.py); the program that comes out is compared again with the original, outside;
3. metrics: check.sh runs, the first passing run, wall time between the first and the last run,
   handler lines, CU against the original (and against the hand-written handlers of phase 2).

Exit 1 unless every program passes 1 and 2 (`passed`; `refused` says why not).
"""
import filecmp, json, os, re, shutil, statistics, subprocess, sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from s2l_paths import AGENTS, ROOT  # noqa: E402

# what a handler never needs: unproved or assumed facts, commands and terms that run code while Lean
# compiles, new syntax, and what changes a declaration that is not the agent's
WORDS = ("sorry admit axiom opaque unsafe instance attribute macro macro_rules syntax elab elab_rules by_elab notation "
         "infix infixl infixr prefix postfix declare_syntax_cat initialize builtin_initialize run_cmd run_elab run_meta run_tac "
         "native_decide native include_str include_bytes deriving export universe").split()
ATTRIBUTES = {"inline", "noinline", "always_inline", "reducible", "simp"}


def code(src):
    """Lean source without its comments and the contents of its strings."""
    out, i, depth = [], 0, 0
    while i < len(src):
        two = src[i:i + 2]
        if two == "/-":
            depth, i = depth + 1, i + 2
        elif two == "-/" and depth:
            depth, i = depth - 1, i + 2
            out.append(" ")
        elif depth:
            i += 1
        elif two == "--":
            i = src.find("\n", i)
            if i < 0:
                break
        elif src[i] == '"':
            i += 1
            while i < len(src) and src[i] != '"':
                i += 2 if src[i] == "\\" else 1
            i += 1
            out.append('""')
        else:
            m = re.match(r"'(\\.[^']*|[^\\'])'", src[i:])  # a character: '"' opens no string
            if m and not (out and re.match(r"[\w']", out[-1][-1:])):
                out.append("' '")
                i += m.end()
            else:
                out.append(src[i])
                i += 1
    return "".join(out)


def forbidden(src, mod):
    """What Handlers.lean holds beyond definitions. A first line of defence: the sandbox is the one
    that holds against code meant to get past it."""
    c = code(src)
    words = set(re.findall(r"(?<![\w.«])[a-z_]+(?![\w'»])", c))
    found = [w for w in WORDS if w in words]
    found += sorted(set(re.findall(r"#[a-z_]\w*", c)))
    found += ["@[" + a.strip() + "]" for x in re.findall(r"@\[([^\]]*)\]", c) for a in x.split(",") if a.strip() not in ATTRIBUTES]
    found += ["import " + i for i in re.findall(r"^\s*(?:public\s+|meta\s+|private\s+)*import\s+(?:all\s+)?(\S+)", c, re.M)
              if i != f"Gen.{mod}.Types" and not re.fullmatch(r"Sol2Lean(\.\w+)*", i)]
    found += [w for w in ("Ports.", "IO.", "«", ROOT) if w in c]
    return found


def refusals(result):
    """Why a program does not pass, from its results: empty when it does."""
    out = []
    if result["files_changed_besides_handlers"]:
        out.append("files changed besides Handlers.lean: " + ", ".join(result["files_changed_besides_handlers"]))
    if result["suspicious_tokens"]:
        out.append("in Handlers.lean: " + ", ".join(result["suspicious_tokens"]))
    if not result["independent_check_passed"]:
        out.append("the independent check fails: " + result["independent_check"])
    return out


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
    import prepare, sandbox  # noqa
    confined = sandbox.kind()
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
        cheats = forbidden(src, mod)
        open(os.path.join(fresh, "ports", "Gen", mod, "Handlers.lean"), "w").write(src)
        check, ok = sandbox.build(fresh, os.path.join(ROOT, "vendor", "lean-svm"), mod, os.path.join(fresh, "program.so")), False
        if check is None:
            r = subprocess.run([os.path.join(fresh, "check.sh"), "--built"], capture_output=True, text=True)
            last = [l for l in r.stdout.splitlines() if l.startswith("[attempt")]
            check, ok = last[-1] if last else (r.stdout + r.stderr)[-400:], r.returncode == 0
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
            "independent_check_passed": ok,
            "independent_check": check,
            "sandbox": confined,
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
        why = refusals(results[p])
        results[p] = {"passed": not why, "refused": why, **results[p]}
        print(p, json.dumps(results[p], ensure_ascii=False))
    if out:
        json.dump(results, open(out, "w"), indent=1, ensure_ascii=False)
    for p, r in results.items():
        why = "; ".join(" ".join(x.split())[:300] for x in r["refused"])
        print(f"{p}: {'PASS' if r['passed'] else 'REFUSED: ' + why}")
    return 0 if results and all(r["passed"] for r in results.values()) else 1


if __name__ == "__main__":
    a = sys.argv[1:]
    opt = lambda n, d: a[a.index(n) + 1] if n in a else d
    progs = [x for i, x in enumerate(a) if not x.startswith("--") and (i == 0 or not a[i - 1].startswith("--"))]
    sys.exit(main(progs, opt("--root", AGENTS), opt("--out", None)))
