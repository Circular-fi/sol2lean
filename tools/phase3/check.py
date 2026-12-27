#!/usr/bin/env python3
"""check.sh — build the handlers and run the differential against the original program.

Stages: 1. Lean (`lake build Gen.<M>.Program`), 2. lean-svm (sBPF), 3. the differential.
Prints only what helps: compiler errors, then the transactions where your program and the
original disagree (results, account differences, logs). Every run is appended to attempts.jsonl.
Exit 0 when everything matches. `--built`: stage 3 alone, on the program.so already there (the
evaluator compiles it apart, in a sandbox).
"""
import json, os, subprocess, sys, time

WS = os.path.dirname(os.path.abspath(__file__))
CFG = json.load(open(os.path.join(WS, "config.json")))
PORTS = os.path.join(WS, "ports")
ENV = dict(os.environ, PATH=os.path.expanduser("~/.elan/bin") + ":" + os.environ["PATH"])
MOD = CFG["module"]
ELF = os.path.join(WS, "program.so")


def sh(cmd, cwd):
    return subprocess.run(cmd, cwd=cwd, env=ENV, capture_output=True, text=True)


def log(stage, passed, summary, t0):
    n = sum(1 for _ in open(os.path.join(WS, "attempts.jsonl")))
    with open(os.path.join(WS, "attempts.jsonl"), "a") as f:
        f.write(json.dumps({"attempt": n + 1, "time": time.strftime("%H:%M:%S"), "seconds": round(time.time() - t0, 1),
                            "stage": stage, "passed": passed, "summary": summary}) + "\n")
    print(f"\n[attempt {n + 1}] stage: {stage} — {'PASS' if passed else 'FAIL'}: {summary}")
    return 0 if passed else 1


def short(s, n=160):
    s = str(s)
    return s if len(s) <= n else s[:n] + "…"


def main():
    t0 = time.time()
    if "--built" in sys.argv[1:]:
        return differential(t0)
    b = sh(["lake", "build", f"Gen.{MOD}.Program"], PORTS)
    if b.returncode:
        out = (b.stdout + b.stderr).splitlines()
        # the errors with their indented continuation lines, first; lake also replays the
        # warnings of modules already built (indented too), which must not crowd them out
        lines, keep = [], False
        for l in out:
            if "error" in l or "warning: declaration uses 'sorry'" in l:
                keep = True
                lines.append(l)
            elif keep and l.startswith("  "):
                lines.append(l)
            else:
                keep = False
        print("\n".join(lines[:80]))
        return log("lean", False, f"{sum('error' in l for l in lines)} error line(s)", t0)
    c = sh(["lake", "exe", "lean-svm", "build", f"Gen.{MOD}.Program", f"Gen.{MOD}.Program.entrypoint", "-o", ELF], PORTS)
    if c.returncode or not os.path.exists(ELF):
        print((c.stdout + c.stderr)[-3000:])
        return log("lean-svm", False, "the sBPF compiler refused the program", t0)
    return differential(t0)


def differential(t0):
    return replay(t0) if CFG["oracle"] == "replay" else scenario(t0)


# the lines a failure logs (workspaces made before the ports wrote them do not ask for it)
ERRORS = ["--errors", CFG["errors"]] if "errors" in CFG else []


def scenario(t0):
    name = CFG["oracle"].split(":")[1]
    bad, report = 0, []
    for rent in ("default", "mainnet"):
        out = os.path.join(WS, f"run-{rent}.json")
        d = sh([os.path.join(WS, "bin", "s2l-diff"), name, CFG["original"], ELF, "--rent", rent, "--variants-all", "--json", out]
               + (["--strict-logs"] if CFG.get("strict_logs") else []) + ERRORS, WS)
        if not os.path.exists(out):
            print(d.stdout[-2000:], d.stderr[-2000:])
            return log("differential", False, "the harness did not run", t0)
        r = json.load(open(out))
        steps = r["steps"]
        ok = sum(s["verdict"] == "match" for s in steps)
        gaps = sum(s["verdict"] == "known-gap" for s in steps)
        div = [s for s in steps if s["verdict"] == "diverge"]
        vdiv = [(s["name"], v) for s in steps for v in s.get("variants", []) if not v["ab_match"] and not v.get("known_gap") and not s.get("known_gap")]
        nvar = sum(len(s.get("variants", [])) for s in steps)
        report.append(f"{rent} rent: {ok}/{len(steps)} steps match ({gaps} known gap), {nvar - len(vdiv)}/{nvar} variants agree")
        if rent == "default" or div or vdiv:
            for s in div[:6]:
                print(f"\n✗ step {s['name']!r} ({rent} rent)\n    original: {s['a']['result']}\n    yours:    {s['b']['result']}")
                for a in s["account_diffs"][:4]:
                    print(f"    account {a['key']} {a['field']}:\n      original {short(a['a'], 300)}\n      yours    {short(a['b'], 300)}")
                if s["logs_only_a"] or s["logs_only_b"]:
                    print("    logs only in the original:", [short(x, 200) for x in s["logs_only_a"][:6]])
                    print("    logs only in yours:       ", [short(x, 200) for x in s["logs_only_b"][:6]])
            for n_, v in vdiv[:8]:
                print(f"\n✗ variant {v['label']} of step {n_!r} ({rent} rent)\n    original: {v['a']}\n    yours:    {v['b']}")
                for a in v["account_diffs"][:2]:
                    print(f"    account {a['key']} {a['field']}: original {short(a['a'], 200)} | yours {short(a['b'], 200)}")
        bad += len(div) + len(vdiv)
        if rent == "default":
            # a step's gap is its note; a variant names its own, or inherits its step's
            explained = [(s["name"], None, s["note"], s["a"]["result"], s["b"]["result"]) for s in steps if s["verdict"] == "known-gap"]
            explained += [(s["name"], v["label"], v.get("known_gap") or s["note"], v["a"], v["b"])
                          for s in steps for v in s.get("variants", []) if not v["ab_match"] and (v.get("known_gap") or s.get("known_gap"))]
            show_gaps(explained, lambda n, var: f"variant {var} of step {n!r}" if var else f"step {n!r}")
    print("\n" + "\n".join(report))
    return log("differential", bad == 0, "; ".join(report), t0)


def show_gaps(explained, what, n=10):
    """The runs a known gap explains (they do not fail the check), with both results."""
    if not explained:
        return
    print(f"\n~ explained by a known gap, not counted: {len(explained)}")
    for name, var, gap, a, b in explained[:n]:
        print(f"  ~ {what(name, var)}: {gap}\n      original: {short(a, 200)}\n      yours:    {short(b, 200)}")
    if len(explained) > n:
        print(f"  ~ … {len(explained) - n} more (the run's JSON report has them all)")


def replay(t0):
    out = os.path.join(WS, "run-replay.json")
    d = sh([os.path.join(WS, "bin", "s2l-replay")] + CFG["replay_args"] + ["--b", ELF, "--variants-all", "--json", out] + ERRORS, WS)
    if not os.path.exists(out):
        print(d.stdout[-2000:], d.stderr[-2000:])
        return log("differential", False, "the harness did not run", t0)
    r = json.load(open(out))
    for t in r["divergences"][:5]:
        print(f"\n✗ transaction {t['signature'][:16]}… slot {t['slot']} ({t['kind']})\n    original: {t['a']}\n    yours:    {t['b']}")
        for a in t["account_diffs"][:4]:
            print(f"    account {a['key']} {a['field']}:\n      original {short(a['a'], 300)}\n      yours    {short(a['b'], 300)}")
        print("    last logs, original:", [short(x, 160) for x in t["logs_a"]])
        print("    last logs, yours:   ", [short(x, 160) for x in t["logs_b"]])
    for sig, _, kind, v in r["variant_divergences"][:8]:
        print(f"\n✗ variant {v['label']} of transaction {sig[:16]}… ({kind})\n    original: {v['a']}\n    yours:    {v['b']}")
        for a in v["account_diffs"][:2]:
            print(f"    account {a['key']} {a['field']}: original {short(a['a'], 200)} | yours {short(a['b'], 200)}")
    nvar = sum(n for n, _ in r["variants"].values())
    vok = sum(m for _, m in r["variants"].values())
    gap_tx = r.get("ab_known_gap", 0)
    summary = (f"{r['ab_match']}/{r['transactions']} mainnet transactions match"
               + (f" (+ {gap_tx} explained by a known gap)" if gap_tx else "") + ", "
               f"{vok}/{nvar} variants agree ({sum(r.get('known_gaps', {}).values()) - gap_tx} explained by a known gap)")
    explained = [(f"{g['signature'][:16]}… slot {g['slot']} ({g['kind']})", g["variant"], g["gap"], g["a"], g["b"]) for g in r.get("known_gap_runs", [])]
    show_gaps(explained, lambda n, var: f"variant {var} of transaction {n}" if var else f"transaction {n}")
    print("\n" + summary)
    passed = r["ab_match"] + gap_tx == r["transactions"] and not r["variant_divergences"]
    return log("differential", passed, summary, t0)


if __name__ == "__main__":
    sys.exit(main())
