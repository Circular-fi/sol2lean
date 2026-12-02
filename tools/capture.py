#!/usr/bin/env python3
"""Capture a program's on-chain history for replay (phase 1).

Usage:
  capture.py signatures <program_id> <out.json>              all signatures, newest first
  capture.py transactions <signatures.json> <out.jsonl> [workers] [--token-balances]
                                                              fetch each transaction (resumable); with
                                                              --token-balances, also re-fetch the records
                                                              stored before token balances were captured
  capture.py elf <program_id> <out.so>                        the deployed ELF (upgradeable loader)
  capture.py accounts <keys.txt> <out.json>                   current state of accounts (with slot)
  capture.py clock <txs.jsonl> <out.json>                     for each slot from Alpenglow's activation:
                                                              its parent and the parent's block time,
                                                              the clock its block ran with (resumable)
  capture.py prefix <signatures.json> <txs.jsonl>             how many transactions, oldest first,
                                                              are captured without a gap
  capture.py external <signatures.json> <txs.jsonl> <program_id> <out.json> [--dry]
                                                              accounts of the program created outside
                                                              its history (a bare System CreateAccount
                                                              in another transaction): owner and size
                                                              today, for the replay to recreate them
  capture.py elf <program_id> <out.so> --expect <sha256>      … refused unless its hash is that one
  capture.py ottersec <program_id>                           OtterSec's verified-build verdict
                                                              (is the source at a commit this ELF?)
  capture.py verify <txs.jsonl> [--sample N]                  authenticity: every signature of every
                                                              transaction over its rebuilt message
                                                              (ed25519); records captured before the
                                                              signatures were stored: N re-fetched at
                                                              random, verified, and compared field by
                                                              field with the stored ones

RPC: $RPC_URL, else the public mainnet endpoint (rate-limited; requests are paced).
Every value is public chain data. The RPC is trusted for what no signature covers (results,
logs, balances): the replay re-executes every transaction and checks them (docs/phase1/REPORT.md).
`verify` needs the `cryptography` package (Ed25519).
"""
import base64, json, os, random, struct, sys, time, urllib.request

RPC = os.environ.get("RPC_URL", "https://api.mainnet-beta.solana.com")
PACE = float(os.environ.get("CAPTURE_PACE", "0.1"))

def rpc(method, params):
    err = None
    for i in range(8):
        try:
            req = urllib.request.Request(RPC, json.dumps({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}).encode(),
                                         {"Content-Type": "application/json", "User-Agent": "sol2lean-capture"})
            r = json.load(urllib.request.urlopen(req, timeout=90))
            if "error" in r:
                raise RuntimeError(r["error"])
            time.sleep(PACE)
            return r["result"]
        except Exception as e:  # rate limits and transient errors: back off
            err = e
            # the public endpoint answers 429 per method and per IP: a short pause clears it; a
            # long exponential back-off only idles the other workers' quota
            limited = "429" in str(e) or "Too many requests" in str(e)
            time.sleep(2 + random.random() * 3 if limited else min(60, 2 ** i))
    raise err

def signatures(pid, out):
    sigs, before = [], None
    while True:
        p = {"limit": 1000}
        if before:
            p["before"] = before
        page = rpc("getSignaturesForAddress", [pid, p])
        if not page:
            break
        sigs += page
        before = page[-1]["signature"]
    json.dump(sigs, open(out, "w"))
    print(f"{len(sigs)} signatures")

def fetch_tx(sig):
    # The public RPC sometimes answers null for a transaction it does have: retry before marking it.
    for i in range(4):
        t = rpc("getTransaction", [sig["signature"], {"encoding": "json", "maxSupportedTransactionVersion": 0,
                                                    "commitment": "confirmed"}])
        if t is not None:
            break
        time.sleep(5 * (i + 1))
    if t is None:
        return {"signature": sig["signature"], "slot": sig["slot"], "missing": True}
    m, meta = t["transaction"]["message"], t["meta"]
    return {
        "signature": sig["signature"], "slot": t["slot"], "blockTime": t.get("blockTime"),
        # what the signers signed: all signatures and the blockhash (`verify`)
        "signatures": t["transaction"]["signatures"], "recentBlockhash": m["recentBlockhash"],
        "version": t.get("version"), "header": m["header"], "accountKeys": m["accountKeys"],
        "addressTableLookups": m.get("addressTableLookups"), "loadedAddresses": meta.get("loadedAddresses"),
        "instructions": m["instructions"], "err": meta["err"], "fee": meta["fee"],
        "preBalances": meta["preBalances"], "postBalances": meta["postBalances"],
        "innerInstructions": meta.get("innerInstructions"), "logMessages": meta.get("logMessages"),
        "computeUnitsConsumed": meta.get("computeUnitsConsumed"),
        # SPL token balances before and after: account index, mint, owner, token program, amount
        # and decimals (the replay synthesizes, syncs and checks token accounts from them). Records
        # captured before they were stored have neither key; `null` is an RPC that had none.
        "preTokenBalances": meta.get("preTokenBalances"), "postTokenBalances": meta.get("postTokenBalances"),
    }

def records(txs):
    """The captured records, one per signature, in file order. A transaction can appear more than
    once (a rerun appends): a real record wins over a `missing` marker, then a record with token
    balances over one captured before they were stored, then the first one."""
    best = {}
    for line in open(txs):
        try:
            r = json.loads(line)
        except ValueError:  # a line cut by an interrupted run
            continue
        rank = (not r.get("missing"), "preTokenBalances" in r)
        if r["signature"] not in best or rank > best[r["signature"]][0]:
            best[r["signature"]] = (rank, r)
    return [r for _, r in best.values()]


def transactions(sig_file, out, *opts):
    """Fetch every transaction (parallel, resumable). Lines are written as they arrive: sort by
    slot and position in the signature list when reading. A rerun fetches again the transactions
    marked missing, and with `--token-balances` those stored without token balances; readers keep
    the most complete record (`records`)."""
    from concurrent.futures import ThreadPoolExecutor, as_completed
    workers = next((o for o in opts if not o.startswith("--")), "8")
    refresh = "--token-balances" in opts
    sigs = json.load(open(sig_file))
    done = set()
    if os.path.exists(out):
        for r in records(out):
            if not r.get("missing") and (not refresh or "preTokenBalances" in r):
                done.add(r["signature"])
    todo = [s for s in reversed(sigs) if s["signature"] not in done]
    print(f"{len(done)} already captured, {len(todo)} to fetch", flush=True)
    with open(out, "a") as f, ThreadPoolExecutor(int(workers)) as ex:
        futs = {ex.submit(fetch_tx, s): s for s in todo}
        for n, fu in enumerate(as_completed(futs)):
            try:
                rec = fu.result()
            except Exception as e:  # out of retries: marked missing, fetched again by a rerun
                print(f"{futs[fu]['signature']}: {e}", flush=True)
                rec = {"signature": futs[fu]["signature"], "slot": futs[fu]["slot"], "missing": True}
            f.write(json.dumps(rec) + "\n")
            f.flush()  # an interrupted run loses nothing it fetched
            if n % 100 == 0:
                print(f"{n}/{len(todo)}", flush=True)
    print("done", flush=True)

def elf_hash(data):
    """The hash solana-verify and OtterSec publish for a program: sha256 of the ELF without its
    trailing zero bytes."""
    import hashlib
    return hashlib.sha256(data.rstrip(b"\0")).hexdigest()


def elf(pid, out, *opts):
    acc = rpc("getAccountInfo", [pid, {"encoding": "jsonParsed"}])["value"]
    pd = acc["data"]["parsed"]["info"]["programData"]
    raw = base64.b64decode(rpc("getAccountInfo", [pd, {"encoding": "base64"}])["value"]["data"][0])
    slot = struct.unpack("<Q", raw[4:12])[0]
    data = raw[45:].rstrip(b"\0")
    # keep the ELF up to its declared section headers end
    e_shoff, = struct.unpack("<Q", data[0x28:0x30]); e_shentsize, e_shnum = struct.unpack("<HH", data[0x3a:0x3e])
    end = max(e_shoff + e_shentsize * e_shnum, len(data))
    data = raw[45:45 + end]
    h = elf_hash(data)
    expect = opts[opts.index("--expect") + 1] if "--expect" in opts else None
    if expect and h != expect:
        raise SystemExit(f"{pid}: the ELF read from {RPC} has sha256 {h}, expected {expect}: refused")
    open(out, "wb").write(data)
    print(f"programData {pd} deployed at slot {slot}, ELF {end} bytes, sha256 {h}"
          + (" (as expected)" if expect else ""))

def programdata(pid, out):
    """The header of the program's ProgramData (upgradeable loader): its deployment slot and its
    upgrade authority, which a program may read (`Account<ProgramData>`, an upgrade-authority
    check in `initialize`). LiteSVM installs a program with no authority (replay rule 24)."""
    acc = rpc("getAccountInfo", [pid, {"encoding": "jsonParsed"}])["value"]
    if acc["owner"] != "BPFLoaderUpgradeab1e11111111111111111111111":
        print(f"{pid}: not an upgradeable program, no ProgramData")
        return
    pd = acc["data"]["parsed"]["info"]["programData"]
    raw = base64.b64decode(rpc("getAccountInfo", [pd, {"encoding": "base64", "dataSlice": {"offset": 0, "length": 45}}])["value"]["data"][0])
    slot = struct.unpack("<Q", raw[4:12])[0]
    auth = b58encode(raw[13:45]) if raw[12] == 1 else None
    json.dump({"programdata": pd, "slot": slot, "authority": auth}, open(out, "w"), indent=1)
    print(f"programData {pd}: slot {slot}, upgrade authority {auth}")

def accounts(keys_file, out):
    keys = [k.strip() for k in open(keys_file) if k.strip()]
    res = {"__slot": rpc("getSlot", [])}
    for i in range(0, len(keys), 90):
        r = rpc("getMultipleAccounts", [keys[i:i + 90], {"encoding": "base64"}])
        for k, v in zip(keys[i:i + 90], r["value"]):
            res[k] = None if v is None else {"lamports": v["lamports"], "owner": v["owner"], "executable": v["executable"],
                                             "data": v["data"][0]}
        res["__slot"] = r["context"]["slot"]
    json.dump(res, open(out, "w"))
    print(f"{len(keys)} accounts at slot {res['__slot']}")

# Alpenglow's activation on mainnet (LiteSVM's feature table): from this slot, the `Clock` a block
# executes with carries its parent's block time (rule 23 of docs/phase1/REPORT.md)
ALPENGLOW = 459648000


def clock(txs, out):
    """For every slot of the corpus from Alpenglow's activation: its parent slot and the parent's
    block time (`getBlock`, `getBlockTime`), resumable. Earlier slots need nothing: their clock is
    their own block time."""
    res = json.load(open(out)) if os.path.exists(out) else {}
    slots = sorted({r["slot"] for r in records(txs) if "accountKeys" in r and r["slot"] >= ALPENGLOW} - {int(s) for s in res})
    print(f"{len(res)} slots known, {len(slots)} to fetch", flush=True)
    for n, s in enumerate(slots):
        b = rpc("getBlock", [s, {"encoding": "json", "transactionDetails": "none", "rewards": False,
                                 "maxSupportedTransactionVersion": 0, "commitment": "confirmed"}])
        res[str(s)] = {"blockTime": b["blockTime"], "parentSlot": b["parentSlot"],
                       "parentBlockTime": rpc("getBlockTime", [b["parentSlot"]])}
        if n % 20 == 19:
            json.dump(res, open(out, "w"), indent=0)
    json.dump(res, open(out, "w"), indent=0)
    print(f"{len(res)} slots")

def prefix(sig_file, txs):
    got = {r["signature"] for r in records(txs) if not r.get("missing")}
    n = 0
    for s in reversed(json.load(open(sig_file))):
        if s["signature"] not in got:
            break
        n += 1
    print(n)

B58 = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"


def b58dec(x):
    n = 0
    for c in x:
        n = n * 58 + B58.index(c)
    b = n.to_bytes((n.bit_length() + 7) // 8, "big") if n else b""
    return b"\0" * (len(x) - len(x.lstrip("1"))) + b


def b58encode(b):
    n = int.from_bytes(b, "big")
    s = ""
    while n:
        n, r = divmod(n, 58)
        s = B58[r] + s
    return "1" * (len(b) - len(b.lstrip(b"\0"))) + s


TOKEN_PROGRAMS = ("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA", "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb")


def external(sig_file, txs, pid, out, dry=None):
    """Keys a top-level instruction of the program receives on their first appearance, already
    funded, and that no System instruction of the history created: then, today's owner and size
    of those the program owns, and today's whole account for the Token / Token-2022 mints among
    them that no token balance of the history shows (the replay's token rules cannot rebuild
    them; replay rule 25)."""
    order = {s["signature"]: i for i, s in enumerate(reversed(json.load(open(sig_file))))}
    recs = [r for r in records(txs) if "accountKeys" in r]
    recs.sort(key=lambda r: (r["slot"], order.get(r["signature"], 0)))
    system = "11111111111111111111111111111111"
    seen, created, cands = set(), set(), []
    for r in recs:
        keys = r["accountKeys"] + (r.get("loadedAddresses") or {}).get("writable", []) + (r.get("loadedAddresses") or {}).get("readonly", [])
        calls = list(r["instructions"]) + [ix for s in (r.get("innerInstructions") or []) for ix in s["instructions"]]
        for ix in calls:
            if keys[ix["programIdIndex"]] == system and ix["accounts"]:
                tag = int.from_bytes(b58dec(ix["data"])[:4].ljust(4, b"\0"), "little")
                tgt = {0: 1, 3: 1, 1: 0, 8: 0, 9: 0, 10: 0}.get(tag)
                if tgt is not None and tgt < len(ix["accounts"]):
                    created.add(keys[ix["accounts"][tgt]])
        for ix in r["instructions"]:
            if keys[ix["programIdIndex"]] != pid:
                continue
            for a in ix["accounts"]:
                k = keys[a]
                if k not in seen and k not in created and r["preBalances"][a] > 0 if a < len(r["preBalances"]) else False:
                    cands.append(k)
                seen.add(k)
        seen.update(keys)
    cands = sorted(set(cands) - created)
    balance_mints = {b["mint"] for r in recs for b in (r.get("preTokenBalances") or []) + (r.get("postTokenBalances") or [])}
    print(f"{len(cands)} candidate accounts")
    if dry:
        return
    res, mints = {}, []
    for i in range(0, len(cands), 90):
        r = rpc("getMultipleAccounts", [cands[i:i + 90], {"encoding": "base64", "dataSlice": {"offset": 0, "length": 0}}])
        for k, v in zip(cands[i:i + 90], r["value"]):
            if v is not None and v["owner"] == pid:
                res[k] = {"owner": v["owner"], "space": v.get("space")}
            elif v is not None and v["owner"] in TOKEN_PROGRAMS and k not in balance_mints:
                mints.append(k)
    # a mint: 82 bytes, or a Token-2022 mint with extensions (account type 1 at offset 165)
    for i in range(0, len(mints), 90):
        r = rpc("getMultipleAccounts", [mints[i:i + 90], {"encoding": "base64"}])
        for k, v in zip(mints[i:i + 90], r["value"]):
            d = base64.b64decode(v["data"][0]) if v else b""
            if len(d) == 82 or (len(d) > 165 and d[165] == 1):
                res[k] = {"owner": v["owner"], "space": len(d), "data": d.hex(), "lamports": v["lamports"], "mint": True}
    # the size: `space` when the RPC reports it, else the full account
    missing = [k for k, v in res.items() if v["space"] is None]
    for i in range(0, len(missing), 90):
        r = rpc("getMultipleAccounts", [missing[i:i + 90], {"encoding": "base64"}])
        for k, v in zip(missing[i:i + 90], r["value"]):
            res[k]["space"] = len(base64.b64decode(v["data"][0]))
    json.dump(res, open(out, "w"), indent=0)
    n_mints = sum(1 for v in res.values() if v.get("mint"))
    print(f"{len(res) - n_mints} of them owned by the program today, {n_mints} mints no token balance shows")


def cu16(n):
    """Solana's compact-u16 (shortvec) length prefix."""
    out = b""
    while True:
        b = n & 0x7F
        n >>= 7
        out += bytes([b | (0x80 if n else 0)])
        if not n:
            return out


def message_bytes(r):
    """The serialized message the signers signed, rebuilt from a captured record (legacy or v0)."""
    h = r["header"]
    out = b"" if r.get("version") in (None, "legacy") else bytes([0x80 | int(r["version"])])
    out += bytes([h["numRequiredSignatures"], h["numReadonlySignedAccounts"], h["numReadonlyUnsignedAccounts"]])
    out += cu16(len(r["accountKeys"])) + b"".join(b58dec(k).rjust(32, b"\0") for k in r["accountKeys"])
    out += b58dec(r["recentBlockhash"]).rjust(32, b"\0")
    out += cu16(len(r["instructions"]))
    for ix in r["instructions"]:
        d = b58dec(ix["data"])
        out += bytes([ix["programIdIndex"]]) + cu16(len(ix["accounts"])) + bytes(ix["accounts"]) + cu16(len(d)) + d
    if r.get("version") not in (None, "legacy"):
        lk = r.get("addressTableLookups") or []
        out += cu16(len(lk))
        for t in lk:
            out += b58dec(t["accountKey"]).rjust(32, b"\0")
            out += cu16(len(t["writableIndexes"])) + bytes(t["writableIndexes"])
            out += cu16(len(t["readonlyIndexes"])) + bytes(t["readonlyIndexes"])
    return out


def verify_record(r):
    """None when every signature verifies over the rebuilt message, else why not."""
    from cryptography.exceptions import InvalidSignature
    from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey
    sigs = r["signatures"]
    if sigs[0] != r["signature"] or len(sigs) != r["header"]["numRequiredSignatures"]:
        return "signature list does not match the record"
    msg = message_bytes(r)
    for i, sg in enumerate(sigs):
        try:
            Ed25519PublicKey.from_public_bytes(b58dec(r["accountKeys"][i]).rjust(32, b"\0")).verify(
                b58dec(sg).rjust(64, b"\0"), msg)
        except InvalidSignature:
            return f"signature {i} does not verify"
    return None


def ottersec(pid):
    """OtterSec's verified-build registry: whether a repository at a commit builds to the deployed
    ELF (their build, their claim). Prints the verdict; exit 1 when unverified or unreachable."""
    try:
        req = urllib.request.Request(f"https://verify.osec.io/status/{pid}", headers={"User-Agent": "sol2lean"})
        r = json.load(urllib.request.urlopen(req, timeout=60))
    except Exception as e:
        raise SystemExit(f"OtterSec registry unreachable: {e}")
    if r.get("is_verified"):
        print(f"OtterSec: verified build of {r.get('repo_url')} (commit {r.get('commit')}), hash {r.get('executable_hash')}")
    else:
        print(f"OtterSec: {r.get('message', 'not verified')}")
        raise SystemExit(1)


SAME = ("slot", "blockTime", "version", "header", "accountKeys", "addressTableLookups", "loadedAddresses",
        "instructions", "err", "fee", "preBalances", "postBalances", "innerInstructions", "logMessages")
# compared only when the stored record has them (older records were captured without)
SAME_IF_STORED = ("preTokenBalances", "postTokenBalances")


def verify(txs, *opts):
    """Authenticate a capture: records with their signatures are verified; with `--sample N`, N of
    the others are re-fetched at random, verified, and compared with the stored record."""
    import random
    recs = [r for r in records(txs) if "accountKeys" in r]
    full = [r for r in recs if "signatures" in r]
    bad = [(r["signature"], why) for r in full if (why := verify_record(r))]
    print(f"{len(recs)} transactions: {len(full) - len(bad)} / {len(full)} with stored signatures verify")
    rest = [r for r in recs if "signatures" not in r]
    n = int(opts[opts.index("--sample") + 1]) if "--sample" in opts else 0
    if rest and n:
        sample = random.Random(0).sample(rest, min(n, len(rest)))
        ok = 0
        for r in sample:
            f = fetch_tx({"signature": r["signature"], "slot": r["slot"]})
            why = "not found" if f.get("missing") else verify_record(f)
            if not why:
                diff = [k for k in SAME + tuple(k for k in SAME_IF_STORED if k in r) if f.get(k) != r.get(k)]
                why = f"differs from the stored record: {diff}" if diff else None
            if why:
                bad.append((r["signature"], why))
            else:
                ok += 1
        print(f"{len(rest)} stored without their signatures: {ok} / {len(sample)} sampled at random verify "
              f"and equal the stored record")
    elif rest:
        print(f"{len(rest)} stored without their signatures (use --sample N to spot-check them)")
    for s, why in bad[:20]:
        print(f"  FAIL {s}: {why}")
    if bad:
        raise SystemExit(1)


if __name__ == "__main__":
    cmd = sys.argv[1]
    {"signatures": signatures, "transactions": transactions, "elf": elf, "accounts": accounts,
     "clock": clock, "prefix": prefix, "external": external, "verify": verify,
     "ottersec": ottersec, "programdata": programdata}[cmd](*sys.argv[2:])
