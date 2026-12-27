#!/usr/bin/env python3
"""Phase 3: an isolated workspace in which an agent writes the handlers of one program.

Usage: prepare.py <program> [--root $S2L_WORK/agents] [--label <dir name>] [--strict-logs]

The workspace holds:
  ports/            the Lake project: the Sol2Lean library and the generated skeleton
                    Gen/<Module>/ (Types, Validate, Program, …) with an EMPTY Handlers.lean;
                    no hand port and no hand-written handler
  rust/             the program's Rust sources (the specification of the handlers)
  BRIEF.md          the task, the interface of the generated code, the library's API
  check.sh          compile (Lean, then lean-svm) and run the differential; every run is logged
                    in attempts.jsonl
"""
import json, os, re, shutil, subprocess, sys, tempfile, textwrap

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from s2l_paths import AGENTS, DIFF, REPLAY, ROOT  # noqa: E402
import s2l_gen  # noqa: E402

PROGRAMS = {
    # name: (crate dir, workspace Cargo.toml dir, Lean module, original ELF, oracle, generator args)
    "favorites": ("programs/pe/basics/favorites/anchor/programs/favorites", "programs/pe/basics/favorites/anchor",
                  "Favorites", "favorites", "scenario:favorites", []),
    "anchor-vault": ("programs/anchor-vault", "programs/anchor-vault", "AnchorVault", "anchor_vault", "scenario:anchor-vault", []),
    "escrow": ("programs/pe/tokens/escrow/anchor/programs/escrow", "programs/pe/tokens/escrow/anchor", "Escrow", "escrow",
               "scenario:escrow", []),
    "token-swap": ("programs/pe/tokens/token-swap/anchor/programs/token-swap", "programs/pe/tokens/token-swap/anchor",
                   "TokenSwap", "swap_example", "scenario:token-swap", []),
    "serum-multisig": ("programs/serum-multisig-v070/programs/multisig", "programs/serum-multisig-v070", "SerumMultisig",
                       "msig-mainnet", "replay:msig:msigmtwzgXJHj2ext4XJjCDmpbcMuufFb5cHuwg6Xdt",
                       ["--program-id", "msigmtwzgXJHj2ext4XJjCDmpbcMuufFb5cHuwg6Xdt"]),
    "realloc": ("programs/pe/basics/realloc/anchor/programs/anchor-realloc", "programs/pe/basics/realloc/anchor", "Realloc",
                "anchor_realloc", "scenario:realloc", []),
    "multisig": ("programs/multisig", "programs/multisig", "Multisig", "multisig", "scenario:multisig", []),
}
# Blind trials (programs never ported): blind/<name>.json, written by scripts/blind.sh, holds the
# same fields; their oracle is the program's mainnet history.
_blind = os.path.join(ROOT, "blind")
if os.path.isdir(_blind):
    for _f in sorted(os.listdir(_blind)):
        if _f.endswith(".json"):
            _c = json.load(open(os.path.join(_blind, _f)))
            PROGRAMS[_c["name"]] = (_c["crate"], _c["workspace"], _c["module"], _c["elf"], _c["oracle"], _c.get("gen_args", []))

LIB_FILES = ["Core", "Num", "Float", "Accounts", "Svm", "Constraints", "U128", "U256", "Borsh", "Anchor014"]


def api_reference():
    """Every definition of the Sol2Lean library with its doc comment (signature only)."""
    out = []
    for f in LIB_FILES:
        if not os.path.exists(os.path.join(ROOT, "ports", "Sol2Lean", f + ".lean")):
            continue
        src = open(os.path.join(ROOT, "ports", "Sol2Lean", f + ".lean")).read()
        out.append(f"\n### Sol2Lean.{f}\n")
        # the namespace each definition sits in, relative to `Sol2Lean` (handlers `open Sol2Lean`):
        # `F64.mulHi`, `A014.chkMut`
        scopes = [(m.start(), m.group(1), m.group(2))
                  for m in re.finditer(r"^(namespace|end) (\S+)[ \t]*$", src, re.M)]

        def qualifier(pos):
            st = []
            for p, kind, name in scopes:
                if p >= pos:
                    break
                if kind == "namespace":
                    st.append(name)
                elif st and st[-1] == name:
                    st.pop()
            parts = ".".join(st).split(".") if st else []
            if parts[:1] == ["Sol2Lean"]:
                parts = parts[1:]
            return "".join(p + "." for p in parts)

        for m in re.finditer(r"(/--(?:(?!-/).)*-/\s*)?(@\[[a-z]+\]\s*)?(def|abbrev) ([^\n]*(?:\n    [^\n]*)*)", src, re.S):
            doc = (m.group(1) or "").strip()
            sig = qualifier(m.start()) + m.group(4).split(":=")[0].strip()
            sig = re.sub(r"\s+", " ", sig)
            if m.group(4).startswith(("dupLoop", "div58", "b58", "utf8Loop")):
                continue
            doc = re.sub(r"\s+", " ", doc.removeprefix("/--").removesuffix("-/")).strip()
            out.append(f"- `{sig}`" + (f" — {doc}" if doc else ""))
    return "\n".join(out)


def main(name, root, strict_logs=False, label=None):
    crate, ws_dir, mod, orig, oracle, gargs = PROGRAMS[name]
    ws = os.path.join(root, label or name)
    if os.path.exists(ws):
        shutil.rmtree(ws)
    os.makedirs(os.path.join(ws, "vendor"))
    os.symlink(os.path.join(ROOT, "vendor", "lean-svm"), os.path.join(ws, "vendor", "lean-svm"))
    ports = os.path.join(ws, "ports")
    os.makedirs(ports)
    for f in ("lake-manifest.json", "lean-toolchain", "Sol2Lean.lean"):
        if os.path.exists(os.path.join(ROOT, "ports", f)):
            shutil.copy(os.path.join(ROOT, "ports", f), ports)
    shutil.copytree(os.path.join(ROOT, "ports", "Sol2Lean"), os.path.join(ports, "Sol2Lean"))
    lake = open(os.path.join(ROOT, "ports", "lakefile.toml")).read()
    lake = lake.replace('defaultTargets = ["Sol2Lean", "Ports", "Gen"]', 'defaultTargets = ["Sol2Lean", "Gen"]')
    lake = re.sub(r"\n# Hand ports of the phase-0 programs.\n\[\[lean_lib\]\]\nname = \"Ports\"\n", "\n", lake)
    open(os.path.join(ports, "lakefile.toml"), "w").write(lake)
    # build cache, without the hand ports and the generated programs
    shutil.copytree(os.path.join(ROOT, "ports", ".lake"), os.path.join(ports, ".lake"), symlinks=True)
    for sub in ("build/lib/lean", "build/ir"):
        for d in ("Ports", "Gen"):
            for p in (os.path.join(ports, ".lake", sub, d), os.path.join(ports, ".lake", sub, d + ".olean")):
                if os.path.isdir(p):
                    shutil.rmtree(p)
                elif os.path.exists(p):
                    os.remove(p)
    # the skeleton, generated fresh; an empty Handlers.lean
    model = os.path.join(ws, "model.json")
    shutil.copy(os.path.join(ROOT, "gen", "models", name + ".json"), model)
    r = subprocess.run([sys.executable, "-I", os.path.join(ROOT, "tools", "s2l_gen.py"), model, mod, "--out",
                        os.path.join(ports, "Gen")] + gargs, capture_output=True, text=True)
    if r.returncode:
        raise SystemExit(r.stderr)
    shutil.copy(os.path.join(ROOT, "ports", "Gen", mod, "Holes.lean"), os.path.join(ports, "Gen", mod, "Holes.lean"))
    # the Rust specification
    shutil.copytree(os.path.join(ROOT, crate, "src"), os.path.join(ws, "rust", "src"))
    shutil.copy(os.path.join(ROOT, crate, "Cargo.toml"), os.path.join(ws, "rust", "Cargo.toml"))
    if os.path.exists(os.path.join(ROOT, ws_dir, "Cargo.toml")) and ws_dir != crate:
        shutil.copy(os.path.join(ROOT, ws_dir, "Cargo.toml"), os.path.join(ws, "rust", "workspace-Cargo.toml"))
    # the oracle
    bins = os.path.join(ws, "bin")
    os.makedirs(bins)
    shutil.copy(DIFF, bins)
    shutil.copy(REPLAY, bins)
    cfg = {"name": name, "module": mod, "oracle": "replay" if oracle.startswith("replay:") else oracle, "original": os.path.join(ROOT, "programs", "elf", "v0", orig + ".so"),
           "profile": json.load(open(os.path.join(ports, "Gen", mod, "Report.json")))["profile"], "strict_logs": strict_logs}
    if oracle.startswith("replay:"):
        _, corpus, pid = oracle.split(":")
        c = os.path.join(ROOT, "phase1", "corpus", corpus)
        n = subprocess.run([sys.executable, "-I", os.path.join(ROOT, "tools", "capture.py"), "prefix",
                            c + "-signatures.json", c + "-transactions.jsonl"], capture_output=True, text=True).stdout.strip()
        cfg["replay_args"] = ["--program", pid, "--corpus", c + "-transactions.jsonl", "--signatures", c + "-signatures.json",
                              "--a", cfg["original"], "--stub", os.path.join(ROOT, "programs/elf/stub/noop.so"), "--limit", n]
        if os.path.exists(c + "-external.json"):
            cfg["replay_args"] += ["--external", c + "-external.json"]
        if os.path.exists(c + "-others.json"):
            cfg["replay_args"] += ["--others", c + "-others.json"]
        if os.path.exists(c + "-clock.json"):
            cfg["replay_args"] += ["--clock", c + "-clock.json"]
        if os.path.exists(c + "-programdata.json"):
            cfg["replay_args"] += ["--program-data", c + "-programdata.json"]
        if os.path.exists(c + "-earlier.json"):
            # rule 29: the program's earlier versions; their ELF paths are relative to ROOT
            v = json.load(open(c + "-earlier.json"))
            for x in v:
                x["file"] = os.path.join(ROOT, x["file"])
            json.dump(v, open(os.path.join(ws, "earlier.json"), "w"), indent=1)
            cfg["replay_args"] += ["--earlier", os.path.join(ws, "earlier.json")]
        cfg["replay_args"] += ["--names", ",".join(i["name"] for i in json.load(open(os.path.join(ROOT, "gen", "models", name + ".json")))["instructions"])]
    json.dump(cfg, open(os.path.join(ws, "config.json"), "w"), indent=1)
    m = json.load(open(model))
    shutil.copy(os.path.join(ROOT, "tools", "phase3", "check.py"), os.path.join(ws, "check.py"))
    open(os.path.join(ws, "check.sh"), "w").write("#!/usr/bin/env bash\nexec python3 -I \"$(dirname \"$0\")/check.py\" \"$@\"\n")
    os.chmod(os.path.join(ws, "check.sh"), 0o755)
    # the brief
    brief = open(os.path.join(ROOT, "tools", "phase3", "BRIEF.template.md")).read()
    ixs = "\n".join(f"- `{i['name']}({', '.join(a['name'] + ': ' + a['ty'].replace(' ', '') for a in i['args'])})` → "
                    f"`handle{''.join(p.capitalize() for p in i['name'].split('_'))}`, accounts `{i['accounts']}`"
                    for i in m["instructions"])
    # the version the program was compiled with (its Cargo.lock's) and that version's choices
    anchor = s2l_gen.anchor_of(m)
    prof = dict(s2l_gen.PROFILES[s2l_gen.profile_of(anchor)], **s2l_gen.quirks_of(anchor))
    brief = brief.replace("{{CLOSE}}", prof["close_fn"])
    brief = (brief.replace("{{NAME}}", name).replace("{{MODULE}}", mod).replace("{{ANCHOR}}", anchor)
             .replace("{{PROFILE}}", cfg["profile"]).replace("{{INSTRUCTIONS}}", ixs)
             .replace("{{ORACLE}}", "the program's mainnet history (every transaction since its deployment that is captured), "
                      "replayed on the deployed ELF and on yours, with adversarial variants of each transaction"
                      + (". The transactions before the program's last upgrade ran an earlier version: they replay on "
                         "that version on both sides, to rebuild the state, and are not compared"
                         if "--earlier" in cfg.get("replay_args", []) else "")
                      if cfg["oracle"] == "replay" else "a scenario of hand-written transactions (success and error paths), "
                      "under two rent configurations, with adversarial variants of each step")
             .replace("{{COVERAGE}}\n\n", coverage(cfg, m))
             .replace("{{INTERFACE}}", interface_ws(ports, mod)).replace("{{API}}", api_reference())
             .replace("{{ROOT}}", ROOT))
    if strict_logs:
        brief = brief.replace("Logs are compared loosely: a\nmissing `msg!` line does not fail.", "**In this workspace logs are compared strictly:**\nevery `msg!` line must be reproduced byte for byte.")
        brief = brief.replace("  Logs are compared loosely, but a strict comparison exists, so write them when you can.",
                              "  Logs are compared strictly here (Anchor's own `AnchorError …` lines excepted).")
    open(os.path.join(ws, "BRIEF.md"), "w").write(brief)
    open(os.path.join(ws, "attempts.jsonl"), "w").close()
    os.makedirs(os.path.join(ws, "tmp"))  # the agent's scratch files (BRIEF: never a shared directory)
    # what the agent receives, file by file: the evaluator compares the workspace to it
    import hashlib
    man = {}
    for dirpath, dirs, files in os.walk(ws):
        dirs[:] = [d for d in dirs if d not in (".lake", "bin", "vendor")]
        for f in files:
            full = os.path.join(dirpath, f)
            rel = os.path.relpath(full, ws)
            if rel in ("attempts.jsonl", "manifest.json"):
                continue
            man[rel] = hashlib.sha256(open(full, "rb").read()).hexdigest()
    json.dump(man, open(os.path.join(ws, "manifest.json"), "w"), indent=0, sort_keys=True)
    print(ws)


def coverage(cfg, m):
    """How often the compared history runs each instruction (the original replayed against
    itself: the report's `by_kind`), naming those it never runs: only a reading of the Rust covers
    them. Empty for a scenario oracle, which runs every instruction."""
    if cfg["oracle"] != "replay":
        return ""
    with tempfile.TemporaryDirectory() as d:
        out = os.path.join(d, "a.json")
        subprocess.run([REPLAY] + cfg["replay_args"] + ["--b", cfg["original"], "--json", out], check=True, capture_output=True)
        by_kind = json.load(open(out))["by_kind"]
    n = {i["name"]: by_kind.get(i["name"], [0])[0] for i in m["instructions"]}
    never = [k for k, v in n.items() if v == 0]
    text = ("How often the compared history runs each instruction (transactions): "
            + ", ".join(f"`{k}` {v}" for k, v in n.items()) + ".")
    if never:
        text += (f" **The history never runs {', '.join(f'`{k}`' for k in never)}.** `./check.sh` cannot see a "
                 "mistake in " + ("that handler" if len(never) == 1 else "those handlers")
                 + ": only your reading of the Rust covers " + ("it" if len(never) == 1 else "them")
                 + ". Read it line by line, with every helper it calls, and check each branch and each error "
                 "against the Rust.")
    return textwrap.fill(text, 100) + "\n\n"


def interface_ws(ports, mod):
    src = open(os.path.join(ports, "Gen", mod, "Types.lean")).read()
    keep = []
    for line in src.splitlines():
        if "Idl" in line:  # Anchor's own IDL instructions: generated in full (Idl.lean), not the agent's
            continue
        if line.startswith("abbrev ") or line.startswith("/-- `") or re.match(r"@\[noinline\] def \w+\.(emit|detach)", line):
            keep.append(line)
    return "\n".join(keep)


if __name__ == "__main__":
    a = sys.argv[1:]
    root = a[a.index("--root") + 1] if "--root" in a else AGENTS
    main(a[0], root, "--strict-logs" in a, a[a.index("--label") + 1] if "--label" in a else None)
