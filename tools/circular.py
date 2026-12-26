#!/usr/bin/env python3
"""The exact mainnet state of recent transactions, from Circular Replay
(https://docs.circular.fi/v2/replay), for `s2l-circular`.

Usage:
  circular.py status                                   the queryable slot window (free)
  circular.py fetch <program_id> <dir> [--recent N] [--signatures a,b,…] [--yes]
                                                       the N most recent transactions of the program
                                                       inside the window (default 20), or the given
                                                       ones: `<sig>.replay.json.gz` (the state every
                                                       loaded account had before and after, the
                                                       slot's sysvars, the programs' bytecode) and
                                                       `<sig>.tx.json` (the signed transaction, from
                                                       the RPC). Already fetched signatures are kept;
                                                       more than 50 new ones need --yes.
  circular.py verify <dir> [--elf <deployed.so> --program <id>]
                                                       what the snapshots rest on, against sources
                                                       independent of Circular: every signature of
                                                       every transaction (Ed25519), the lamports
                                                       and token balances the RPC records before
                                                       and after it for every loaded account, its
                                                       slot and clock (the parent block's time,
                                                       since Alpenglow), and the program's bytecode
                                                       against the deployed ELF's hash (free)
  circular.py programs <dir>                           mainnet ELFs of the programs LiteSVM bundles
                                                       other builds of (Token, Token-2022, Memo,
                                                       Stake), for REPLAY_PROGRAMS_DIR

Needs CIRCULAR_API_KEY (a Circular Pro key with Replay access) in the environment; it is sent
only to pro.circular.fi and never written anywhere. One transaction costs 25 000 credits; a
failed request costs none. Signatures and transactions come from $RPC_URL, else the public
mainnet endpoint.
"""
import base64, gzip, json, os, sys, time, urllib.error, urllib.request

API = "https://pro.circular.fi/v2/replay"
RPC = os.environ.get("RPC_URL", "https://api.mainnet-beta.solana.com")


def key():
    k = os.environ.get("CIRCULAR_API_KEY")
    if not k:
        sys.exit("CIRCULAR_API_KEY is not set (a Circular Pro key with Replay access)")
    return k


def api(path, tries=8):
    """GET a replay route; waits on 429 / 503 as the response asks."""
    for i in range(tries):
        req = urllib.request.Request(API + path, headers={"x-api-key": key(), "Accept-Encoding": "gzip",
                                                          "User-Agent": "sol2lean"})
        try:
            with urllib.request.urlopen(req, timeout=300) as r:
                body = r.read()
                if r.headers.get("Content-Encoding") == "gzip":
                    body = gzip.decompress(body)
                return json.loads(body)
        except urllib.error.HTTPError as e:
            if e.code in (429, 502, 503, 504) and i + 1 < tries:
                wait = int(e.headers.get("Retry-After") or 0) or min(60, 5 * 2 ** i)
                print(f"  {e.code}, retry in {wait}s", file=sys.stderr)
                time.sleep(wait)
                continue
            raise SystemExit(f"{path}: HTTP {e.code} {e.read()[:300]!r}")
        except (urllib.error.URLError, ConnectionError, TimeoutError) as e:
            # a dropped connection costs no credits: try again
            if i + 1 < tries:
                print(f"  {type(e).__name__}, retry in {5 * 2 ** i}s", file=sys.stderr)
                time.sleep(min(60, 5 * 2 ** i))
                continue
            raise SystemExit(f"{path}: {e}")
    raise SystemExit(f"{path}: gave up")


def rpc(method, params):
    for i in range(8):
        try:
            req = urllib.request.Request(RPC, json.dumps({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}).encode(),
                                         {"Content-Type": "application/json", "User-Agent": "sol2lean"})
            r = json.load(urllib.request.urlopen(req, timeout=90))
            if "error" in r:
                raise RuntimeError(r["error"])
            time.sleep(0.5)
            return r["result"]
        except Exception:
            time.sleep(min(60, 2 ** i))
    raise SystemExit(f"RPC {method} failed")


def status():
    d = api("/status")["data"]
    print(json.dumps(d))
    return d


def recent(pid, lo, n):
    """The program's most recent signatures with a slot inside the window, newest first."""
    out, before = [], None
    while len(out) < n:
        p = {"limit": 1000}
        if before:
            p["before"] = before
        page = rpc("getSignaturesForAddress", [pid, p])
        if not page:
            break
        for s in page:
            if s["slot"] < lo or len(out) >= n:
                return out
            out.append(s)
        before = page[-1]["signature"]
    return out[:n]


def fetch(pid, d, *opts):
    os.makedirs(d, exist_ok=True)
    w = status()
    n = int(opts[opts.index("--recent") + 1]) if "--recent" in opts else 20
    if "--signatures" in opts:
        sigs = [{"signature": s} for s in opts[opts.index("--signatures") + 1].split(",") if s]
    else:
        sigs = recent(pid, w["min_query_slot"], n)
    new = [s for s in sigs if not os.path.exists(os.path.join(d, s["signature"] + ".replay.json.gz"))]
    print(f"{len(sigs)} transactions of {pid} in the window [{w['min_query_slot']}, {w['max_indexed_slot']}]; "
          f"{len(new)} not cached yet: {25000 * len(new):,} credits")
    if len(new) > 50 and "--yes" not in opts:
        sys.exit(f"{len(new)} transactions to fetch ({25000 * len(new):,} credits): pass --yes to confirm")
    for i, s in enumerate(sigs):
        sig = s["signature"]
        rp, tp = os.path.join(d, sig + ".replay.json.gz"), os.path.join(d, sig + ".tx.json")
        if not os.path.exists(tp):
            t = rpc("getTransaction", [sig, {"encoding": "base64", "maxSupportedTransactionVersion": 1,
                                             "commitment": "confirmed"}])
            if t is None:
                print(f"  {sig[:16]}…: not found by the RPC, skipped")
                continue
            m = t["meta"]
            json.dump({"signature": sig, "slot": t["slot"], "blockTime": t.get("blockTime"),
                       "transaction": t["transaction"][0], "err": m["err"], "fee": m["fee"],
                       "loaded": m.get("loadedAddresses") or {"writable": [], "readonly": []},
                       "innerInstructions": m.get("innerInstructions"), "logMessages": m.get("logMessages"),
                       "computeUnitsConsumed": m.get("computeUnitsConsumed"), **balances(m)}, open(tp, "w"))
        if not os.path.exists(rp):
            r = api(f"/tx/{sig}?program_details=true")
            if not r.get("success"):
                print(f"  {sig[:16]}…: {r.get('errors')}")
                continue
            with gzip.open(rp, "wt") as f:
                json.dump(r["data"], f)
            print(f"  [{i + 1}/{len(sigs)}] {sig[:16]}… slot {r['data']['slot']}", flush=True)


def balances(meta):
    """What the RPC records of a transaction's effect, to check Circular's snapshot against."""
    return {k: meta.get(k) or [] for k in ("preBalances", "postBalances", "preTokenBalances", "postTokenBalances")}


B58 = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"


def b58enc(b):
    n, out = int.from_bytes(b, "big"), ""
    while n:
        n, r = divmod(n, 58)
        out = B58[r] + out
    return "1" * (len(b) - len(b.lstrip(b"\0"))) + out


def shortvec(b, i):
    n = s = 0
    while True:
        x = b[i]
        i += 1
        n |= (x & 0x7F) << s
        s += 7
        if not x & 0x80:
            return n, i


def wire(tx):
    """Signatures, signed message, static keys and required signer count of a wire transaction."""
    raw = base64.b64decode(tx)
    if raw[0] == 0x81:  # version 1 (SIMD-0385): the message, whose keys follow a 41-byte header, then the signatures
        nreq, nk = raw[1], raw[41]
        end = len(raw) - 64 * nreq
        return [raw[end + 64 * k:end + 64 * k + 64] for k in range(nreq)], raw[:end], [raw[42 + 32 * k:74 + 32 * k] for k in range(nk)], nreq
    n, i = shortvec(raw, 0)
    sigs, msg = [raw[i + 64 * k:i + 64 * k + 64] for k in range(n)], raw[i + 64 * n:]
    j = 1 if msg[0] & 0x80 else 0
    nreq = msg[j]
    nk, j = shortvec(msg, j + 3)
    return sigs, msg, [msg[j + 32 * k:j + 32 * k + 32] for k in range(nk)], nreq


def verify(d, *opts):
    from cryptography.exceptions import InvalidSignature
    from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import capture
    elf = opts[opts.index("--elf") + 1] if "--elf" in opts else None
    pid = opts[opts.index("--program") + 1] if "--program" in opts else None
    want = capture.elf_hash(open(elf, "rb").read()) if elf else None
    sigs_ = sorted(f[:-len(".replay.json.gz")] for f in os.listdir(d) if f.endswith(".replay.json.gz"))
    ok = {k: 0 for k in ("signatures", "balances", "token balances", "slot and clock", "bytecode")}
    bad = []
    for sig in sigs_:
        tp = os.path.join(d, sig + ".tx.json")
        if not os.path.exists(tp):
            bad.append((sig, "no transaction from the RPC"))
            continue
        t = json.load(open(tp))
        if "preBalances" not in t:  # fetched before the balances were stored: ask the RPC again
            for i in range(5):  # a load-balanced public endpoint sometimes answers null
                r = rpc("getTransaction", [sig, {"encoding": "base64", "maxSupportedTransactionVersion": 1,
                                                 "commitment": "confirmed"}])
                if r:
                    break
                time.sleep(2 + 3 * i)
            if not r:
                bad.append((sig, "the RPC does not return the transaction"))
                continue
            t.update(balances(r["meta"]))
            json.dump(t, open(tp, "w"))
        snap = json.load(gzip.open(os.path.join(d, sig + ".replay.json.gz")))
        # the transaction is the one its signers signed
        sigs, msg, keys, nreq = wire(t["transaction"])
        try:
            if b58enc(sigs[0]) != sig or len(sigs) != nreq or snap.get("signature") != sig:
                raise InvalidSignature
            for k in range(nreq):
                Ed25519PublicKey.from_public_bytes(keys[k]).verify(sigs[k], msg)
            ok["signatures"] += 1
        except InvalidSignature:
            bad.append((sig, "a signature does not verify over the transaction"))
        # Circular's state agrees with the RPC's record of the transaction's effect
        loaded = t.get("loaded") or {}
        allk = [b58enc(k) for k in keys] + loaded.get("writable", []) + loaded.get("readonly", [])
        lam = lambda side, k: (snap[side].get(k) or {}).get("lamports", 0)
        miss = [f"{k} {side}: {lam(side, k)} vs {t[rk][i]}" for side, rk in (("pre", "preBalances"), ("post", "postBalances"))
                for i, k in enumerate(allk) if i < len(t[rk]) and lam(side, k) != t[rk][i]]
        if len(t["preBalances"]) != len(allk):
            miss.append(f"{len(allk)} keys, {len(t['preBalances'])} balances")
        if miss:
            bad.append((sig, "lamports: " + "; ".join(miss[:3])))
        else:
            ok["balances"] += 1
        tmiss = []
        for side, rk in (("pre", "preTokenBalances"), ("post", "postTokenBalances")):
            for tb in t[rk]:
                k = allk[tb["accountIndex"]]
                data = base64.b64decode((snap[side].get(k) or {}).get("data", ""))
                got = (b58enc(data[:32]), b58enc(data[32:64]), int.from_bytes(data[64:72], "little")) if len(data) >= 72 else None
                exp = (tb["mint"], tb.get("owner"), int(tb["uiTokenAmount"]["amount"]))
                if not got or got[0] != exp[0] or got[2] != exp[2] or (exp[1] and got[1] != exp[1]):
                    tmiss.append(f"{k} {side}: {got} vs {exp}")
        if tmiss:
            bad.append((sig, "token balances: " + "; ".join(tmiss[:3])))
        else:
            ok["token balances"] += 1
        # the slot, and the clock: since Alpenglow, the parent block's time (phase-1 report, rule 23)
        if "parentBlockTime" not in t:
            b = rpc("getBlock", [t["slot"], {"encoding": "json", "transactionDetails": "none", "rewards": False,
                                             "maxSupportedTransactionVersion": 1, "commitment": "confirmed"}])
            t["parentSlot"], t["parentBlockTime"] = b["parentSlot"], rpc("getBlockTime", [b["parentSlot"]])
            json.dump(t, open(tp, "w"))
        if snap["slot"] == t["slot"] and snap["execution"]["unix_timestamp"] == t["parentBlockTime"]:
            ok["slot and clock"] += 1
        else:
            bad.append((sig, f"slot {snap['slot']} vs {t['slot']}, clock {snap['execution']['unix_timestamp']} vs "
                             f"the parent block's time {t['parentBlockTime']}"))
        # the program ran as deployed: its bytecode in the snapshot is the deployed ELF
        if want:
            pd = base64.b64decode(((snap.get("programs_pre") or {}).get(pid) or {}).get("state", {}).get("data", ""))
            if len(pd) > 45 and capture.elf_hash(pd[45:]) == want:
                ok["bytecode"] += 1
            else:
                dep = int.from_bytes(pd[4:12], "little") if len(pd) >= 12 else None
                bad.append((sig, f"program bytecode is not the deployed ELF (deployed at slot {dep})"))
    n = len(sigs_)
    print(f"{n} snapshots: " + ", ".join(f"{k} {v}/{n}" for k, v in ok.items() if k != "bytecode" or want))
    for sig, why in bad:
        print(f"  {sig[:16]}…: {why}")
    if bad:
        sys.exit(1)


def programs(d):
    """Mainnet ELFs: loader-v2 programs hold their ELF in the program account; upgradeable ones in
    their programdata (after a 45-byte header)."""
    os.makedirs(d, exist_ok=True)
    for pid in ("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA", "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb",
                "MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr", "Stake11111111111111111111111111111111111111"):
        acc = rpc("getAccountInfo", [pid, {"encoding": "base64"}])["value"]
        raw = base64.b64decode(acc["data"][0])
        if acc["owner"] == "BPFLoaderUpgradeab1e11111111111111111111111":
            sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
            import capture
            capture.elf(pid, os.path.join(d, pid + ".so"))
        else:
            open(os.path.join(d, pid + ".so"), "wb").write(raw)
            print(f"{pid}: {len(raw)} bytes (loader v2)")


if __name__ == "__main__":
    a = sys.argv[1:]
    if not a:
        sys.exit(__doc__)
    {"status": lambda: status(), "fetch": lambda: fetch(*a[1:]), "verify": lambda: verify(*a[1:]),
     "programs": lambda: programs(*a[1:])}[a[0]]()
