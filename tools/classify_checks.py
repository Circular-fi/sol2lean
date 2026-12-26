#!/usr/bin/env python3
"""Summarize check-removal campaigns and classify the surviving checks.

Usage: classify_checks.py <program> … (reads docs/phase2/checks-<program>.json and gen/models/<program>.json)

A surviving check is one whose removal no transaction notices. The rules below name the ones
that cannot fail given the checks Anchor runs before them; anything else is `unexplained`.
"""
import json, sys

ROOT = __file__.rsplit("/tools/", 1)[0]


def constraints(model, ix_struct, account):
    for f in model["accounts"][ix_struct]["fields"]:
        if f["name"] == account:
            return f
    return None


def classify(model, check):
    # check id: <Ix>.<account>.<constraint>[#n]
    ixn, account, what = check["instruction"], check["account"], check["constraint"]
    struct = next(i["accounts"] for i in model["instructions"] if "".join(p.capitalize() for p in i["name"].split("_")) == ixn)
    f = constraints(model, struct, account)
    if f is None:
        return "unexplained"
    if what == "raw" and any("ERASED_AUTHORITY" in c.get("expr", "") for c in f["constraints"]) and any(c["kind"] == "mut" for c in f["constraints"]):
        return "the erased IDL authority is the System program's address, which is never writable: `mut` comes first"
    init = next((c for c in f["constraints"] if c["kind"] == "init"), None)
    if init and what in ("mut", "signer", "rent_exempt") and not init["if_needed"]:
        return "after `init`: the System program requires a writable signer and `init` funds the account"
    if init and init["if_needed"] and what in ("init-owner", "rent_exempt", "init-rent", "mut"):
        return "after `init_if_needed`: the checked deserialization / `init-space` / `init-rent` came first"
    if what.startswith("has_one:"):
        tgt = what.split(":", 1)[1].split("#")[0]
        for c in f["constraints"]:
            if c["kind"] == "seeds" and c.get("list") and any(tgt in s.replace(" ", "").split(".")[0:1] for s in c["list"]):
                return "`has_one` on an account whose seeds contain the target: the seeds check comes first"
    if what == "seeds" or what.startswith("seeds#"):
        sd = next((c for c in f["constraints"] if c["kind"] == "seeds"), None)
        if sd and sd.get("list"):
            bases = [x.replace(" ", "").split(".")[0] for x in sd["list"] if not x.strip().startswith('b"') and "." in x]
            if bases and all(b == account for b in bases):
                return "seeds over the account's own stored fields: every account the program creates satisfies them"
        # an ATA initialized earlier in the instruction derives its address from this account
        for g in model["accounts"][struct]["fields"]:
            for c in g["constraints"]:
                if c["kind"] == "init" and c.get("init_kind") == "associated_token" and c["args"].get("authority") == account:
                    return "masked: the associated token accounts `init` creates first derive their address from it"
    # an associated-token account checked or initialized earlier derives from the same account:
    # replacing it makes that ATA fail first
    tgt = what.split(":", 1)[1].split("#")[0] if what.startswith("has_one:") else account
    if what.startswith("has_one:") or what in ("seeds", "mint") or what.startswith("seeds#"):
        fields = model["accounts"][struct]["fields"]
        mine = next(i for i, g in enumerate(fields) if g["name"] == account)
        for i, g in enumerate(fields):
            for c in g["constraints"]:
                ata_init = c["kind"] == "init" and c.get("init_kind") == "associated_token" and tgt in (c["args"].get("mint"), c["args"].get("authority"))
                ata_chk = c["kind"] == "associated_token" and i < mine and tgt in (c.get("mint"), c.get("wallet"))
                if ata_init or ata_chk:
                    return "masked: an associated token account checked or created before derives from it"
    if what == "close":
        dest = next(c["sol_dest"] for c in f["constraints"] if c["kind"] == "close")
        d = constraints(model, struct, dest)
        if d and (d["kind"] == "SystemAccount" or (d["kind"] == "Signer" and any(c["kind"] == "seeds" for c in f["constraints"]))):
            return "`close`: the destination is a System account or a signer, the closed account a PDA of the program"
    if what == "mut":
        # the payer of an init / realloc in the same instruction
        for g in model["accounts"][struct]["fields"]:
            for c in g["constraints"]:
                if c["kind"] in ("init", "realloc") and c.get("payer") == account:
                    return "payer of an `init` / `realloc` of the same instruction: the System CPI needs it writable first"
    return "unexplained"


def main(progs):
    rows, total, killed, reasons = [], 0, 0, {}
    for p in progs:
        r = json.load(open(f"{ROOT}/docs/phase2/checks-{p}.json"))
        m = json.load(open(f"{ROOT}/gen/models/{p}.json"))
        idl = json.load(open(f"{ROOT}/gen/models/_anchor-idl-030.json"))
        res = r["results"]
        k = sum(x["result"] == "killed" for x in res)
        surv = [x for x in res if x["result"] != "killed"]
        total += len(res)
        killed += k
        cls = []
        for x in surv:
            c = classify(idl if x["instruction"].startswith("Idl") else m, x) if x["result"] == "survived" else x["result"]
            reasons[c] = reasons.get(c, 0) + 1
            cls.append((x["id"], c))
        rows.append((p, len(res), k, cls))
    print(f"| Program | Checks | Removal caught | Survivors |\n|---|---|---|---|")
    for p, n, k, cls in rows:
        s = "; ".join(f"`{i}`" for i, _ in cls) or "—"
        print(f"| {p} | {n} | {k} | {s} |")
    print(f"\n**Total: {killed} / {total} caught.** Survivors by reason:\n")
    for c, n in sorted(reasons.items(), key=lambda x: -x[1]):
        print(f"- {n} × {c}")
    print()
    return killed, total


if __name__ == "__main__":
    main(sys.argv[1:])
