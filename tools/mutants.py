#!/usr/bin/env python3
"""Mutation check of a port: does the differential scenario catch deliberately wrong ports?

Usage: mutants.py <port.lean> <Namespace> <scenario> <original.so> <mutants.json>
       <scenario> = replay:<args.json> uses the history replay as the oracle: args.json is the
       s2l-replay argument list (program, corpus, --a, stub, …) without --b.
       $KEEP_ELF=<dir> keeps each mutant's ELF as <dir>/<id>.so (to replay it again later).
mutants.json: [{"id": "M1", "what": "...", "find": "exact text", "replace": "text", "file": optional}, ...]
A port mutant is written as ports/Ports/Mutant.lean (namespace renamed); a mutant with "file"
(relative to ports/, e.g. "Sol2Lean/Borsh.lean") edits that shared file in place and restores it.
Each is built, compiled with lean-svm and run through s2l-diff. A mutant is "killed" when the
scenario reports a hard divergence.
"""
import json, os, shutil, subprocess, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from s2l_paths import DIFF, REPLAY, ROOT, WORK  # noqa: E402

PORTS = os.path.join(ROOT, "ports")
ENV = dict(os.environ, PATH=os.path.expanduser("~/.elan/bin") + ":" + os.environ["PATH"])

def sh(cmd, cwd):
    return subprocess.run(cmd, cwd=cwd, env=ENV, capture_output=True, text=True)

def main(port, ns, scenario, orig, spec):
    src = open(port).read()
    out = []
    mutant_file = os.path.join(PORTS, "Ports", "Mutant.lean")
    for m in json.load(open(spec)):
        target = os.path.join(PORTS, m["file"]) if "file" in m else None
        text = open(target).read() if target else src
        if text.count(m["find"]) != 1:
            out.append({**m, "result": "bad-mutant (find text not unique)"})
            print(f'{m["id"]:4} bad-mutant', flush=True); continue
        mutated = text.replace(m["find"], m["replace"])
        if target:
            open(target, "w").write(mutated)
            mod, entry = ns, ns + ".entrypoint"
        else:
            open(mutant_file, "w").write(mutated.replace(f"namespace {ns}", "namespace Ports.Mutant")
                                         .replace(f"end {ns}", "end Ports.Mutant"))
            mod, entry = "Ports.Mutant", "Ports.Mutant.entrypoint"
        try:
            b = sh(["lake", "build", mod], PORTS)
            if b.returncode != 0:
                out.append({**m, "result": "does-not-build"}); print(f'{m["id"]:4} does-not-build', flush=True); continue
            so = os.path.join(WORK, "mutant.so")
            c = sh(["lake", "exe", "lean-svm", "build", mod, entry, "-o", so], PORTS)
            if c.returncode != 0:
                out.append({**m, "result": "does-not-compile: " + c.stderr.strip()[:200]}); continue
            if os.environ.get("KEEP_ELF"):
                os.makedirs(os.environ["KEEP_ELF"], exist_ok=True)
                shutil.copy(so, os.path.join(os.environ["KEEP_ELF"], m["id"] + ".so"))
            if scenario.startswith("replay:"):
                d = sh([REPLAY] + json.load(open(scenario[7:])) + ["--b", so], ROOT)
                caught = [l.split(None, 4)[4][:90] for l in d.stdout.splitlines() if l.strip().startswith("DIVERGE")]
            else:
                d = sh([DIFF, scenario, orig, so] + m.get("diff_args", []), ROOT)
                caught = [l.split("  ")[0].strip() for l in d.stdout.splitlines() if " diverge " in l]
            out.append({**m, "result": "killed" if d.returncode == 1 else "survived", "caught_by": caught[:3]})
            print(f'{m["id"]:4} {out[-1]["result"]:9} {m["what"]}  {caught[:2]}', flush=True)
        finally:
            if target:
                open(target, "w").write(text)
    if os.path.exists(mutant_file):
        os.remove(mutant_file)
    sh(["lake", "build"], PORTS)  # back to the unmutated library
    killed = sum(1 for o in out if o["result"] == "killed")
    print(f"{killed}/{len(out)} mutants killed")
    json.dump(out, open(spec.replace(".json", ".result.json"), "w"), indent=1)

if __name__ == "__main__":
    main(*sys.argv[1:6])
