#!/usr/bin/env python3
"""s2l-gen — lean-svm skeleton of an Anchor program, from the model `s2l-model` extracts.

Usage: s2l_gen.py <model.json> <Module> [--program-id <base58>] [--out ports/Gen] [--no-idl]
                 [--event-cpi on|off] [--missing-optionals on|off]

Writes, under <out>/<Module>/:
  Types.lean      constants (program id, discriminators, errors), Borsh layouts of the program's
                  types as cell records (load / size / store / detach), per-instruction contexts
  Validate.lean   per instruction: arguments, then `try_accounts` in the order the Anchor
                  version's codegen checks it, then `exit` (re-serialization of `mut` accounts)
  Holes.lean      constraints the generator cannot translate (`constraint = <Rust expr>` it does
                  not understand): one function each, to write by hand (template if absent, or
                  while every body is still the template's)
  Handlers.lean   the instruction handlers (template with failing bodies if absent; never overwritten)
  Program.lean    entrypoint: dispatch → validate → handler → exit
  Skeleton.lean   the same entrypoint with every handler replaced by a sentinel failure
                  (`Custom(999999)`): what the skeleton differential runs
  Report.json     every check emitted (id, instruction, account, constraint, error) and every hole

A check is emitted as a call of the Sol2Lean library chosen by the Anchor version profile.
`--event-cpi` and `--missing-optionals` answer for anchor-lang's features `event-cpi` and
`allow-missing-optionals` when the model cannot tell (`"event_cpi": null`).
Each check gets an id; `--drop <id>` emits the skeleton without it (check-removal mutants).
"""
import contextlib, hashlib, json, os, re, sys

B58 = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"
SENTINEL = 999999


def b58dec(s):
    n = 0
    for c in s:
        n = n * 58 + B58.index(c)
    b = n.to_bytes((n.bit_length() + 7) // 8, "big") if n else b""
    return b"\0" * (len(s) - len(s.lstrip("1"))) + b


def u64le(b):
    return int.from_bytes(b, "little")


def key_words(pk):
    b = b58dec(pk)
    assert len(b) == 32, pk
    return [u64le(b[i:i + 8]) for i in (0, 8, 16, 24)]


def on_curve(b):
    """Whether 32 bytes are the encoding of a point of ed25519: x² = (y² - 1) / (d·y² + 1) has a root."""
    p = 2**255 - 19
    y2 = pow(u64le(b) % 2**255, 2, p)
    u, v = y2 - 1, (-121665 * pow(121666, -1, p) * y2 + 1) % p
    return pow(u * v, (p - 1) // 2, p) in (0, 1)


def find_pda(seeds, program):
    """`Pubkey::find_program_address`: the address and the bump."""
    for bump in range(255, -1, -1):
        b = hashlib.sha256(b"".join(seeds) + bytes([bump]) + program + b"ProgramDerivedAddress").digest()
        if not on_curve(b):
            return b, bump


def words(b):
    """`b` cut into little-endian words, one load or store each: (offset, bits, value)."""
    out, p = [], 0
    for w in (8, 4, 2, 1):
        while p + w <= len(b):
            out.append((p, 8 * w, int.from_bytes(b[p:p + w], "little")))
            p += w
    return out


def bytes_at(p, b):
    """The Lean test that the bytes `b` are at `p`."""
    return " && ".join(f"(← loadU{bits} {p} {o}) == {v:#x}" for o, bits, v in words(b)) or "true"


def camel(s):
    return "".join(p[:1].upper() + p[1:] for p in s.split("_"))


def log_name(s):
    """The instruction's name in Anchor's log: the camel case of the crate `heck` (`createATA` →
    `CreateAta`)."""
    words = []
    for w in s.split("_"):
        start, case = 0, ""  # the case of the word's last letter so far
        for i, c in enumerate(w[:-1]):
            now = "l" if c.islower() else "u" if c.isupper() else case
            if now == "l" and w[i + 1].isupper():
                words.append(w[start:i + 1])
                start, case = i + 1, ""
            elif case == "u" and c.isupper() and w[i + 1].islower():
                words.append(w[start:i])
                start, case = i, ""
            else:
                case = now
        words.append(w[start:])
    return "".join(x[:1].upper() + x[1:].lower() for x in words)


def hx(v):
    return f"0x{v:016x}"


KNOWN_PROGRAMS = {
    "System": "11111111111111111111111111111111",
    "Token": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA",
    "Token2022": "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb",
    "AssociatedToken": "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL",
    "Metadata": "metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s",
    "Memo": "MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr",
}

# the wrapped-SOL mints of the token programs (`native_mint::ID`)
NATIVE_MINT = "So11111111111111111111111111111111111111112"
NATIVE_MINT_2022 = "9pan9bMn5HatX4EJdBwg9VgCa7Uz5HL8N1m5D3NdXejP"

# `…::<module>::ID` of the sysvars and native programs (`solana_program::sysvar::instructions::ID`,
# `solana_sdk_ids::ed25519_program::ID`, …): the module name before `ID`
KNOWN_IDS = {
    "instructions": "Sysvar1nstructions1111111111111111111111111",
    "clock": "SysvarC1ock11111111111111111111111111111111",
    "rent": "SysvarRent111111111111111111111111111111111",
    "slot_hashes": "SysvarS1otHashes111111111111111111111111111",
    "stake_history": "SysvarStakeHistory1111111111111111111111111",
    "epoch_schedule": "SysvarEpochSchedu1e111111111111111111111111",
    "last_restart_slot": "SysvarLastRestartS1ot1111111111111111111111",
    "recent_blockhashes": "SysvarRecentB1ockHashes11111111111111111111",
    "ed25519_program": "Ed25519SigVerify111111111111111111111111111",
    "secp256k1_program": "KeccakSecp256k11111111111111111111111111111",
    "secp256r1_program": "Secp256r1SigVerify1111111111111111111111111",
    "compute_budget": "ComputeBudget111111111111111111111111111111",
    "bpf_loader_upgradeable": "BPFLoaderUpgradeab1e11111111111111111111111",
    "memo": KNOWN_PROGRAMS["Memo"],
    "spl_memo": KNOWN_PROGRAMS["Memo"],
    "metadata": KNOWN_PROGRAMS["Metadata"],
    "mpl_token_metadata": KNOWN_PROGRAMS["Metadata"],
    "spl_associated_token_account": KNOWN_PROGRAMS["AssociatedToken"],
    "address_lookup_table": "AddressLookupTab1e1111111111111111111111111",
    "solana_address_lookup_table": "AddressLookupTab1e1111111111111111111111111",
    "stake": "Stake11111111111111111111111111111111111111",
    "vote": "Vote111111111111111111111111111111111111111",
    "solana_instructions_sysvar": "Sysvar1nstructions1111111111111111111111111",
}
# anchor-spl's functions that give the address of an associated token account, with their number of arguments
ATA_FNS = {"get_associated_token_address": 2, "get_associated_token_address_with_program_id": 3}
# …when a longer path starts with one of these crates, or with a module of theirs that a glob brings
KNOWN_CRATES = re.compile(r"(anchor_(lang|spl)|solana_\w+|spl_\w+|mpl_token_metadata|sysvar|token|token_2022|token_interface|associated_token|metadata|address_lookup_table)$")

# --- Anchor version profiles -----------------------------------------------------------------

PROFILES = {
    # Anchor 0.14: ProgramAccount/AccountInfo/Sysvar, `#[error]` at 300, no declared-id check,
    # no `Instruction:` log, `&accounts[0]` (panic) for init/zero fields, IDL instructions.
    "0.14": dict(err="AErr014", lib="A014", next="A014.next w", next_raw="nextAccPanic w",
                 declared_id=False, ix_log=False, short_ix="instructionMissing", dup_check=False,
                 idl="A014.idlDispatch input progId ix.ptr ix.len", event_tag=None,
                 mut="A014.chkMut", signer="A014.chkSigner", has_one="A014.chkHasOne",
                 zero="0.14", init_fn=None, close_fn="anchorClose"),
    # Anchor 0.30–0.32: no duplicate-mutable check; the IDL instructions are compiled in unless the
    # `no-idl` feature (`--no-idl`: `IdlInstructionStub`), generated from gen/anchor-idl/v030;
    # `zero` panics under 8 bytes (`&data[..8]`), `close` panics on a lamport overflow; `init`
    # funds with create_account, or transfer + allocate + assign. Version quirks: `quirks_of`.
    "0.32": dict(err="AErr", lib="", next="nextAcc w", next_raw="nextAcc w",
                 declared_id=True, ix_log=True, short_ix="instructionFallbackNotFound", dup_check=False,
                 idl="generated", event_tag="SolanaM.fail (aerr AErr.eventInstructionStub)",
                 mut="chkMut", signer="chkSignerConstraint", has_one="chkHasOne",
                 zero="panic", init_fn="anchorInitAccount", close_fn="anchorClosePanic",
                 realloc_fn="anchorReallocPanic"),
    # Anchor 1.x, as 1.2.2 generates it: duplicate-mutable check, no IDL instructions; `zero`
    # refuses under 8 bytes and the key of an earlier `zero` / `init` field; `init` tops up a
    # pre-funded account with `CreateAccountAllowPrefund`. Earlier 1.x versions: `quirks_of`.
    "1.2": dict(err="AErr", lib="", next="nextAcc w", next_raw="nextAcc w",
                declared_id=True, ix_log=True, short_ix="instructionFallbackNotFound", dup_check=True,
                idl=None, event_tag="SolanaM.fail (aerr AErr.eventInstructionStub)",
                mut="chkMut", signer="chkSignerConstraint", has_one="chkHasOne",
                zero="1.x", zero_unique=True, init_fn="anchorInitAccountV1", close_fn="anchorClose",
                realloc_fn="anchorRealloc"),
}
# Anchor 0.27–0.29: anchor-syn 0.30.1's codegen for every construct the generator emits (same
# error numbering, IDL instructions and `IdlAccount`, constraint order, `init`, `zero`, `close`,
# events), except the entry: `data.len() < 8` returns `InstructionMissing` before the dispatch
# (0.31 dropped that check). docs/phase2/REPORT.md, "Anchor 0.29 and 0.2x profiles".
PROFILES["0.29"] = dict(PROFILES["0.32"], short_ix="instructionMissing")


def profile_of(anchor):
    """The codegen profile of an Anchor version. Only versions whose codegen was compared with the
    generated code have one. 0.15–0.26 do not: their IDL instructions are another set
    (`IdlAccount { authority, data: Vec<u8> }`, 5 variants) and they still dispatch `#[state]`;
    0.15–0.21 have no declared-id check, and 0.15–0.18 number errors like 0.14."""
    if anchor.startswith("0.14."):
        return "0.14"
    if anchor.startswith(("0.27.", "0.28.", "0.29.")):
        return "0.29"
    if anchor.startswith(("0.30.", "0.31.", "0.32.")):
        return "0.32"
    if anchor.startswith(("1.0.", "1.1.")) or anchor in ("1.2.0", "1.2.1", "1.2.2"):
        return "1.2"
    raise SystemExit(f"Anchor {anchor}: no codegen profile (supported: 0.14, 0.27–0.29, 0.30–0.32, 1.0–1.2.2)")


def version_key(v):
    return tuple(int(x) if x.isdigit() else 0 for x in v.split("-")[0].split("."))


def tuples(model):
    """The model with a struct in place of each tuple type, of the same encoding: `(u64, bool)` is
    `Tuple_u64_bool`, with the fields `0` and `1`."""
    made, names = {}, {t["name"] for t in model["types"]}

    def struct(m):
        depth, at, parts = 0, 0, []
        for i, x in enumerate(m.group(1) + ","):
            depth += (x in "<[") - (x in ">]")
            if x == "," and not depth:
                parts.append(m.group(1)[at:i].strip())
                at = i + 1
        if len(parts) == 1:  # `(T)`
            return parts[0]
        parts = [x for x in parts if x]
        if (key := tuple(re.sub(r"\s", "", x) for x in parts)) not in made:
            name = "_".join(["Tuple", *re.findall(r"\w+", " ".join(parts))])
            while name in names:
                name += "_"
            names.add(name)
            made[key] = {"name": name, "attr": None, "init_space": True, "variants": None, "fields": [{"name": str(i), "ty": x} for i, x in enumerate(parts)]}
        return made[key]["name"]

    def named(ty):
        while (new := re.sub(r"\(\s*([^()\s][^()]*)\)", struct, ty)) != ty:
            ty = new
        return ty
    for f in type_fields(model):
        if f.get("lens") and "(" in f["ty"]:  # they count the arrays of the whole type
            raise Unsupported(f"type {f['ty']} (array length)")
    m = retype(model, named)
    m["types"] += made.values()
    return m


def anchor_of(model):
    """The Anchor version whose codegen the program has: its `Cargo.lock`'s. Without a lock, cargo
    resolves the `Cargo.toml` requirement (a caret one) to the newest release: for 1.x, the newest
    one the profiles were compared with."""
    if model.get("anchor_lock"):
        return model["anchor_lock"]
    if model["anchor"].startswith("1.") and version_key(model["anchor"]) <= (1, 2, 2):
        return "1.2.2"
    return model["anchor"]


def quirks_of(anchor):
    """Differences between the versions a profile covers, as overrides of its flags."""
    q = {}
    if anchor.startswith("0.27."):
        # no `EVENT_IX_TAG` arm in the dispatch (event CPI came in 0.28): the fallback answers
        q["event_tag"] = None
    if anchor.startswith(("0.27.", "0.28.")):
        # `associated_token::token_program` (not in 0.27) derives the address with the classic Token program
        # id (`get_associated_token_address`), whatever the token program (fixed in 0.29)
        q["ata_classic_derivation"] = True
    if anchor.startswith("0.27."):
        # `init_if_needed` of a token account or a mint does not compare its owner with the token program
        q["init_token_program"] = False
    if anchor.startswith("0.30."):
        # the entry still returns `InstructionMissing` under 8 bytes (dropped in 0.31)
        q["short_ix"] = "instructionMissing"
    if anchor.startswith(("0.31.", "0.32.")):
        # `zero` also refuses the key of an earlier `zero` / `init` field (`ConstraintZero`)
        q["zero_unique"] = True
    if not anchor.startswith("1."):
        # `#[event_cpi]` checks its authority with `seeds = [b"__event_authority"], bump`, not yet
        # with `address = crate::EVENT_AUTHORITY_AND_BUMP.0`, which the model says (1.0)
        q["event_seeds"] = True
    if anchor.startswith("1."):
        v = version_key(anchor)
        # `token::…` name the account and show the keys (read in 1.2.2, not in 1.1.2)
        q["token_named"] = v >= (1, 2, 0)
        if v < (1, 2, 2):
            # `init` of a pre-funded account: `Transfer` + `Allocate` + `Assign`, as 0.32
            # (`CreateAccountAllowPrefund` came in 1.2.2); the token and mint `init` likewise
            q["init_fn"] = "anchorInitAccount"
            q["realloc_fn"] = "anchorReallocV12"  # no `payer == acc` check (1.2.2)
        if v < (1, 2, 0):
            # `zero` panics under 8 bytes (`&data[..8]`); `realloc` credits the payer with
            # `checked_add(..).unwrap()` (both as 0.32)
            q["zero"] = "panic"
            q["realloc_fn"] = "anchorReallocPanic"
        if v < (1, 1, 0):
            # `common::close` adds the lamports with `checked_add(..).unwrap()` (a panic)
            q["close_fn"] = "anchorClosePanic"
        if v < (1, 0, 2):
            # `Program::try_from` skips the key check when `T::id()` is `Pubkey::default()` (meant
            # for `Program<()>`), which is also the System program's id: `Program<System>` accepts
            # any executable account (fixed in 1.0.2)
            q["program_default_id_unchecked"] = True
    return q


# The Token-2022 crate each anchor-spl asks for, for a program without a lock
TOKEN_2022 = {"0.27": "spl-token-2022 0.5.0", "0.28": "spl-token-2022 0.6.1", "0.29": "spl-token-2022 0.9.0", "0.30": "spl-token-2022 3.0.5",
              "0.31": "spl-token-2022 6.0.0", "0.32": "spl-token-2022 8.0.1", "1": "spl-token-2022-interface 2.1.0"}


def token_2022_of(model, sizes=True):
    """The version of Token-2022's crate, as `tokAccountSpace` takes it. `sizes`: for the size of a new token account."""
    anchor = anchor_of(model)
    of = model.get("token_2022") or TOKEN_2022["1" if anchor.startswith("1.") else ".".join(anchor.split(".")[:2])]
    m = re.fullmatch(r"spl-token-2022(-interface)? (\d+)\.(\d+)\.\d+", of)
    v = m and 100 * int(m[2]) + int(m[3])
    if not m or sizes and not (100 <= v < 500 if m[1] else 5 <= v < 1000):  # the versions whose rules were read
        raise Unsupported(f"init of a token account with {of}")
    return v + (1000 if m[1] else 0)


# The fields of spl-token's `Account` and `Mint` a constraint may read: byte offset in the account's data and
# kind (`copt`: a `COption<Pubkey>`)
SPL_FIELDS = {
    "TokenAccount": {"mint": (0, "key"), "owner": (32, "key"), "amount": (64, "u64"), "delegate": (72, "copt"), "delegated_amount": (121, "u64"),
                     "close_authority": (129, "copt")},
    "Mint": {"mint_authority": (0, "copt"), "supply": (36, "u64"), "decimals": (44, "u8"), "is_initialized": (45, "bool"), "freeze_authority": (46, "copt")},
}
# The sysvars an account can hold (`Sysvar<Clock>`): their module in `KNOWN_IDS`, bincode size, `bool`s and fields
SYSVARS = {
    "Clock": ("clock", 40, [], {"slot": (0, "u64"), "epoch_start_timestamp": (8, "i64"), "epoch": (16, "u64"), "leader_schedule_epoch": (24, "u64"),
                                "unix_timestamp": (32, "i64")}),
    "EpochSchedule": ("epoch_schedule", 33, [16], {"slots_per_epoch": (0, "u64"), "leader_schedule_slot_offset": (8, "u64"), "warmup": (16, "bool"),
                                                   "first_normal_epoch": (17, "u64"), "first_normal_slot": (25, "u64")}),
    "LastRestartSlot": ("last_restart_slot", 8, [], {"last_restart_slot": (0, "u64")}),
}
# The methods of an option that are a `match`: how many arguments; from them, and from the functions among them, the
# name and the value for `Some`, and the value for `None`
# the methods that Rust gives to `[u8]`, `Vec<u8>` and `str`: found before those of a trait
SLICE_FNS = {*"""align_to array_chunks array_windows as_array as_ascii as_bytes as_chunks as_ptr as_ptr_range as_slice as_str
    append binary_search binary_search_by binary_search_by_key bytes capacity char_indices chars chunk_by chunks chunks_exact clone concat connect
    contains copy_from_slice copy_within dedup drain each_ref ends_with eq eq_ignore_ascii_case escape_ascii escape_debug escape_default
    escape_unicode extend_from_slice fill fill_with find first first_chunk flatten get get_unchecked insert into_boxed_slice
    into_boxed_str into_bytes into_iter into_string is_ascii is_char_boundary is_empty is_sorted is_sorted_by is_sorted_by_key iter
    join last last_chunk len lines make_ascii_lowercase make_ascii_uppercase map match_indices matches parse partition_dedup
    partition_point pop push push_str rchunks rchunks_exact remove repeat replace replacen reserve resize resize_with retain
    reverse rfind rmatch_indices rmatches rotate_left rotate_right rsplit rsplit_once rsplit_terminator rsplitn select_nth_unstable
    sort sort_by sort_by_cached_key sort_by_key sort_floats sort_unstable sort_unstable_by sort_unstable_by_key splice split split_array split_ascii_whitespace
    split_at split_at_checked split_first split_first_chunk split_inclusive split_last split_last_chunk split_off split_off_first split_off_last
    split_once split_terminator split_whitespace splitn starts_with strip_prefix strip_suffix subslice_range swap swap_remove swap_with_slice to_ascii_lowercase
    to_ascii_uppercase to_lowercase to_uppercase to_vec trim trim_ascii trim_ascii_end trim_ascii_start trim_end trim_end_matches trim_matches
    trim_prefix trim_start trim_start_matches trim_suffix truncate utf8_chunks windows write_copy_of_slice""".split()}
OPTION_FNS = {
    "map": (1, lambda a, f: ((f[0][1][0], ("fn", ["Some"], [f[0][2]])), ("path", ["None"]))),
    "and_then": (1, lambda a, f: ((f[0][1][0], f[0][2]), ("path", ["None"]))),
    "is_some_and": (1, lambda a, f: ((f[0][1][0], f[0][2]), ("path", ["false"]))),
    "is_none_or": (1, lambda a, f: ((f[0][1][0], f[0][2]), ("path", ["true"]))),
    "map_or": (2, lambda a, f: ((f[1][1][0], f[1][2]), a[0])),  # `a[0]`, computed before
    "map_or_else": (2, lambda a, f: ((f[1][1][0], f[1][2]), f[0][2])),
    "unwrap_or_else": (1, lambda a, f: (("it", ("path", ["it"])), f[0][2])),
}
NUM_FNS = ("min", "max", *(f"{how}_{op}" for how in ("saturating", "checked") for op in ("add", "sub", "mul", "div", "rem")))
# The account types that dereference to `AccountInfo`
RAW_ACCOUNTS = ("UncheckedAccount", "AccountInfo", "Signer", "SystemAccount", "Program", "Interface")


# `#[event_cpi]`'s authority, a PDA of the program
EVENT_AUTHORITY = b"__event_authority"
EVENT_SEEDS = {"kind": "seeds", "list": [f'b"{EVENT_AUTHORITY.decode()}"'], "expr": None, "bump": None, "has_bump": True, "program": None}


# the constants of Solana's crates (`solana_program::hash::HASH_BYTES`): never one of the program's
SOLANA_CONSTS = {n: {"ty": ty, "expr": str(v)} for n, ty, v in (
    ("HASH_BYTES", "usize", 32), ("LAMPORTS_PER_SOL", "u64", 10**9), ("MAX_SEEDS", "usize", 16), ("MAX_SEED_LEN", "usize", 32),
    ("PUBKEY_BYTES", "usize", 32), ("SECP256K1_PUBLIC_KEY_LENGTH", "usize", 64), ("SECP256K1_SIGNATURE_LENGTH", "usize", 64))}


# `T::SPL_DISCRIMINATOR_SLICE` of `spl_transfer_hook_interface::instruction`: the start of the hash of a name
SPL_DISCRIMINATORS = {t: {"ty": "&[u8]", "expr": str([*hashlib.sha256(b"spl-transfer-hook-interface:" + name).digest()[:8]])} for t, name in (
    ("ExecuteInstruction", b"execute"), ("InitializeExtraAccountMetaListInstruction", b"initialize-extra-account-metas"),
    ("UpdateExtraAccountMetaListInstruction", b"update-extra-account-metas"))}


def is_event_authority(expr):
    return re.sub(r"\s|^crate\s*::", "", expr) == "EVENT_AUTHORITY_AND_BUMP.0"


class Unsupported(Exception):
    pass


# Anchor's IDL accounts structs, from anchor-syn 0.30.1 (the same in 0.27–0.32: since 0.27,
# `IdlAccount { authority, data_len }` and the 7 variants below)
IDL_MODEL = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "gen", "models", "_anchor-idl-030.json")
# `IdlInstruction` variants in order, the instruction of gen/anchor-idl/v030 for each, its log
IDL_VARIANTS = [("idl_create_account", "IdlCreateAccount"), ("idl_create_buffer", "IdlCreateBuffer"),
                ("idl_write", "IdlWrite"), ("idl_set_buffer", "IdlSetBuffer"), ("idl_set_authority", "IdlSetAuthority"),
                ("idl_close_account", "IdlCloseAccount"), ("idl_resize_account", "IdlResizeAccount")]


PATH_PREFIX = re.compile(r"(?:\b[A-Za-z_][A-Za-z0-9_]*\s*::\s*)+(?=[A-Za-z_])")


def type_fields(model):
    return [f for t in model["types"] for f in (t.get("fields") or []) + [x for _, fs in t.get("variants") or [] for x in fs]]


def retype(model, f, account=None):
    """A copy of the model where `f` rewrote every type: arguments, results, fields, account inners (`account`:
    for those that are not accounts structs)."""
    m = json.loads(json.dumps(model))
    args = [a for ix in m["instructions"] for a in ix["args"]] + [a for st in m["accounts"].values() for a in st.get("ix_args") or []]
    for x in args + type_fields(m):
        x["ty"] = f(x["ty"])
    for ix in m["instructions"]:
        if ix.get("returns"):
            ix["returns"] = f(ix["returns"])
    for x in [x for st in m["accounts"].values() for x in st["fields"] if x.get("inner")]:
        x["inner"] = (f if x["kind"] == "Composite" else account or f)(x["inner"])
    return m


def strip_paths(model):
    """Type names as the crate's types are keyed: `Structs::PriceDataPayload` (a module alias,
    `use crate::structs as Structs`), `crate::state::Vault` → the last segment. Types of one crate
    are unique by name. Only types are rewritten (arguments, record fields, account inners), never
    constraint or constant expressions."""
    types, ours = {t["name"] for t in model["types"]}, {"crate", "self", "super", *(model.get("modules") or [])}

    def strip(ty, own={*model["accounts"], *types}):
        for x in PATH_PREFIX.finditer(ty) if model.get("modules") is not None else ():
            path, name = re.sub(r"\s", "", x.group(0)), re.match(r"\w+", ty[x.end():]).group(0)
            if name in own and path.split("::")[0] not in ours:
                raise Unsupported(f"type {path}{name} of another crate has the name of one of this crate's")
        return PATH_PREFIX.sub("", ty)

    return retype(model, strip, lambda ty: strip(ty, types))  # `Account<anchor_spl::token::Mint>` next to accounts `Mint`


def merge_idl(model):
    """The program's model plus Anchor's IDL instructions (`idl_variant`: the `IdlInstruction` tag),
    their accounts structs, `IdlAccount` and `ERASED_AUTHORITY`."""
    with open(IDL_MODEL) as f:
        idl = json.load(f)
    m = dict(model)
    m["types"] = m["types"] + [t for t in idl["types"] if t not in m["types"]]
    names = [t["name"] for t in m["types"]]
    clash = (set(idl["accounts"]) & set(m["accounts"]) | {n for n in names if names.count(n) > 1}
             | {n for n, c in idl["consts"].items() if (m.get("consts") or {}).get(n, c) != c})
    if clash:
        raise Unsupported(f"names of Anchor's IDL instructions the program uses too: {sorted(clash)}")
    m["accounts"] = {**m["accounts"], **idl["accounts"]}
    m["consts"] = {**idl["consts"], **(m.get("consts") or {})}
    by = {i["name"]: i for i in idl["instructions"]}
    m["instructions"] = m["instructions"] + [dict(by[n], idl_variant=v) for v, (n, _) in enumerate(IDL_VARIANTS)]
    return m


# --- Rust types ------------------------------------------------------------------------------

PRIM = {"u8": 1, "i8": 1, "bool": 1, "u16": 2, "i16": 2, "u32": 4, "i32": 4, "u64": 8, "i64": 8,
        "u128": 16, "i128": 16, "f32": 4, "f64": 8}


# Borsh reads and writes no NaN: the bits without the sign, and those of the infinity
NAN = {"f32": (0x7fffffff, 0x7f800000), "f64": (0x7fffffffffffffff, 0x7ff0000000000000)}


def not_nan(ty, x):
    return f"{x} &&& {NAN[ty][0]:#x} <= {NAN[ty][1]:#x}"


def parse_ty(s):
    toks = re.findall(r"[A-Za-z_][A-Za-z0-9_]*|\d+|[<>\[\];,&']", s)
    pos = [0]

    def peek():
        return toks[pos[0]] if pos[0] < len(toks) else None

    def take(x=None):
        t = peek()
        if t is None or x is not None and t != x:
            raise Unsupported(f"type {s}")
        pos[0] += 1
        return t

    def ty():
        t = take()
        if t == "[":
            inner = ty()
            take(";")
            n = take()
            if not n.isdigit():
                raise Unsupported(f"type {s} (array length)")
            n = int(n)
            take("]")
            return ("arr", inner, n)
        # path: keep the last segment
        while peek() == ":":
            take()
        if t in PRIM:
            return ("prim", t)
        if t in ("Pubkey", "Address"):
            return ("pubkey",)
        if t == "String":
            return ("string",)
        if t in ("Vec", "Option", "Box"):
            take("<")
            inner = ty()
            take(">")
            return {"Vec": ("vec", inner), "Option": ("opt", inner), "Box": inner}[t]
        return ("named", t)

    r = ty()
    # `()`, or a type with generic arguments: never the first name alone
    if peek() is not None or "(" in s:
        raise Unsupported(f"type {s}")
    return r


def kinds(d):
    """The fields of a struct, or of each variant of an enum."""
    return [d["fields"]] if d["variants"] is None else [fs for _, fs in d["variants"]]


class Types:
    """Borsh layouts of the program's types and their decoded cell records.

    Cells (8 bytes each) of a decoded value:
      integer / bool / unit enum: 1 (value; u128: 2)   Pubkey, [u8; N]: 1 (pointer)
      Vec<T>, String: 3 (pointer to the first element, count, byte length)
      Option<T>: 1 (tag) + cells of T                  named struct: its fields, inline
      enum: 1 (tag); when its variants hold values, 3 (tag, ptr to them as encoded, their bytes)
    """

    # anchor-lang's own account types the generator knows how to check (`bpf_upgradeable_state.rs`)
    BUILTIN = {"ProgramData": {"name": "ProgramData", "attr": "builtin", "init_space": False, "variants": None,
                               "fields": [{"name": "slot", "ty": "u64"},
                                          {"name": "upgrade_authority_address", "ty": "Option < Pubkey >"}]}}

    def __init__(self, model):
        self.defs = {**self.BUILTIN, **(model.get("enums") or {}), **{t["name"]: t for t in model["types"]}}
        self.ambiguous = model.get("ambiguous") or {}
        self.own_space = None  # the `INIT_SPACE` that a type gives itself: `Gen` computes it

    def named(self, n):
        if n not in self.defs:
            raise Unsupported(f"type {n}: {self.ambiguous[n]}" if n in self.ambiguous else f"type {n} not in the crate")
        return self.defs[n]

    def data(self, t):
        """An enum whose variants hold values."""
        return t[0] == "named" and any(fs for _, fs in self.named(t[1])["variants"] or [])

    def fixed(self, t):
        k = t[0]
        if k == "prim":
            return PRIM[t[1]]
        if k == "pubkey":
            return 32
        if k == "arr":
            f = self.fixed(t[1])
            return None if f is None else f * t[2]
        if k in ("vec", "string", "opt"):
            return None
        d = self.named(t[1])
        if d["variants"] is not None:
            if all(not f for _, f in d["variants"]):
                return 1
            return None
        sizes = [self.fixed(parse_ty(f["ty"])) for f in d["fields"]]
        return None if None in sizes else sum(sizes)

    def validates(self, t):
        """Decoding can fail beyond running out of bytes (bool, tags, UTF-8, NaN)."""
        k = t[0]
        if k == "prim":
            return t[1] == "bool" or t[1] in NAN
        if k in ("pubkey",):
            return False
        if k in ("string", "opt"):
            return True
        if k in ("vec", "arr"):
            return self.validates(t[1])
        d = self.named(t[1])
        if d["variants"] is not None:
            return True
        return any(self.validates(parse_ty(f["ty"])) for f in d["fields"])

    def empty(self, t):
        """No byte in memory (Rust's `size_of`): Borsh reads no vector of it."""
        if t[0] == "arr":
            return t[2] == 0 or self.empty(t[1])
        if t[0] != "named":
            return False
        d = self.named(t[1])
        return len(kinds(d)) < 2 and all(self.empty(parse_ty(f["ty"])) for fs in kinds(d) for f in fs)

    def floats(self, t):
        if t[0] == "prim":
            return t[1] in NAN
        inner = [parse_ty(f["ty"]) for fs in kinds(self.named(t[1])) for f in fs] if t[0] == "named" else [x for x in t[1:] if isinstance(x, tuple)]
        return any(self.floats(x) for x in inner)

    def cells(self, t):
        k = t[0]
        if k == "prim":
            return 2 if PRIM[t[1]] == 16 else 1
        if k in ("pubkey", "arr"):
            return 1
        if k in ("vec", "string"):
            return 3
        if k == "opt":
            return 1 + self.cells(t[1])
        d = self.named(t[1])
        if d["variants"] is not None:
            return 3 if self.data(t) else 1
        return sum(self.cells(parse_ty(f["ty"])) for f in d["fields"])

    def field_space(self, f):
        return self.init_space(parse_ty(f["ty"]), f.get("max_len"), iter(f.get("lens") or []))

    def init_space(self, t, max_len=None, lens=iter(())):
        """Anchor's `#[derive(InitSpace)]` size of a type (`#[max_len]` for Vec / String; `lens`: see
        `array_lengths`, the innermost array first)."""
        ml = list(max_len or [])
        k = t[0]
        if k in ("string", "vec") and not ml:
            raise Unsupported("INIT_SPACE of a field whose #[max_len] is missing or not a known constant")
        if k == "prim":
            return PRIM[t[1]]
        if k == "pubkey":
            return 32
        if k == "string":
            return 4 + ml[0]
        if k == "vec":
            return 4 + ml[0] * self.init_space(t[1], ml[1:], lens)
        if k == "opt":
            return 1 + self.init_space(t[1], ml, lens)
        if k == "arr":
            size = self.init_space(t[1], ml, lens)
            at0, at1 = next(lens, (0, t[2]))
            return at0 + (at1 - at0) * size
        d = self.named(t[1])
        if not d.get("init_space"):
            return self.own_space(t[1])
        if d["variants"] is not None:
            return 1 + max([sum(self.field_space(f) for f in fs) for _, fs in d["variants"]] or [0])
        return sum(self.field_space(f) for f in d["fields"])

    def layout(self, name):
        """[(field, type, cell offset in bytes)] of a named struct."""
        out, off = [], 0
        for f in self.named(name)["fields"]:
            t = parse_ty(f["ty"])
            out.append((f["name"], t, off))
            off += 8 * self.cells(t)
        return out, off


# --- Rust expression subset ------------------------------------------------------------------

def tokenize(s):
    return re.findall(r'b"(?:[^"\\]|\\.)*"|"(?:[^"\\]|\\.)*"|::|==|!=|<=|>=|=>|&&|\|\||[A-Za-z_][A-Za-z0-9_]*|\d\w*|\S', s)


def int_literal(t):
    """A Rust integer literal (`1_000`, `0xffu8`, `0b11`): (value, suffix or `None`)."""
    m = re.fullmatch(r"(?:0x([0-9a-fA-F]+)|0o([0-7]+)|0b([01]+)|(\d+))([iu](?:8|16|32|64|128|size))?", t.replace("_", ""))
    if not m:  # `1e3`, `1f64`, …
        raise Unsupported(f"literal {t}")
    v, base = next((x, b) for x, b in zip(m.groups(), (16, 8, 2, 10)) if x)
    return int(v, base), m.group(5)


def byte_string(t):
    """The bytes of a Rust `b"…"`: `\\0` is one byte whatever follows (Python reads octal digits)."""
    def one(m):
        e = m.group(1)
        if e[0] != "x" and e not in BYTE_ESCAPES:
            raise Unsupported(f"byte string {t}")
        return chr(int(e[1:], 16)) if e[0] == "x" else BYTE_ESCAPES[e]
    return re.sub(r"\\(x[0-9a-fA-F]{2}|.)", one, t[2:-1], flags=re.S).encode("latin-1")


BYTE_ESCAPES = {"n": "\n", "r": "\r", "t": "\t", "0": "\0", "\\": "\\", "'": "'", '"': '"'}


class Parser:
    """`a.b`, `a.f()`, `T::C`, literals, `&x`, `[x]`, `x[..]`, `x as T`, arithmetic, comparisons, `&&`/`||`/`!`,
    `if`, `match`, `matches!`, closures, and the blocks the model keeps (`known::followed`)."""

    def __init__(self, s, throws=()):
        """`throws`: where each `require!`, `err!` and `error!` of `s` is, in their order."""
        self.t, self.i, self.src = tokenize(s), 0, s
        macros = [i for i, t in enumerate(self.t[:-1]) if self.t[i + 1] == "!" and re.fullmatch(r"require\w*|err|error", t)]
        self.throws = dict(zip(macros, throws)) if len(throws) == len(macros) else {}

    def peek(self, k=0):
        return self.t[self.i + k] if self.i + k < len(self.t) else None

    def take(self, x=None):
        t = self.peek()
        if t is None or (x is not None and t != x):
            raise Unsupported(f"expression {self.src!r}")
        self.i += 1
        return t

    def parse(self, body=False):
        """The expression; `body`: that of a function, which a `return` can end."""
        e = self.expr()
        if self.peek() is not None:
            raise Unsupported(f"expression {self.src!r}")
        return settled(e, body)

    def expr(self, prec=0):
        ops = [("||",), ("&&",), ("==", "!=", "<", "<=", ">", ">="), ("|",), ("^",), ("&",), ("<<", ">>"), ("+", "-"), ("*", "/", "%")]
        if prec == len(ops):
            e = self.unary()
            while self.peek() == "as":
                self.take()
                e = ("cast", e, self.take())
            return e
        e = self.expr(prec + 1)
        while (op := self.peek() * 2 if self.peek() in ("<", ">") and self.peek(1) == self.peek() else self.peek()) in ops[prec]:
            self.i += 2 if op in ("<<", ">>") else 1
            e = ("bin", op, e, self.expr(prec + 1))
        return e

    def unary(self):
        if self.peek() in ("!", "&", "*", "-"):
            op = self.take()
            if op == "&" and self.peek() == "mut":
                self.take()
            return ("un", op, self.unary())
        return self.postfix(self.primary())

    def primary(self):
        t = self.take()
        if t == "(":
            if self.peek() == ")":
                self.take()
                return ("tuple", [])
            e = self.expr()
            if self.peek() == self.peek(1) == ".":  # `(1..=9)`
                self.i += 2
                closed = self.peek() == "=" and self.take()
                e = ("range", e, self.expr(), bool(closed))
            elif self.peek() == ",":
                e = ("tuple", [e, *self.args(opened=True)])
                return e
            self.take(")")
            return e
        if t in ("|", "||"):
            names = []
            while t == "|" and self.peek() != "|":
                if self.peek() == "&":
                    self.take()
                names.append(self.name())
                if self.peek() == ",":
                    self.take()
            if t == "|":
                self.take("|")
            return ("closure", names, self.expr())
        if t == "{":
            return self.block()
        if t == "if":
            return self.if_()
        if t == "return":
            return ("return", self.expr())
        if t == "match":
            e, arms = self.expr(), []
            self.take("{")
            while self.peek() != "}":
                arms.append((*self.pattern_if(), (self.take("=>"), self.expr())[1]))
                if self.peek() == ",":
                    self.take()
            self.take("}")
            return ("match", e, arms)
        if self.peek() == "!" and self.peek(1) == "(" and t in ("panic", "unreachable", "unimplemented", "todo"):
            self.take()
            depth = 0
            while depth or self.peek() == "(":
                depth += {"(": 1, ")": -1}.get(self.take(), 0)
            return ("panic",)
        if self.peek() == "!" and self.peek(1) == "(" and t in ("matches", "err", "error"):
            at = self.throws.get(self.i - 1)
            self.take()
            self.take("(")
            e = self.expr() if t == "matches" else ("error", self.expr(), at)
            if t == "matches":
                self.take(",")
                e = ("match", e, [(*self.pattern_if(), ("path", ["true"])), (("wild",), None, ("path", ["false"]))])
            self.take(")")
            return ("fn", ["Err"], [e]) if t == "err" else e
        if t == "[":
            items = []
            while self.peek() != "]":
                items.append(self.expr())
                if self.peek() == ";" and len(items) == 1:  # `[0; 8]`
                    self.take()
                    n = self.expr()
                    if n[0] != "int" or n[1] > 1024:
                        raise Unsupported(f"expression {self.src!r}")
                    items *= n[1]
                    break
                if self.peek() == ",":
                    self.take()
            self.take("]")
            return ("arr", items)
        if t.startswith('b"'):
            return ("bytes", byte_string(t))
        if re.fullmatch(r'"[ !#-\[\]-~]*"', t):
            return ("bytes", t[1:-1].encode())  # a `str` without escapes
        if t[0].isdigit():
            return ("int", *int_literal(t))
        if re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*", t):
            path = [t]
            while self.peek() == "::":
                self.take()
                if self.peek() == "<":  # turbofish
                    return self.size_of(path)
                path.append(self.take())
            if self.peek() == "(":
                return ("fn", path, self.args())
            return ("path", path)
        raise Unsupported(f"expression {self.src!r}")

    def name(self):
        t = self.take()
        if not re.fullmatch(r"[a-z_][A-Za-z0-9_]*", t) or t in ("mut", "ref"):
            raise Unsupported(f"expression {self.src!r}")
        return t

    def if_(self):
        """An `if`, from its condition."""
        join, a = self.if_then()
        self.take("else")
        t = self.take()
        if t not in ("if", "{"):
            raise Unsupported(f"expression {self.src!r}")
        return join(a, self.if_() if t == "if" else self.block())

    def if_then(self):
        """An `if` up to its `else`: what makes the expression of its two branches, and the first one."""
        if self.peek() == "let":
            self.take()
            p = self.pattern()
            self.take("=")
            e = self.expr()
            join = lambda a, b: ("match", e, [(p, None, a), (("wild",), None, b)])
        else:
            c = self.expr()
            join = lambda a, b: ("if", c, a, b)
        self.take("{")
        return join, self.block()

    def block(self):
        """What is left of a block: ("let", names, type, value, rest), ("require", macro, arguments, rest, origin),
        ("return", value), or its value."""
        t, at = self.peek(), self.i
        if t == "let" and self.peek(1) == "mut":
            return self.filled()
        if t == "let":
            self.take()
            if self.peek() == "(":
                self.take()
                names = []
                while self.peek() != ")":
                    names.append(self.name())
                    if self.peek() == ",":
                        self.take()
                self.take(")")
            else:
                names = self.name() if self.peek(1) in (":", "=") else ""
            ty = []
            if self.peek() not in (":", "="):  # `let Some(x) = e else { return y; };`
                self.i = at + 1
                p = self.pattern()
                self.take("=")
                e = self.expr()
                self.take("else")
                self.take("{")
                other = self.block()
                self.take(";")
                return ("match", e, [(p, None, self.block()), (("wild",), None, other)])
            if self.peek() == ":":
                self.take()
                while self.peek() != "=":
                    ty.append(self.take())
            self.take("=")
            e = self.expr()
            self.take(";")
            return ("let", names, " ".join(ty), e, self.block())
        if t and t.startswith("require") and self.peek(1) == "!":
            self.i += 2
            args = self.args()
            self.take(";")
            return ("require", t, args, self.block(), self.throws.get(at))
        if t == "return":
            self.take()
            e = self.expr()
            if self.peek() == ";":
                self.take()
            self.take("}")
            return ("return", e)
        if t == "if":
            self.take()
            join, a = self.if_then()
            if self.peek() != "else":  # `if c { return x; }`, then the rest
                if a[0] != "return":
                    raise Unsupported(f"expression {self.src!r}")
                if self.peek() == ";":
                    self.take()
                return join(a, self.block())
            self.i = at
        e = self.expr()
        if e[0] == "try" and self.peek() == ";":  # `f(..)?;`
            self.take()
            return ("let", "_", "", e, self.block())
        self.take("}")
        return e

    def filled(self):
        """`let mut b = [0u8; 32]; b[24..].copy_from_slice(x); …`: what fills it is next to it, and it is a value for the rest."""
        self.i += 2
        name, ty = self.name(), ""
        if self.peek() == ":":
            self.take()
            while self.peek() != "=":
                ty += self.take()
        self.take("=")
        self.take("[")
        item = self.expr()
        self.take(";")
        n, parts = self.expr(), []
        self.take("]")
        self.take(";")
        while self.peek() == name and self.peek(1) in ("[", "."):
            at, e = self.i, self.expr()
            if e[0] != "call" or e[2] != "copy_from_slice" or self.peek() != ";":
                self.i = at
                break
            self.take()
            parts.append(("part", e[1][2] if e[1][0] == "index" else None, e[3][0]))
        return ("let", name, "", ("filled", ty, item, n, parts), self.block())

    def pattern_if(self):
        """The pattern of an arm, and its `if`."""
        p = self.pattern()
        if self.peek() != "if":
            return p, None
        self.take()
        return p, self.expr()

    def pattern(self):
        """("wild",), ("bind", name), ("lit", expression), ("variant", path, [(field, pattern)]), ("tuple", patterns), ("or", patterns)."""
        some = [self.pattern_one()]
        while self.peek() == "|":
            self.take()
            some.append(self.pattern_one())
        return some[0] if len(some) == 1 else ("or", some)

    def pattern_one(self):
        t = self.peek()
        if t in ("&", "ref"):
            self.take()
            return self.pattern_one()
        if t == "_":
            self.take()
            return ("wild",)
        if t == "(":
            self.take()
            of = []
            while self.peek() != ")":
                of.append(self.pattern())
                if self.peek() == ",":
                    self.take()
            self.take(")")
            return ("tuple", of) if len(of) != 1 else of[0]
        if t in ("true", "false") or not re.fullmatch(r"[A-Za-z_]\w*", t or ""):
            e = self.unary()
            if self.peek() == ".":
                raise Unsupported(f"expression {self.src!r}")
            return ("lit", e)
        path = [self.take()]
        while self.peek() == "::":
            self.take()
            path.append(self.take())
        of = []
        if self.peek() in ("(", "{"):
            end = {"(": ")", "{": "}"}[self.take()]
            while self.peek() != end:
                if self.peek() == self.peek(1) == ".":  # the last fields
                    self.i += 2
                    if self.peek() != end:
                        raise Unsupported(f"expression {self.src!r}")
                    break
                if end == ")":
                    of.append((len(of), self.pattern()))
                else:
                    name = self.name()
                    if self.peek() == ":":
                        self.take()
                        of.append((name, self.pattern()))
                    else:
                        of.append((name, ("bind", name)))
                if self.peek() == ",":
                    self.take()
            self.take(end)
        elif len(path) == 1 and re.match(r"[a-z_]", path[0]):
            return ("bind", path[0])
        return ("variant", path, of)

    def size_of(self, path):
        """`size_of::<T>()`, from its `<`: the type as text."""
        ty = []
        while path[-1] == "size_of" and self.peek() and (not ty or ty.count("<") > ty.count(">")):
            ty.append(self.take())
        if not ty or self.args():
            raise Unsupported(f"expression {self.src!r}")
        return ("size_of", PATH_PREFIX.sub("", " ".join(ty[1:-1])))

    def args(self, opened=False):
        self.take("," if opened else "(")
        a = []
        while self.peek() != ")":
            a.append(self.expr())
            if self.peek() == ",":
                self.take()
        self.take(")")
        return a

    def postfix(self, e):
        while self.peek() in (".", "[", "?") and not self.peek() == self.peek(1) == ".":
            t = self.take()
            if t == "?":
                e = ("try", e)
                continue
            if t == "[" and self.peek() == self.peek(1) == "." and self.peek(2) == "]":  # `x[..]`: all of it
                self.i += 2
                self.take("]")
                e = ("call", e, "[..]", [])
                continue
            if t == "[":
                part = lambda: self.peek() == self.peek(1) == "."
                idx = None if part() else self.expr()
                if part():  # `x[i..j]`, `x[..=j]`
                    self.i += 2
                    closed = self.peek() == "=" and bool(self.take())
                    idx = ("range", idx, None if self.peek() == "]" else self.expr(), closed)
                self.take("]")
                e = ("index", e, idx)
                continue
            name = self.take()
            if name == "sum" and self.peek() == "::":  # `.sum::<usize>()`
                self.i += 4
            if self.peek() == "(":
                e = ("call", e, name, self.args())
            else:
                e = ("field", e, name)
        return e


def bound(p):
    """The names a pattern binds."""
    if p[0] == "bind":
        return {p[1]}
    return set().union(*(bound(x) for x in ([x for _, x in p[2]] if p[0] == "variant" else p[1]))) if p[0] in ("variant", "tuple", "or") else set()


def free(e):
    """The names an expression reads and does not bind."""
    if not isinstance(e, (tuple, list)) or e and e[0] in ("lowered", "int", "bytes", "size_of"):
        return set()
    if e and e[0] == "path":
        return {e[1][0]} if len(e[1]) == 1 else set()
    if e and e[0] == "closure":
        return free(e[2]) - {*e[1]}
    if e and e[0] == "let":
        return free(e[3]) | free(e[4]) - ({e[1]} if isinstance(e[1], str) else {*e[1]})
    if e and e[0] == "match":
        return free(e[1]).union(*((free(g) | free(x)) - bound(p) for p, g, x in e[2]))
    return set().union(*map(free, e))


def dotted(e, structs):
    """`e` where `pay.house`, an account of the struct of accounts `pay`, is one name (`structs`: theirs)."""
    if not structs or not isinstance(e, (tuple, list)) or e and e[0] in ("lowered", "int", "bytes", "size_of"):
        return e
    if isinstance(e, list):
        return [dotted(x, structs) for x in e]
    names = {"closure": lambda: {*e[1]}, "let": lambda: {e[1]} if isinstance(e[1], str) else {*e[1]},
             "match": lambda: set().union(*(bound(p) for p, _, _ in e[2]))}.get(e[0] if e else None, set)()
    if hidden := names & structs:
        raise Unsupported(f"a name that hides the accounts `{min(hidden)}`")
    e = tuple(dotted(x, structs) for x in e)
    if e and e[0] == "field" and e[1][0] == "path" and len(e[1][1]) == 1 and e[1][1][0] in structs:
        return ("path", [f"{e[1][1][0]}.{e[2]}"])
    return e


def replaced(e, by):
    """`e` where the names of `by` stand for these expressions. A name bound in `e` that one of them reads is changed."""
    if not by or not isinstance(e, (tuple, list)) or e and e[0] in ("lowered", "int", "bytes", "size_of"):
        return e
    if isinstance(e, list):
        return [replaced(x, by) for x in e]

    def under(names, *of):
        inner = {n: x for n, x in by.items() if n not in names and n in set().union(*map(free, of))}
        taken, new = set().union(*map(free, inner.values())), {}
        for n in names:
            while n in taken and (new.get(n, n) in taken or new.get(n, n) in set().union(*map(free, of))):
                new[n] = new.get(n, n) + "'"
        return new, [replaced(x, {**inner, **{n: ("path", [m]) for n, m in new.items()}}) for x in of]
    if e[0] == "path":
        return by.get(e[1][0], e) if len(e[1]) == 1 else e
    if e[0] == "closure":
        new, (body,) = under(e[1], e[2])
        return ("closure", [new.get(n, n) for n in e[1]], body)
    if e[0] == "let":
        one = isinstance(e[1], str)
        new, (rest,) = under([e[1]] if one else e[1], e[4])
        return ("let", new.get(e[1], e[1]) if one else [new.get(n, n) for n in e[1]], e[2], replaced(e[3], by), rest)
    if e[0] == "match":
        arms = []
        for p, g, x in e[2]:
            new, (g, x) = under(bound(p), g or ("wild",), x)
            arms.append((renamed(p, new), None if g == ("wild",) else g, x))
        return ("match", replaced(e[1], by), arms)
    return tuple(replaced(x, by) for x in e)


def slice_of(ty):
    """`T` of the type `&[T]`, `None` of any other."""
    m = re.fullmatch(r"&?\s*\[(.+)\]", ty)
    return m.group(1).strip() if m and ";" not in re.sub(r"\[.*\]", "", m.group(1)) else None


def sizes(e, slices):
    """`e` with `size_of_val(x)` as a product, for the parameters `x: &[T]` of `slices` ({x: T})."""
    if not isinstance(e, (tuple, list)):
        return e
    if e and e[0] == "fn" and e[1][-1] == "size_of_val" and len(e[2]) == 1 and e[2][0][0] == "path" and e[2][0][1][0] in slices:
        return ("bin", "*", ("call", e[2][0], "len", []), ("size_of", slices[e[2][0][1][0]]))
    return type(e)(sizes(x, slices) for x in e)


def renamed(p, new):
    """A pattern whose names are changed."""
    if p[0] == "bind":
        return ("bind", new.get(p[1], p[1]))
    if p[0] == "variant":
        return ("variant", p[1], [(n, renamed(x, new)) for n, x in p[2]])
    return (p[0], [renamed(x, new) for x in p[1]]) if p[0] in ("tuple", "or") else p


def settled(e, tail):
    """`e` without its `return`s. They leave the function: only where it ends (`tail`) are they the value they give."""
    if not isinstance(e, (tuple, list)):
        return e
    if isinstance(e, list):
        return [settled(x, False) for x in e]
    ends = {"if": (2, 3), "let": (4,), "require": (3,), "closure": (2,)}.get(e and e[0], ())
    if e and e[0] == "let" and tail and e[3][0] in ("if", "match"):  # `let x = match y { A(z) => z, _ => return false };`
        of = [(("wild",), None, x) for x in e[3][2:]] if e[3][0] == "if" else e[3][2]
        goes_on = [i for i, (_, _, x) in enumerate(of) if x[0] != "return"]
        if len(goes_on) == 1 < len(of):
            p, g, x = of[goes_on[0]]
            new = {n: n + "'" for n in bound(p) & free(e[4])}
            p, x, g = renamed(p, new), *(y and replaced(y, {n: ("path", [m]) for n, m in new.items()}) for y in (x, g))
            of = [*of[:goes_on[0]], (p, g, ("let", e[1], e[2], x, e[4])), *of[goes_on[0] + 1:]]
            return settled(("if", e[3][1], of[0][2], of[1][2]) if e[3][0] == "if" else ("match", e[3][1], of), tail)
    if e and e[0] == "return":
        if not tail:
            raise Unsupported("a `return` inside an expression")
        return settled(e[1], True)
    if e and e[0] == "match":
        return ("match", settled(e[1], False), [(p, settled(g, False), settled(x, tail)) for p, g, x in e[2]])
    return tuple(settled(x, i in ends and (tail or e[0] == "closure")) for i, x in enumerate(e))


def place(e):
    """An expression that only names something: it can be written again where a name stands for it."""
    while e[0] == "field" or e[0] == "un" and e[1] in "&*" or e[0] == "call" and e[2] in ("to_account_info", "as_ref", "[..]", "clone", "key") and not e[3]:
        e = e[2] if e[0] == "un" else e[1]
    return e[0] == "path" and len(e[1]) == 1 or e[0] == "lowered"


def bare(e):
    """`x` of `&x`, `*x`, `x.as_ref()`, `x[..]`, `x.clone()`."""
    while e[0] == "un" and e[1] in "&*" or e[0] == "call" and e[2] in ("as_ref", "[..]", "clone") and not e[3]:
        e = e[2] if e[0] == "un" else e[1]
    return e


# --- Numbers ---------------------------------------------------------------------------------

UNSIGNED = {"u8": 2**8 - 1, "u16": 2**16 - 1, "u32": 2**32 - 1, "u64": 2**64 - 1, "usize": 2**64 - 1}
SIGNED = {"i8": 2**7 - 1, "i16": 2**15 - 1, "i32": 2**31 - 1, "i64": 2**63 - 1, "isize": 2**63 - 1}
INTS = (*UNSIGNED, *SIGNED, "u128", "i128")


class Num(str):
    """The Lean text of a number held in a `UInt64`, with what Rust knows of it: its type (`None`:
    an unsuffixed literal, which takes the other operand's) and the values it can have. A signed
    number is held as the 64 bits of its two's complement, sign-extended from its type's width. A
    plain `str` of kind `u64` is a value nothing is known of."""

    def __new__(cls, text, ty=None, lo=None, hi=None):
        x = super().__new__(cls, text)
        low, high = (-SIGNED[ty] - 1, SIGNED[ty]) if ty in SIGNED else (0, UNSIGNED.get(ty, 2**64 - 1))
        x.ty, x.lo, x.hi = ty, low if lo is None else lo, high if hi is None else hi
        return x


def int_num(v, ty=None):
    """An integer constant."""
    if ty in WIDE or not -2**63 <= v < 2**64:
        if ty not in (None, *WIDE) or not -2**127 <= v < 2**128:
            raise Unsupported(f"literal {v}")
        return Wide((str(v % 2**64), str((v >> 64) % 2**64)), ty)
    return Num(v % 2**64, ty, v, v)


WIDE = ("u128", "i128")


class Wide(tuple):
    """A 128-bit integer (kind `wide`): the Lean texts of its low and high words."""

    def __new__(cls, words, ty):
        x = super().__new__(cls, words)
        x.ty = ty
        return x


def widen(x, ty):
    """An operand next to a 128-bit one: `ty`'s, or an unsuffixed constant."""
    if isinstance(x, Wide) and x.ty in (None, ty):
        return x
    if isinstance(x, Num) and x.ty is None and x.lo == x.hi:
        return Wide((str(x.lo % 2**64), str((x.lo >> 64) % 2**64)), ty)
    raise Unsupported(f"operands of types {ty} and {getattr(x, 'ty', None)}")


def num_cell(text, ty):
    """A decoded integer (or `bool`) cell. `UInt64` operations do not have the meaning of the wider
    and the floating-point types."""
    if ty in ("u128", "i128", "f32", "f64"):
        raise Unsupported(f"a value of type {ty}")
    if ty in SIGNED and SIGNED[ty] < 2**63 - 1:  # the cell holds the value's bytes, zero-extended
        text = f"(signExt {8 * PRIM[ty]} {text})"
    return Num(text, ty, hi=1 if ty == "bool" else None)


def num_types(a, b, what):
    """The type two operands share."""
    for x in (a, b):
        if not isinstance(x, Num):
            raise Unsupported(f"{what}: operand of unknown type")
    if a.ty and b.ty and a.ty != b.ty:
        raise Unsupported(f"{what}: operands of types {a.ty} and {b.ty}")
    ty = a.ty or b.ty
    for x in (a, b):  # literals: what they make fits in the type they take
        if x.ty is None and ty in INTS and not (Num("", ty).lo <= x.lo and x.hi <= Num("", ty).hi):
            raise Unsupported(f"{what}: literals beyond {ty}")
    return ty


def arith_range(op, a, b):
    """The values `a op b` can have, before any overflow (a zero divisor left out)."""
    if op == "+":
        return a.lo + b.lo, a.hi + b.hi
    if op == "-":
        return a.lo - b.hi, a.hi - b.lo
    if op == "*":
        v = [x * y for x in (a.lo, a.hi) for y in (b.lo, b.hi)]
        return min(v), max(v)
    size = max(abs(a.lo), abs(a.hi))  # `/` and `%` go toward zero
    if op == "%":
        size = min(size, max(abs(b.lo), abs(b.hi), 1) - 1)
    elif b.lo > 0:
        return min(a.lo // b.lo if a.lo >= 0 else -(-a.lo // b.lo), a.lo // b.hi if a.lo >= 0 else 0), max(a.hi // b.lo, 0)
    return (-size if a.lo < 0 or b.lo < 0 and op == "/" else 0), size


# --- Emission ---------------------------------------------------------------------------------

class Pre(list):
    """The statements of a nested block. Its names start after those of the enclosing block, which
    a value lowered there (a helper's argument) may still use."""

    def __init__(self, outer):
        super().__init__()
        self.base = getattr(outer, "base", 0) + len(outer) + 1


class Says:
    """What the generated Lean of a constraint function says of the state `s`: the statement of its theorem. Each check
    reads `s`, so the names its lines define stand for terms on `s`. What a function writes is its seeds, an address
    and a bump: `memory` holds what each buffer has, and `cells` the cells of the context that must be pointers."""
    READS = {"loadU64": "s.readU64 ({} + {})", "loadU32": "s.readU32 ({} + {})", "loadU16": "s.readU16 ({} + {})", "loadU8": "s.readU8 ({} + {})",
             "AccountView.dataLen": "s.readU64 ({} + ABI.accDataLenOffset)", "AccountView.lamports": "s.readU64 ({} + ABI.accLamportsOffset)"}
    TESTS = {"pubkeyEq": "keyEq s {} {}", "keyIs": "keyConst s {} {} {} {} {}", "AccountView.isSigner": "isSigner s {}",
             "AccountView.isWritable": "isWritable s {}", "AccountView.isExecutable": "isExecutable s {}"}
    CHECKS = {**{x + "chkMut": ["isWritable s {}"] for x in ("", "A014.")}, **{x + "chkHasOne": ["keyEq s {} (AccountView.keyPtr {})"] for x in ("", "A014.")},
              **{x: ["isSigner s {}"] for x in ("chkSigner", "chkSignerConstraint", "A014.chkSigner")},
              "chkTokenMintAuthority": ["keyEq s (tokOwnerPtr {0}) (AccountView.keyPtr {2})", "keyEq s (tokMintPtr {0}) (AccountView.keyPtr {1})"],
              "chkTokenAuthority": ["keyEq s (tokOwnerPtr {}) (AccountView.keyPtr {})"], "chkTokenMint": ["keyEq s (tokMintPtr {}) (AccountView.keyPtr {})"],
              **{x: ["keyEq s (AccountView.ownerPtr {}) (AccountView.keyPtr {})"] for x in ("chkTokenTokenProgram", "chkMintTokenProgram")},
              "requireSameKey": ["keyEq s {0} {1}"], "requireKeyConst": ["keyConst s {0} {1} {2} {3} {4}"], "rustPanic": ["False"], "pure": []}
    ASSOCIATED = {"chkAssociated": ["keyEq s (AccountView.ownerPtr {0}) (AccountView.keyPtr {3})", "keyEq s (tokOwnerPtr {0}) (AccountView.keyPtr {1})",
                                    "(∃ b, find [{1k}, {3k}, {2k}] ataProgram = some (keyAt s (AccountView.keyPtr {0}), b))"],
                  "chkAssociatedClassic": ["keyEq s (tokOwnerPtr {0}) (AccountView.keyPtr {1})",
                                           "(∃ b, find [{1k}, tokenProgram.1, {2k}] ataProgram = some (keyAt s (AccountView.keyPtr {0}), b))"]}
    CONDITION = ("SolanaM.require", "requireA", "requireBare", "requireValues")
    COMPARE = {"==": "=", "!=": "≠", "<=": "≤", ">=": "≥", "<": "<", ">": ">"}
    TOKEN = r"\(←|0x[0-9a-f]+|\d+|[A-Za-z_][\w.']*|&&&|\|\|\||&&|\|\||[=!<>]=|<<<|>>>|[()!<>+\-*/%&|^]|\.\w+|\S"

    def __init__(self):
        self.names = {}  # a name of the function -> (is it a condition, its term)
        self.memory, self.derived, self.cells, self.stored = {}, {}, set(), set()

    def function(self, body):
        """The propositions a function's success means, in order."""
        out = self.lines(body)
        if self.derived:
            raise Unsupported("an address derived and not compared")
        return out

    def words(self, t):
        """`f a (b c) d` -> its parts."""
        out, depth = [""], 0
        for c in t:
            depth += (c == "(") - (c == ")")
            if c == " " and not depth:
                out.append("")
            else:
                out[-1] += c
        return out

    def place(self, x, more="0"):
        """`(buffer, offset)` when `x` is an address in a buffer of the function, else None."""
        m = re.fullmatch(r"(\w+)|\((\w+) \+ (\d+)\)", x)
        name = m and (m.group(1) or m.group(2))
        return (name, int(m.group(3) or 0) + int(more)) if name in self.memory and more.isdigit() else None

    def pointer(self, x):
        """`x`, an address: the cell of the context it comes from holds a pointer."""
        found = re.findall(r"s\.readU64 \(ctx \+ (\d+|\([\d+ ]+\))\)", x)
        if x.count("s.readU") > 1 or len(found) != x.count("s.readU"):
            raise Unsupported(f"the address {x}")
        self.cells |= {eval(k) for k in found}
        return x

    @classmethod
    def addresses(cls, x):
        """The cells of the context that `x`, a proposition, reads as pointers."""
        out = set()
        for m in re.finditer(r"\b(keyEq|keyConst|keyAt|isSigner|isWritable|isExecutable|s\.readBytes)( s)? ", x):
            depth, end = 0, m.end()
            while end < len(x) and (depth or x[end] not in ")],"):
                depth += (x[end] in "([") - (x[end] in ")]")
                end += 1
            args = cls.words(cls, x[m.end():end])[:2 if m.group(1) == "keyEq" else 1]
            out |= {eval(k) for a in args for k in re.findall(r"s\.readU64 \(ctx \+ (\d+|\([\d+ ]+\))\)", a)}
        return out

    def key(self, x):
        return f"(keyAt s {self.pointer(x)}).1"

    def seed(self, x, n):
        """The bytes of a seed: a text, an integer, a bump, a key or bytes of an account."""
        if not n.isdigit():
            raise Unsupported(f"a seed of {n} bytes")
        n, at = int(n), self.place(x)
        if not at:
            p = self.value(self.term(x))
            return self.key(p) if n == 32 else f"s.readBytes {self.pointer(p)} {n}"
        have, out, k = self.memory[at[0]], [], 0
        while k < n:
            size, v = have.get(at[1] + k, (0, None))
            if not size:
                raise Unsupported(f"a seed at {x}")
            whole = size <= n - k
            if size == 1:
                out.append(f"[{v}]")
            elif re.fullmatch(r"0x[0-9a-f]+", v):
                out.append(int(v, 16).to_bytes(8, "little")[:n - k])
            else:
                out.append(f"le {v}" if whole else f"(le {v}).take {n - k}")
            k += size
        if all(isinstance(y, bytes) for y in out):
            b = b"".join(out)
            readable = all(32 <= c < 127 and c not in b'"\\' for c in b)
            return f'text "{b.decode()}"' if readable else f"[{', '.join(map(hex, b))}]"
        if len(out) > 1 and all(isinstance(y, str) and y.startswith("[") for y in out):
            return f"[{', '.join(y[1:-1] for y in out)}]"
        if len(out) != 1:
            raise Unsupported(f"a seed at {x}")
        return out[0]

    def write(self, t):
        """Whether `t` writes a buffer, and only that."""
        f, *args = self.words(t)
        if f in ("storeU64", "storeU8") and len(args) == 3:
            v = args[2]
            if f == "storeU64" and args[0] == "ctx" and v == "bump.toUInt64" and args[1].isdigit():
                self.stored.add(int(args[1]))
                return True
            at = self.place(args[0], args[1])
            if at:
                if f == "storeU8":
                    m = re.fullmatch(r"\((.*)\)\.toUInt8", v)
                    v = m and f"({self.value(self.term(m.group(1)))}).toUInt8"
                elif not re.fullmatch(r"0x[0-9a-f]+", v):
                    v = self.value(self.term(v))
                if not v:
                    raise Unsupported(t)
                self.memory[at[0]][at[1]] = (8 if f == "storeU64" else 1, v)
                return True
        if f == "seedAt" and len(args) == 4 and args[0] in self.memory and args[1].isdigit():
            self.memory[args[0]]["seed", int(args[1])] = self.seed(args[2], args[3])
            return True
        return False

    def derive(self, how, args):
        """`create` or `find` over the seeds of a buffer: the address is compared later."""
        sd, n, prog, out = args
        at = self.place(out)
        if sd not in self.memory or not n.isdigit() or not at or self.derived:
            raise Unsupported(f"{how} {' '.join(args)}")
        seeds = [self.memory[sd].get(("seed", i)) for i in range(int(n))]
        if None in seeds:
            raise Unsupported(f"{how} with a seed missing")
        self.derived[at] = (how, f"{how} [{', '.join(seeds)}] (keyAt s {self.pointer(self.value(self.term(prog)))})")

    def lines(self, body):
        out, lines = [], [y for y in body if y.strip() and not y.strip().startswith("--")]
        while lines:
            y = lines.pop(0)
            t = y.strip()
            if m := re.fullmatch(r"let (\w+) ← if (.*) then do", t):  # `a && b`, with what `b` needs
                inner = []
                while lines and lines[0].strip() != "else pure false":
                    inner.append(lines.pop(0))
                if not lines or not inner:
                    raise Unsupported(t)
                lines.pop(0)
                both = [self.condition(m.group(2)), *self.lines(inner[:-1])]
                last = inner[-1].strip()
                if n := re.fullmatch(r"pure \((.*) : Bool\)", last):
                    last = n.group(1)
                self.names[m.group(1)] = (True, " ∧ ".join([*both, self.condition(last if n else f"(← {last})")]))
            elif m := re.fullmatch(r"let (\w+) ← stackAlloc \d+", t):
                self.memory[m.group(1)] = {}
            elif m := re.fullmatch(r"let bump ← findPda (.*)", t):
                self.derive("find", self.words(m.group(1)))
            elif m := re.fullmatch(r"requireA \(← createPda (.*)\) AErr(?:014)?\.\w+", t):
                self.derive("create", self.words(m.group(1)))
            elif self.write(t):
                pass
            elif m := re.fullmatch(r"let (\w+) ← (.*)", t):
                self.names[m.group(1)] = self.term(f"(← {m.group(2)})")
            elif m := re.fullmatch(r"if (.*) then rustPanic", t):
                out.append(self.negated(self.condition(m.group(1))))
            elif t.startswith(("let ", "if ", "else")):
                raise Unsupported(t)
            else:
                m = re.fullmatch(r"unnamed \((.*)\)", t)
                t = m.group(1) if m else t
                f, *args = self.words(t)
                at = f == "requireSameKey" and len(args) == 3 and self.place(args[1])
                if at in self.derived and not self.place(args[0]):
                    how, address = self.derived.pop(at)
                    k = f"keyAt s {self.pointer(self.value(self.term(args[0])))}"
                    out.append(f"{address} = some ({k})" if how == "create" else f"(∃ b, {address} = some ({k}, b))")
                elif f in self.ASSOCIATED:
                    self.memory[f] = {}  # it takes the stack
                    args = [self.value(self.term(x)) for x in args]
                    keys = {f"{i}k": self.key(f"(AccountView.keyPtr {x})") for i, x in enumerate(args)}
                    out += [re.sub(r"\{(\w+)\}", lambda x: keys.get(x.group(1)) or args[int(x.group(1))], p) for p in self.ASSOCIATED[f]]
                else:
                    out += self.check(t)
        return out

    def check(self, t):
        """A statement that succeeds or fails."""
        self.toks, self.text = re.findall(self.TOKEN, t), t
        f = self.toks.pop(0)
        if f in self.CONDITION:
            return [self.prop(self.atom())]
        if f not in self.CHECKS:
            raise Unsupported(t)
        args = []
        while self.toks:
            args.append(self.value(self.atom()))
        for x in args if f not in ("requireKeyConst", "rustPanic", "pure") else args[:1]:
            self.pointer(x)
        return [p.format(*args) for p in self.CHECKS[f]]

    def term(self, t):
        self.toks, self.text = re.findall(self.TOKEN, t), t
        x = self.either()
        if self.toks:
            raise Unsupported(t)
        return x

    def condition(self, t):
        return self.prop(self.term(t))

    def prop(self, x):
        if not x[0]:
            raise Unsupported(self.text)
        return x[1]

    def value(self, x):
        if x[0]:
            raise Unsupported(self.text)
        return x[1]

    def negated(self, p):
        return f"¬ {p}" if re.fullmatch(r"\(.*\)|keyEq [^∧∨]*|keyConst [^∧∨]*", p) and "∧" not in p and "∨" not in p else f"¬ ({p})"

    def chain(self, op, says, of):
        x = of()
        while self.toks[:1] == [op]:
            self.toks.pop(0)
            y = of()
            x = (True, f"({self.prop(x)} {says} {self.prop(y)})")
        return x

    def either(self):
        return self.chain("||", "∨", lambda: self.chain("&&", "∧", self.compared))

    def compared(self):
        x = self.sum()
        if self.toks[:1] and self.toks[0] in self.COMPARE:
            op = self.COMPARE[self.toks.pop(0)]
            y = self.sum()
            return True, f"{self.value(x)} {op} {self.value(y)}"
        return x

    def sum(self):
        x = self.applied()
        while self.toks[:1] and self.toks[0] in ("+", "-", "*"):
            op, y = self.toks.pop(0), None
            y = self.applied()
            x = (False, f"{self.value(x)} {op} {self.value(y)}")
        return x

    def applied(self):
        if self.toks[:1] == ["!"]:
            self.toks.pop(0)
            return True, self.negated(self.prop(self.applied()))
        x = self.atom()
        if not x[0] and re.fullmatch(r"AccountView\.\w+Ptr|tok\w+Ptr|aerr", x[1]):
            return False, f"{x[1]} {self.value(self.atom())}"
        return x

    def atom(self):
        t = self.toks.pop(0) if self.toks else ""
        if t == "(←":
            f, args = self.toks.pop(0), []
            while self.toks and self.toks[0] != ")":
                args.append(self.value(self.atom()))
            self.close()
            if f in self.READS:
                if args[0] == "ctx" and self.stored & {eval(args[1])}:
                    raise Unsupported("a bump read back")
                self.pointer(args[0])
                return False, f"({self.READS[f].format(*args)})"
            if f in self.TESTS:
                for x in args if f != "keyIs" else args[:1]:
                    self.pointer(x)
                return True, self.TESTS[f].format(*args)
            raise Unsupported(f"{f} {' '.join(args)}")
        if t == "(":
            is_prop, x = self.either()
            self.close()
            return is_prop, x if is_prop or x.startswith("(") and x.endswith(")") and x.count("(") == 1 else f"({x})"
        if t in self.names:
            return self.names[t]
        if re.fullmatch(r"0x[0-9a-f]+|\d+|ctx|progId|AccountView\.(key|owner|data)Ptr|tok(Owner|Mint)Ptr|AErr\.\w+|A?Err(014)?\.\w+|aerr|errValues", t):
            return False, t
        raise Unsupported(self.text)

    def close(self):
        if not self.toks or self.toks.pop(0) != ")":
            raise Unsupported(self.text)


def hoisted(body):
    """`body` with what it takes on the stack taken first, when that comes after several branches: lean-svm asks for
    a constant size, and follows a constant through four joins only. The bytes are the same: one place for each."""
    joins, late = 0, False
    for y in body:
        late |= joins > 3 and "stackAlloc" in y
        joins += len(re.findall(r"\bif\b|\|\||&&", y))
    if not late:
        return body
    top, out, names = [], [], []
    for y in body:
        indent = len(y) - len(y.lstrip())
        names = [x for x in names if x[0] <= indent]
        now = {old: new for _, old, new in names}
        m = re.match(r" *let (\w+)\b", y)
        if m and (size := re.fullmatch(r" *let \w+ ← stackAlloc (\d+)( .*)?", y)):
            top.append(f"  let mem{len(top)} ← stackAlloc {size.group(1)}")
            names.append((indent, m.group(1), f"mem{len(top) - 1}"))
            continue
        head = m.end() if m else 0
        out.append(y[:head] + re.sub(r"\b[a-z]\w*\b", lambda x: now.get(x.group(), x.group()), y[head:]))
        if m:
            names.append((indent, m.group(1), m.group(1)))
    return top + out


def least(x):
    """A lower bound of a lowered unsigned expression: its literals, through `+` and `*`."""
    x = re.sub(r"\(← loadU64 \w+ (\w+|\([^()]*\))\)", "0", x)
    return eval(x) if re.fullmatch(r"[\d+*() ]+", x) else 0


# The methods a type has by a `derive`, or that any type has: not those of what it dereferences to
NOT_THROUGH = {"borrow", "clone", "cmp", "deref", "eq", "fmt", "hash", "into", "ne", "partial_cmp", "serialize", "to_owned", "to_string", "try_into", "try_to_vec"}
# The names of the statements: what they hold when it is not a `UInt64`
NAMES = {"sc": "Bool", "oe": "Bool", "is": "Bool", "ok": "Bool", "bump": "UInt8"}


def unborrowed(e):
    """`x` of `&x`."""
    return unborrowed(e[2]) if e[:2] == ("un", "&") else e


def hash_of(path):
    """The syscall of a hash of Solana's crates, by its whole path (`gen/src/link.rs` writes it), or `None`."""
    if path[-1] not in ("hash", "hashv") or not path[0].startswith(("solana_", "anchor_lang")):
        return None
    return {"solana_sha256_hasher": "sha256", "hash": "sha256", "solana_keccak_hasher": "keccak256", "keccak": "keccak256"}.get(path[-2])


def fresh(prefix, pre):
    """A name for the next statement of `pre`."""
    NAMES.setdefault(prefix, "UInt64")
    return f"{prefix}{getattr(pre, 'base', 0) + len(pre)}"


def show_ty(ty):
    """A type as Rust writes it."""
    k = ty[0]
    if k in ("opt", "vec"):
        return f"{'Option' if k == 'opt' else 'Vec'}<{show_ty(ty[1])}>"
    return {"prim": lambda: ty[1], "named": lambda: ty[1], "pubkey": lambda: "Pubkey", "string": lambda: "String",
            "arr": lambda: f"[{show_ty(ty[1])}; {ty[2]}]"}[k]()


class Encoded:
    """What the cells of a record hold, of the value encoded at `p`: the lines of `T.Read`, as `Gen.read_lines` fills them."""

    def __init__(self):
        self.places, self.props, self.cells, self.pointers, self.options = [], [], [], [], []
        self.base, self.k = "p", 0  # the place of the next field

    def at(self, k=0):
        return f"{self.base} + {self.k + k}" if self.k + k else self.base

    def read(self, bits, k=0):
        """The integer of `bits` bits there."""
        at = f"({self.at(k)})" if self.k + k else self.base
        return f"s.readU{bits} {at}" if bits in (8, 64) else f"(s.readU{bits} {at}).toUInt64"

    def moved(self, place):
        """The next field is at `place`, which the data gives."""
        self.places.append(place)
        self.base, self.k = f"q{len(self.places)}", 0

    def cell(self, o, value, pointer=False, given=None):
        self.cells.append(o)
        if pointer and not given:
            self.pointers.append(o)
        if value is not None:
            self.props[-1][1].append((given, f"s.readU64 (rec + {o}) = {value}"))

    def field(self, T, ty, o, about):
        self.props.append((about, []))
        self.value(T, ty, o, None)

    def value(self, T, ty, o, given):
        """`given`: under which condition the value is there (an `Option`)."""
        k, fixed = ty[0], T.fixed(ty)
        byte = self.read(8)
        if k == "prim":
            n = PRIM[ty[1]]
            if ty[1] == "bool":
                self.cell(o, f"(if {byte} == 1 then 1 else 0)", given=given)
            else:
                for i in range(0, n, 8):
                    self.cell(o + i, self.read(64, i) if n >= 8 else f"({byte}).toUInt64" if n == 1 else self.read(8 * n), given=given)
            self.k += n
        elif k == "pubkey" or k == "arr" and fixed is not None and (not T.validates(ty) or ty[1] == ("prim", "bool")):
            self.cell(o, self.at(), pointer=True, given=given)
            self.k += fixed
        elif k == "string" or k == "vec" and not T.empty(ty[1]) and ty[1] != ("string",):
            f = 1 if k == "string" or ty[1] == ("prim", "bool") else T.fixed(ty[1])
            opaque = k == "vec" and ty[1] != ("prim", "bool") and (f is None or T.validates(ty[1]))
            if opaque and not (ty[1][0] == "named" and T.named(ty[1][1])["variants"] is None):
                raise Unsupported(f"the length of {ty}")
            count = self.read(32)
            length = count if f == 1 else f"{f} * {count}"
            self.cell(o, self.at(4), pointer=True, given=given)
            self.cell(o + 8, count, given=given)
            self.cell(o + 16, None if opaque else length, given=given)
            self.moved(f"s.readU64 (rec + {o}) + s.readU64 (rec + {o + 16})" if opaque else f"{self.at(4)} + {length}")
        elif k == "opt":
            self.cell(o, f"({byte}).toUInt64", given=given)
            tag, none = f"{byte} == 1", self.at(1)
            self.k += 1
            before = len(self.places)
            if not given and (ty[1][0] in ("pubkey", "arr")):
                self.options.append(o)
            self.value(T, ty[1], o + 8, " ∧ ".join([*([given] if given else []), tag]))
            if len(self.places) != before:
                raise Unsupported(f"the length of {ty}")
            self.moved(f"if {tag} then {self.at()} else {none}")
        elif k == "named" and T.named(ty[1])["variants"] is None:
            for _, t2, o2 in T.layout(ty[1])[0]:
                self.value(T, t2, o + o2, given)
        elif k == "named" and not T.data(ty):
            self.cell(o, f"({byte}).toUInt64", given=given)
            self.k += 1
        else:
            raise Unsupported(f"the place of {ty}")

    def lean(self):
        L = [f"  let q{i + 1} := {x}" for i, x in enumerate(self.places)]
        fields = [(about, [f"({c} → {x})" if c else x for c, x in xs]) for about, xs in self.props if xs]
        for i, (about, xs) in enumerate(fields):
            L += [f"  -- {about}", f"  {' ∧ '.join(xs)}{' ∧' if i + 1 < len(fields) else ''}"]
        return L


class Gen:
    def __init__(self, model, module, program_id=None, drop=(), no_idl=False, event_cpi=None, missing_optionals=None):
        self.m = model  # `const` reads it
        self.m = model = tuples(strip_paths(self.array_lengths(model)))
        self.mod = module
        self.methods = {k.split("::")[-1] for k in (*model.get("fns", {}), *(model.get("ambiguous") or {})) if "::" in k}
        self.ns = f"Gen.{module}"
        self.anchor = anchor_of(model)
        self.prof_name = profile_of(self.anchor)
        self.p = dict(PROFILES[self.prof_name], **quirks_of(self.anchor))
        syn = model.get("anchor_syn")  # the lock may pair another anchor-syn with this anchor-lang
        if syn and (profile_of(syn), quirks_of(syn)) != (self.prof_name, quirks_of(self.anchor)):
            raise Unsupported(f"anchor-lang {self.anchor} with the macros of anchor-syn {syn}, which generate other code")
        # features of the crate that Anchor's generated code reads itself
        features = model.get("features") or ()
        for f, why in (("no-entrypoint", "the program has none"), ("anchor-debug", "Anchor logs every account it reads")):
            if f in features:
                raise Unsupported(f"the feature `{f}`: {why}")
        if "no-log-ix-name" in features:
            self.p["ix_log"] = False
        no_idl = no_idl or "no-idl" in features
        if no_idl and self.p["idl"] and self.p["idl"] != "generated":  # 0.14
            self.p["idl"] = f"SolanaM.fail (aerr {self.p['err']}.idlInstructionStub)"
        if self.p["idl"] == "generated":
            if no_idl:
                self.p["idl"] = "SolanaM.fail (aerr AErr.idlInstructionStub)"
            else:
                self.m = model = merge_idl(model)
        self.E = self.p["err"]
        self.T = Types(model)
        self.T.own_space = lambda name: self.const_int(("path", [name, "INIT_SPACE"]))
        self.pid = program_id or model["program_id"]
        if not self.pid:
            raise Unsupported("the program's id is not in the model (no declare_id! with a literal): pass --program-id")
        if model.get("event_cpi", False) is None:
            model["event_cpi"] = event_cpi
        if self.p["event_tag"] and model.get("event_cpi", False) is None:
            raise Unsupported("a dependency may turn on anchor-lang's `event-cpi`: pass --event-cpi on or off")
        self.event_cpi = bool(self.p["event_tag"] and model.get("event_cpi"))
        if model.get("missing_optionals", False) is None:
            model["missing_optionals"] = missing_optionals
            if missing_optionals is None:
                raise Unsupported("a dependency may turn on anchor-lang's `allow-missing-optionals`: pass --missing-optionals on or off")
        if self.event_cpi:
            self.p["event_tag"] = "runEvent input"
            for f in (f for st in model["accounts"].values() for f in st["fields"]) if self.p.get("event_seeds") else ():
                f["constraints"] = [dict(EVENT_SEEDS) if is_event_authority(c.get("address") or "") else c for c in f["constraints"]]
        self.drop = set(drop)
        self.skippers, self.skips = set(), []
        self.checks = []  # Report: every emitted check
        self.at = ""      # where the constraints being written are: `pay_`, in the struct of accounts `pay`
        self.holes = []   # constraints left to Holes.lean
        self.notes = []
        self.refusals = None  # a list: what is refused is noted there with its place, and the rest is still read
        self.field_fns, self.loops, self.types_text, self.ix_fns = [], [], "", {}
        self.validation_codes = set()  # program error codes raised by constraints (`@ MyError`)
        self.proof_stats = {}

    @contextlib.contextmanager
    def told(self, where):
        """What is refused in this part of the program does not hide what is refused in the others."""
        try:
            yield
        except Unsupported as why:
            if self.refusals is None:
                raise
            if (where, str(why)) not in self.refusals:
                self.refusals.append((where, str(why)))

    # helpers
    def err(self, name):
        return f"{self.E}.{name}"

    def foreign(self, path):
        """Whether the path starts at another crate: whatever its last segments are, it names nothing of this one."""
        mods = self.m.get("modules")
        return mods is not None and len(path) > 1 and not path[0][:1].isupper() and path[0] not in ("crate", "self", "super", *mods)

    def const(self, path):
        """The constant or function `path` (segments) names: its entry in `consts`, or `None`. A bare
        name or a path through the crate's modules is keyed by its last segment; `Type::NAME` by
        both. Never another item that happens to have the same last segment."""
        full, path = path, [p for i, p in enumerate(path) if i == len(path) - 1 or p not in ("crate", "self", "super")]
        name = "::".join(path[-2:])
        if len(path) > 1:
            mods = self.m.get("modules")
            if path[-2] in {**UNSIGNED, **SIGNED} and path[-1] in ("MIN", "MAX", "BITS"):
                top = {**UNSIGNED, **SIGNED}[path[-2]]
                v = {"MIN": 0 if path[-2] in UNSIGNED else -top - 1, "MAX": top, "BITS": 64 if path[-2] in ("usize", "isize") else 8 * PRIM[path[-2]]}[path[-1]]
                return {"ty": "u32" if path[-1] == "BITS" else path[-2], "expr": str(v)}
            if path[-2] in WIDE and path[-1] in ("MIN", "MAX"):
                v = {"u128": (0, 2**128 - 1), "i128": (-2**127, 2**127 - 1)}[path[-2]][path[-1] == "MAX"]
                return {"ty": path[-2], "expr": str(v)}
            if path[-2] in INTS or path[-2] in ("f32", "f64", "bool"):
                raise Unsupported(f"{name} (a constant of a primitive type)")
            if not path[-2][:1].isupper() and (mods is None or path[-2] in mods):
                name = path[-1]
        if path[:-2] == ["spl_transfer_hook_interface", "instruction"] and path[-1] == "SPL_DISCRIMINATOR_SLICE" and path[-2] in SPL_DISCRIMINATORS:
            return SPL_DISCRIMINATORS[path[-2]]
        given = SOLANA_CONSTS.get(path[-1])
        if given and len(path) > 1 and re.match(r"solana_\w+$|anchor_lang$", path[0]) and path[0] not in (self.m.get("modules") or []):
            return given
        return None if self.foreign(full) else self.item(self.m["consts"], name, path, full) or (given if path[0] != "another_crate" else None)

    def item(self, table, name, path, full):
        """The constant or the function of the crate that has this name; of several, the one that its path says."""
        ambiguous = self.m.get("ambiguous") or {}
        for n in (name, "::".join(path)):
            if n in ambiguous:
                # `a::FEE` with several `FEE`: the one of the only module whose path ends with `a`
                key = "::".join(path) if len(path) > 1 else "::".join(full)
                found = [k for k in {**table, **ambiguous} if k == key or full[0] != "crate" and k.endswith("::" + key)]
                if len(full) > 1 and full[0] not in ("self", "super") and len(found) == 1 and found[0] in table:
                    return table[found[0]]
                raise Unsupported(f"{n}: {ambiguous[n]}")
        return table.get(name)

    def function(self, path):
        """The function of the crate that `path` names (`None`: another's), and its type for `Type::f`."""
        of, mods = [x for x in path[:-1] if x not in ("crate", "self", "super")], self.m.get("modules")
        of_module = all(not x[:1].isupper() and (mods is None or x in mods) for x in of)
        f = None if self.foreign(path) else self.item(self.m.get("fns", {}), path[-1] if of_module else "::".join(path[-2:]), [*of, path[-1]], path)
        return f, None if of_module else of[-1]

    def array_lengths(self, model):
        """The model with the lengths of its arrays as numbers: `[u8; HASH_BYTES]`, `[u8; 2 * a::N]`. One that
        cannot be computed stays, and `parse_ty` refuses the types that need it.

        `InitSpace` puts a length as written before `* size`: `[u16; N + 1]` counts for `N + 1 * 2`. A field
        with such a length has `lens`: per array, what it counts for with elements of 0 and of 1 byte."""
        length = re.compile(r";\s*([^;\[\]]+?)\s*\]")

        def value(src):
            try:
                return self.const_int(Parser(src).parse())
            except Unsupported:
                return None
        m = retype(model, lambda ty: length.sub(lambda x: x.group(0) if value(x.group(1)) is None else f"; {value(x.group(1))}]", ty))
        for old, new in zip(type_fields(model), type_fields(m)):
            lens = [(value(f"{x} * 0"), value(x)) for x in length.findall(old["ty"])]
            if any(at0 for at0, _ in lens):
                new["lens"] = lens
        return m

    def const_int(self, e, depth=8):
        """The value of a constant expression of an unsigned integer type. The crate compiles, so none of its
        steps overflows."""
        v = None
        if e[0] == "int":
            v = e[1]
        elif e[0] == "size_of":
            v = self.rust_size(e[1])
        elif e[0] == "cast":
            v = self.const_int(e[1], depth)
            if v > UNSIGNED.get(e[2], -1):
                raise Unsupported(f"constant {v} as {e[2]}")
        elif e[0] == "bin" and e[1] in ("+", "-", "*", "/", "%", "<<", ">>"):
            a, b = self.const_int(e[2], depth), self.const_int(e[3], depth)
            v = {"<<": lambda: a << b if b < 64 else None, ">>": lambda: a >> b if b < 64 else None, "+": lambda: a + b, "-": lambda: a - b, "*": lambda: a * b, "/": lambda: a // b, "%": lambda: a % b}[e[1]]() if b or e[1] not in "/%" else None
        elif e[0] == "path" and depth and (c := self.const(e[1])) and c["ty"].replace(" ", "") in UNSIGNED:
            expr = re.sub(r"\bSelf\b", e[1][-2], c["expr"]) if len(e[1]) > 1 else c["expr"]
            v = self.const_int(Parser(expr).parse(), depth - 1)
        if v is None or not 0 <= v < 2**64:
            raise Unsupported(f"constant {e}")
        return v

    def key_const(self, expr):
        """A constant `Pubkey` (`address = …`): the four LE words of its 32 bytes. Accepts the
        program's own `ID`, a const or literal `Pubkey::new_from_array([..])`, `pubkey!("..")`,
        `Pubkey::from_str("..")`, `from_str_const`, and the known program ids."""
        e = expr.replace(" ", "")
        if is_event_authority(e):
            return self.event_authority()[0]
        for _ in range(4):  # resolve constants, and functions without parameters
            if self.p["declared_id"] and re.fullmatch(r"((crate|self|super)::)*(ID|id\(\))", e):
                return key_words(self.pid)  # whatever constant of a module has this name
            c = self.const(e.split("::")) if re.fullmatch(r"\w+(::\w+)*", e) else None
            f = self.function(e[:-2].split("::"))[0] if re.fullmatch(r"\w+(::\w+)*\(\)", e) else None
            if f and not f["params"]:
                e = f["body"].replace(" ", "")
                continue
            if not c:
                break
            e = c["expr"].replace(" ", "")
        if re.fullmatch(r"(\w+::)*Pubkey::default\(\)", e):
            return [0] * 4
        path, own = e.split("::"), (self.m.get("name") or "").replace("_", "").lower()
        if path[-1] in ("ID", "id()"):
            # `system_program::ID`, `anchor_spl::token_2022::ID`: a known program; a sysvar or a
            # native program (`KNOWN_IDS`); the program's own (`ID`, `crate::ID`); else unknown
            if path[-2:-1] == ["program"]:  # `address_lookup_table::program::ID`
                del path[-2]
            if path[0].startswith(("spl_", "solana_")):
                path[0] = path[0].removesuffix("_interface")
            if len(path) > 2 and not KNOWN_CRATES.match(path[0]) and path[-2] not in ("crate", "self", "super"):
                raise Unsupported(f"address {expr}")
            if len(path) > 1 and path[-2] in KNOWN_IDS:
                return key_words(KNOWN_IDS[path[-2]])
            if len(path) > 1 and path[-2] == "native_mint":
                # `spl_token::native_mint::ID` (wrapped SOL); `spl_token_2022::native_mint::ID`
                return key_words(NATIVE_MINT_2022 if any("2022" in x for x in path) else NATIVE_MINT)
            mod = path[-2].replace("_program", "").replace("spl_", "").replace("_", "").lower() if len(path) > 1 else ""
            for k_, pk in KNOWN_PROGRAMS.items():
                if mod == k_.lower():
                    return key_words(pk)
            if len(path) == 1 or path[-2] in ("crate", "self", "super") or path[-2].replace("_", "").lower() == own:
                return key_words(self.pid)
            raise Unsupported(f"address {expr}")
        m = re.search(r"new_from_array\(\[(\d\w*);32\]\)", e)
        if m:
            return [u64le(bytes([int_literal(m.group(1))[0]] * 32)[i:i + 8]) for i in (0, 8, 16, 24)]
        m = re.search(r"new_from_array\(\[(\d[\w,]*)\]\)", e)
        if m:
            b = bytes(int_literal(x)[0] for x in m.group(1).split(",") if x)
            assert len(b) == 32, expr
            return [u64le(b[i:i + 8]) for i in (0, 8, 16, 24)]
        m = re.search(r'(?:pubkey!|from_str(?:_const)?)\("([1-9A-HJ-NP-Za-km-z]+)"\)', e)
        if m:
            return key_words(m.group(1))
        raise Unsupported(f"address {expr}")

    def key_on_stack(self, expr, pre):
        """The 32 bytes of a constant key."""
        v = fresh("kc", pre)
        pre += [f"  let {v} ← stackAlloc 32"] + [f"  storeU64 {v} {8 * i} {hx(x)}" for i, x in enumerate(self.key_const(expr))]
        return v

    def constant_key(self, v, pre, before):
        """The words of the constant key `v`, taken back from the stack when it was put there for this comparison
        alone (after the first `before` lines of `pre`)."""
        at = next((i for i, y in enumerate(pre) if i >= before and y == f"  let {v} ← stackAlloc 32"), None)
        words = [y.removeprefix(f"  storeU64 {v} {8 * i} ") for i, y in enumerate(pre[at + 1:at + 5])] if at is not None else []
        if len(words) < 4 or any(not re.fullmatch(r"0x[0-9a-f]+", w) for w in words):
            return None
        del pre[at:at + 5]
        return words

    def event_authority(self):
        """`crate::EVENT_AUTHORITY_AND_BUMP`: the words of the key, the bump."""
        key, bump = find_pda([EVENT_AUTHORITY], b58dec(self.pid))
        return [u64le(key[i:i + 8]) for i in (0, 8, 16, 24)], bump

    # --- Rust's `size_of::<T>()` (account `space` written as Rust memory sizes) ---
    RUST_PRIM = {"bool": (1, 1), "u8": (1, 1), "i8": (1, 1), "u16": (2, 2), "i16": (2, 2), "u32": (4, 4), "i32": (4, 4),
                 "f32": (4, 4), "u64": (8, 8), "i64": (8, 8), "f64": (8, 8), "usize": (8, 8), "isize": (8, 8),
                 "u128": (16, 8), "i128": (16, 8), "Pubkey": (32, 1)}

    def rust_size(self, ty):
        """`size_of::<ty>()` on the sBPF target."""
        return self.rust_layout(ty)[0]

    def rust_layout(self, ty):
        """Size, alignment and number of free values of a Rust type on the sBPF target (64-bit; `u128`
        aligned to 8, as the Solana platform tools lay it out: checked on deployed accounts' lengths).
        rustc orders the fields of a struct by decreasing alignment, so its size is their sum rounded up to
        its alignment; `repr(C)` keeps their order, with padding, and `packed` has none. An option
        takes no more than its value when the bytes of that one leave a value free (a `bool` of 2)."""
        t = re.sub(r"\s+", "", ty)
        up = lambda n, a: (n + a - 1) // a * a
        if t in self.RUST_PRIM:
            return *self.RUST_PRIM[t], 254 if t == "bool" else 0
        m = re.fullmatch(r"\[(.+);(\d+)\]", t)
        if m:
            sz, al, free = self.rust_layout(m.group(1))
            return sz * int(m.group(2)), al, free if int(m.group(2)) else 0
        if t.startswith("Vec<") or t == "String":
            return 24, 8, 1  # its pointer is never 0
        m = re.fullmatch(r"Option<(.+)>", t)
        if m:
            sz, al, free = self.rust_layout(m.group(1))
            return (sz, al, free - 1) if free else (up(al + sz, al), al, 254)
        d, no = self.T.defs.get(t), Unsupported(f"size_of::<{ty}>()")
        if d is None:
            raise no
        said = d.get("repr") or "Rust"
        if said == "zero_copy" and version_key(anchor_of(self.m)) < (0, 27):
            raise no  # packed in the first versions
        said = set({"zero_copy": "C", "zero_copy(unsafe)": "packed"}.get(said, said).split(","))
        if d.get("variants") is not None:
            n = len(d["variants"])
            if any(fs for _, fs in d["variants"]):
                raise Unsupported(f"size_of::<{ty}>() of an enum with fields")
            size = {"Rust": int(n > 1), "C": 4, **{f"{s}{8 * k}": k for s in "iu" for k in (1, 2, 4, 8)}}.get(*said) if len(said) == 1 else None
            tags, src = [], d.get("discriminants") or [None] * n
            for x in src:  # `A = 5, B`: 5 and 6
                if x and not re.fullmatch(r"\d+(u8)?", x):
                    raise Unsupported(f"size_of::<{ty}>() of an enum with `= {x}`")
                tags.append(int(x.removesuffix("u8")) if x else tags[-1] + 1 if tags else 0)
            if size is None or not tags or max(tags) > 255 or size == 0 and max(tags):
                raise no
            return size, max(size, 1), 256**size - (max(tags) - min(tags) + 1)
        fields = [self.rust_layout(f["ty"]) for f in d.get("fields") or []]
        free = max([x for _, _, x in fields] or [0])
        if said <= {"Rust", "C", "packed"} and "packed" in said:
            return sum(sz for sz, _, _ in fields), 1, free
        al = max([a for _, a, _ in fields] or [1])
        if said == {"C"}:
            return self.in_order(fields)[1], al, free
        if said not in ({"Rust"}, {"transparent"}):  # `align(16)`, `packed(2)`
            raise no
        return up(sum(sz for sz, _, _ in fields), al), al, free

    def in_order(self, fields, packed=False):
        """The offsets of a struct's fields (their layouts) in the order of the source, and its size."""
        off, at, most = 0, [], max([1, *(a for _, a, _ in fields)])
        for sz, a, _ in fields:
            off = off if packed else (off + a - 1) // a * a
            at.append(off)
            off += sz
        return at, off if packed else (off + most - 1) // most * most

    def memory_fields(self, name):
        """{field: (its type, its offset)} of a struct in Rust's memory. rustc orders the fields itself, but for
        `repr(C)`; packed, it keeps their order unless one leaves values free (a `bool`, an enum)."""
        d = self.T.named(name)
        said = {"zero_copy": "C", "zero_copy(unsafe)": "packed"}.get(d.get("repr"), d.get("repr") or "Rust").split(",")
        fields = [self.rust_layout(f["ty"]) for f in d["fields"]]
        size = self.rust_size(name)
        if "C" not in said and ("packed" not in said or any(free for _, _, free in fields)):
            raise Unsupported(f"the order rustc gives to the fields of {name}")
        at, total = self.in_order(fields, "packed" in said)
        assert total == size, name
        return {f["name"]: (f["ty"], o) for f, o in zip(d["fields"], at)}

    def user_err(self, expr):
        """`@ MyError::Variant` → the program's error code (as a `UInt64` program error)."""
        *enum, name = expr.replace(" ", "").split("::")
        # without the enum's name (`use MyError::*`), the variant must be of one enum only
        codes = [c["code"] for e in self.errors() if not enum or enum[-1] == e["name"] for c in e["codes"] if c["name"] == name]
        if len(codes) != 1:
            raise Unsupported(f"error {expr} (the program's errors: {', '.join(e['name'] for e in self.errors()) or 'none'})")
        self.validation_codes.add(codes[0])
        return f"(aerr {codes[0]})"

    # Where an error comes from, for the line Anchor logs (`Sol2Lean.Errors`). 0.14 logs its message alone.
    def named(self, name, lines):
        """These lines, whose errors are of the account `name` (`.with_account_name`)."""
        lines, name = [lines] if isinstance(lines, str) else lines, name.split(".")[-1]
        if self.prof_name == "0.14" or not lines:
            return [f"  {x.strip()}" for x in lines] if len(lines) == 1 else lines
        if len(lines) == 1:
            return [f"  onAccount Acct.{name} ({lines[0].strip()})"]
        return [f"  onAccount Acct.{name} do", *("  " + x for x in lines)]

    def unnamed(self, call):
        """This call, whose errors name no account (`.into()`, `?`)."""
        return call if self.prof_name == "0.14" else f"unnamed ({call})"

    def thrown(self, origin, call):
        """This call, whose errors `error!` makes in the code of a macro: at the macro's line."""
        src = origin and self.sources().get(origin["file"])
        return f"onSource Src.{src} {origin['line']} ({call})" if src else self.unnamed(call)

    def sources(self):
        """{file: its name in `Src`}: the source files where an error may be made (`errAt` counts 128 of them)."""
        out, files = {}, self.m.get("files") or ()
        if len(files) > 128:
            self.note(f"{len(files)} source files: `Src` holds the first 128, an error made in another is logged without its line")
        for f in files[:128]:
            name = re.sub(r"\W", "_", re.sub(r"(/mod)?\.rs$", "", f.split("src/", 1)[-1]))
            while name in out.values():
                name += "_"
            out[f] = name
        return out

    def note(self, text):
        """Something that whoever ports the program should know."""
        if text not in self.notes:
            self.notes.append(text)

    def account_names(self):
        """The accounts' names, as the errors tell them: those of a struct in another are not told apart."""
        def of(scope):
            return [x for f in scope["fields"] for x in [f["name"], *(of(scope["within"][f["name"]]) if f["name"] in scope["within"] else [])]]
        names = [x for ix in self.m["instructions"] for x in of(self.scope(ix["accounts"]))]
        return list(dict.fromkeys(names + (["event_authority"] if self.event_cpi else [])))

    def error_texts(self):
        """(number, name, message) of the program's errors, and of Anchor's that this version words otherwise."""
        text = lambda c: c["name"] if c["msg"] is None else c["msg"].replace("{{", "{").replace("}}", "}")
        out = [(c["code"], c["name"], text(c)) for e in self.errors() for c in e["codes"]]
        for n in {c for c, *_ in out}:
            if len({x for x in out if x[0] == n}) > 1:
                self.note(f"error {n} has several names ({', '.join(dict.fromkeys(x[1] for x in out if x[0] == n))}): the log says the first")
        if version_key(self.anchor) < (0, 31):
            out += [(100, "InstructionMissing", "8 byte instruction identifier not provided"),
                    (3001, "AccountDiscriminatorNotFound", "No 8 byte discriminator was found on the account"),
                    (3002, "AccountDiscriminatorMismatch", "8 byte discriminator did not match what was expected")]
        return out

    def errors(self):
        """The program's `#[error_code]` enums."""
        return [e for e in [self.m.get("errors"), *(self.m.get("more_errors") or [])] if e]

    def acct_types(self):
        return [t for t in self.m["types"] if t["attr"] == "account"]

    def disc(self, item, ns):
        """The discriminator of an instruction, an account or an event: `discriminator = ..`, any
        number of bytes, or the first 8 of a hash of its name."""
        if item.get("discriminator"):
            return self.const_bytes(Parser(item["discriminator"]).parse())
        name = (item.get("of") or item)["name"]
        return hashlib.sha256(f"{item.get('namespace') or ns}:{name}".encode()).digest()[:8]

    def owner(self, rt):
        """The words of the program that owns the accounts of type `rt`; `None`: this program."""
        of = self.T.defs[rt].get("of")
        if not of:
            return None
        if not of["owner"]:
            raise Unsupported(f"Account<{rt}>: the id of the crate {of['crate']}")
        w = self.key_const(of["owner"])
        return None if w == key_words(self.pid) else w

    def const_bytes(self, e):
        """The bytes of a constant expression: `[1, 2]`, `b".."`, `&..`, a constant's name."""
        if e[0] == "bytes":
            return e[1]
        if e[0] == "un" and e[1] == "&":
            return self.const_bytes(e[2])
        if e[0] == "arr" and all(x[0] == "int" and x[1] < 256 and x[2] in (None, "u8") for x in e[1]):
            return bytes(x[1] for x in e[1])
        c = self.const(e[1]) if e[0] == "path" else None
        if not c:
            raise Unsupported(f"discriminator {'::'.join(e[1]) if e[0] == 'path' else e}")
        return self.const_bytes(Parser(c["expr"]).parse())

    def loader(self, f):
        """The type `T` of an `AccountLoader<T>` field, else `None`."""
        if f["kind"] != "AccountLoader":
            return None
        d = self.T.defs.get(f["inner"], {})
        if not d.get("zero_copy") or d.get("attr") != "account":
            raise Unsupported(f"AccountLoader<{f['inner']}>: not a `#[account(zero_copy)]` of the crate")
        if len(self.disc(d, "account")) != 8:
            raise Unsupported(f"AccountLoader<{f['inner']}>: a discriminator that has not 8 bytes")
        return f["inner"]

    def chk_account(self, a, rt, checked, loader=False):
        """`Account::try_from` (`checked`) or `try_from_unchecked` of a `#[account]`, up to its body; or
        those of `AccountLoader`."""
        flag = str(checked).lower()
        if loader:
            if self.owner(rt) and not checked:
                raise Unsupported(f"init or zero of an account of another program ({rt})")
            return f"{rt}.chkLoaded {a}" if self.owner(rt) else f"chkLoader {a} progId acct{rt} {flag}"
        if self.owner(rt):
            if not checked:
                raise Unsupported(f"init or zero of an account of another program ({rt})")
            return f"{rt}.chkOwned {a}"
        if len(self.disc(self.T.defs[rt], "account")) != 8:
            return f"{rt}.chkAcc {a} progId {flag}"
        return f"chkProgramAccount {a} progId acct{rt} 0 {flag}"

    def check(self, ix, field, what, err, line):
        """Register a check; return its lines (or a comment if dropped)."""
        field = self.at + field
        cid = f"{ix}.{field}.{what}"
        n = sum(1 for c in self.checks if c["id"] == cid or c["id"].startswith(cid + "#"))
        if n:
            cid = f"{cid}#{n}"
        self.checks.append({"id": cid, "instruction": ix, "account": field, "constraint": what, "error": err})
        if cid in self.drop:
            return [f"  -- dropped check {cid}"]
        return [f"  -- check {cid}"] + ([line] if isinstance(line, str) else line)

    # --- Types.lean ---
    def types_lean(self):
        L = [f"/- Generated by tools/s2l_gen.py from the model of `{self.m['name']}` (Anchor {self.m['anchor']},",
             f"   profile {self.prof_name}). Do not edit: regenerate. -/",
             "import Sol2Lean", "", "open LeanSVM", "open Sol2Lean", "", "set_option linter.unusedVariables false  -- generated code: contexts and records are passed whole", f"namespace {self.ns}", ""]
        w = key_words(self.pid)
        L.append(f"/-- `{self.pid}` -/")
        for i in range(4):
            L.append(f"abbrev programW{i} : UInt64 := {hx(w[i])}")
        L.append("")
        for ix in self.m["instructions"]:
            d = self.disc(ix, "global")
            if len(d) == 8:
                L.append(f"abbrev ix{camel(ix['name'])} : UInt64 := {hx(u64le(d))}")
        for t in [*self.acct_types(), *(t for t in self.m["types"] if t["attr"] == "event")]:
            d = self.disc(t, t["attr"])
            if len(d) == 8:
                L.append(f"abbrev {'acct' if t['attr'] == 'account' else 'event'}{t['name']} : UInt64 := {hx(u64le(d))}")
        if self.m.get("errors"):
            L.append("")
            for c in self.m["errors"]["codes"]:
                L.append(f"abbrev err{c['name']} : UInt32 := {c['code']}")
            for e in self.m.get("more_errors") or []:  # `ErrB::Small` → `errErrB_Small`
                for c in e["codes"]:
                    L.append(f"abbrev err{e['name']}_{c['name']} : UInt32 := {c['code']}")
        lean = lambda s: json.dumps(s, ensure_ascii=False)
        if self.prof_name != "0.14":  # which logs numbers alone
            L += ["", "/-! ### What the log says of an error (`Sol2Lean.ErrorLog`) -/", "",
                  "/-- The program's errors: number, name, message. -/",
                  "def errorTexts : List (UInt32 × String × String) := [",
                  ",\n".join(f"  ({n}, {lean(name)}, {lean(msg)})" for n, name, msg in self.error_texts()) + "]"]
            for what, ns, table, doc in ((self.account_names(), "Acct", "accountNames", "The accounts' names"),
                                         (self.sources(), "Src", "sourceFiles", "The source files, for `errAt`")):
                names = list(what.values()) if isinstance(what, dict) else what
                L += ["", f"/-- {doc}. -/", f"def {table} : List String := [", ",\n".join(f"  {lean(x)}" for x in what) + "]",
                      *(f"abbrev {ns}.{x} : UInt64 := {i}" for i, x in enumerate(names))]
        L += ["", "/-! ### Heap map (32 KiB): account walker, exit scratch, detached copies, handlers -/", "",
              "abbrev walkCap : UInt64 := 256",
              "abbrev heapWalker : Ptr := heapBase",
              "abbrev heapDetachTop : Ptr := heapBase + 0xff8   -- bump pointer of `detach`",
              "abbrev heapScratch : Ptr := heapBase + 0x1000",
              "abbrev scratchSize : UInt64 := 0x3000",
              "abbrev heapDetach : Ptr := heapBase + 0x4000",
              "abbrev heapUser : Ptr := heapBase + 0x6000", ""]
        L += self.layouts()
        L += self.contexts()
        L += self.msg_literals()
        L += ["", f"end {self.ns}", ""]
        self.types_text = "\n".join(L)
        return self.types_text

    def memory_lines(self, t):
        """Where the fields of a zero-copy type are, and for an account what its `AccountLoader` does."""
        name, size = t["name"], self.rust_size(t["name"])
        try:
            fields = self.memory_fields(name)
        except Unsupported as ex:
            L = [f"/-- `{name}` in memory: {size} bytes. Not known: {ex}. -/"]
        else:
            L = [f"/-- `{name}` in memory: {', '.join(f'[{o}] {f}: {ty}' for f, (ty, o) in fields.items())} ({size} bytes). -/",
                 *(f"abbrev {name}.at_{f} : UInt64 := {o}" for f, (_, o) in fields.items())]
        L += [f"abbrev {name}.bytes : UInt64 := {size}", ""]
        if t["attr"] != "account" or len(self.disc(t, "account")) != 8:
            return L
        err = lambda e: f"(aerr {self.err(e)})"
        panics = self.p["zero"] == "panic"  # before 1.2 the value is a slice of the data, whatever its length
        whole = f"  if (← AccountView.dataLen acc) < {8 + size} then " + ("rustPanic" if panics else f"SolanaM.fail {err('accountDidNotDeserialize')}")
        some = "  if (← AccountView.dataLen acc) < 8 then "
        writable = f"  requireA (← AccountView.isWritable acc) {self.err('accountNotMutable')}"
        L += [f"/-- `AccountLoader::<{name}>::load`: where the value is, in the account's data. -/",
              f"@[noinline] def {name}.load (acc : AccountView) : SolanaM Ptr := do",
              some + f"SolanaM.fail {err('accountDiscriminatorNotFound')}",
              f"  requireA ((← AccountView.readDataU64 acc 0) == acct{name}) {self.err('accountDiscriminatorMismatch')}",
              whole, "  return AccountView.dataPtr acc + 8", "",
              f"/-- `load_mut`: `load` of a writable account. -/",
              f"@[noinline] def {name}.loadMut (acc : AccountView) : SolanaM Ptr := do", writable, f"  {name}.load acc", "",
              f"/-- `load_init`: the discriminator must be zero; `exit` writes it. -/",
              f"@[noinline] def {name}.loadInit (acc : AccountView) : SolanaM Ptr := do", writable,
              *([some + "rustPanic"] if panics else [whole]),
              f"  requireA ((← AccountView.readDataU64 acc 0) == 0) {self.err('accountDiscriminatorAlreadySet')}",
              *([whole] if panics else []), "  return AccountView.dataPtr acc + 8", ""]
        if t.get("of") and (not t["of"]["owner"] or self.owner(name)):
            return L + ([] if not t["of"]["owner"] else [
                f"/-- `AccountLoader::<{name}>::try_from`: the program of the crate `{t['of']['crate']}` owns it. -/",
                f"@[noinline] def {name}.chkLoaded (acc : AccountView) : SolanaM Unit := do",
                "  let own ← stackAlloc 32", *(f"  storeU64 own {8 * i} {hx(x)}" for i, x in enumerate(self.owner(name))),
                f"  chkLoader acc own acct{name} true", ""])
        return L + [f"/-- `AccountLoader::<{name}>::exit`: the discriminator; the handler wrote the rest in place. -/",
                    f"@[noinline] def {name}.exit (acc : AccountView) : SolanaM Unit := do",
                    some + "rustPanic" if panics else whole, f"  storeU64 (AccountView.dataPtr acc) 0 acct{name}", ""]

    def layouts(self):
        zero_copy = [t for t in self.m["types"] if t.get("zero_copy")]
        L = ["/-! ### Borsh layouts (decoded as cell records) -/", ""]
        done = set()
        for t in self.ordered_types():
            if t["variants"] is not None:
                continue
            name = t["name"]
            with self.told(name):
                lay, size = self.T.layout(name)
                start = len(L)
                L.append(f"/-- `{name}`: {', '.join(f'[{o}] {f}' for f, _, o in lay)} ({size} bytes). -/")
                for f, ty, o in lay:
                    L.append(f"abbrev {name}.f_{f} : UInt64 := {o}")
                L.append(f"abbrev {name}.cells : UInt64 := {max(size, 8)}")
                L.append("")
                # load
                L.append(f"@[noinline] def {name}.load (r rec : Ptr) (err : UInt64) : SolanaM Unit := do")
                body = []
                for f, ty, o in lay:
                    body += self.read_lines(ty, "r", f"rec + {o}", f"{name}.{f}")
                L += body or ["  pure ()"]
                L.append("")
                # skip (validate + advance), and skipN for vectors of it
                if self.T.validates(("named", name)):
                    L.append(f"@[noinline] def {name}.skip (r : Ptr) (err : UInt64) : SolanaM Unit := do")
                    L += [*self.skip_fields(name), "", *self.skip_loop(name)]
                # size
                L.append(f"@[noinline] def {name}.size (rec : Ptr) : SolanaM UInt64 := do")
                fixed, dyn = 0, []
                for f, ty, o in lay:
                    a, d = self.size_parts(ty, o)
                    fixed += a
                    dyn += d
                L.append("  return " + " + ".join([str(fixed)] + dyn))
                L.append("")
                # store
                L.append(f"@[noinline] def {name}.store (w rec : Ptr) : SolanaM Unit := do")
                body = []
                for f, ty, o in lay:
                    body += self.write_lines(ty, "w", f"rec + {o}", t["attr"] == "event")
                L += body or ["  pure ()"]
                L.append("")
                # detach: copy every dynamic field out of the account (Anchor's cached copy)
                L.append(f"/-- Point every borrowed field of a `{name}` record at a private copy (Anchor works on a")
                L.append("    deserialized copy: call it before a CPI that may rewrite the account). -/")
                L.append(f"@[noinline] def {name}.detach (rec : Ptr) : SolanaM Unit := do")
                L += [x for _, ty, o in lay for x in self.detach_lines(ty, o)] or ["  pure ()"]
                L.append("")
                if t["attr"] == "event":
                    L += [f"/-- `emit!({name} {{ .. }})`: `sol_log_data` of the discriminator and the Borsh body. -/",
                          f"@[noinline] def {name}.emit (rec : Ptr) : SolanaM Unit := do",
                          "  let w ← stackAlloc 16",
                          "  storeU64 w 0 heapScratch",
                          "  storeU64 w 8 (heapScratch + scratchSize)",
                          *self.write_disc(t, "  "),
                          f"  {name}.store w rec",
                          "  emitEvent heapScratch ((← loadU64 w 0) - heapScratch)", ""]
                if t["attr"] == "event" and self.event_cpi:
                    L += [f"/-- `emit_cpi!({name} {{ .. }})`: the program calls itself with the event, signed by `#[event_cpi]`'s",
                          "    `event_authority`. -/",
                          f"@[noinline] def {name}.emitCpi (rec : Ptr) (authority : AccountView) (progId : Ptr) : SolanaM Unit := do",
                          "  let w ← stackAlloc 16",
                          "  storeU64 heapScratch 0 eventIxTag",
                          "  storeU64 w 0 (heapScratch + 8)",
                          "  storeU64 w 8 (heapScratch + scratchSize)",
                          *self.write_disc(t, "  "),
                          f"  {name}.store w rec",
                          f"  invokeEvent authority progId {self.event_authority()[1]} heapScratch ((← loadU64 w 0) - heapScratch)", ""]
                if t["attr"] == "account":
                    d = self.disc(t, "account")
                    L += self.disc_lines(name, d) if len(d) != 8 else []
                    foreign = t.get("of") and (not t["of"]["owner"] or self.owner(name))
                    if t.get("of") and t["of"]["owner"] and foreign:
                        L += [f"/-- `Account::<{name}>::try_from`, up to the body: the program of the crate `{t['of']['crate']}` owns it, so",
                              "    `exit` writes nothing back. -/",
                              f"@[noinline] def {name}.chkOwned (acc : AccountView) : SolanaM Unit := do",
                              "  let own ← stackAlloc 32", *(f"  storeU64 own {8 * i} {hx(x)}" for i, x in enumerate(self.owner(name))),
                              f"  {f'chkProgramAccount acc own acct{name} 0 true' if len(d) == 8 else f'{name}.chkAcc acc own true'}", ""]
                    L += [f"/-- Decode the account's body (after the discriminator) into a `{name}` record. -/",
                          f"@[noinline] def {name}.loadAcc (acc : AccountView) (rec : Ptr) : SolanaM Unit := do",
                          "  let r ← stackAlloc 24",
                          "  let dp := AccountView.dataPtr acc",
                          f"  rdInit r (dp + {len(d)}) (dp + (← AccountView.dataLen acc))",
                          f"  {name}.load r rec (aerr {self.err('accountDidNotDeserialize')})", "",
                          f"/-- `{name}::try_deserialize`: fewer than {len(d)} bytes is `AccountDiscriminatorNotFound`, another",
                          "    discriminator `AccountDiscriminatorMismatch`, then the body as `loadAcc` (`AccountDidNotDeserialize`).",
                          "    The owner is not checked (`Account::try_from` checks it first: `AccountOwnedByWrongProgram`). -/",
                          f"@[noinline] def {name}.tryDeserialize (acc : AccountView) (rec : Ptr) : SolanaM Unit := do",
                          f"  requireA ((← AccountView.dataLen acc) >= {len(d)}) {self.err('accountDiscriminatorNotFound')}",
                          f"  requireA ({f'(← AccountView.readDataU64 acc 0) == acct{name}' if len(d) == 8 else f'← {name}.hasDisc (AccountView.dataPtr acc)'}) {self.err('accountDiscriminatorMismatch')}",
                          f"  {name}.loadAcc acc rec", ""]
                if t["attr"] == "account" and not foreign:
                    L += self.inplace_lines(name, lay, len(d)) + [
                          f"/-- `exit`: serialize the record (discriminator first) into the account; it must fit.",
                          f"    In place when every borrowed field is already where it goes, else through the scratch. -/",
                          f"@[noinline] def {name}.exit (acc : AccountView) (rec : Ptr) : SolanaM Unit := do",
                          f"  let total := {len(d)} + (← {name}.size rec)",
                          "  let dp := AccountView.dataPtr acc",
                          "  let len ← AccountView.dataLen acc",
                          f"  requireA (total <= len) {self.err('accountDidNotSerialize')}",
                          "  let w ← stackAlloc 16",
                          f"  if ← {name}.inPlace rec dp len then",
                          "    storeU64 w 0 dp",
                          "    storeU64 w 8 (dp + len)",
                          *self.write_disc(t, "    "),
                          f"    {name}.store w rec",
                          "  else",
                          f"    requireA (total <= scratchSize) {self.err('accountDidNotSerialize')}",
                          "    storeU64 w 0 heapScratch",
                          "    storeU64 w 8 (heapScratch + scratchSize)",
                          *self.write_disc(t, "    "),
                          f"    {name}.store w rec",
                          "    memcpy dp heapScratch total", ""]
                done.add(name)
                L[start:start], self.skips = self.skips, []
        for a in (a for ix in self.m["instructions"] for a in ix["args"]):  # those of the arguments
            with contextlib.suppress(Unsupported):  # `validate_ix` says so
                self.read_lines(parse_ty(a["ty"]), "r", "ctx", "")
        L += self.skips
        if zero_copy:
            L += ["/-! ### Zero-copy types (in place, as Rust lays them out) -/", ""] + [x for t in zero_copy for x in self.memory_lines(t)]
        # shared helper for detach
        L.insert(2, "\n".join([
            "/-- Copy `n` bytes at the pointer in `cell` to the detach area and repoint the cell. A panic when the",
            "    area (8 KiB for the whole instruction) is full: Anchor's heap may still have room there. -/",
            "@[noinline] def detachCell (cell n : Ptr) : SolanaM Unit := do",
            "  let top ← loadU64 heapDetachTop 0",
            "  let dst := if top == 0 then heapDetach else top",
            "  if n > heapUser - dst then rustPanic",
            "  memcpy dst (← loadU64 cell 0) n",
            "  storeU64 cell 0 dst",
            "  storeU64 heapDetachTop 0 (dst + ((n + 7) &&& 0xfffffffffffffff8))", ""]))
        return L

    def ordered_types(self):
        """The types Borsh encodes, each after the types its fields use: all of the crate's but the zero-copy
        ones, unless one of the others or an argument holds them."""
        out, seen = [], set()

        def names(ty):
            if ty[0] == "named":
                yield ty[1]
            elif ty[0] in ("vec", "opt", "arr"):
                yield from names(ty[1])

        def visit(t, inside=()):
            if t["name"] in inside:
                raise Unsupported(f"type {t['name']}, which contains itself")
            if t["name"] in seen:
                return
            seen.add(t["name"])
            for f in (f for fs in kinds(t) for f in fs):
                for n in names(parse_ty(f["ty"])):
                    if n in self.T.defs:
                        visit(self.T.defs[n], (*inside, t["name"]))
            out.append(t)

        for t in self.m["types"]:
            if not t.get("zero_copy"):
                visit(t)
        for ty in [a["ty"] for ix in self.m["instructions"] for a in ix["args"]] + [ix["returns"] for ix in self.m["instructions"] if ix.get("returns")]:
            for n in re.findall(r"\w+", ty):
                if n in self.T.defs:
                    visit(self.T.defs[n])
        return out

    def write_disc(self, t, indent):
        """The lines that write the discriminator of an account or event type at the writer `w`."""
        d = self.disc(t, t["attr"])
        if len(d) == 8:
            return [f"{indent}wrU64 w {'acct' if t['attr'] == 'account' else 'event'}{t['name']}"]
        return [f"{indent}wrU{bits} w {v:#x}" for _, bits, v in words(d)]

    def disc_lines(self, name, d):
        """The checks of a discriminator `d` that has not 8 bytes, in place of `chkProgramAccount`
        and `chkZeroDisc`."""
        n = len(d)
        short = "rustPanic" if self.p["zero"] == "panic" else f"SolanaM.fail (aerr {self.err('accountDidNotDeserialize')})"
        return [f"/-- `{name}::DISCRIMINATOR` ({n} bytes) is at `p`. -/",
                f"@[noinline] def {name}.hasDisc (p : Ptr) : SolanaM Bool := do",
                f"  return {bytes_at('p', d)}", "",
                f"/-- `Account::<{name}>::try_from` (`checked`) or `try_from_unchecked`, up to the body. -/",
                f"@[noinline] def {name}.chkAcc (acc : AccountView) (progId : Ptr) (checked : Bool) : SolanaM Unit := do",
                "  chkInitialized acc",
                f"  requireSameKey (AccountView.ownerPtr acc) progId (aerr {self.err('accountOwnedByWrongProgram')})",
                "  let len ← AccountView.dataLen acc",
                "  if checked then",
                f"    requireA (len >= {n}) {self.err('accountDiscriminatorNotFound')}",
                f"    requireA (← {name}.hasDisc (AccountView.dataPtr acc)) {self.err('accountDiscriminatorMismatch')}",
                f"  else if len < {n} then", "    rustPanic", "",
                f"/-- `#[account(zero)]`: the {n} bytes of the discriminator are there, and zero. -/",
                f"@[noinline] def {name}.chkZero (acc : AccountView) : SolanaM Unit := do",
                f"  if (← AccountView.dataLen acc) < {n} then", f"    {short}",
                "  let p := AccountView.dataPtr acc",
                f"  requireA ({bytes_at('p', bytes(n))}) {self.err('constraintZero')}", ""]

    def inplace_lines(self, name, lay, disc):
        """`T.inPlace rec dp len`: every pointer cell that points into the account data, at any
        depth (fields of nested structs, the value of a `Some`), sits exactly where the encoding
        puts it (so writing in order never clobbers a later source)."""
        L = [f"@[noinline] def {name}.inPlace (rec dp len : Ptr) : SolanaM Bool := do",
             f"  let c0 := dp + {disc}"]
        n = [0]

        def fresh(pfx):
            n[0] += 1
            return f"{pfx}{n[0]}"

        def has_ptr(ty):
            k = ty[0]
            if k in ("pubkey", "arr", "vec", "string") or self.T.data(ty):
                return True
            if k == "opt":
                return has_ptr(ty[1])
            if k == "named" and self.T.named(ty[1])["variants"] is None:
                return any(has_ptr(t2) for _, t2, _ in self.T.layout(ty[1])[0])
            return False

        def walk(fields, base, cur, conds, top):
            """The conditions of the cells of `fields` (record offset `base`), from position `cur`;
            returns the position after them. Top-level names stay `p<i>` / `c<i>`."""
            for i, (_, ty, o) in enumerate(fields):
                o += base
                k = ty[0]
                if k in ("pubkey", "arr", "vec", "string") or self.T.data(ty):
                    pre = 4 if k in ("vec", "string") else 1 if k == "named" else 0
                    v = f"p{i}" if top else fresh("q")
                    L.append(f"  let {v} ← loadU64 rec {o + 8 if k == 'named' else o}")
                    conds.append(f"({v} < dp || {v} >= dp + len || {v} == {cur} + {pre})")
                elif k == "opt" and has_ptr(ty[1]):
                    t = fresh("t")
                    L.append(f"  let {t} ← loadU64 rec {o}")
                    sub = []
                    walk([(None, ty[1], 8)], o, f"({cur} + 1)", sub, False)
                    conds.append(f"({t} != 1 || ({' && '.join(sub)}))")
                elif k == "named" and has_ptr(ty):
                    end = walk(self.T.layout(ty[1])[0], o, cur, conds, False)
                    c = f"c{i + 1}" if top else fresh("d")
                    L.append(f"  let {c} := {end}")
                    cur = c
                    continue
                fixed = self.T.fixed(ty)
                if fixed is not None:
                    nxt = f"{cur} + {fixed}"
                elif k in ("vec", "string"):
                    nxt = f"{cur} + 4 + (← loadU64 rec {o + 16})"
                else:
                    a, d = self.size_parts(ty, o)
                    nxt = " + ".join([cur, str(a)] + d)
                c = f"c{i + 1}" if top else fresh("d")
                L.append(f"  let {c} := {nxt}")
                cur = c
            return cur

        conds = []
        walk(lay, 0, "c0", conds, True)
        L.append("  return " + (" && ".join(conds) if conds else "true"))
        L.append("")
        return L

    def read_lines(self, ty, r, dst, what):
        k = ty[0]
        if k == "prim":
            n = ty[1]
            sz = PRIM[n]
            if n == "bool":
                return [f"  storeU64 ({dst}) 0 (if (← rdBool {r} err) then 1 else 0)"]
            if n in NAN:
                ok = not_nan(n, f"(← loadU64 ({dst}) 0)")
                return [f"  storeU64 ({dst}) 0 (← rdU{8 * sz} {r} err)", f"  SolanaM.require ({ok}) err"]
            if sz == 1:
                return [f"  storeU64 ({dst}) 0 (← rdU8 {r} err).toUInt64"]
            if sz == 2:
                return [f"  storeU64 ({dst}) 0 (← rdU16 {r} err)"]
            if sz == 4:
                return [f"  storeU64 ({dst}) 0 (← rdU32 {r} err)"]
            if sz == 8:
                return [f"  storeU64 ({dst}) 0 (← rdU64 {r} err)"]
            return [f"  storeU64 ({dst}) 0 (← rdU64 {r} err)", f"  storeU64 ({dst}) 8 (← rdU64 {r} err)"]
        if k == "pubkey":
            return [f"  storeU64 ({dst}) 0 (← rdBytes {r} 32 err)"]
        if k == "arr":
            f = self.T.fixed(ty)
            if f is None:
                raise Unsupported(f"array {ty}")
            if self.T.validates(ty):
                return [f"  let p ← loadU64 {r} 0", *self.skip_all(ty[1], r, ty[2]), f"  storeU64 ({dst}) 0 p"]
            return [f"  storeU64 ({dst}) 0 (← rdBytes {r} {f} err)"]
        if k == "string":
            return [f"  rdString {r} ({dst}) err", f"  storeU64 ({dst}) 16 (← loadU64 ({dst}) 8)",
                    f"  storeU64 ({dst}) 8 (← loadU64 ({dst}) 16)"]
        if k == "vec":
            el = ty[1]
            f = self.T.fixed(el)
            if self.T.empty(el):
                raise Unsupported(f"a vector of {el}, which takes no memory: Borsh refuses it")
            if el == ("prim", "bool"):
                return [f"  let n ← rdU32 {r} err", f"  let p ← loadU64 {r} 0", f"  rdBools {r} err n",
                        f"  storeU64 ({dst}) 0 p", f"  storeU64 ({dst}) 8 n", f"  storeU64 ({dst}) 16 n"]
            if f is not None and not self.T.validates(el):
                return [f"  let n ← rdU32 {r} err", f"  let p ← rdBytes {r} ({f} * n) err",
                        f"  storeU64 ({dst}) 0 p", f"  storeU64 ({dst}) 8 n", f"  storeU64 ({dst}) 16 ({f} * n)"]
            if el[0] == "named" and self.T.named(el[1])["variants"] is None and self.T.validates(el):  # what has a `skipN`
                return [f"  let n ← rdU32 {r} err", f"  let p ← loadU64 {r} 0", f"  {el[1]}.skipN {r} err n",
                        f"  storeU64 ({dst}) 0 p", f"  storeU64 ({dst}) 8 n",
                        f"  storeU64 ({dst}) 16 ((← loadU64 {r} 0) - p)"]
            if el == ("string",):
                return [f"  let tmp ← stackAlloc 24", f"  rdVecString {r} tmp err",
                        f"  storeU64 ({dst}) 0 ((← loadU64 tmp 0) + 4)", f"  storeU64 ({dst}) 8 (← loadU64 tmp 16)",
                        f"  storeU64 ({dst}) 16 ((← loadU64 tmp 8) - 4)"]
            return [f"  let n ← rdU32 {r} err", f"  let p ← loadU64 {r} 0", *self.skip_all(el, r, "n"),
                    f"  storeU64 ({dst}) 0 p", f"  storeU64 ({dst}) 8 n", f"  storeU64 ({dst}) 16 ((← loadU64 {r} 0) - p)"]
        if k == "opt":
            inner = self.read_lines(ty[1], r, f"{dst} + 8", what)
            return [f"  let tag ← rdU8 {r} err", f"  SolanaM.require (tag <= 1) err",
                    f"  storeU64 ({dst}) 0 tag.toUInt64", "  if tag == 1 then"] + ["  " + x for x in inner]
        if k == "named":
            d = self.T.named(ty[1])
            if d["variants"] is not None:
                nv = len(d["variants"])
                if self.T.data(ty):
                    return [f"  let p ← loadU64 {r} 0", f"  {self.skipper(ty)}.skip {r} err", f"  storeU64 ({dst}) 0 (← loadU8 p 0).toUInt64",
                            f"  storeU64 ({dst}) 8 (p + 1)", f"  storeU64 ({dst}) 16 ((← loadU64 {r} 0) - (p + 1))"]
                return [f"  let tag ← rdU8 {r} err", f"  SolanaM.require (tag.toUInt64 < {nv}) err",
                        f"  storeU64 ({dst}) 0 tag.toUInt64"]
            lay, _ = self.T.layout(ty[1])
            out = []
            for f, t2, o in lay:
                out += self.read_lines(t2, r, f"{dst} + {o}", f"{what}.{f}")
            return out
        raise Unsupported(f"type {ty}")

    def skip_all(self, ty, r, n, err="err"):
        """Check `n` encoded values of type `ty` in a row, and pass them."""
        f = self.T.fixed(ty)
        if f is not None and not self.T.validates(ty):
            return [f"  let _ ← rdBytes {r} ({f} * {n}) {err}"]
        return [f"  rdBools {r} {err} {n}" if ty == ("prim", "bool") else f"  {self.skipper(ty)}.skipN {r} {err} {n}"]

    def skip_fields(self, name):
        """The same checks as `load`, with no buffer: a stack buffer in a loop is a new one at each turn."""
        out, run = [], 0
        for _, ty, _ in self.T.layout(name)[0]:
            f = self.T.fixed(ty)
            if f is not None and not self.T.validates(ty):
                run += f
                continue
            out += ([f"  let _ ← rdBytes r {run} err"] if run else []) + self.skip_one(ty)
            run = 0
        return out + ([f"  let _ ← rdBytes r {run} err"] if run else []) or ["  pure ()"]

    def skip_one(self, ty):
        k = ty[0]
        if k == "named" and self.T.named(ty[1])["variants"] is None or self.T.data(ty):
            return [f"  {self.skipper(ty)}.skip r err"]
        if k == "arr":
            return self.skip_all(ty[1], "r", ty[2])
        if k == "vec":
            self.read_lines(ty, "r", "tmp", "")  # what is refused there
            return ["  let n ← rdU32 r err", *self.skip_all(ty[1], "r", "n")]
        if k == "opt":
            return ["  let tag ← rdU8 r err", "  SolanaM.require (tag <= 1) err", "  if tag == 1 then", *("  " + x for x in self.skip_one(ty[1]))]
        if self.T.fixed(ty) is not None and not self.T.validates(ty):
            return self.skip_all(ty, "r", 1)
        if k == "string":
            return ["  skipString r err"]
        if k == "named":
            return ["  let tag ← rdU8 r err", f"  SolanaM.require (tag.toUInt64 < {len(self.T.named(ty[1])['variants'])}) err"]
        if ty == ("prim", "bool"):
            return ["  let _ ← rdBool r err"]
        if k == "prim" and ty[1] in NAN:
            return [f"  let x ← rdU{8 * PRIM[ty[1]]} r err", f"  SolanaM.require ({not_nan(ty[1], 'x')}) err"]
        raise Unsupported(f"type {ty}")

    def skipper(self, ty):
        """The prefix of `skip` and `skipN` for this type; what they need comes before the type now written."""
        struct = ty[0] == "named" and self.T.named(ty[1])["variants"] is None
        word = lambda t: {"prim": lambda: t[1], "named": lambda: t[1], "arr": lambda: f"arr{t[2]}_{word(t[1])}"}.get(t[0], lambda: "_".join([t[0], *map(word, t[1:])]))()
        name = ty[1] if struct or self.T.data(ty) else f"Elements.{word(ty)}"
        if name not in self.skippers and not (struct and self.T.validates(ty)):
            self.skippers.add(name)
            if self.T.data(ty):
                self.skips += self.skip_values(name)
                body = ["  let tag ← rdU8 r err", f"  SolanaM.require (tag.toUInt64 < {len(self.T.named(name)['variants'])}) err", f"  {name}.skipValues r err tag.toUInt64"]
            else:
                body = self.skip_fields(name) if struct else self.skip_one(ty)
            self.skips += [f"@[noinline] def {name}.skip (r : Ptr) (err : UInt64) : SolanaM Unit := do", *body, "", *self.skip_loop(name)]
        return name

    def skip_values(self, name):
        """What follows the tag of an enum."""
        variants, L = self.T.named(name)["variants"], []
        for i, (_, fs) in enumerate(variants):
            if fs:
                L += [f"  {'else ' if L else ''}if tag == {i} then", *("  " + x for f in fs for x in self.skip_one(parse_ty(f["ty"])))]
        holds = lambda fs: "" if not fs else f"({', '.join(f['ty'] for f in fs)})" if fs[0]["name"] == "0" else " { " + ", ".join(f"{f['name']}: {f['ty']}" for f in fs) + " }"
        return [f"/-- `{name}`: [0] the variant, [8] a pointer to its values as Borsh writes them, [16] their bytes.",
                *(f"    {i}: {v}{holds(fs)}".replace(" < ", "<").replace(" >", ">") for i, (v, fs) in enumerate(variants)),
                "    Checks the values of the variant `tag`, and passes them. -/",
                f"@[noinline] def {name}.skipValues (r : Ptr) (err tag : UInt64) : SolanaM Unit := do", *L, ""]

    def skip_loop(self, name):
        return [f"def {name}.skipN (r : Ptr) (err : UInt64) (n : UInt64) : SolanaM Unit := do",
                "  if h : n = 0 then return ()", "  else",
                f"    {name}.skip r err", f"    {name}.skipN r err (n - 1)",
                "termination_by n.toNat", "decreasing_by exact fuel_dec h", ""]

    def size_parts(self, ty, o):
        k = ty[0]
        f = self.T.fixed(ty)
        if f is not None and k != "named":
            return f, []
        if k in ("vec", "string"):
            return 4, [f"(← loadU64 rec {o + 16})"]
        if k == "opt":
            fi = self.T.fixed(ty[1])
            if fi is None:
                # `Option<String>`, `Option<Vec<T>>`, …: the value's cells follow the tag cell. A
                # product, not an `if`: Lean lifts no `(← …)` out of an `if` branch (the cells of
                # a `None` are read and multiplied by 0)
                a, d = self.size_parts(ty[1], o + 8)
                return 1, [f"((if (← loadU64 rec {o}) == 1 then 1 else 0) * ({' + '.join([str(a)] + d)}))"]
            return 1, [f"(if (← loadU64 rec {o}) == 1 then {fi} else 0)"]
        if k == "named":
            if f is not None:
                return f, []
            if self.T.data(ty):
                return 1, [f"(← loadU64 rec {o + 16})"]
            lay, _ = self.T.layout(ty[1])
            a, d = 0, []
            for _, t2, o2 in lay:
                x, y = self.size_parts(t2, o + o2)
                a += x
                d += y
            return a, d
        raise Unsupported(f"size of {ty}")

    def detach_lines(self, ty, o):
        """Copy what the cells at `rec + o` point to."""
        k = ty[0]
        if k in ("vec", "string") or self.T.data(ty):
            return [f"  detachCell (rec + {o + 8 * (k == 'named')}) (← loadU64 rec {o + 16})"]
        if k in ("pubkey", "arr"):
            return [f"  detachCell (rec + {o}) {self.T.fixed(ty)}"]
        inner = self.detach_lines(ty[1], o + 8) if k == "opt" else []
        if inner:
            return [f"  if (← loadU64 rec {o}) == 1 then", *("  " + x for x in inner)]
        if k == "named" and self.T.named(ty[1])["variants"] is None:
            return [x for _, t2, o2 in self.T.layout(ty[1])[0] for x in self.detach_lines(t2, o + o2)]
        return []

    def write_lines(self, ty, w, src, unwrap=False):
        """`unwrap`: a NaN is a panic (events, results), not `AccountDidNotSerialize`. Before Anchor 1.0 it
        always is: Borsh 0.x asserts."""
        k = ty[0]
        if k == "prim":
            sz = PRIM[ty[1]]
            fn = {1: "wrU8", 2: "wrU16", 4: "wrU32", 8: "wrU64"}.get(sz)
            if ty[1] in NAN:
                ok = not_nan(ty[1], f"(← loadU64 ({src}) 0)")
                return [f"  if !({ok}) then rustPanic" if unwrap or not self.anchor.startswith("1.") else f"  requireA ({ok}) {self.err('accountDidNotSerialize')}", f"  {fn} {w} (← loadU64 ({src}) 0)"]
            if fn:
                return [f"  {fn} {w} (← loadU64 ({src}) 0)"]
            return [f"  wrU64 {w} (← loadU64 ({src}) 0)", f"  wrU64 {w} (← loadU64 ({src}) 8)"]
        check, data = [], self.T.data(ty)
        if (k in ("arr", "vec") or data) and self.T.floats(ty):  # the handler's bytes, copied: they may hold a NaN
            if unwrap:
                raise Unsupported(f"floats in an array, a vector or an enum of an event or of a result, where a NaN panics: {ty}")
            if not self.anchor.startswith("1."):
                raise Unsupported(f"floats in an array, a vector or an enum, where a NaN panics: {ty}")
            end, err = self.T.fixed(ty) if k == "arr" else f"(← loadU64 ({src}) 16)", f"(aerr {self.err('accountDidNotSerialize')})"
            at = f"(← loadU64 ({src}) {8 if data else 0})"
            check = ["  let r ← stackAlloc 24", f"  rdInit r {at} ({at} + {end})",
                     *([f"  {self.skipper(ty)}.skipValues r {err} (← loadU64 ({src}) 0)"] if data else
                       self.skip_all(ty[1], "r", ty[2] if k == "arr" else f"(← loadU64 ({src}) 8)", err))]
        if k in ("pubkey", "arr"):
            return [*check, f"  wrBytesKeep {w} (← loadU64 ({src}) 0) {self.T.fixed(ty)}"]
        if k in ("vec", "string"):
            return [*check, f"  wrU32 {w} (← loadU64 ({src}) 8)", f"  wrBytesKeep {w} (← loadU64 ({src}) 0) (← loadU64 ({src}) 16)"]
        if k == "opt":
            inner = self.write_lines(ty[1], w, f"{src} + 8", unwrap)
            return [f"  wrU8 {w} (← loadU64 ({src}) 0)", f"  if (← loadU64 ({src}) 0) == 1 then"] + ["  " + x for x in inner]
        if k == "named":
            d = self.T.named(ty[1])
            if d["variants"] is not None:
                values = [f"  wrBytesKeep {w} (← loadU64 ({src}) 8) (← loadU64 ({src}) 16)"] if data else []
                return [*check, f"  wrU8 {w} (← loadU64 ({src}) 0)", *values]
            lay, _ = self.T.layout(ty[1])
            out = []
            for _, t2, o in lay:
                out += self.write_lines(t2, w, f"{src} + {o}", unwrap)
            return out
        raise Unsupported(f"write {ty}")

    # --- contexts ---
    def scope(self, struct, at="", first=0):
        """A struct of accounts as its `try_accounts` goes through it. `accounts`: every account it takes, in order,
        those of the structs in it too, each with its view and its name in the context (`cell`: `pay_house`);
        `own`: its own; `within`: the structs in it; `named`: what its constraints can name (`house`, `pay.house`)."""
        name = (struct or "").split("::")
        acc = self.m["accounts"].get(name[-1]) if "another_crate" not in name else None
        if acc is None:
            raise Unsupported(f"accounts struct {struct}")
        out = {"struct": name[-1], "at": at, "ix_args": acc.get("ix_args") or [], "fields": acc["fields"], "accounts": [], "own": [], "within": {}}
        for f in acc["fields"]:
            if f["kind"] == "Composite":
                if self.prof_name == "0.14":
                    raise Unsupported(f"a struct of accounts in another, `{f['inner']}` (0.14)")
                inner = out["within"][f["name"]] = self.scope(f["inner"], f"{at}{f['name']}_", first + len(out["accounts"]))
                out["accounts"] += inner["accounts"]
            else:
                x = {**f, "view": f"a{first + len(out['accounts'])}", "at": at, "cell": at + f["name"]}
                out["own"].append(x)
                out["accounts"].append(x)
        out["named"] = out["own"] + [{**f, "name": f"{n}.{f['name']}"} for n, x in out["within"].items() for f in x["named"]]
        out["structs"] = {*out["within"], *(f"{n}.{y}" for n, x in out["within"].items() for y in x["structs"])}
        return out

    def resized(self, scope):
        """The accounts with a `realloc`, in the order they are resized: those of a struct before its parent's."""
        return [f for x in scope["within"].values() for f in self.resized(x)] + [f for f in scope["own"] if any(c["kind"] == "realloc" for c in f["constraints"])]

    def decodes(self, ix, scope, taken=0):
        """The structs of accounts whose `#[instruction(..)]` are not the instruction's next arguments (`taken` are before):
        they are decoded from the data again, as Anchor does for all."""
        same = lambda a, b: re.sub(r"\s", "", a["ty"]) == re.sub(r"\s", "", b["ty"])
        seen, left = scope["ix_args"], ix["args"][taken:]
        own = len(seen) > len(left) or not all(map(same, seen, left))
        if own and taken:
            raise Unsupported(f"#[instruction({', '.join(a['name'] + ': ' + a['ty'] for a in seen)})] of `{scope['struct']}` after {taken} arguments of `{ix['name']}`, decoded by the struct around it")
        inner = [y for x in scope["within"].values() if x["ix_args"] or x["within"] for y in self.decodes(ix, x, taken + len(seen))] if not own else []
        if own and any(x["ix_args"] for x in self.inside(scope)):
            raise Unsupported(f"#[instruction(..)] of a struct in `{scope['struct']}`, whose own are not the arguments of `{ix['name']}`")
        return [scope["at"]] * own + inner

    def inside(self, scope):
        return [y for x in scope["within"].values() for y in (x, *self.inside(x))]

    def ctx_layout(self, ix):
        """Cells of an instruction's context: accounts, decoded records, arguments, bumps, result."""
        scope = self.scope(ix["accounts"])
        lay, off, cells = {}, 0, [f["cell"] for f in scope["accounts"]]
        if twice := {x for x in cells if cells.count(x) > 1}:
            raise Unsupported(f"two accounts of `{ix['accounts']}` would be `{min(twice)}`")
        for name in cells:
            lay[name] = off
            off += 8
        for f in scope["accounts"]:
            rt = self.record_type(f)
            if rt:
                lay[f["cell"] + "Rec"] = off
                off += self.T.layout(rt)[1] or 8
        for a in ix["args"]:
            lay["arg_" + a["name"]] = off
            off += 8 * self.T.cells(parse_ty(a["ty"]))
        own = self.decodes(ix, scope)
        for x in (scope, *self.inside(scope)):
            for a in x["ix_args"] if x["at"] in own else ():
                lay[f"again_{x['at']}{a['name']}"] = off
                off += 8 * self.T.cells(parse_ty(a["ty"]))
        for f in scope["accounts"]:
            if any(c["kind"] == "seeds" or (c["kind"] == "init" and c.get("seeds")) for c in f["constraints"]):
                lay["bump_" + f["cell"]] = off
                off += 8
        resized = self.resized(scope)
        for f in resized if len(resized) > 1 else []:  # 1 once this field's `realloc` changed the size
            lay["resized_" + f["cell"]] = off
            off += 8
        if ix.get("returns"):  # `T` of `Result<T>`: the handler writes it
            if "returned" in lay:
                raise Unsupported(f"an account named `returned` in `{ix['accounts']}`, and a result of `{ix['name']}`")
            lay["returned"] = off
            off += 8 * self.T.cells(parse_ty(ix["returns"])) or 8
        return lay, off

    def unknown_account(self, name):
        return Unsupported(f"Account<{name}>" + (f": {self.T.ambiguous[name]}" if name in self.T.ambiguous else ""))

    def record_type(self, f):
        if f["kind"] == "Account" and self.T.defs.get(f["inner"], {}).get("zero_copy"):
            raise Unsupported(f"Account<{f['inner']}> of a zero-copy type")
        if f["kind"] in ("Account", "ProgramAccount") and f["inner"] in {t["name"] for t in self.acct_types()}:
            return f["inner"]
        if f["kind"] == "Account" and self.T.defs.get(f["inner"], {}).get("attr") == "builtin":
            return f["inner"]
        return None

    def contexts(self):
        L = ["/-! ### Instruction contexts (cells at `ctx`) -/", ""]
        for ix in self.m["instructions"]:
            n = camel(ix["name"])
            with self.told(ix["accounts"]):
                lay, size = self.ctx_layout(ix)
                scope = self.scope(ix["accounts"])
                options = [f["cell"] for f in scope["accounts"] if f.get("optional")]
                inner = [f"`{x}`: {f['inner']}" for x, f in ((f["name"], f) for f in scope["fields"]) if f["kind"] == "Composite"]
                L.append(f"/-- `{ix['name']}` ({ix['accounts']})." + (f" 0 for `None`, the rest of their cells unset: {', '.join(options)}." if options else "")
                         + (f" Structs of accounts, whose names their accounts take: {', '.join(inner)}." if inner else "") + " -/")
                for k, o in lay.items():
                    L.append(f"abbrev Ctx{n}.{k} : UInt64 := {o}")
                L.append(f"abbrev Ctx{n}.size : UInt64 := {max(size, 8)}")
                L.append("")
        return L

    # --- expressions ---
    def lower(self, e, env, pre, want=None):
        """Lower an expression to (lean, kind); kind ∈ u64, bool, key (32-byte pointer),
        bytes (pointer, length), acct (AccountView), optacct (the same, 0 for `None`), opt (cells: base, offset, type),
        enum (tag, pointer to its values, type), struct (cells: base, offset, type), encoded (pointer to a struct as Borsh
        writes it, type), vec (pointer, count, bytes, type),
        tuple (values), ok (the value of an `Ok`), never (left with an error). `pre` collects statements. With `want="bool"`, the cell of a `bool` (0 or 1) is one."""
        x, kd = self.lower_as_is(e, env, pre, want)
        return (f"({x} != 0)", "bool") if want == "bool" and kd == "u64" and getattr(x, "ty", None) == "bool" else (x, kd)

    def lower_as_is(self, e, env, pre, want):
        k = e[0]
        if env.get("tried") and k not in ("try", "fn", "call", "if", "match", "let", "require"):
            env = {**env, "tried": False}  # `tried`: an `Err` here is one of the instruction (`f(x)?`)
        calm = {**env, "tried": False}
        if k in ("field", "call", "try"):
            opened, env = self.opened(e, env, pre)
            if opened is not e:
                return self.lower(opened, env, pre, want)
        if k == "index" and e[2][0] == "range":
            return self.part(self.bytes_of(e[1], env, pre), e[2], env, pre), "bytes"
        if k in ("field", "index", "try", "un", "lowered") and (at := self.in_memory(e, env, pre)):
            return self.memory_value(*at, want)
        if k == "lowered":
            return e[1], e[2]
        if k == "int":
            return self.int_value(e[1], e[2])
        if k == "size_of":
            n = self.rust_size(e[1])
            return Num(n, "usize", n, n), "u64"
        if k == "if":
            c, kd = self.lower(e[1], calm, pre, "bool")
            if kd != "bool":
                raise Unsupported(f"`if` on {kd}")
            return self.choose(c, *(lambda p, x=x: self.lower(x, env, p, want) for x in e[2:4]), pre)
        if k == "match":
            return self.match(e[1], e[2], env, pre, want)
        if k == "let":
            return self.lower(replaced(e[4], self.let(e[1], e[2], e[3], calm, pre)), env, pre, want)
        if k == "require":
            if not env.get("exits", True):
                raise Unsupported(f"{e[1]}! in a function called without `?`")
            op = {"require": None, "require_keys_eq": "==", "require_eq": "==", "require_keys_neq": "!=", "require_neq": "!=", "require_gt": ">", "require_gte": ">="}.get(e[1], "")
            if op == "" or len(e[2]) != (2 if op is None else 3):
                raise Unsupported(f"{e[1]}! of {len(e[2])} arguments")
            fail = self.error_of(("error", e[2][-1], e[4]))
            if op is None:
                c, kd = self.lower(e[2][0], calm, pre, "bool")
                if kd != "bool":
                    raise Unsupported(f"require! on {kd}")
                pre.append(f"  SolanaM.require {c} {fail}")
            else:
                self.require_two(e[1], op, *e[2][:2], fail, calm, pre)
            return self.lower(e[3], env, pre, want)
        if k == "panic":
            pre.append("  rustPanic")
            return None, "never"
        if k == "tuple":
            return [self.lower(x, env, pre) for x in e[1]], "tuple"
        if k == "bytes" or k == "arr" and e[1] and all(x[0] == "int" and x[1] < 256 and x[2] in (None, "u8") for x in e[1]):
            b = e[1] if k == "bytes" else self.const_bytes(e)
            v = fresh("lit", pre)
            pre.append(f"  let {v} ← stackAlloc {max(8, (len(b) + 7) // 8 * 8)}")
            for i in range(0, len(b), 8):
                pre.append(f"  storeU64 {v} {i} {hx(u64le(b[i:i + 8].ljust(8, b'\0')))}")
            return (v, str(len(b))), "bytes"
        if k == "un" and e[1] == "&":
            return self.lower(e[2], env, pre, want)
        if k == "cast":
            x, kd = self.lower(e[1], env, pre)
            ty = e[2]
            if kd == "enum":
                x, kd = self.discriminant(x), "u64"
            if kd == "bool":
                x, kd = Num(f"(if {x} then 1 else 0)", "u8", 0, 1), "u64"
            if kd == "wide" and ty in WIDE:
                return Wide(x, ty), kd
            if kd == "wide":  # its low bits
                x, kd = Num(x[0], "u64"), "u64"
            if kd != "u64" or not isinstance(x, Num) or x.ty is None and x.lo != x.hi or ty not in INTS:
                raise Unsupported(f"{getattr(x, 'ty', None) or kd} as {ty}")
            if ty in WIDE:  # a negative one keeps its sign
                if x.lo == x.hi:
                    return widen(Num(x, None, x.lo, x.hi), ty), "wide"
                x = self.once(x, kd, pre, cells=True) if x.lo < 0 else x
                return Wide((x, f"(if {x} < 0x8000000000000000 then 0 else 0xffffffffffffffff)" if x.lo < 0 else "0"), ty), "wide"
            if (0 if ty in UNSIGNED else -SIGNED[ty] - 1) <= x.lo and x.hi <= {**UNSIGNED, **SIGNED}[ty]:
                return Num(x, ty, x.lo, x.hi), "u64"
            if ty in SIGNED and PRIM.get(ty, 8) < 8:
                return Num(f"(signExt {8 * PRIM[ty]} {x})", ty), "u64"
            return Num(x if PRIM.get(ty, 8) == 8 else f"({x} &&& {hx(UNSIGNED[ty])})", ty), "u64"
        if k == "try":  # `expr?`: the lowered helpers fail with the error themselves
            x = e[1]
            if not env.get("exits", True):
                raise Unsupported("`?` in a function called without `?`")
            if x[0] == "call" and x[2] in ("ok_or", "ok_or_else", "map_err") and len(x[3]) == 1:
                fail = x[3][0]
                if x[2] != "ok_or":
                    fail = fail[2] if fail[0] == "closure" else None
                v, kd = self.lower(x[1], calm, pre)
                if kd != "opt" or fail is None:
                    raise Unsupported(f"{x[2]} on {kd}")
                pre.append(f"  SolanaM.require ((← loadU64 {v[0]} ({v[1]})) == 1) {self.error_of(fail)}")
                return self.cell_value_at(v[0], f"{v[1]} + 8", v[2], want)
            v, kd = self.lower(x, {**env, "tried": True}, pre, want)
            if kd == "ok":
                return v
            if kd != "never" and not (x[0] == "call" and x[2] == "programdata_address"):
                raise Unsupported(f"`?` on {kd}")  # of an option: it would leave the function with `None`
            return v, kd
        if k == "un" and e[1] == "!":
            x, kd = self.lower(e[2], env, pre, want="bool")
            if kd != "bool":
                raise Unsupported("`!` on an integer (bitwise not)")
            return f"(!{x})", "bool"
        if k == "un" and e[1] == "-":
            if e[2][0] == "int":  # `-5`, and `-128i8`, whose `128` alone does not fit
                return self.int_value(-e[2][1], e[2][2])
            x, kd = self.lower(e[2], env, pre)
            if kd != "u64" or getattr(x, "ty", None) not in SIGNED:
                raise Unsupported(f"`-` on {getattr(x, 'ty', None) or kd}")
            return self.arith("-", int_num(0, x.ty), x, pre), "u64"
        if k == "path":
            p = e[1]
            within = {"crate", "self", "super", *(self.m.get("modules") or [])}
            if len(p) > 1 and p[-1] == "INIT_SPACE" and {*p[:-2]} <= within and self.T.defs.get(p[-2], {}).get("init_space"):
                n = self.T.init_space(("named", p[-2]))
                return Num(n, "usize", n, n), "u64"
            if p[-1] == "None" and p[:-1][-1:] in ([], ["Option"], ["COption"]):
                return None, "none"
            if p == ["__program_id"]:  # Anchor's own name for the program's id, that 1.x hides
                return self.key_on_stack("crate::ID", pre), "key"
            if p in (["true"], ["false"]):
                return ("true" if p[0] == "true" else "false"), "bool"
            if len(p) == 1 and p[0] in env["accounts"]:
                return env["accounts"][p[0]], "optacct" if p[0] in env["optional"] else "acct"
            if len(p) == 1 and p[0] in env["args"]:
                return self.arg_value(p[0], env)
            if len(p) > 1 and self.foreign(p) and p[-1] != "ID" and not self.const(p):
                raise Unsupported(f"name {'::'.join(p)} of another crate")
            if len(p) > 1 and p[-2] in self.T.ambiguous:
                raise Unsupported(f"{p[-2]}: {self.T.ambiguous[p[-2]]}")
            if len(p) > 1 and (of := self.T.defs.get(p[-2])) and of["variants"] is not None and (at := next((i for i, v in enumerate(of["variants"]) if v[0] == p[-1]), None)) is not None:
                if of["variants"][at][1]:
                    raise Unsupported(f"{p[-2]}::{p[-1]} without its values")
                return (str(at), None, p[-2]), "enum"
            name = "::".join(p)
            # a known address (`spl_token::native_mint::ID`, the program's `ID`), or a constant one
            c = None if p[-1] == "ID" else self.const(p)
            if p[-1] == "ID" or c and c.get("ty", "").replace(" ", "") == "Pubkey":
                return self.key_on_stack(name, pre), "key"
            if c:
                expr = c["expr"]
                if len(p) >= 2 and self.m["consts"].get(name) is c:
                    # an associated constant (`GlobalConfig::SIZE`): `Self` is its type
                    expr = re.sub(r"\bSelf\b", p[-2], expr)
                x, kd = self.lower(Parser(expr).parse(), env, pre, want)
                if kd in ("u64", "wide"):
                    ty = c.get("ty", "").replace(" ", "")
                    if ty in WIDE:
                        return widen(x, ty), "wide"
                    if ty not in INTS or not isinstance(x, Num) or x.ty not in (None, ty):
                        raise Unsupported(f"constant {name} of type {ty}")
                    x = Num(x, ty, x.lo, x.hi)
                return x, kd
            raise Unsupported(f"name {name}")
        if k == "un" and e[1] == "*":  # of a reference
            if self.derefs(t := self.static_type(e[2], env)):
                raise Unsupported(f"`*` on {t[1]}, which gives another value")
            x, kd = self.lower(e[2], env, pre, want)
            if kd not in ("key", "u64", "wide", "bool", "bytes", "opt", "vec", "enum", "struct", "encoded"):
                raise Unsupported(f"expression {e}")
            return x, kd
        if k == "field":
            base, f = e[1], e[2]
            if base[0] in ("fn", "call", "lowered", "try", "if", "match", "let", "tuple") and f in ("0", "1", "2", "3") and not self.struct_at(base, env):
                x, kd = self.lower(base, env, pre)
                if kd == "encoded":
                    return self.encoded_field(*x, f, pre)
                if kd == "tuple" and int(f) < len(x):
                    return x[int(f)]
                if kd == "bytes" and x[1] == "32" and f == "0":  # a `Hash`
                    return x, kd
                if kd != "pda" or f not in "01":
                    raise Unsupported(f"field {f}")
                return x[int(f)], ("key", "u64")[int(f)]
            if base[0] == "path" and len(base[1]) == 1 and base[1][0] in env["optional"]:
                raise Unsupported(f"field {f} of the optional account {base[1][0]}")
            if self.sysvar_get(base) == "Clock" and f in SYSVARS["Clock"][3]:
                off, ty = SYSVARS["Clock"][3][f]
                v = fresh("clk", pre)
                pre.append(f"  let {v} ← clockWord {off}")
                return Num(v, ty), "u64"
            if f in ("owner", "is_signer", "is_writable", "executable") and (a := self.account_info(base, env)):
                if f == "owner":
                    return f"(AccountView.ownerPtr {a})", "key"
                return f"(← AccountView.{ {'is_signer': 'isSigner', 'is_writable': 'isWritable', 'executable': 'isExecutable'}[f]} {a})", "bool"
            if base[0] == "call" and base[2] == "to_account_info":
                base = base[1]
                if f != "key":  # never a field of the account's record
                    raise Unsupported(f"AccountInfo.{f}")
                return self.lower(("call", base, "key", []), env, pre)
            # a field of an SPL token account or mint (`Account` / `InterfaceAccount` of
            # `TokenAccount` / `Mint`): its bytes in the account's data, spl's layout
            if base[0] == "path" and len(base[1]) == 1 and base[1][0] in env["accounts"]:
                spl = self.spl_kind(env, base[1][0])
                held = SPL_FIELDS[spl] if spl else next((SYSVARS[x["inner"]][3] for x in env["fields"] if x["name"] == base[1][0] and x["kind"] == "Sysvar"
                                                         and x["inner"] in SYSVARS), {})
                if f in held:
                    off, ty = held[f]
                    a = env["accounts"][base[1][0]]
                    if ty == "key":
                        return f"(AccountView.dataPtr {a} + {off})", "key"
                    if ty == "copt":  # the cells of an option: its tag, a pointer to the key
                        v = fresh("co", pre)
                        pre += [f"  let {v} ← stackAlloc 16", f"  storeU64 {v} 0 (← loadU32 (AccountView.dataPtr {a}) {off}).toUInt64",
                                f"  storeU64 {v} 8 (AccountView.dataPtr {a} + {off + 4})"]
                        return (v, "0", ("pubkey",)), "opt"
                    if ty == "bool":
                        return f"((← loadU8 (AccountView.dataPtr {a}) {off}) != 0)", "bool"
                    if ty == "u8":
                        return Num(f"(← loadU8 (AccountView.dataPtr {a}) {off}).toUInt64", "u8"), "u64"
                    return Num(f"(← loadU64 (AccountView.dataPtr {a}) {off})", ty), "u64"
            # a field of a struct argument (`#[instruction(payload: Payload)]`), or of a nested
            # struct field: cells at a known offset of the context
            rec = self.struct_at(base, env)
            if rec and not (base[0] == "path" and len(base[1]) == 1 and base[1][0] in env["records"]):
                rt, off = rec
                lay, _ = self.T.layout(rt)
                for fn, ty, o in lay:
                    if fn == f:
                        return self.cell_value(f"{off} + {o}", ty, want)
            if base[0] == "path" and len(base[1]) == 1 and base[1][0] in env["records"]:
                acc = base[1][0]
                rt, off = env["records"][acc]
                lay, _ = self.T.layout(rt)
                for fn, ty, o in lay:
                    if fn == f:
                        cell = f"(← loadU64 ctx ({off} + {o}))"
                        if ty[0] == "pubkey":
                            return cell, "key"
                        if ty[0] == "prim":
                            if ty[1] == "bool" and want == "bool":
                                return f"({cell} != 0)", "bool"  # a `bool` cell holds 0 or 1
                            if ty[1] in WIDE:
                                return self.cell_value(f"{off} + {o}", ty)
                            return num_cell(cell, ty[1]), "u64"
                        if ty[0] == "arr" and ty[1] == ("prim", "u8"):
                            return (cell, str(ty[2])), "bytes"  # `[u8; N]`: a pointer to its bytes
                        return self.cell_value(f"{off} + {o}", ty, want)
            if (t := self.static_type(base, env)) and t[0] == "named" and not rec:
                x, kd = self.lower(base, env, pre)
                if kd == "encoded":
                    return self.encoded_field(*x, f, pre)
            if f == "key":  # `AccountInfo.key`, unless the account's record has a field `key`
                x, kd = self.lower(base, env, pre)
                if kd == "acct":
                    return f"(AccountView.keyPtr {x})", "key"
            raise Unsupported(f"field {f}")
        if k == "index":
            return self.element(e, env, pre, want)
        if k == "filled":
            return self.fill(*e[1:], env, pre), "bytes"
        if k == "call":
            base, meth = e[1], e[2]
            if base[0] in ("call", "fn", "if", "match", "try") and meth in self.methods and not self.static_type(base, env):
                base = ("lowered", *self.lower(base, calm, pre))
            if own := self.own_method(base, meth, env):
                return self.follow(*own, e[3], env, pre, want, this=base)
            env = calm
            if meth not in NOT_THROUGH and (given := self.through(base, env, pre)):
                return self.lower(("call", given, meth, e[3]), env, pre, want)
            if meth in OPTION_FNS and len(e[3]) == OPTION_FNS[meth][0]:
                fns = [x if x[0] == "closure" else ("closure", ["x"], ("fn", x[1], [("path", ["x"])])) if x[0] == "path" else None for x in e[3]]
                if meth == "map_or":
                    fns[0], e = ("",), (*e[:3], [("lowered", *self.lower(e[3][0], env, pre)), e[3][1]])
                if None in fns:
                    raise Unsupported(f"{meth} of something else than a function")
                some, none = OPTION_FNS[meth][1](e[3], fns)
                return self.match(base, [(("variant", ["Some"], [(0, ("bind", some[0]))]), None, some[1]), (("wild",), None, none)], env, pre, want)
            if meth in ("any", "all", "count", "sum") and (of := self.elements(base, env, pre)):
                return self.loop(meth, *of, e[3], env, pre)
            if meth == "contains" and len(e[3]) == 1 and base[0] != "range" and (of := self.elements(base, env, pre)):
                x = ("lowered", *self.lower(e[3][0], env, pre))
                return self.loop("any", *of, [("closure", ["it"], ("bin", "==", ("path", ["it"]), x))], env, pre)
            if meth in ("get", "first", "last") and len(e[3]) == (meth == "get") and (of := self.elements(base, env, pre)):
                return self.element_or_none(meth, of[0], e[3], env, pre)
            if meth == "is_empty" and not e[3]:
                return self.lower(("bin", "==", ("call", base, "len", []), ("int", 0, None)), env, pre)
            if meth in NUM_FNS and len(e[3]) == 1:
                return self.num_method(meth, base, e[3][0], env, pre)
            if meth == "contains" and base[0] == "range" and len(e[3]) == 1:
                x = ("lowered", *self.lower(e[3][0], env, pre))
                return self.lower(("bin", "&&", ("bin", "<=", base[1], x), ("bin", "<=" if base[3] else "<", x, base[2])), env, pre)
            if meth in ("to_account_info", "as_ref", "as_slice", "[..]", "as_bytes", "into_bytes", "clone", "deref", "borrow"):
                return self.lower(base, env, pre, want)
            if meth in ("key", "to_bytes"):
                x, kd = self.lower(base, env, pre)
                if kd == "acct" and meth == "key":
                    return f"(AccountView.keyPtr {x})", "key"
                if kd == "key" and meth == "key":
                    return x, "key"
                if kd == "key" and meth == "to_bytes":
                    return (x, "32"), "bytes"
                if kd == "bytes" and meth == "to_bytes" and x[1] == "32":  # a `Hash`
                    return x, kd
            if meth == "to_string" and not e[3]:  # of an integer, in decimal
                x, kd = self.lower(base, env, pre)
                ty = getattr(x, "ty", None)
                if ty not in UNSIGNED and ty not in SIGNED:
                    raise Unsupported(f"to_string of a value of type {ty or kd}")
                v = fresh("text", pre)
                pre.append(f"  let {v} ← stackAlloc 24")
                n = fresh("n", pre)
                pre.append(f"  let {n} ← fmt{'I' if ty in SIGNED else 'U'}64 {v} 0 ({x})")
                return (v, n), "bytes"
            if meth == "to_be_bytes":
                x, kd = self.lower(base, env, pre)
                ty = getattr(x, "ty", None)
                if ty not in UNSIGNED and ty not in SIGNED and kd != "wide":
                    raise Unsupported(f"to_be_bytes of a value of type {ty or kd}")
                words = [(x[1], 8), (x[0], 8)] if kd == "wide" else [(x, PRIM.get(ty, 8))]  # `usize`: 8 on the sBPF target
                v, at = fresh("be", pre), 0
                pre.append(f"  let {v} ← stackAlloc {8 * len(words)}")
                for word, w in words:  # the most significant byte first
                    n = fresh("n", pre)
                    pre.append(f"  let {n} : UInt64 := {word}")
                    pre += [f"  storeU8 {v} {at + i} ({n} >>> {8 * (w - 1 - i)}).toUInt8" for i in range(w)]
                    at += w
                return (v, str(at)), "bytes"
            if meth == "to_le_bytes":
                # as many bytes as the integer's Rust type has (`u8` → 1, …); the first bytes of
                # a little-endian u64 are those of the narrower value
                x, kd = self.lower(base, env, pre)
                if kd == "wide":
                    v = fresh("le", pre)
                    pre += [f"  let {v} ← stackAlloc 16", f"  storeU64 {v} 0 {x[0]}", f"  storeU64 {v} 8 {x[1]}"]
                    return (v, "16"), "bytes"
                ty = getattr(x, "ty", None)
                if ty not in UNSIGNED and ty not in SIGNED:
                    raise Unsupported(f"to_le_bytes of a value of type {ty or kd}")
                w = PRIM.get(ty, 8)  # `usize`: 8 on the sBPF target
                v = fresh("le", pre)
                pre += [f"  let {v} ← stackAlloc 8", f"  storeU64 {v} 0 {x}"]
                return (v, str(w)), "bytes"
            if meth in ("is_some", "is_none", "unwrap"):
                x, kd = self.lower(base, env, pre)
                if kd == "ok" and meth == "unwrap":
                    return x
                if kd == "optacct" and meth != "unwrap":
                    return f"({x} {'!=' if meth == 'is_some' else '=='} 0)", "bool"
                if kd == "opt":
                    b, o, inner = x
                    if meth == "unwrap":  # a panic on `None`, as in Rust
                        pre.append(f"  if (← loadU64 {b} ({o})) != 1 then rustPanic")
                        return self.cell_value_at(b, f"{o} + 8", inner, want)
                    return f"((← loadU64 {b} ({o})) {'==' if meth == 'is_some' else '!='} 1)", "bool"
            if meth in ("unwrap_or", "unwrap_or_default"):
                x, kd = self.lower(base, env, pre)
                if kd == "opt" and (x[2] == ("pubkey",) or x[2][0] == "prim" and x[2][1] in (*UNSIGNED, *SIGNED, "bool")):
                    b, o, inner = x
                    some, k = self.cell_value_at(b, f"{o} + 8", inner, "bool" if inner == ("prim", "bool") else None)
                    if meth == "unwrap_or":
                        none, kn = self.lower(e[3][0], env, pre, "bool" if k == "bool" else None)
                        if kn == "u64":
                            num_types(some, none, "unwrap_or")
                    else:
                        none, kn = (self.key_on_stack("Pubkey::default()", pre), "key") if k == "key" else ("false" if k == "bool" else "0", k)
                    if kn != k:
                        raise Unsupported(f"unwrap_or of {k} and {kn}")
                    v = fresh("ok" if k == "bool" else "or", pre)
                    pre.append(f"  let {v} ← if (← loadU64 {b} ({o})) == 1 then pure {some} else pure {'(' + none + ')' if k == 'u64' else none}")
                    return Num(v, some.ty) if k == "u64" else v, k
            if meth == "lamports" and not e[3] and (a := self.account_info(base, env)) or meth == "get_lamports" and not e[3] and (a := self.account_info(base, env, True)):
                return Num(f"(← AccountView.lamports {a})", "u64"), "u64"
            if meth in ("data_len", "data_is_empty") and not e[3] and (a := self.account_info(base, env)):
                n = f"(← AccountView.dataLen {a})"
                return (Num(n, "usize", 0, 2**32), "u64") if meth == "data_len" else (f"({n} == 0)", "bool")
            if meth == "minimum_balance" and self.sysvar_get(base) == "Rent" and len(e[3]) == 1:
                x, kd = self.lower(e[3][0], env, pre)
                if kd != "u64" or not isinstance(x, Num) or x.ty not in (None, "usize") or x.hi > 2**32:
                    raise Unsupported("minimum_balance of any number")
                v = fresh("rent", pre)
                pre.append(f"  let {v} ← rentMinBalance ({x})")
                return Num(v, "u64"), "u64"
            if meth == "programdata_address":
                x, kd = self.lower(base, env, pre)
                if kd == "acct":
                    v = fresh("pda", pre)
                    pre += [f"  let {v} ← stackAlloc 16", f"  {self.unnamed(f'programDataAddress {x} {v}')}"]
                    return (v, "0", ("pubkey",)), "opt"
            if meth == "len" and base[0] == "path" and base[1][-1:] == ["DISCRIMINATOR"] and self.T.defs.get("::".join(base[1][-2:-1]), {}).get("attr") in ("account", "event"):
                t = self.T.defs[base[1][-2]]
                n = len(self.disc(t, t["attr"]))
                return Num(n, "usize", n, n), "u64"
            if meth == "len":
                x, kd = self.lower(base, env, pre)
                # a length is far below 2^32: the data comes from an instruction or an account
                if kd == "bytes":
                    n = int(x[1]) if x[1].isdigit() else None
                    return Num(x[1], "usize", n or 0, 2**32 if n is None else n), "u64"
                if kd == "vec":  # `Vec<T>::len()`: the element count
                    return Num(x[1], "usize", 0, 2**32), "u64"
            raise Unsupported(f"method {meth}")
        called, env = env, calm
        if k == "fn" and e[1] in (["Ok"], ["Err"]) and len(e[2]) == 1:
            if not called.get("tried"):
                raise Unsupported(f"{e[1][0]} without `?`")
            if e[1] == ["Ok"]:
                return self.lower(e[2][0], env, pre, want), "ok"
            pre.append(f"  SolanaM.fail {self.error_of(e[2][0])}")
            return None, "never"
        if k == "fn" and e[1][-2:] in (["cmp", "min"], ["cmp", "max"]) and e[1][0] in ("std", "core", "cmp") and len(e[2]) == 2 and "cmp" not in (self.m.get("modules") or []):
            return self.num_method(e[1][-1], *e[2], env, pre)
        if k == "fn" and len(e[1]) == 2 and e[1][0] in INTS and e[1][1] in ("from", "try_from") and len(e[2]) == 1:
            return self.convert(e[1][0], e[1][1] == "try_from", e[2][0], env, pre)
        if k == "fn" and e[1][-1] == "Some" and e[1][:-1][-1:] in ([], ["Option"], ["COption"]) and len(e[2]) == 1:
            return self.lower(e[2][0], env, pre), "some"
        if k == "fn" and e[1][-2:] == ["Pubkey", "default"] and not e[2]:
            return self.key_on_stack("Pubkey::default()", pre), "key"
        if k == "fn" and e[1][-2:] in (["Pubkey", "from"], ["Pubkey", "new_from_array"]) and len(e[2]) == 1:
            x, kd = self.lower(e[2][0], env, pre)
            if kd != "bytes" or x[1] != "32":
                raise Unsupported(f"{'::'.join(e[1])} of {kd}")
            return x[0], "key"
        if k == "fn":
            name = "::".join(e[1])
            if e[1][-1] == "id" and not e[2] and (len(e[1]) == 1 or "::".join(e[1][-2:]) not in self.m.get("fns", {})):
                return self.key_on_stack(name + "()", pre), "key"
            f, of = self.function(e[1])
            if len(e[1]) == 2 and e[1][0] in INTS and e[1][1] in ("from_be_bytes", "from_le_bytes") and len(e[2]) == 1:
                return self.int_of_bytes(e[1][0], e[1][1] == "from_be_bytes", e[2][0], env, pre)
            if not f and e[1][-2:] == ["Pubkey", "find_program_address"] and len(e[2]) == 2:
                return self.find_address(*e[2], env, pre), "pda"
            if not f and (algorithm := hash_of(e[1])) and len(e[2]) == 1:
                return self.hashed(algorithm, e[1][-1] == "hashv", e[2][0], env, pre), "bytes"
            if not f and e[1][0] == "spl_tlv_account_resolution" and e[1][-2:] == ["ExtraAccountMetaList", "size_of"] and len(e[2]) == 1:
                n = 16 + 35 * self.const_int(e[2][0])  # a discriminator and two lengths, then the metas
                return (Num(n, "usize", n, n), "u64"), "ok"
            if not f and e[1][-1] in ATA_FNS and len(e[2]) == ATA_FNS[e[1][-1]] and e[1][0] not in ("crate", "another_crate"):
                keys = [self.lower(x, env, pre) for x in e[2]]
                if any(kd != "key" for _, kd in keys):
                    raise Unsupported(f"call {name} of {[kd for _, kd in keys]}")
                if len(keys) == 2:
                    keys.append((self.key_on_stack("token::ID", pre), "key"))
                v = fresh("ata", pre)
                pre += [f"  let {v} ← stackAlloc 32", f"  ataAddress {' '.join(x for x, _ in keys)} {v}"]
                return v, "key"
            if f:
                return self.follow(f, of, e[2], called, pre, want)
            raise Unsupported(f"call {name}")
        if k == "arr" and len(e[1]) == 1:
            x, kd = self.lower(e[1][0], env, pre)
            if kd == "u64" and getattr(x, "ty", None) in ("u8", None):
                v = fresh("b", pre)
                pre += [f"  let {v} ← stackAlloc 8", f"  storeU8 {v} 0 ({x}).toUInt8"]
                return (v, "1"), "bytes"
        if k == "bin" and e[1] in ("&&", "||"):
            a, ka = self.lower(e[2], env, pre, want="bool")
            if ka != "bool":
                raise Unsupported(f"`{e[1]}` on {ka}")
            return self.then(a, e[1], lambda p: self.lower(e[3], env, p, want="bool"), pre), "bool"
        if k == "bin" and e[1] in ("<<", ">>", "&", "|", "^"):
            a, ka = self.lower(e[2], env, pre)
            b, kb = self.lower(e[3], env, pre)
            if ka == kb == "bool" and e[1] in "&|^":
                return f"({a} {dict(zip('&|^', ('&&', '||', '!=')))[e[1]]} {b})", "bool"
            if ka != "u64" or kb != "u64":
                raise Unsupported(f"`{e[1]}` on {ka} and {kb}")
            return self.bits(e[1], a, b), "u64"
        before = len(pre)
        if k == "bin" and e[1] in ("==", "!="):
            a, ka = self.lower(e[2], env, pre)
            b, kb = self.lower(e[3], env, pre)
            if ka == kb == "enum" and a[2] == b[2]:
                if self.T.defs[a[2]].get("own_eq") or all(x[1] or not x[0].isdigit() and self.T.data(("named", x[2])) for x in (a, b)):
                    raise Unsupported(f"`{e[1]}` of two {a[2]}")
                return f"({a[0]} {e[1]} {b[0]})", "bool"  # one of them holds no value: the tags say it all
            if ka in ("struct", "encoded") and kb in ("struct", "encoded") and a[-1] == b[-1]:  # `derive(PartialEq)`: field by field
                d = self.T.named(a[-1])
                if d.get("own_eq"):
                    raise Unsupported(f"`{e[1]}` of two {a[-1]}, which derives no `PartialEq`")
                a, b, same = ("lowered", a, ka), ("lowered", b, kb), ("path", ["true"])
                for f in reversed(d["fields"]):
                    one = ("bin", "==", ("field", a, f["name"]), ("field", b, f["name"]))
                    same = one if same == ("path", ["true"]) else ("bin", "&&", one, same)
                x, _ = self.lower(same, env, pre, "bool")
                return (x if e[1] == "==" else f"(!{x})"), "bool"
            if {ka, kb} == {"opt", "some"}:
                (ob, oo, inner), (x, kx) = (a, b) if ka == "opt" else (b, a)
                if inner == ("pubkey",) and kx in ("key", "acct"):
                    if kx == "acct":
                        x = f"(AccountView.keyPtr {x})"
                    test = f"pubkeyEq (← loadU64 {ob} ({oo} + 8)) {x}"
                elif inner[0] == "prim" and kx == "u64":
                    num_types(num_cell("", inner[1]), x, "option comparison")
                    test = f"pure ({num_cell(f'(← loadU64 {ob} ({oo} + 8))', inner[1])} == {x})"
                else:
                    raise Unsupported(f"option comparison {e}")
                v = fresh("oe", pre)
                pre += [f"  let {v} ← if (← loadU64 {ob} ({oo})) == 1 then do", f"      {test}", "    else pure false"]
                return (v if e[1] == "==" else f"(!{v})"), "bool"
            if ka == kb == "opt" and a[2] == b[2] and (a[2] == ("pubkey",) or a[2][0] == "prim" and a[2][1] not in WIDE):
                (p, i, of), (q, j, _) = a, b
                x, y = f"(← loadU64 {p} ({i} + 8))", f"(← loadU64 {q} ({j} + 8))"
                v, test = fresh("oe", pre), f"pubkeyEq {x} {y}" if of == ("pubkey",) else f"pure ({num_cell(x, of[1])} == {num_cell(y, of[1])})"
                pre += [f"  let {v} ← if (← loadU64 {p} ({i})) == 1 then do", f"      if (← loadU64 {q} ({j})) == 1 then {test} else pure false",
                        f"    else pure ((← loadU64 {q} ({j})) != 1)"]
                return (v if e[1] == "==" else f"(!{v})"), "bool"
            if {ka, kb} == {"opt", "none"}:
                ob, oo, _ = a if ka == "opt" else b
                return f"((← loadU64 {ob} ({oo})) {'!=' if e[1] == '==' else '=='} 1)", "bool"
            if {ka, kb} == {"bool", "u64"}:  # a `bool` cell next to a computed one
                (a, ka), (b, kb) = self.lower(("lowered", a, ka), env, pre, "bool"), self.lower(("lowered", b, kb), env, pre, "bool")
            e = ("bin", e[1], ("lowered", a, ka), ("lowered", b, kb))
        if k == "bin":
            op = e[1]
            a, ka = self.lower(e[2], env, pre)
            b, kb = self.lower(e[3], env, pre)
            if op in ("==", "!=") and "key" in (ka, kb) and {ka, kb} <= {"key", "acct"}:
                if ka == "acct":
                    a = f"(AccountView.keyPtr {a})"
                if kb == "acct":
                    b = f"(AccountView.keyPtr {b})"
                eq = f"pubkeyEq {a} {b}"
                for x, y in ((a, b), (b, a)):
                    if words := self.constant_key(y, pre, before):
                        eq = f"keyIs {x} {' '.join(words)}"
                        break
                return (f"(← {eq})" if op == "==" else f"(!(← {eq}))"), "bool"
            if op in ("<", "<=", ">", ">=") and ka == kb == "key":
                lt = f"(← pubkeyLt {a} {b})" if op in ("<", ">=") else f"(← pubkeyLt {b} {a})"
                return (lt if op in "<>" else f"(!{lt})"), "bool"
            if op in ("==", "!=") and {ka, kb} == {"bytes", "key"}:  # `k.as_ref() == x[..]`: 32 bytes
                a, b, ka, kb = (a, "32") if ka == "key" else a, (b, "32") if kb == "key" else b, "bytes", "bytes"
            if op in ("==", "!=") and ka == kb == "bytes":
                (p, n), (q, m) = a, b
                eq = f"(← bytesEq {p} {q} {n})" if n == m else f"(← sliceEq {p} {n} {q} {m})"
                return (eq if op == "==" else f"(!{eq})"), "bool"
            if op in ("==", "!=") and ka == kb == "bool":
                return f"({a} {op} {b})", "bool"
            if "wide" in (ka, kb) and {ka, kb} <= {"wide", "u64"}:
                return self.wide(op, a, b, pre)
            if ka == kb == "enum" and a[2] == b[2] and op in ("<", "<=", ">", ">="):  # by their numbers
                d = self.T.defs[a[2]]
                if not d.get("ordered") or d.get("discriminants") or self.T.data(("named", a[2])) or a[0].isdigit() and b[0].isdigit():
                    raise Unsupported(f"`{op}` of two {a[2]}")
                return f"({a[0]} {op} {b[0]})", "bool"
            if ka != "u64" or kb != "u64":
                raise Unsupported(f"`{op}` on {ka} and {kb}")
            if op in ("==", "!=", "<", "<=", ">", ">="):
                ty = num_types(a, b, f"`{op}`")
                if ty in SIGNED and op not in ("==", "!="):
                    fn = {"<": "sLt", "<=": "sLe", ">": "sGt", ">=": "sGe"}[op]
                    return f"({fn} ({a}) ({b}))", "bool"
                return f"({a} {op} {b})", "bool"
            if op in ("+", "-", "*", "/", "%"):
                return self.arith(op, a, b, pre), "u64"
        raise Unsupported(f"expression {e}")

    def then(self, a, op, right, pre, lazy=False):
        """`a && b` or `a || b`, where `right(statements)` lowers `b`: its statements (an `unwrap`, an option
        comparison, …) run only when Rust would evaluate it. `lazy`: so do its reads."""
        pre_b = Pre(pre)
        b, kb = right(pre_b)
        if kb != "bool":
            raise Unsupported(f"`{op}` on {kb}")
        if not pre_b and not (lazy and re.search(r"← (?!loadU64 (?:ctx|opt\d+|co\d+) )", b)):
            return f"({a} {op} {b})"
        v = fresh("sc", pre)
        body = ["    " + x for x in pre_b] + [f"      pure ({b} : Bool)"]
        if op == "&&":
            pre += [f"  let {v} ← if {a} then do"] + body + ["    else pure false"]
        else:
            pre += [f"  let {v} ← if {a} then pure true else do"] + body
        return v

    def choose(self, cond, first, second, pre):
        """The value of `first(statements)` when `cond`, else that of `second(statements)`; the statements of the
        other one do not run."""
        sides = []
        for f in (first, second):
            p = Pre(pre)
            sides.append((p, *f(p)))
        (pa, a, ka), (pb, b, kb) = sides
        if ka == kb == "never":
            raise Unsupported("an `if` that only fails")
        if not pa and not pb and (a, b) in (("true", "false"), ("false", "true")):
            return cond if a == "true" else f"(!{cond})", "bool"
        words, build = self.joined(b, kb, b, kb) if ka == "never" else self.joined(a, ka, a, ka) if kb == "never" else self.joined(a, ka, b, kb)
        one = len(words) == 1
        v = fresh("ok" if one and words[0][2] == "Bool" else "if", pre)
        if not one:
            pre.append(f"  let {v} ← stackAlloc {8 * len(words)}")

        def side(p, kd, i):
            lines = ["    " + x for x in p]
            if kd == "never" and one:
                lines.append(f"      pure ({'false' if words[0][2] == 'Bool' else 0} : {words[0][2]})")
            if kd != "never":
                lines += [f"      pure ({words[0][i]} : {words[0][2]})"] if one else [
                    f"      storeU64 {v} {8 * n} {w[i] if w[2] != 'Bool' else f'(if {w[i]} then 1 else 0)'}" for n, w in enumerate(words)]
            return lines or ["      pure ()"]
        pre += [f"  let {v} ← if {cond} then do" if one else f"  if {cond} then", *(x if one else x[2:] for x in side(pa, ka, 0)),
                "    else do" if one else "  else", *(x if one else x[2:] for x in side(pb, kb, 1))]
        return build([v] if one else [f"((← loadU64 {v} {8 * n}) != 0)" if w[2] == "Bool" else f"(← loadU64 {v} {8 * n})" for n, w in enumerate(words)], pre)

    def joined(self, a, ka, b, kb):
        """Two values as the words of one: [(the first's, the second's, Lean type)], and what makes a value of the words."""
        as_bool = lambda x, kd: (f"({x} != 0)", "bool") if kd == "u64" and getattr(x, "ty", None) == "bool" else (x, kd)
        if "bool" in (ka, kb):
            (a, ka), (b, kb) = as_bool(a, ka), as_bool(b, kb)
        if ka == "acct" and kb in ("acct", "key") or kb == "acct" and ka == "key":
            a, b = (f"(AccountView.keyPtr {x})" if kd == "acct" else x for x, kd in ((a, ka), (b, kb)))
            if ka == kb:
                raise Unsupported("an `if` between two accounts")
            ka = kb = "key"
        if ka == kb == "bool":
            return [(a, b, "Bool")], lambda w, pre: (w[0], "bool")
        if ka == kb == "key":
            return [(a, b, "UInt64")], lambda w, pre: (w[0], "key")
        if ka == kb == "ok":
            words, build = self.joined(*a, *b)
            return words, lambda w, pre: (build(w, pre), "ok")
        if ka == kb == "u64":
            ty = num_types(a, b, "`if`")
            return [(a, b, "UInt64")], lambda w, pre: (Num(w[0], ty, min(a.lo, b.lo), max(a.hi, b.hi)), "u64")
        if ka == kb == "bytes":
            if a[1] == b[1] and a[1].isdigit():
                return [(a[0], b[0], "UInt64")], lambda w, pre: ((w[0], a[1]), "bytes")
            return [(a[0], b[0], "UInt64"), (a[1], b[1], "UInt64")], lambda w, pre: ((w[0], w[1]), "bytes")
        if ka == kb == "tuple" and len(a) == len(b):
            parts = [self.joined(*x, *y) for x, y in zip(a, b)]

            def build(w, pre):
                out = []
                for words, make in parts:
                    out.append(make(w[:len(words)], pre))
                    w = w[len(words):]
                return out, "tuple"
            return [x for words, _ in parts for x in words], build
        if ka == kb == "enum" and a[2] == b[2] and not self.T.data(("named", a[2])):
            return [(a[0], b[0], "UInt64")], lambda w, pre: ((w[0], None, a[2]), "enum")
        if {ka, kb} <= {"opt", "some", "none"}:
            of = {x[2] if kd == "opt" else ("pubkey",) if x[1] in ("key", "acct") else ("prim", x[0].ty) if x[1] == "u64" and x[0].ty else ("prim", "bool") if x[1] == "bool" else None
                  for x, kd in ((a, ka), (b, kb)) if kd != "none"}
            t = of.pop() if len(of) == 1 else None
            if t is None or t != ("pubkey",) and not (t[0] == "prim" and t[1] not in WIDE):
                raise Unsupported(f"an `if` between {ka} and {kb}")
            word = {"key": lambda x: x, "acct": lambda x: f"(AccountView.keyPtr {x})", "u64": lambda x: x, "bool": lambda x: f"(if {x} then 1 else 0)"}
            cells = lambda x, kd: (f"(← loadU64 {x[0]} ({x[1]}))", f"(← loadU64 {x[0]} ({x[1]} + 8))") if kd == "opt" else ("0", "0") if kd == "none" else ("1", word[x[1]](x[0]))
            (ta, va), (tb, vb) = cells(a, ka), cells(b, kb)

            def build(w, pre):
                v = fresh("opt", pre)
                pre += [f"  let {v} ← stackAlloc 16", f"  storeU64 {v} 0 {w[0]}", f"  storeU64 {v} 8 {w[1]}"]
                return (v, "0", t), "opt"
            return [(ta, tb, "UInt64"), (va, vb, "UInt64")], build
        raise Unsupported(f"an `if` between {ka} and {kb}")

    def let(self, names, ty, e, env, pre):
        """What the names of a `let` stand for."""
        if isinstance(names, list):
            x, kd = self.lower(e, env, pre)
            if kd == "pda":
                x, kd = [(x[0], "key"), (x[1], "u64")], "tuple"
            if kd != "tuple" or len(x) != len(names):
                raise Unsupported(f"`let` of {len(names)} names on {kd}")
            return {n: ("lowered", *v) for n, v in zip(names, x) if n != "_"}
        while e[0] == "un" and e[1] in "&*" and place(e):
            e = e[2]  # what the name stands for is used through the reference, or not, all the same
        root = e
        while root[0] in ("field", "un", "call"):
            root = root[2] if root[0] == "un" else root[1]
        if place(e) and ty not in INTS and (root[0] == "lowered" or root[1][0] in env["accounts"] or root[1][0] in env["args"]):
            return {names: e}
        if bare(e) == ("arr", []) and (of := slice_of(ty)):  # `&[]`
            of = parse_ty(of)
            return {names: ("lowered", ("0", "0"), "bytes") if of == ("prim", "u8") else ("lowered", ("0", "0", "0", of), "vec")}
        x, kd = self.lower(e, env, pre)
        if kd == "u64" and ty in INTS and isinstance(x, Num) and x.ty is None:
            x, kd = (widen(x, ty), "wide") if ty in WIDE else (Num(x, ty, x.lo, x.hi), kd)
        return {names: ("lowered", self.once(x, kd, pre), kd)}

    def once(self, x, kd, pre, cells=False):
        """A value that is read several times, computed once: one that is only a cell stays as it is, but with `cells`."""
        if not cells and re.fullmatch(r"\(?\(← loadU64 \w+ (\d+|\([^()]*\))\)( != 0\))?", x if isinstance(x, str) else ""):
            return x
        if kd == "bool" and "(" in x or kd == "u64" and getattr(x, "lo", 0) != getattr(x, "hi", 1) and "(" in x:
            v = fresh("is" if kd == "bool" else "v", pre)
            pre.append(f"  let {v} : {'Bool' if kd == 'bool' else 'UInt64'} := {x}")
            return v if kd == "bool" or not isinstance(x, Num) else Num(v, x.ty, x.lo, x.hi)
        return x

    def error_of(self, e):
        """The error `e` makes: `MyError::X`, `MyError::X.into()`, `error!(MyError::X)`, which tells its line."""
        made, src = False, None
        while e[0] == "error" or e[0] == "call" and e[2] == "into" and not e[3]:
            if e[0] == "error" and not made:
                made, src = True, e[2] and (self.sources().get(e[2][0]), e[2][1])
            e = e[1]
        if e[0] != "path":
            raise Unsupported(f"error {e}")
        fail = self.user_err("::".join(e[1]))
        if src and src[0] and self.prof_name != "0.14":
            return fail.replace("(aerr ", "(errAt ").replace(")", f" Src.{src[0]} {src[1]})")
        if made and self.prof_name != "0.14":
            self.note(f"the line of an `error!` or `require!` that makes {e[1][-1]} is not known: the port logs it without")
        return fail.replace("(aerr ", "(bareErr ")

    def require_two(self, macro, op, a, b, fail, env, pre):
        """`require_eq!(a, b, …)` and the like, whose error holds the two values."""
        sides = []
        for x in (a, b):
            v, kd = self.lower(x, env, pre)
            sides.append(("lowered", self.once(v, kd, pre), kd))
        c, kd = self.lower(("bin", op, *sides), env, pre, "bool")
        if kd != "bool":
            raise Unsupported(f"{macro}! on {kd}")
        (_, a, ka), (_, b, kb) = sides
        if self.prof_name != "0.14" and {ka, kb} <= {"key", "acct"}:
            a, b = (f"(AccountView.keyPtr {x})" if k == "acct" else x for x, k in ((a, ka), (b, kb)))
            pre.append(f"  if !{c} then failKeys {a} {b} {fail}")
        elif self.prof_name != "0.14" and ka == kb == "u64":
            signed = "I64" if {getattr(a, "ty", None), getattr(b, "ty", None)} & {*SIGNED} else ""
            pre.append(f"  requireValues{signed} {c} {a} {b} {fail}")
        else:
            if self.prof_name != "0.14":
                self.note(f"the values that a `{macro}!` compares ({ka}, {kb}) are not logged")
            pre.append(f"  SolanaM.require {c} {fail}")

    def match(self, e, arms, env, pre, want):
        """`match e { … }`: `arms` as (pattern, guard, value). The last one has no test: a `match` leaves nothing out."""
        calm, x = {**env, "tried": False}, bare(e)
        if x[0] == "path" and len(x[1]) == 1 and x[1][0] in env["optional"]:
            name = x[1][0]
            env["opened"].add(name)
            v, there = (name, "optacct"), {**env, "optional": env["optional"] - {name}}
        else:
            v, there = self.lower(e, calm, pre), env
            v = self.once(*v, pre), v[1]

        def arm(i, p):
            pattern, guard, value = arms[i]
            test, names = self.pattern(pattern, *v, env)
            if i == len(arms) - 1 and guard is None:
                return self.lower(replaced(value, names(p)), there, p, want)
            c = test(p) if test else "true"
            if guard is not None:
                c = self.then(c, "&&", lambda q: self.lower(replaced(guard, names(q)), {**there, "tried": False}, q, "bool"), p, lazy=True)
            return self.choose(c, lambda q: self.lower(replaced(value, names(q)), there, q, want), lambda q: arm(i + 1, q), p)
        return arm(0, pre)

    def pattern(self, p, x, kd, env):
        """The test of a pattern on a value (`None`: it always matches), and what its names stand for: two functions of
        the statements they add. The names are only read once the test has passed."""
        nothing = lambda pre: {}
        if p[0] == "wild":
            return None, nothing
        if p[0] == "bind":
            if kd == "optacct":
                raise Unsupported("a name for an optional account")
            return None, lambda pre: {p[1]: ("lowered", x, kd)}
        if p[0] == "lit" or p[0] == "variant" and not p[2] and kd == "u64":  # a constant
            of = p[1] if p[0] == "lit" else ("path", p[1])
            return lambda pre: self.lower(("bin", "==", ("lowered", x, kd), of), env, pre)[0], nothing
        if p[0] == "or":
            tests = [self.pattern(q, x, kd, env)[0] for q in p[1]]
            if bound(p) or None in tests:
                raise Unsupported("names in a pattern with `|`")

            def either(pre):
                c = tests[0](pre)
                for t in tests[1:]:
                    c = self.then(c, "||", lambda q, t=t: (t(q), "bool"), pre)
                return c
            return either, nothing
        if p[0] == "tuple" and kd == "tuple" and len(x) == len(p[1]):
            return self.patterns([(q, lambda pre, v=v: v) for q, v in zip(p[1], x)], None, env)
        if p[0] != "variant":
            raise Unsupported(f"a pattern on {kd}")
        path, fields = p[1], p[2]
        if kd == "optacct" and path in (["Some"], ["None"]):
            a = env["accounts"][x]
            if path == ["None"]:
                return lambda pre: f"({a} == 0)", nothing
            if fields[0][1][0] not in ("bind", "wild"):
                raise Unsupported("a pattern on an optional account")
            return lambda pre: f"({a} != 0)", lambda pre: {fields[0][1][1]: ("path", [x])} if fields[0][1][0] == "bind" else {}
        if kd == "opt" and path[-1] in ("Some", "None") and path[-2:-1] in ([], ["Option"], ["COption"]):
            b, o, inner = x
            is_some = f"((← loadU64 {b} ({o})) {'==' if path[-1] == 'Some' else '!='} 1)"
            return self.patterns([(q, lambda pre: self.cell_value_at(b, f"{o} + 8", inner)) for _, q in fields], is_some, env)
        if kd == "enum" and len(path) > 1 and path[-2] == x[2]:
            variants = self.T.defs[x[2]]["variants"]
            at = next((i for i, v in enumerate(variants) if v[0] == path[-1]), None)
            if at is None:
                raise Unsupported(f"pattern {'::'.join(path)}")
            values = {i if f["name"].isdigit() else f["name"]: (sum(self.sized(parse_ty(g["ty"])) for g in variants[at][1][:i]), parse_ty(f["ty"]))
                      for i, f in enumerate(variants[at][1])} if any(q[0] != "wild" for _, q in fields) else {}
            return self.patterns([(q, lambda pre, n=n: self.encoded(x[1], *values[n], pre)) for n, q in fields if q[0] != "wild"], f"({x[0]} == {at})", env)
        raise Unsupported(f"pattern {'::'.join(path)} on {kd}")

    def patterns(self, parts, first, env):
        """`pattern` for several values, each a function of the statements that read it, after the test `first`."""
        def test(pre):
            c = first
            for q, value in parts:
                if self.pattern(q, *value(Pre([])), env)[0]:
                    one = lambda p, q=q, value=value: (self.pattern(q, *value(p), env)[0](p), "bool")
                    c = one(pre)[0] if c is None else self.then(c, "&&", one, pre, lazy=True)
            return c

        def names(pre):
            return {n: v for q, value in parts for n, v in self.pattern(q, *value(pre), env)[1](pre).items()}
        some = first is not None or any(self.pattern(q, *value(Pre([])), env)[0] for q, value in parts)
        return test if some else None, names

    def sized(self, t):
        n = self.T.fixed(t)
        if n is None:
            raise Unsupported("a value after one of no fixed size")
        return n

    def encoded(self, p, off, t, pre):
        """The value of type `t` that Borsh wrote at `p + off`."""
        q = fresh("at", pre)
        pre.append(f"  let {q} := {p}")
        if t[0] == "opt" and (t[1] == ("pubkey",) or t[1][0] == "prim" and t[1][1] not in WIDE):
            v = fresh("opt", pre)
            word = f"({q} + {off + 1})" if t[1] == ("pubkey",) else f"(← loadU{8 * PRIM[t[1][1]]} {q} {off + 1})" + ("" if PRIM[t[1][1]] == 8 else ".toUInt64")
            pre += [f"  let {v} ← stackAlloc 16", f"  storeU64 {v} 0 (← loadU8 {q} {off}).toUInt64", f"  storeU64 {v} 8 0",
                    f"  if (← loadU64 {v} 0) == 1 then storeU64 {v} 8 {word}"]
            return (v, "0", t[1]), "opt"
        if t[0] == "string" or t == ("vec", ("prim", "u8")):
            return (f"({q} + {off + 4})", f"(← loadU32 {q} {off}).toUInt64"), "bytes"
        if t[0] == "vec":
            self.sized(t[1])
            return (f"({q} + {off + 4})", f"(← loadU32 {q} {off}).toUInt64", None, t[1]), "vec"
        if t[0] == "named" and self.T.named(t[1])["variants"] is None:
            if not off:
                return (q, t[1]), "encoded"
            at = fresh("at", pre)
            pre.append(f"  let {at} := {q} + {off}")
            return (at, t[1]), "encoded"
        if t[0] == "named":
            return (f"(← loadU8 {q} {off}).toUInt64", f"({q} + {off + 1})" if self.T.data(t) else None, t[1]), "enum"
        return self.memory_value(f"{q} + {off}", t)

    def bytes_of(self, e, env, pre):
        """(pointer, length) of the bytes that `e` is."""
        if given := self.through(e, env, pre):
            return self.bytes_of(given, env, pre)
        x, kd = self.lower(e, env, pre)
        if kd not in ("bytes", "key"):
            raise Unsupported(f"a range of {kd}")
        return x if kd == "bytes" else (x, "32")

    def part(self, of, e, env, pre):
        """`of[i..j]`: a panic when it ends before it starts or after the end of `of`."""
        (p, n), (_, start, end, closed) = of, e
        if closed:
            raise Unsupported("a range that holds its end")

        def index(x):
            i, ki = self.lower(x, env, pre)
            if ki != "u64" or not isinstance(i, Num) or i.ty not in (None, "usize"):
                raise Unsupported(f"a range by a {getattr(i, 'ty', None) or ki}")
            return str(i.lo) if i.lo == i.hi else str(self.once(i, ki, pre, cells=True))
        i, j = index(start) if start else "0", index(end) if end else None
        if j is None:
            if not n.isdigit():
                j = fresh("n", pre)
                pre.append(f"  let {j} : UInt64 := {n}")
            n = j = j or n
        within = [None if a.isdigit() and b.isdigit() and int(a) <= int(b) or a == "0" or a == b else f"({b}) < ({a})" for a, b in ((i, j), (j, n))]
        if any(within):
            pre.append(f"  if {' || '.join(x for x in within if x)} then rustPanic")
        size = str(max(int(j) - int(i), 0)) if i.isdigit() and j.isdigit() else j if i == "0" else f"(({j}) - ({i}))"
        return p if i == "0" else f"({p} + ({i}))", size

    def same_length(self, a, b, pre):
        """A panic when these lengths differ."""
        if a != b:
            pre.append(f"  if ({a}) != {b} then rustPanic")

    def fill(self, ty, item, n, parts, env, pre):
        """`let mut b = [0; n]`, then `b[i..j].copy_from_slice(x)` for each of the `parts`."""
        n, x, ty = self.const_int(n), self.const_int(item), ty.replace(" ", "")
        if not (re.fullmatch(r"\[u8;.*\]", ty) if ty else item[0] == "int" and (item[2] == "u8" or parts)) or item[0] == "int" and item[2] not in (None, "u8") or not 0 < n <= 1024:
            raise Unsupported(f"an array of {n} {ty or item[2] or 'numbers'}")
        v = fresh("buf", pre)
        pre.append(f"  let {v} ← stackAlloc {-(-n // 8) * 8}")
        if not parts or parts[0][1] is not None:
            pre.append(f"  memset {v} {x} {n}")
        for _, where, data in parts:
            to, size = self.part((v, str(n)), where, env, pre) if where else (v, str(n))
            p, m = self.slice(data, env, pre)
            self.same_length(m, size, pre)
            pre.append(f"  memcpy {to} {p} {size}")
        return v, str(n)

    def int_of_bytes(self, ty, big, e, env, pre):
        """`T::from_be_bytes(x)` (`big`), `T::from_le_bytes(x)`; `x` is an array, or `slice.try_into().unwrap()`."""
        array, w = e, 16 if ty in WIDE else PRIM.get(ty, 8)
        if e[0] == "call" and e[2] in ("unwrap", "expect") and e[1][0] == "call" and e[1][2] == "try_into" and not e[1][3]:
            array = e[1][1]
        elif e[0] == "try" or e[0] == "call" and e[2] not in ("to_bytes", "clone"):
            raise Unsupported(f"{ty}::from_{'be' if big else 'le'}_bytes of a value that may fail")
        p, n = self.bytes_of(array, env, pre)
        self.same_length(n, str(w), pre)
        at = fresh("at", pre)
        pre.append(f"  let {at} := {p}")
        if not big or w == 1:
            return self.memory_value(at, ("prim", ty))
        word = lambda off, w: f"(swapBytes {'' if w == 8 else '('}(← loadU{8 * w} {at} {off}){'' if w == 8 else f'.toUInt64 <<< {64 - 8 * w})'})"
        if ty in WIDE:
            return Wide((word(8, 8), word(0, 8)), ty), "wide"
        return num_cell(word(0, w), ty), "u64"

    def element(self, e, env, pre, want):
        """`x[i]`, of an array or a vector whose elements have a fixed size."""
        if given := self.through(e[1], env, pre):
            return self.lower(("index", given, e[2]), env, pre, want)
        t = self.static_type(e[1], env)
        x, kd = self.lower(e[1], env, pre) if not t or t[0] != "arr" or t[1] == ("prim", "u8") else (None, "arr")
        if kd == "arr":
            of, n = t[1], str(t[2])
            p = self.cell_of(e[1], env)
        elif kd == "bytes":
            (p, n), of = x, ("prim", "u8")
        elif kd == "vec":
            p, n, _, of = x
        else:
            raise Unsupported(f"an element of {kd}")
        i, ki = self.lower(e[2], env, pre)
        if ki != "u64" or not isinstance(i, Num) or i.ty not in (None, "usize"):
            raise Unsupported(f"an element by a {getattr(i, 'ty', None) or ki}")
        if not (n.isdigit() and i.hi < int(n)):
            pre.append(f"  if ({i}) >= {n} then rustPanic")
        at = fresh("el", pre)
        pre.append(f"  let {at} := {p} + ({i}) * {self.sized(of)}")
        return self.encoded(at, 0, of, pre)

    def elements(self, e, env, pre):
        """(pointer, count, type) of the elements that `e` gives, and the functions they go through: ("map" or
        "filter", closure). `None` for what is not an array or a vector."""
        fns = []
        while e[0] == "call" and (e[2] in ("iter", "into_iter", "copied", "cloned", "as_slice", "to_vec") and not e[3] or e[2] in ("map", "filter") and len(e[3]) == 1):
            if e[3]:
                f = e[3][0]
                if f[0] == "path":
                    f = ("closure", ["it"], ("fn", f[1], [("path", ["it"])]))
                if f[0] != "closure" or len(f[1]) != 1:
                    raise Unsupported(f"{e[2]} of something else than a function")
                fns.insert(0, (e[2], f))
            e = e[1]
        if given := self.through(e, env, pre):
            of, more = self.elements(given, env, pre) or (None, [])
            return of and (of, more + fns)
        t, at = self.static_type(e, env), self.in_memory(e, env, pre)
        if not at and t and t[0] == "arr" and t[1] != ("prim", "u8"):
            return (self.cell_of(e, env), str(t[2]), t[1]), fns
        if at and (m := parse_ty(at[1]))[0] == "arr" and (m[1] == ("pubkey",) or m[1][0] == "prim" and m[1][1] not in WIDE):
            return (f"({at[0]})", str(m[2]), m[1]), fns  # as Borsh writes them
        if at or not t or t[0] not in ("arr", "vec"):
            return None  # not of a `str`, whose `contains` is another
        x, kd = self.lower(e, env, pre)
        return ((x[0], x[1], x[3]) if kd == "vec" else (*x, ("prim", "u8"))), fns

    def loop(self, what, of, fns, args, env, pre):
        """`any`, `all`, `count` or `sum` of these elements: a function of its own that calls itself for the next one.
        It takes the names it reads as parameters."""
        if len(args) != (what in ("any", "all")) or args and (args[0][0] != "closure" or len(args[0][1]) != 1):
            raise Unsupported(f"{what} of something else than a function")
        (p, n, t), body, calm = of, Pre(pre), {**env, "tried": False, "exits": False}
        if what == "count" and not fns:
            return Num(n, "usize", 0, 2**32), "u64"
        x, test = ("lowered", *self.encoded("p", 0, t, body)), None
        call = lambda f, q, want=None: self.lower(replaced(f[2], {f[1][0]: x}), calm, q, want)
        for i, (how, f) in enumerate(fns):
            if how == "map":
                x = ("lowered", *call(f, body))
            elif any(h == "map" for h, _ in fns[i + 1:]):
                raise Unsupported("map after filter")  # it is not computed for the others
            else:
                test = self.then(test, "&&", lambda q: call(f, q, "bool"), body, lazy=True) if test else call(f, body, "bool")[0]
        if what in ("any", "all"):
            f = args[0] if what == "any" else ("closure", args[0][1], ("un", "!", args[0][2]))
            test = self.then(test, "&&", lambda q: call(f, q, "bool"), body, lazy=True) if test else call(f, body, "bool")[0]
            result, ends = "Bool", ["false"]
        else:
            result, ends = "UInt64", ["sum"]
            if what == "sum" and (test or x[2] != "u64" or getattr(x[1], "ty", None) not in UNSIGNED):
                raise Unsupported("sum of values that are not unsigned integers")
            ty = x[1].ty if what == "sum" else "usize"
        name, prefix = f"loop{len(self.loops)}", lambda x: re.sub(r"\d+$", "", x)

        def outside(text):
            """The names that this text reads and does not bind, and the parameters for them."""
            bound = set(re.findall(r"let (\w+)", text))
            read = [x for x in dict.fromkeys(re.findall(r"\b(?:ctx|progId|[a-z]+\d+)\b", text)) if x not in bound and (x in ("ctx", "progId") or prefix(x) in ("a", *NAMES))]
            return read, "".join(f"({x} : {NAMES.get(prefix(x), 'UInt64')}) " for x in read)
        step, asked = [], x[1] if what == "sum" else test
        if any("stackAlloc" in y for y in body):  # one frame for each element: a loop would use the same bytes again
            read, params = outside("\n".join([*body, asked]))
            step = [f"/-- What `{name}` asks of the value at `p`. -/", f"@[noinline] def {name}Of {params}(p : UInt64) : SolanaM {'UInt64' if what == 'sum' else 'Bool'} := do", *hoisted([*body, f"  return {asked}"]), ""]
            body = Pre(body)
            body.clear()
            v = fresh("n" if what == "sum" else "ok", body)
            body.append(f"  let {v} ← {' '.join([f'{name}Of', *read, 'p'])}")
            asked = Num(v, x[1].ty, x[1].lo, x[1].hi) if what == "sum" else v
        if result == "Bool":
            more = [f"  if {asked} then return true", "  else"]
        else:  # a count of values in memory cannot overflow
            total = self.arith("+", Num("sum", ty), asked, body) if what == "sum" else f"(if {asked} then sum + 1 else sum)" if asked else "sum + 1"
            more = [f"  let sum : UInt64 := {total}"]
        size = self.encoded_size("p", 0, t, body)
        read, params = outside("\n".join([*body, *more]))
        self.loops.append([*step, f"/-- `{what}` of the `n` values at `p`. -/",
                           f"def {name} {params}({' '.join(['p', 'n', *ends[result == 'Bool':]])} : UInt64) : SolanaM {result} := do",
                           f"  if h : n = 0 then return {ends[0]}", "  else", *("  " + y for y in [*body, *more]),
                           f"    {'  ' * (result == 'Bool')}{' '.join([name, *read, f'(p + {size})', '(n - 1)', *ends[result == 'Bool':]])}", "termination_by n.toNat", "decreasing_by exact fuel_dec h", ""])
        v = fresh("ok" if result == "Bool" else "n", pre)
        pre.append(f"  let {v} ← {' '.join([name, *read, f'({p})', f'({n})', *(['0'] if result != 'Bool' else [])])}")
        return (v if what != "all" else f"(!{v})", "bool") if result == "Bool" else (Num(v, ty), "u64")

    def element_or_none(self, meth, of, args, env, pre):
        """`x.get(i)`, `x.first()`, `x.last()`: the cells of an option."""
        p, n, t = of
        if t != ("pubkey",) and (t[0] != "prim" or t[1] in WIDE):
            raise Unsupported(f"{meth} of elements of type {t}")
        n = self.once(Num(n, "usize", 0, 2**32), "u64", pre, cells=True)
        i, ki = self.lower(args[0], env, pre) if args else (Num("0", "usize", 0, 0) if meth == "first" else Num(f"({n} - 1)", "usize"), "u64")
        if ki != "u64" or not isinstance(i, Num) or i.ty not in (None, "usize"):
            raise Unsupported(f"{meth} by a {getattr(i, 'ty', None) or ki}")
        i, v = self.once(i, "u64", pre, cells=True), fresh("opt", pre)
        inner = Pre(pre)
        x, kd = self.encoded(f"({p} + {i} * {self.sized(t)})", 0, t, inner)
        pre += [f"  let {v} ← stackAlloc 16", f"  storeU64 {v} 0 0", f"  storeU64 {v} 8 0", f"  if {i} < {n} then", *("  " + y for y in inner), f"    storeU64 {v} 0 1", f"    storeU64 {v} 8 {x}"]
        return (v, "0", t), "opt"

    def encoded_size(self, p, off, t, pre):
        """The bytes of the value of type `t` that Borsh wrote at `p + off`."""
        if (n := self.T.fixed(t)) is not None:
            return Num(n, "usize", n, n)
        if t[0] in ("string", "vec"):
            k = 1 if t[0] == "string" else self.sized(t[1])
            v = fresh("size", pre)
            pre.append(f"  let {v} : UInt64 := 4 + (← loadU32 {p} {off}).toUInt64 * {k}")
            return Num(v, "usize", 4, 2**32)
        if t[0] == "opt":
            v = fresh("size", pre)
            pre.append(f"  let {v} : UInt64 := 1 + (← loadU8 {p} {off}).toUInt64 * {self.sized(t[1])}")
            return Num(v, "usize", 1, 2**32)
        if t[0] == "named" and self.T.named(t[1])["variants"] is None:
            at = p
            for f in self.T.named(t[1])["fields"]:
                n = self.encoded_size(at, off, parse_ty(f["ty"]), pre)
                if n.isdigit():
                    off += int(n)
                else:
                    v = fresh("at", pre)
                    pre.append(f"  let {v} : UInt64 := {at} + {off} + {n}")
                    at, off = v, 0
            v = fresh("size", pre)
            pre.append(f"  let {v} : UInt64 := {at} + {off} - {p}")
            return Num(v, "usize", 0, 2**32)
        raise Unsupported(f"the size of a value of type {t}")

    def encoded_field(self, p, name, f, pre):
        """The field `f` of the struct that Borsh wrote at `p`."""
        at, off = p, 0
        for g in self.T.named(name)["fields"]:
            if g["name"] == f:
                return self.encoded(at, off, parse_ty(g["ty"]), pre)
            n = self.encoded_size(at, off, parse_ty(g["ty"]), pre)
            if n.isdigit():
                off += int(n)
            else:
                v = fresh("at", pre)
                pre.append(f"  let {v} : UInt64 := {at} + {off} + {n}")
                at, off = v, 0
        raise Unsupported(f"field {f} of {name}")

    def cell_of(self, e, env):
        """The cell of a field or an argument: for an array, a pointer to its bytes."""
        e = bare(e)
        if e[0] == "path" and len(e[1]) == 1 and e[1][0] in env["args"]:
            return f"(← loadU64 ctx {env['args'][e[1][0]][0]})"
        if e[0] == "field" and (of := self.struct_at(e[1], env)):
            o = next((o for fn, _, o in self.T.layout(of[0])[0] if fn == e[2]), None)
            if o is not None:
                return f"(← loadU64 ctx ({of[1]} + {o}))"
        raise Unsupported(f"an array that is neither a field nor an argument: {e}")

    def static_type(self, e, env):
        """The type of a value the accounts or the arguments hold, `None` for any other."""
        whole, e = e, bare(e)
        while whole is not e:
            if (whole[0] == "un" and whole[1] == "*" or whole[0] == "call" and whole[2] != "clone") and (t := self.static_type(e, env)) and t[0] == "named" and any(f"{t[1]}::{x}" in y for x in ("deref", "as_ref") for y in (self.m.get("fns", {}), self.m.get("ambiguous") or {})):
                return None  # what the type of the crate makes of itself
            whole = whole[2] if whole[0] == "un" else whole[1]
        if e[0] == "path" and len(e[1]) == 1 and e[1][0] not in env["optional"]:
            n = e[1][0]
            return ("named", env["records"][n][0]) if n in env["records"] else env["args"][n][1] if n in env["args"] else None
        if e[0] == "path" and len(e[1]) > 1 and any(v[0] == e[1][-1] for v in self.T.defs.get(e[1][-2], {}).get("variants") or []):
            return ("named", e[1][-2])
        if e[0] == "lowered":
            if e[2] == "key":
                return ("pubkey",)
            return ("named", e[1][-1]) if e[2] in ("struct", "enum", "encoded", "memory") else ("vec", e[1][3]) if e[2] == "vec" else None
        if e[0] == "index" and e[2][0] == "range":
            return None
        if e[0] == "index" and (t := self.static_type(e[1], env)) and t[0] in ("arr", "vec"):
            return t[1]
        if e[0] == "field" and (t := self.static_type(e[1], env)) and t[0] == "named" and self.T.defs.get(t[1], {}).get("variants", []) is None:
            return next((parse_ty(f["ty"]) for f in self.T.defs[t[1]]["fields"] if f["name"] == e[2]), None)
        return ("named", t) if (t := self.loader_value(e, env)) else None

    def loader_value(self, e, env):
        """`T` when `e` is `x.load()?`, for an `AccountLoader<T>`."""
        e = bare(e)
        if e[0] == "try" and e[1][0] == "call" and e[1][2] in ("load", "load_mut") and not e[1][3]:
            return next((self.loader(f) for f in env["fields"] if e[1][1] == ("path", [f["name"]]) and f["name"] not in env["optional"]), None)

    def loaded(self, e, env, pre):
        """`e` where `x.load()?` is done, by the caller: what follows only reads it."""
        if e[0] in ("field", "index"):
            return (e[0], self.loaded(e[1], env, pre), e[2])
        if e[0] == "un" and e[1] in "&*":
            return ("un", e[1], self.loaded(e[2], env, pre))
        return ("lowered", self.in_memory(e, env, pre), "memory") if e[0] == "try" and self.loader_value(e, env) else e

    def derefs(self, t):
        """Whether the crate says what `*x` is for this type: not `x`."""
        return bool(t) and t[0] == "named" and any(f"{t[1]}::deref" in x for x in (self.m.get("fns", {}), self.m.get("ambiguous") or {}))

    def through(self, e, env, pre):
        """What `e` gives of itself for what it has not, with the crate's `Deref`: `x.0` when that is all it says."""
        if not (own := self.own_method(e, "deref", env, implicit=True)):
            return None
        if self.own_method(e, "index", env):
            raise Unsupported(f"{own[1]}, which has an `Index` of its own")
        body = Parser(own[0]["body"]).parse(body=True)
        return replaced(body, {"self": e}) if place(body) and free(body) == {"self"} else ("lowered", *self.follow(*own, [], env, pre, None, this=e))

    def own_method(self, base, meth, env, implicit=False):
        """The function of the crate that `base.meth(..)` calls, with its type."""
        t = self.static_type(base, env)
        if (not t or t[0] in ("arr", "vec", "string")) and f"s2l_bytes::{meth}" in {**self.m.get("fns", {}), **(self.m.get("ambiguous") or {})} and meth not in SLICE_FNS:
            if f"s2l_bytes::{meth}" in (self.m.get("ambiguous") or {}):
                raise Unsupported(f"method {meth} of bytes: {self.m['ambiguous'][f's2l_bytes::{meth}']}")
            return self.m["fns"][f"s2l_bytes::{meth}"], "s2l_bytes"
        if not t or t[0] not in ("named", "pubkey"):
            return None
        of, x = t[1] if t[0] == "named" else "Pubkey", bare(base)
        key = f"{of}::{meth}"
        if not implicit and x[0] == "path" and x[1][0] in env["records"] and meth in ("key", "to_account_info", "to_account_infos", "to_account_metas", "as_ref", "clone", "reload", "exit", "close", "get_lamports", "into_inner", "set_inner", "deref", "fmt"):
            return None  # the account's own come first
        if key in (self.m.get("ambiguous") or {}):
            raise Unsupported(f"{key}: {self.m['ambiguous'][key]}")
        f = self.m.get("fns", {}).get(key)
        return (f, of) if f else None

    def follow(self, f, of, args, env, pre, want, this=None):
        """The value of the crate's function `f` (of the type `of`) for these arguments: what they name takes the
        place of its parameters, and what they compute is computed once."""
        if this is None and len(args) == len(f["params"]) + 1 and re.search(r"\bself\b", f["body"]):
            this, args = args[0], args[1:]
        if len(args) != len(f["params"]) or any(not re.fullmatch(r"\w+", p) for p in f["params"]):
            raise Unsupported(f"a call with {len(args)} arguments of a function of ({', '.join(f['params'])})")
        if env.get("depth", 0) > 8:
            raise Unsupported("functions that call each other too deep")
        body = Parser(re.sub(r"\bSelf\b", of, f["body"]) if of else f["body"], [(x["file"], x["line"]) for x in f.get("throws") or ()]).parse(body=True)
        body = sizes(body, {p: of for p, ty in zip(f["params"], f.get("types") or []) if (of := slice_of(ty))})
        if hidden := (free(body) - {*f["params"], "self"}) & {*env["accounts"], *env["args"]}:
            raise Unsupported(f"a function that reads {', '.join(sorted(hidden))}, a name the accounts have too")
        calm, by = {**env, "tried": False}, {}
        if this is not None:
            by["self"] = self.loaded(this, calm, pre)
        for p, a, ty in zip(f["params"], args, f.get("types") or [""] * len(args)):
            if re.fullmatch(r"&?\[&(?:'\w+)?\[u8\](?:;\w+)?\]", ty.replace(" ", "")) and unborrowed(a)[0] == "arr":  # each slice is computed once
                by[p] = ("arr", [("lowered", self.slice(x, calm, pre), "bytes") for x in unborrowed(a)[1]])
                continue
            by |= self.let(p, ty.replace(" ", "").lstrip("&"), self.loaded(a, calm, pre), calm, pre)
        tried = env.get("tried", False)
        x, kd = self.lower(replaced(body, by), {**env, "exits": tried, "tried": tried, "depth": env.get("depth", 0) + 1}, pre, want)
        if kd == "u64" and isinstance(x, Num) and x.ty is None and (ty := f.get("ret", "")) in INTS:
            return (widen(x, ty), "wide") if ty in WIDE else (Num(x, ty, x.lo, x.hi), kd)
        return x, kd

    def discriminant(self, x):
        """`E::A as u8`, `state as u8`: the number of the variant."""
        d = self.T.defs[x[2]]
        if self.T.data(("named", x[2])):
            raise Unsupported(f"{x[2]} as a number")
        numbers, n = [], -1
        for said in d.get("discriminants") or [None] * len(d["variants"]):
            n = n + 1 if said is None else self.const_int(Parser(said).parse())
            numbers.append(n)
        if x[0].isdigit():
            return int_num(numbers[int(x[0])])
        if numbers != list(range(len(numbers))):
            raise Unsupported(f"{x[2]} as a number, with discriminants of its own")
        return Num(x[0], "u8" if len(numbers) <= 256 else "u64", 0, len(numbers) - 1)

    def bits(self, op, a, b):
        """`a & b`, `a << n`, …, of unsigned integers."""
        if op in ("<<", ">>"):
            ty, top = a.ty, UNSIGNED.get(a.ty, 2**64 - 1)
            if b.lo != b.hi or not 0 <= b.lo < top.bit_length() or a.ty not in (None, *UNSIGNED):
                raise Unsupported(f"`{op}` of {ty} by a number that is not constant, or too large")
            if a.lo == a.hi:
                v = a.lo << b.lo if op == "<<" else a.lo >> b.lo
                if a.ty is None and 2**31 <= v < 2**32:
                    raise Unsupported(f"`{op}` on a literal")  # an `i32`, negative, or what the other operand is
                return Num(v & top, ty, v & top, v & top)
            v = f"({a} {op * 1}{op[0]} {b})"
            return Num(f"({v} &&& {hx(top)})" if op == "<<" and top < 2**64 - 1 else v, ty, 0, None if op == "<<" else a.hi >> b.lo)
        ty = num_types(a, b, f"`{op}`")
        if ty not in (None, *UNSIGNED):
            raise Unsupported(f"`{op}` on {ty}")
        return Num(f"({a} { {'&': '&&&', '|': '|||', '^': '^^^'}[op]} {b})", ty, 0, min(a.hi, b.hi) if op == "&" else 2 ** max(a.hi, b.hi).bit_length() - 1)

    def num_method(self, meth, a, b, env, pre):
        """`a.min(b)`, `a.saturating_sub(b)`, `a.checked_add(b)` (an option), …"""
        (a, ka), (b, kb) = self.lower(a, env, pre), self.lower(b, env, pre)
        if ka != "u64" or kb != "u64":
            raise Unsupported(f"{meth} on {ka} and {kb}")
        ty = num_types(a, b, meth)
        a, b = self.once(a, ka, pre, cells=True), self.once(b, kb, pre, cells=True)
        if meth in ("min", "max"):
            less = f"(sLt ({a}) ({b}))" if ty in SIGNED else f"(({a}) < ({b}))"
            pick = min if meth == "min" else max
            return Num(f"(if {less} then {a if meth == 'min' else b} else {b if meth == 'min' else a})", ty, pick(a.lo, b.lo), pick(a.hi, b.hi)), "u64"
        if ty not in UNSIGNED:
            raise Unsupported(f"{meth} on {ty}")
        (how, op), top = meth.split("_"), UNSIGNED[ty]
        lo, hi = arith_range({"add": "+", "sub": "-", "mul": "*", "div": "/", "rem": "%"}[op], a, b)
        fits = {"add": f"({a} + {b} >= {a} && {a} + {b} <= {top})", "sub": f"({b} <= {a})", "mul": f"({a} == 0 || ({a} * {b}) / {a} == {b} && {a} * {b} <= {top})",
                "div": f"({b} != 0)", "rem": f"({b} != 0)"}[op]
        value = f"({a} { {'add': '+', 'sub': '-', 'mul': '*', 'div': '/', 'rem': '%'}[op]} {b})"
        if how == "saturating":
            if op not in ("add", "sub", "mul"):
                raise Unsupported(meth)
            return Num(f"(if {fits} then {value} else {0 if op == 'sub' else top})", ty, max(lo, 0), min(max(hi, 0), top)), "u64"
        return self.option(fits, value, ty, pre)

    def option(self, some, value, ty, pre):
        """The cells of an `Option<ty>`."""
        v = fresh("opt", pre)
        pre += [f"  let {v} ← stackAlloc 16", f"  storeU64 {v} 0 (if {some} then 1 else 0)", f"  storeU64 {v} 8 0", f"  if {some} then storeU64 {v} 8 {value}"]
        return (v, "0", ("prim", ty)), "opt"

    def convert(self, ty, can_fail, e, env, pre):
        """`u64::from(x)`; `u8::try_from(x)`, read as an option."""
        x, kd = self.lower(e, env, pre)
        if kd == "bool" and not can_fail:
            x, kd = Num(f"(if {x} then 1 else 0)", "bool", 0, 1), "u64"
        if kd == "u64" and ty == "u128" and getattr(x, "ty", None) in (*UNSIGNED, "bool") and not can_fail:
            return Wide((x, "0"), ty), "wide"
        if kd != "u64" or getattr(x, "ty", None) is None or x.ty in SIGNED or ty in WIDE:
            raise Unsupported(f"{ty}::{'try_' * can_fail}from({getattr(x, 'ty', None) or kd})")
        top = {**UNSIGNED, **SIGNED}[ty]
        if not can_fail:
            if x.hi > top:
                raise Unsupported(f"{ty}::from({x.ty})")
            return Num(x, ty, x.lo, x.hi), "u64"
        v = fresh("n", pre)
        pre.append(f"  let {v} : UInt64 := {x}")
        return self.option(f"({v} <= {top})", v, ty, pre)

    def arith(self, op, a, b, pre):
        """`a op b` as Rust computes it: in `UInt64` when no value can overflow the operands' type or
        divide by zero, else a statement that panics where Rust does (`Sol2Lean.Num`). Built without
        overflow checks, `+ - *` wrap at the type's width."""
        ty = num_types(a, b, f"`{op}`")
        if ty in SIGNED:
            return self.arith_signed(op, a, b, ty, pre)
        lo, hi = arith_range(op, a, b)
        top = UNSIGNED.get(ty, 2**64 - 1)
        if b.lo > 0 if op in "/%" else lo >= 0 and hi <= top:
            return Num(f"({a} {op} {b})", ty, lo, hi)
        if ty is None:
            raise Unsupported(f"`{op}` on literals can overflow")
        fn, args = {"+": "addChk", "-": "subChk", "*": "mulChk", "/": "divChk", "%": "remChk"}[op], f"({a}) ({b})"
        if op in "+-*":
            checks = self.m.get("overflow_checks")
            if checks is None:
                raise Unsupported(f"`{op}` on {ty} can overflow, and the model does not say if the build checks it")
            if not checks:
                wrapped = f"({a} {op} {b})"
                return Num(wrapped if top == 2**64 - 1 else f"({wrapped} &&& {top})", ty)
            if op != "-" and top != 2**64 - 1:
                fn, args = fn + "Max", f"{args} {top}"
        v = fresh("n", pre)
        pre.append(f"  let {v} ← {fn} {args}")
        return Num(v, ty, max(lo, 0), min(max(hi, 0), top))

    def arith_signed(self, op, a, b, ty, pre):
        """`arith` for the signed types. The narrower ones are computed on 64 bits, where they cannot
        overflow, then checked or wrapped at their width; `MIN / -1` and `MIN % -1` always panic."""
        lo, hi = arith_range(op, a, b)
        top, bits = SIGNED[ty], 8 * PRIM.get(ty, 8)

        def bind(call):
            v = fresh("n", pre)
            pre.append(f"  let {v} ← {call}")
            return v
        if op in "/%":
            pure = {"/": "divTruncI64", "%": "remTruncI64"}[op]
            if b.lo > 0:
                return Num(f"({pure} ({a}) ({b}))", ty, lo, hi)
            q = bind(f"divChkI64 ({a}) ({b})")
            if bits < 64:
                q = bind(f"fitChkI {bits} {q}")
            return Num(q if op == "/" else f"({pure} ({a}) ({b}))", ty)
        plain = f"({a} {op} {b})"
        if -top - 1 <= lo and hi <= top:
            return Num(plain, ty, lo, hi)
        checks = self.m.get("overflow_checks")
        if checks is None:
            raise Unsupported(f"`{op}` on {ty} can overflow, and the model does not say if the build checks it")
        if not checks:
            return Num(plain if bits == 64 else f"(signExt {bits} {plain})", ty)
        if bits < 64:
            return Num(bind(f"fitChkI {bits} {plain}"), ty)
        return Num(bind(f"{ {'+': 'addChkI64', '-': 'subChkI64', '*': 'mulChkI64'}[op]} ({a}) ({b})"), ty)

    def int_value(self, v, ty):
        x = int_num(v, ty)
        return x, "wide" if isinstance(x, Wide) else "u64"

    def wide(self, op, a, b, pre):
        """`a op b` on 128-bit integers."""
        ty = a.ty or b.ty
        if ty not in WIDE:
            raise Unsupported(f"`{op}` on {ty or 'integers'} and a literal above 64 bits")
        a, b = widen(a, ty), widen(b, ty)
        if op in ("==", "!="):
            eq = f"({a[0]} == {b[0]} && {a[1]} == {b[1]})"
            return (eq if op == "==" else f"(!{eq})"), "bool"
        if op in ("<", "<=", ">", ">="):
            sign = lambda hi: f"({hi} ^^^ 0x8000000000000000)" if ty == "i128" else hi
            lt = lambda x, y: f"(lt128 {sign(x[1])} {x[0]} {sign(y[1])} {y[0]})"
            return {"<": lt(a, b), ">": lt(b, a), "<=": f"(!{lt(b, a)})", ">=": f"(!{lt(a, b)})"}[op], "bool"
        if ty != "u128" or op not in "+-*/%":
            raise Unsupported(f"`{op}` on {ty}")
        if op in "+-*" and not self.m.get("overflow_checks"):
            raise Unsupported(f"`{op}` on u128 can overflow, in a build without overflow checks")
        v = fresh("w", pre)
        if op in "/%":  # a zero divisor panics
            pre += [f"  let {v} ← stackAlloc 32", f"  divRem128 {a[1]} {a[0]} {b[1]} {b[0]} {v} ({v} + 16)"]
            out = {"/": 0, "%": 16}[op]
        else:
            pre += [f"  let {v} ← stackAlloc 48"] + [f"  storeU64 {v} {8 * i} {x}" for i, x in enumerate((*a, *b))]
            pre.append(f"  { {'+': 'add128Chk', '-': 'sub128Chk', '*': 'mul128Chk'}[op]} {v} ({v} + 16) ({v} + 32)")
            out = 32
        return Wide((f"(← loadU64 {v} {out})", f"(← loadU64 {v} {out + 8})"), ty), "wide"

    def opened(self, e, env, pre):
        """`e` with `opt.as_ref().unwrap()` and `opt.as_ref().ok_or(MyError::X)?`, for an optional account
        `opt`, turned into the account; `pre` gets the test. Also the `env` where it is one."""
        if e[0] not in ("field", "call", "try"):
            return e, env
        x, fail = None, None
        if e[0] == "call" and e[2] == "unwrap":
            x, fail = e[1], lambda a: f"  if {a} == 0 then rustPanic"
        elif e[0] == "try" and e[1][0] == "call" and e[1][2] == "ok_or" and len(e[1][3]) == 1 and e[1][3][0][0] == "path":
            x, fail = e[1][1], lambda a: f"  SolanaM.require ({a} != 0) {self.error_of(e[1][3][0])}"
        while x and x[0] == "call" and x[2] == "as_ref":
            x = x[1]
        if x and x[0] == "path" and len(x[1]) == 1 and x[1][0] in env["optional"]:
            name = x[1][0]
            pre.append(fail(env["accounts"][name]))
            env["opened"].add(name)
            return x, {**env, "optional": env["optional"] - {name}}
        inner, env = self.opened(e[1], env, pre)
        return (e if inner is e[1] else (e[0], inner, *e[2:])), env

    def account_info(self, e, env, any_type=False):
        """The account whose `AccountInfo` `e` is: one of a type that dereferences to it, or any after `to_account_info()`."""
        while e[0] == "un" and e[1] in "&*" or e[0] == "call" and e[2] in ("to_account_info", "clone") and not e[3]:
            any_type |= e[0] == "call" and e[2] == "to_account_info"
            e = e[2] if e[0] == "un" else e[1]
        f = next((f for f in env["fields"] if e == ("path", [f["name"]])), None) if len(e) == 2 else None
        return env["accounts"][f["name"]] if f and f["name"] not in env["optional"] and (any_type or f["kind"] in RAW_ACCOUNTS) else None

    def sysvar_get(self, e):
        """`Clock` for `Clock::get()?` or `Clock::get().unwrap()`."""
        call = e[1] if e[0] == "try" or e[0] == "call" and e[2] == "unwrap" else ("",)
        if call[0] != "fn" or call[2] or call[1][-1] != "get" or len(call[1]) < 2 or len(call[1]) > 2 and not KNOWN_CRATES.match(call[1][0]):
            return None
        return None if call[1][-2] in self.T.defs or "::".join(call[1][-2:]) in self.m.get("fns", {}) else call[1][-2]

    def struct_at(self, e, env):
        """(struct type, context offset) when `e` names a struct value held in context cells: an
        account record, a struct argument, or a struct field of either."""
        if e[0] == "lowered":
            return (e[1][2], e[1][1]) if e[2] == "struct" and e[1][0] == "ctx" else None
        if e[0] == "un" and e[1] in "&*":
            of = self.struct_at(e[2], env)
            if of and e[1] == "*" and self.derefs(("named", of[0])):
                raise Unsupported(f"`*` on {of[0]}, which gives another value")
            return of
        if e[0] == "path" and len(e[1]) == 1:
            n = e[1][0]
            if n in env["records"] and n not in env["optional"]:
                return env["records"][n]
            if n in env["args"] and env["args"][n][1][0] == "named" and self.T.defs.get(env["args"][n][1][1], {}).get("fields") is not None:
                return env["args"][n][1][1], env["args"][n][0]
        if e[0] == "field":
            outer = self.struct_at(e[1], env)
            if outer:
                lay, _ = self.T.layout(outer[0])
                for fn, ty, o in lay:
                    if fn == e[2] and ty[0] == "named" and self.T.defs.get(ty[1], {}).get("fields") is not None:
                        return ty[1], f"{outer[1]} + {o}"
        return None

    def in_memory(self, e, env, pre):
        """(address, type) of `x.load()?`, and of a field or an element of it; `pre` gets the call."""
        if e[0] == "lowered" and e[2] == "memory":
            return e[1]
        if e[0] == "try" and e[1][0] == "call" and e[1][2] in ("load", "load_mut") and not e[1][3]:
            x = e[1][1]
            f = next((f for f in env["fields"] if x == ("path", [f["name"]])), None)
            if not f or not self.loader(f) or f["name"] in env["optional"]:
                return None
            if not env.get("exits", True):
                raise Unsupported("`?` in a function called without `?`")
            at = fresh("at", pre)
            pre.append(f"  let {at} ← unnamed ({f['inner']}.{'load' if e[1][2] == 'load' else 'loadMut'} {env['accounts'][f['name']]})")
            return at, f["inner"]
        if e[0] == "un" and e[1] in "&*":
            return self.in_memory(e[2], env, pre)
        if e[0] not in ("field", "index") or e[0] == "index" and e[2][0] == "range" or not (at := self.in_memory(e[1], env, pre)):
            return None
        p, ty = at
        if e[0] == "field":
            if self.T.defs.get(ty, {}).get("fields") is None or e[2] not in (fields := self.memory_fields(ty)):
                raise Unsupported(f"field {e[2]} of {ty}")
            of, o = fields[e[2]]
        else:
            m = re.fullmatch(r"\[(.+);\s*(\d+)\s*\]", ty)
            try:
                i = self.const_int(e[2])
            except Unsupported:
                i = None
            if not m or i is None or i >= int(m.group(2)):
                raise Unsupported(f"element of {ty}")
            of = m.group(1).strip()
            o = i * self.rust_size(of)
        base, _, o0 = p.partition(" + ")
        return f"{base} + {int(o0 or 0) + o}", of

    def memory_value(self, p, ty, want=None):
        """The value of type `ty` (its text, or what `parse_ty` made of it) at the address `p`."""
        t = ty if isinstance(ty, tuple) else parse_ty(ty)
        if t[0] == "pubkey":
            return f"({p})", "key"
        if t[0] == "arr" and t[1] == ("prim", "u8"):
            return (f"({p})", str(t[2])), "bytes"
        if t[0] != "prim":
            raise Unsupported(f"a value in memory of type {ty}")
        base, _, o = p.partition(" + ")
        word = lambda bits, d=0: f"(← loadU{bits} {base} {int(o or 0) + d})" + ("" if bits == 64 else ".toUInt64")
        if t[1] in WIDE:
            return Wide((word(64), word(64, 8)), t[1]), "wide"
        if t[1] == "bool":  # another byte than 0 and 1 is undefined behavior in Rust
            return (f"({word(8)} != 0)", "bool") if want == "bool" else (num_cell(word(8), "bool"), "u64")
        return num_cell(word(8 * PRIM[t[1]]), t[1]), "u64"

    def cell_value(self, off, ty, want=None):
        """The value of type `ty` whose cells start at context offset `off`."""
        return self.cell_value_at("ctx", off, ty, want)

    def cell_value_at(self, base, off, ty, want=None):
        """The value of type `ty` whose cells start at `base + off` (an option: its cells, kind opt)."""
        if ty[0] == "opt":
            return (base, off, ty[1]), "opt"
        cell = lambda d: f"(← loadU64 {base} {int(off) + d})" if off.isdigit() else f"(← loadU64 {base} ({off} + {d}))"
        if ty[0] == "pubkey":
            return cell(0), "key"
        if ty[0] == "prim":
            if ty[1] == "bool" and want == "bool":
                return f"({cell(0)} != 0)", "bool"  # a `bool` cell holds 0 or 1
            if ty[1] in WIDE:
                return Wide((cell(0), cell(8)), ty[1]), "wide"
            return num_cell(cell(0), ty[1]), "u64"
        if ty[0] == "arr" and ty[1] == ("prim", "u8"):
            return (cell(0), str(ty[2])), "bytes"
        if ty[0] == "string" or (ty[0] == "vec" and ty[1] == ("prim", "u8")):
            return (cell(0), cell(16)), "bytes"
        if ty[0] == "vec":
            return (cell(0), cell(8), cell(16), ty[1]), "vec"
        if ty[0] == "named" and self.T.named(ty[1])["variants"] is not None:
            return (cell(0), cell(8) if self.T.data(ty) else None, ty[1]), "enum"
        if ty[0] == "named":
            return (base, off, ty[1]), "struct"
        raise Unsupported(f"value of type {ty}")

    def arg_value(self, name, env):
        off, ty = env["args"][name]
        return self.cell_value(str(off), ty)

    def find_address(self, seeds, program, env, pre):
        """`Pubkey::find_program_address(&[..], &program)`: a pointer to the address, and the bump."""
        seeds = unborrowed(seeds)
        if seeds[0] != "arr":
            raise Unsupported("find_program_address of seeds that are not in a list")
        parts, (prog, kd) = [self.seed_of(x, env, pre) for x in seeds[1]], self.lower(program, env, pre)
        if kd != "key":
            raise Unsupported(f"find_program_address for a program of kind {kd}")
        sd, b, n = fresh("sd", pre), fresh("bump", pre), 16 * len(parts)
        pre += [f"  let {sd} ← stackAlloc {n + 32}", *(f"  seedAt {sd} {i} {p} {ln}" for i, (p, ln) in enumerate(parts)),
                f"  let {b} ← findPda {sd} {len(parts)} {prog} ({sd} + {n})"]
        return f"({sd} + {n})", Num(f"{b}.toUInt64", "u8")

    def slice(self, e, env, pre):
        """The bytes `e` stands for: a pointer, a length."""
        return ("0", "0") if unborrowed(e) == ("arr", []) else self.seed_of(e, env, pre)

    def hashed(self, algorithm, many, data, env, pre):
        """`hash(data)`, `hashv(&[a, b])`: a pointer to the 32 bytes of the hash."""
        if many and unborrowed(data)[0] != "arr":
            raise Unsupported("hashv of something else than a list")
        parts = [self.slice(x, env, pre) for x in (unborrowed(data)[1] if many else [data])]
        v, n = fresh("hash", pre), 16 * len(parts)
        pre += [f"  let {v} ← stackAlloc {32 + n}", *(f"  seedAt ({v} + 32) {i} {p} {ln}" for i, (p, ln) in enumerate(parts)),
                f"  let _ ← {algorithm} ({v} + 32) {len(parts)} {v}"]
        return v, "32"

    def parsed(self, text, env):
        """An expression of a constraint: what names an account is one name (`pay.house`)."""
        return dotted(Parser(text).parse(), env.get("structs"))

    def payer(self, c, env):
        """The account `payer` names, one of a struct of accounts too."""
        name = "".join(c["payer"].split())
        if name not in env["accounts"]:
            raise Unsupported(f"payer = {c['payer']}")
        return env["accounts"][name]

    def as_seed(self, s, env, pre):
        return self.seed_of(self.parsed(s, env), env, pre)

    def seed_of(self, e, env, pre):
        x, kd = self.lower(e, env, pre)
        if kd == "key":
            return x, "32"
        if kd == "acct":
            return f"(AccountView.keyPtr {x})", "32"
        if kd == "bytes":
            return x
        raise Unsupported(f"seed {e} of kind {kd}")

    # --- `msg!` texts ---
    def msg_literals(self):
        """One writer per text piece of the crate's `msg!` format strings (`logBuf` needs runtime
        buffers; lean-svm allows string literals only in `LeanSVM.log`)."""
        logs = self.m.get("logs") or []
        pieces = []  # (text, format)
        for fmt in logs:
            parts, cur, i, holes = [], "", 0, 0
            while i < len(fmt):
                c = fmt[i]
                if fmt.startswith("{{", i) or fmt.startswith("}}", i):
                    cur += c
                    i += 2
                elif c == "{":
                    j = fmt.find("}", i)
                    parts.append(cur)
                    cur = ""
                    holes += 1
                    i = j + 1 if j >= 0 else len(fmt)
                else:
                    cur += c
                    i += 1
            parts.append(cur)
            if holes:
                pieces += [(p, fmt) for p in parts if p]
        if not pieces:
            return []
        L = ["", "/-! ### `msg!` texts of the Rust source",
             "Every `msg!` format string with placeholders, cut at them; one writer per text piece:",
             "`lit… (buf off : UInt64) : SolanaM UInt64` writes the UTF-8 bytes at `buf + off` and returns",
             "the new offset, like `fmtU64` / `fmtBase58` / `fmtDebugStr`. Build the line in a buffer, then",
             "`logBuf buf len`. A `msg!` without placeholders is a constant line: `LeanSVM.log \"…\"`. -/", ""]
        names, done = set(), {}
        sym = {"!": "Bang", "%": "Pct", ".": "Dot", ",": "Comma", ":": "Colon", " ": "Sp", "-": "Dash", "?": "Q",
               "(": "Paren", ")": "Paren", "'": "Quote", '"': "Quote", "=": "Eq", "/": "Slash", "[": "Br", "]": "Br"}
        for text, fmt in pieces:
            if text in done:
                continue
            words = re.findall(r"[A-Za-z0-9]+", text)
            base = "lit" + ("".join(w[:1].upper() + w[1:] for w in words[:4]) if words
                            else "".join(sym.get(ch, "Sym") for ch in text.strip() or " ")[:24])
            name, k = base, 2
            while name in names:
                name, k = f"{base}{k}", k + 1
            names.add(name)
            done[text] = name
            b = text.encode()
            esc = text.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n")
            fesc = fmt.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n")
            L.append(f'/-- `{name} buf off`: "{esc}" ({len(b)} bytes), in `msg!("{fesc}")` -/')
            L.append(f"@[noinline] def {name} (buf off : UInt64) : SolanaM UInt64 := do")
            p = 0
            while p + 8 <= len(b):
                L.append(f"  storeU64 (buf + off) {p} {hx(u64le(b[p:p + 8]))}")
                p += 8
            for w, st in ((4, "storeU32"), (2, "storeU16"), (1, "storeU8")):
                if p + w <= len(b):
                    L.append(f"  {st} (buf + off) {p} {int.from_bytes(b[p:p + w], 'little'):#x}")
                    p += w
            L += [f"  return off + {len(b)}", ""]
        return L

    # --- Validate.lean ---
    def validate_lean(self):
        if all("idl_variant" in ix for ix in self.m["instructions"]):  # none but Anchor's IDL instructions
            raise Unsupported("no instruction: not a program")
        L = [f"/- Generated by tools/s2l_gen.py (profile {self.prof_name}). Do not edit: regenerate. -/",
             f"import Gen.{self.mod}.Types", f"import Gen.{self.mod}.Holes", "", "open LeanSVM", "open Sol2Lean",
             "", "set_option linter.unusedVariables false  -- generated code: contexts and records are passed whole", f"namespace {self.ns}", ""]
        self.loops = []
        fields = []
        for ix in self.m["instructions"]:
            with self.told(ix["name"]):
                fields += self.validate_ix(ix)
        L += [*(x for loop in self.loops for x in loop), *fields, f"end {self.ns}", ""]
        self.ix_fns = {m[1]: m[2] for m in re.finditer(r"def (validate\w+) .*\n((?:  .*\n)+)", "\n".join(fields) + "\n")}
        return "\n".join(L)

    def deser(self, ixn, f, a, env):
        """Typed `try_accounts` of one field (deserialization checks)."""
        k, inner, name = f["kind"], f["inner"], f["name"]
        out = []
        P = self.prof_name
        if k == "Signer":
            out += self.check(ixn, name, "signer-type", "accountNotSigner", f"  chkSigner {a}")
        elif k in ("Account", "ProgramAccount"):
            rt = self.record_type(f)
            if rt and self.T.defs[rt].get("attr") == "builtin":
                out += self.check(ixn, name, "program-data", "accountNotInitialized/OwnedByWrongProgram/NotProgramData",
                                  f"  chkProgramDataAcc {a} (ctx + {env['records'][name][1]})")
            elif rt:
                if P == "0.14":
                    out += self.check(ixn, name, "program-account", "accountNotProgramOwned/Discriminator",
                                      f"  A014.chkProgramAccount {a} progId acct{rt} true")
                else:
                    out += self.check(ixn, name, "account", "accountNotInitialized/OwnedByWrongProgram/Discriminator",
                                      f"  {self.chk_account(a, rt, True)}")
                out += [f"  {rt}.loadAcc {a} (ctx + {env['records'][name][1]})"]
            elif inner == "Mint":
                out += self.check(ixn, name, "spl-mint", "accountOwnedByWrongProgram/DidNotDeserialize", f"  chkSplMint {a}")
            elif inner == "TokenAccount":
                out += self.check(ixn, name, "spl-token-account", "accountOwnedByWrongProgram/DidNotDeserialize",
                                  f"  chkSplTokenAccount {a}")
            else:
                raise self.unknown_account(inner)
        elif k == "AccountLoader":
            if P == "0.14":
                raise Unsupported("AccountLoader in 0.14")
            out += self.check(ixn, name, "account-loader", "accountOwnedByWrongProgram/Discriminator", f"  {self.chk_account(a, self.loader(f), True, True)}")
        elif k == "InterfaceAccount":
            fn = {"Mint": "chkIfaceMint", "TokenAccount": "chkIfaceTokenAccount"}.get(inner)
            if not fn:
                raise Unsupported(f"InterfaceAccount<{inner}>")
            out += self.check(ixn, name, "interface-account", "accountOwnedByWrongProgram/DidNotDeserialize", f"  {fn} {a} {self.unpack_version()}")
        elif k == "Program":
            given = (self.m.get("programs") or {}).get(inner)
            pk = None if given else KNOWN_PROGRAMS.get(inner)
            if not pk and inner.replace("_", "").lower() == (self.m.get("name") or "").replace("_", "").lower():
                pk = self.pid  # `Program<'info, crate::program::Self>`: the program itself
            anyone = inner == "__SolanaProgramUnitType"  # `Program<'info>`
            if not pk and not given and not anyone:
                raise Unsupported(f"Program<{inner}>")
            w = [] if anyone else self.key_const(given) if given else key_words(pk)
            if anyone or self.p.get("program_default_id_unchecked") and not any(w):
                # 1.0.0–1.0.1: no key check for an all-zero id (`Program<System>`)
                out += self.check(ixn, name, "program", "invalidProgramExecutable",
                                  f"  requireA (← AccountView.isExecutable {a}) AErr.invalidProgramExecutable")
            else:
                out += self.check(ixn, name, "program", "invalidProgramId",
                                  f"  chkProgram {a} {' '.join(hx(x) for x in w)}")
        elif k == "Interface":
            if inner != "TokenInterface":
                raise Unsupported(f"Interface<{inner}>")
            out += self.check(ixn, name, "interface", "invalidProgramId", f"  chkTokenInterface {a}")
        elif k == "SystemAccount":
            out += self.check(ixn, name, "system-account", "accountNotSystemOwned", f"  chkSystemAccount {a}")
        elif k == "Sysvar":
            if inner == "Rent" and P == "0.14":
                out += self.check(ixn, name, "sysvar-rent", "InvalidArgument", f"  A014.chkRentSysvar {a}")
            elif inner == "Rent":
                out += self.check(ixn, name, "sysvar-rent", "AccountSysvarMismatch", f"  chkSysvarRent {a}")
            elif inner == "SlotHashes" and P != "0.14":  # `SlotHashes::from_account_info` always fails
                out += self.check(ixn, name, "sysvar", "AccountSysvarMismatch", f"  requireA false {self.err('accountSysvarMismatch')}")
            elif inner in SYSVARS and P != "0.14":
                module, size, bools, _ = SYSVARS[inner]
                out += self.check(ixn, name, "sysvar", "AccountSysvarMismatch", [
                    f"  chkSysvar {a} {' '.join(hx(x) for x in key_words(KNOWN_IDS[module]))} {size}", *(f"  chkSysvarBool {a} {o}" for o in bools)])
            else:
                raise Unsupported(f"Sysvar<{inner}>")
        elif k in ("UncheckedAccount", "AccountInfo"):
            pass
        else:
            raise Unsupported(f"account kind {k}")
        return out

    def given(self, ixn, f, env, *exprs):
        """Anchor's `generate_check`: the optional accounts a constraint names (`payer`, a `has_one`
        target, …) must be there. They are ordinary accounts for the rest of this constraint."""
        names = [n for n in dict.fromkeys((e or "").strip() for e in exprs) if n in env["optional"]]
        env["optional"].difference_update(names)
        return self.check(ixn, f["name"], "present", "constraintAccountIsNone", [
            x for n in names for x in self.named(n, f"requireA ({env['accounts'][n]} != 0) {self.err('constraintAccountIsNone')}")]) if names else []

    def constraint(self, ixn, f, c, a, env):
        """The lines of one constraint. In its own constraints, an optional account is there (`if let
        Some(x) = &x`); another one is an `Option`."""
        env = {**env, "optional": env["optional"] - {f["name"]}, "opened": set()}
        lines = self.constraint_lines(ixn, f, c, a, env)
        for o in env["optional"] - env["opened"]:
            var = env["accounts"][o]
            if re.search(rf"\b{var}\b(?! [!=]= 0\))", "\n".join(x for x in lines if not x.strip().startswith("--"))):
                raise Unsupported(f"{c['kind']} of {f['name']} with the optional account {o}")
        return lines

    def is_key(self, ixn, ptr, expr, c, name, what, code, env):
        """The key at `ptr` is a constant, or one the accounts hold (`address = config.game_verifier`)."""
        pre = []
        try:
            test = f"requireKeyConst ({ptr}) {' '.join(hx(x) for x in self.key_const(expr))}"
        except Unsupported:
            x, kd = self.lower(self.parsed(expr, env), env, pre)
            if kd != "key":
                raise
            test = f"requireSameKey ({ptr}) {x}"
        fail = f"{test} {self.user_err(c['error']) if c.get('error') else f'(aerr {self.err(code)})'}"
        return self.check(ixn, name, what, code, pre + [f"  {fail}"] if pre else f"  {fail}")

    def constraint_lines(self, ixn, f, c, a, env):
        k, name = c["kind"], f["name"]
        P = self.p
        if k in ("mut", "signer") and c.get("error"):  # `mut @ MyError::Variant`: the same test, the program's error
            test = {"mut": "isWritable", "signer": "isSigner"}[k]
            return self.check(ixn, name, k, "custom", f"  SolanaM.require (← AccountView.{test} {a}) {self.user_err(c['error'])}")
        if k == "dup":  # leaves the field out of the duplicate-mutable check (`validate_ix`)
            return []
        if k == "zeroed":
            rt = self.record_type(f) or self.loader(f)
            if not rt:
                raise self.unknown_account(f["inner"])
            own = len(self.disc(self.T.defs[rt], "account")) != 8
            if P["zero"] == "0.14":
                lines = self.check(ixn, name, "zero", "constraintZero", f"  A014.chkZeroDisc {a}")
                lines += [f"  A014.chkProgramAccount {a} progId acct{rt} false"]
            elif P["zero"] == "panic":
                # 0.27–0.32 and 1.0–1.1: `&__data[..8]` panics under 8 bytes; 0.31, 0.32 and 1.x then
                # refuse the key of an earlier `zero` / `init` field (`ConstraintZero`)
                lines = self.check(ixn, name, "zero", "constraintZero", f"  {f'{rt}.chkZero' if own else 'chkZeroDiscPanic'} {a}")
            else:
                lines = self.check(ixn, name, "zero", "accountDidNotDeserialize/constraintZero", f"  {f'{rt}.chkZero' if own else 'chkZeroDisc'} {a}")
            if P["zero"] != "0.14":
                if P.get("zero_unique"):
                    for o in env["fields"][:[x["name"] for x in env["fields"]].index(name)]:
                        if any(x["kind"] in ("zeroed", "init") for x in o["constraints"]):
                            other = env["accounts"][o["name"]]
                            if o.get("optional"):
                                env["opened"].add(o["name"])
                                lines += [f"  if ({other} != 0) then"]
                            lines += [("  " if o.get("optional") else "") + f"  requireA (!(← pubkeyEq (AccountView.keyPtr {a}) (AccountView.keyPtr {other}))) {self.err('constraintZero')}"]
                lines += [f"  {self.chk_account(a, rt, False, bool(self.loader(f)))}"]
            if not self.loader(f):
                lines += [f"  {rt}.loadAcc {a} (ctx + {env['records'][name][1]})"]
            return lines
        if k == "mut":
            return self.check(ixn, name, "mut", "constraintMut", f"  {P['mut']} {a}")
        if k == "signer":
            return self.check(ixn, name, "signer", "constraintSigner", f"  {P['signer']} {a}")
        if k == "has_one" and (self.loader(f) or self.spl_kind(env, name)):
            there, pre = self.given(ixn, f, env, c["target"]), []
            x, kd = self.lower(("field", ("try", ("call", ("path", [name]), "load", [])) if self.loader(f) else ("path", [name]), c["target"]), env, pre)
            if kd != "key":
                raise Unsupported(f"has_one = {c['target']}, of kind {kd}")
            fail = self.user_err(c["error"]) if c.get("error") else f"(aerr {self.err('constraintHasOne')})"
            return there + self.check(ixn, name, f"has_one:{c['target']}", "custom" if c.get("error") else "constraintHasOne",
                                      pre + [f"  requireSameKey {x} (AccountView.keyPtr {env['accounts'][c['target']]}) {fail}"])
        if k == "has_one":
            rt, off = env["records"].get(name, (None, 0))
            o = next((o for fn, _, o in self.T.layout(rt)[0] if fn == c["target"]), None) if rt else None
            if o is None:
                raise Unsupported(f"has_one = {c['target']} on {f['inner']}")
            tgt = env["accounts"][c["target"]]
            there = self.given(ixn, f, env, c["target"])
            if c.get("error"):  # `has_one = target @ MyError::Variant`: the same test, the program's error
                return there + self.check(ixn, name, f"has_one:{c['target']}", "custom",
                                  f"  requireSameKey (← loadU64 ctx ({off} + {o})) (AccountView.keyPtr {tgt}) {self.user_err(c['error'])}")
            return there + self.check(ixn, name, f"has_one:{c['target']}", "constraintHasOne",
                              f"  {P['has_one']} (← loadU64 ctx ({off} + {o})) {tgt}")
        if k == "raw":
            fail = f"(aerr {self.err('constraintRaw')})"
            if c.get("error"):
                fail = self.user_err(c["error"])
            pre = []
            try:
                x, kd = self.lower(self.parsed(c["expr"], env), env, pre, want="bool")
                if kd != "bool":
                    raise Unsupported(f"a constraint of kind {kd}")
                body = pre + [f"  SolanaM.require {x} {fail}"]
            except Unsupported as ex:
                hn = f"hole{camel(ixn)}{camel(self.at + name)}{len(self.holes)}"
                self.holes.append({"name": hn, "instruction": ixn, "account": self.at + name, "expr": c["expr"], "why": str(ex)})
                body = [f"  SolanaM.require (← {hn} ctx progId) {fail}"]
            return self.check(ixn, name, "raw", "constraintRaw", body)
        if k == "rent_exempt":
            if not c["enforce"]:
                return []
            fn = "A014.chkRentExempt" if self.prof_name == "0.14" else "chkRentExempt"
            return self.check(ixn, name, "rent_exempt", "constraintRentExempt", f"  {fn} {a}")
        if k == "associated_token":
            there, pre = self.given(ixn, f, env, c["wallet"], c["mint"], c.get("token_program")), []
            if c.get("token_program") and P.get("ata_classic_derivation"):
                raise Unsupported("associated_token::token_program in 0.28 (address derived with the classic Token id)")
            tok = f" {self.key_ref(c['token_program'], env, pre)}" if c.get("token_program") else ""
            n = len(pre)
            wallet = self.key_ref(c["wallet"], env, pre)
            m = len(pre)
            mint = self.key_ref(c["mint"], env, pre)
            lines = [f"  chkAssociated{'' if tok else 'Classic'} {a} {wallet} {mint}{tok}"]
            if pre:  # each operand is evaluated after the test of the one before
                lines = [*pre[:n], *([f"  chkAssociatedProgram {a}{tok}"] if tok else []), *pre[n:m], f"  chkTokenAuthority {a} {wallet}", *pre[m:], *lines]
            return there + self.check(ixn, name, "associated_token", f"constraintTokenMint/Owner/{'TokenProgram/' if tok else ''}accountNotAssociatedTokenAccount",
                                      lines if pre else lines[0])
        if k == "token_account":
            # anchor-syn `generate_constraint_token_account`: authority, then mint, then token program
            parts, refs = [], {}
            shown = (lambda x: x) if self.p.get("token_named") else (lambda x: f"  {self.unnamed(x.strip())}")
            for arg, fn, err in [("authority", "chkTokenAuthority", "constraintTokenOwner"), ("mint", "chkTokenMint", "constraintTokenMint"),
                                 ("token_program", "chkTokenTokenProgram", "constraintTokenTokenProgram")]:
                if c.get(arg):
                    pre = []
                    there = self.given(ixn, f, env, c[arg])
                    refs[arg] = self.key_ref(c[arg], env, pre)
                    parts.append((there, pre, shown(f"  {fn} {a} {refs[arg]}"), err))
            if any(there or pre for there, pre, *_ in parts):  # each after its own test
                return [x for there, pre, line, err in parts for x in there + self.check(ixn, name, "token_account", err, [*pre, line])]
            lines = [line for _, _, line, _ in parts]
            if c.get("mint") and c.get("authority"):
                lines[:2] = [shown(f"  chkTokenMintAuthority {a} {refs['mint']} {refs['authority']}")]
            what = "/".join(x for x, y in (("constraintTokenOwner", "authority"), ("constraintTokenMint", "mint"),
                                           ("constraintTokenTokenProgram", "token_program")) if c.get(y))
            if c.get("mint") and c.get("authority") and not c.get("token_program"):
                what = "constraintTokenMint/constraintTokenOwner"  # the name the earlier reports use
            return self.check(ixn, name, "token_account", what, lines if len(lines) > 1 else lines[0])
        if k == "mint":
            return self.mint_checks(ixn, f, a, env, c["args"], ("decimals", "authority", "freeze_authority", "token_program"))
        if k == "executable":
            return self.check(ixn, name, "executable", "constraintExecutable",
                              f"  requireA (← AccountView.isExecutable {a}) {self.err('constraintExecutable')}")
        if k == "address":
            return self.is_key(ixn, f"AccountView.keyPtr {a}", c["address"], c, name, "address", "constraintAddress", env)
        if k == "owner":  # the account's owner program
            return self.is_key(ixn, f"AccountView.ownerPtr {a}", c["owner"], c, name, "owner", "constraintOwner", env)
        if k == "realloc" and self.loader(f):
            raise Unsupported(f"realloc of an AccountLoader<{f['inner']}>")
        if k in ("close", "realloc") and (rt := self.record_type(f) or self.loader(f)) and self.owner(rt):
            raise Unsupported(f"{k} of an account of another program ({f['inner']})")
        if k == "close":
            there = self.given(ixn, f, env, c["sol_dest"])
            dest = self.acct_ref(c["sol_dest"], env, [])  # a field's name
            return there + self.check(ixn, name, "close", "constraintClose",
                              f"  requireA (!(← pubkeyEq (AccountView.keyPtr {a}) (AccountView.keyPtr {dest}))) {self.err('constraintClose')}")
        if k == "seeds" and any(x["kind"] == "init" and x.get("seeds") for x in f["constraints"]):
            return []  # checked by `init` (1.x and 0.32 codegen emit nothing here)
        if k == "init":
            return self.init_lines(ixn, f, c, a, env)
        if k == "realloc":
            if self.prof_name == "0.14":
                raise Unsupported("realloc in 0.14")
            pre = []
            sp, _ = self.lower(self.parsed(c["space"], env), env, pre)
            payer = self.payer(c, env)
            run = f"  {self.p['realloc_fn']} {env['system']} {payer} {a}"
            cells = env["resized"]
            if a not in cells:
                return self.check(ixn, name, "realloc", "accountReallocExceedsLimit/…", pre + [f"{run} ({sp})"])
            # several `realloc` fields: not again the account an earlier one resized
            once = []
            for o in list(cells)[:list(cells).index(a)]:
                env["opened"] |= {n for n, x in env["accounts"].items() if x == o}  # its cell is 0 when it is `None`
                once += [f"  if (← loadU64 ctx {cells[o]}) == 1 then",
                         f"    requireA (!(← pubkeyEq (AccountView.keyPtr {a}) (AccountView.keyPtr {o}))) {self.err('accountDuplicateReallocs')}"]
            return self.check(ixn, name, "realloc", "accountDuplicateReallocs/accountReallocExceedsLimit/…", once + pre + [
                f"  let space := {sp}", f"  storeU64 ctx {cells[a]} (if (← AccountView.dataLen {a}) == space then 0 else 1)", f"{run} space"])
        if k == "seeds":
            pre = []
            seeds = c["list"]
            if seeds is None:
                raise Unsupported("seeds expression")
            parts = [self.as_seed(s, env, pre) for s in seeds]
            n = len(parts)
            bump = c.get("bump")
            # `seeds::program = expr`: the PDA of that program (`expr.key()`), else of this one
            prog = "progId"
            if c.get("program"):
                pp, ln = self.as_seed(c["program"], env, pre)
                if ln != "32":
                    raise Unsupported(f"seeds::program {c['program']}")
                prog = pp
            lines = pre + [f"  let sd ← stackAlloc {16 * (n + 1) + 48}"]
            for i, (p, ln) in enumerate(parts):
                lines.append(f"  seedAt sd {i} {p} {ln}")
            pda = f"(sd + {16 * (n + 1)})"
            if bump is not None:
                bx, _ = self.lower(self.parsed(bump, env), env, lines)
                # `Pubkey::create_program_address` tests the lengths itself; the syscall would abort
                lines += [f"  requireA ({ln} <= 32) {self.err('constraintSeeds')}" for _, ln in parts if not ln.isdigit() or int(ln) > 32]
                lines += [f"  storeU8 (sd + {16 * (n + 1) + 40}) 0 ({bx}).toUInt8",
                          f"  seedAt sd {n} (sd + {16 * (n + 1) + 40}) 1",
                          f"  requireA (← createPda sd {n + 1} {prog} {pda}) {self.err('constraintSeeds')}"]
            else:
                lines += [f"  let bump ← findPda sd {n} {prog} {pda}",
                          f"  storeU64 ctx {env['bumps'][name]} bump.toUInt64"]
            lines.append(f"  requireSameKey (AccountView.keyPtr {a}) {pda} (aerr {self.err('constraintSeeds')})")
            return self.check(ixn, name, "seeds", "constraintSeeds", lines)
        raise Unsupported(f"constraint {k}")

    def seeds_buffer(self, seeds, env, lines):
        """Seeds at `sd` (16 bytes each, one spare slot for the bump), PDA address at `sd + 16 * (n + 1)`,
        bump byte at `sd + 16 * (n + 1) + 40`. Returns n."""
        parts = [self.as_seed(x, env, lines) for x in seeds]
        n = len(parts)
        lines.append(f"  let sd ← stackAlloc {16 * (n + 1) + 48}")
        for i, (p, ln) in enumerate(parts):
            lines.append(f"  seedAt sd {i} {p} {ln}")
        return n

    def mint_checks(self, ixn, f, a, env, args, order, what="mint"):
        """The constraints `mint::…` on the mint `a`, one check for each."""
        out = []
        for arg in order:
            if arg not in args:
                continue
            there, pre = self.given(ixn, f, env, args[arg]), []
            if arg == "decimals":
                x, kd = self.lower(self.parsed(args[arg], env), env, pre)
                if kd != "u64" or getattr(x, "ty", None) not in (None, "u8"):
                    raise Unsupported(f"mint::decimals = {args[arg]}")
                x = f"({x})"
            elif args[arg]:
                x = self.key_ref(args[arg], env, pre)
            fn, err = {"decimals": ("chkMintDecimals", "constraintMintDecimals"), "authority": ("chkMintAuthority", "constraintMintMintAuthority"),
                       "freeze_authority": ("chkMintFreezeAuthority", "constraintMintFreezeAuthority"),
                       "token_program": ("chkMintTokenProgram", "constraintMintTokenProgram")}[arg]
            line = f"  {fn} {a} {x}" if args[arg] else f"  chkMintNoFreezeAuthority {a}"
            if what == "mint":  # `init_if_needed` names the account, not `mint::…`
                line = f"  {self.unnamed(line.strip())}"
            out += there + self.check(ixn, f["name"], what, err, [*pre, line])
        return out

    def init_seeds(self, ixn, f, c, a, env):
        """The PDA of an `init`: its lines, and the signer seeds of the CPI that creates it (0: none)."""
        name, sd = f["name"], c.get("seeds")
        if not sd:
            return [], "0"
        if sd.get("program"):
            raise Unsupported("init with seeds::program")
        if sd["list"] is None:
            raise Unsupported("seeds expression")
        lines = []
        n = self.seeds_buffer(sd["list"], env, lines)
        pda = f"(sd + {16 * (n + 1)})"
        # the derivation is needed by the CPI (signer seeds); only the comparisons are checks
        out = lines + [f"  let bump ← findPda sd {n} progId {pda}",
                       f"  storeU64 ctx {env['bumps'][name]} bump.toUInt64"]
        cmp = [f"  requireSameKey (AccountView.keyPtr {a}) {pda} (aerr {self.err('constraintSeeds')})"]
        if sd.get("bump"):
            bx, _ = self.lower(self.parsed(sd["bump"], env), env, cmp)
            cmp.append(f"  requireValues (bump.toUInt64 == ({bx})) bump.toUInt64 ({bx}) (aerr {self.err('constraintSeeds')})")
        out += self.check(ixn, name, "init-seeds", "constraintSeeds", cmp)
        out += [f"  storeU8 (sd + {16 * (n + 1) + 40}) 0 bump", f"  seedAt sd {n} (sd + {16 * (n + 1) + 40}) 1",
                "  let signer ← stackAlloc 16", f"  signerAt signer sd {n + 1}"]
        return out, "signer"

    def init_lines(self, ixn, f, c, a, env):
        """`#[account(init | init_if_needed, payer, space, seeds?)]` of an account of this program, or of
        an account without a type, which may have another owner."""
        name = f["name"]
        if self.prof_name == "0.14":
            raise Unsupported("init in 0.14")
        if c["init_kind"] == "associated_token":
            return self.init_ata(ixn, f, c, a, env)
        if c["init_kind"] == "mint":
            return self.init_mint(ixn, f, c, a, env)
        if c["init_kind"] == "token":
            return self.init_token(ixn, f, c, a, env)
        rt, loader = self.record_type(f) or self.loader(f), bool(self.loader(f))
        bare = f["kind"] in ("UncheckedAccount", "AccountInfo")
        if c["init_kind"] != "program" and not bare or c["args"].get("owner") and not bare:
            raise Unsupported(f"init of kind {c['init_kind']}" + (" with an owner" if c["args"].get("owner") else ""))
        if not rt and not bare:
            raise Unsupported(f"init of {f['kind']}<{f['inner']}>")
        payer = self.payer(c, env)
        there = self.given(ixn, f, env, "system_program")
        out, signer = self.init_seeds(ixn, f, c, a, env)
        if not c.get("space"):
            raise Unsupported("init without space")
        pre = []
        sp, _ = self.lower(self.parsed(c["space"], env), env, pre)
        out += there + pre + [f"  let space := {sp}"]
        paid = self.given(ixn, f, env, c["payer"])
        owner = "progId"
        if c["args"].get("owner"):
            owner, kd = self.lower(self.parsed(c["args"]["owner"], env), env, out)
            if kd != "key":
                raise Unsupported(f"init with owner = {c['args']['owner']}")
        make = f"{self.p['init_fn']} {env['system']} {payer} {a} space {owner} {signer}"
        make = f"  {self.thrown(env['origin'], make)}"
        # `try_from_unchecked` of the new account: `&data[8..]` panics (`chkAcc` has its own test)
        short = [] if loader or bare or least(sp) >= 8 or len(self.disc(self.T.defs[rt], "account")) != 8 else ["  if space < 8 then rustPanic"]
        made, there_already = ([], []) if bare else ([*short, f"  {self.chk_account(a, rt, False, loader)}"], [f"  {self.chk_account(a, rt, True, loader)}"])
        load = [] if loader or bare else [f"  {rt}.loadAcc {a} (ctx + {env['records'][name][1]})"]
        if c["if_needed"]:
            out += self.check(ixn, name, "init", "system CreateAccount / accountOwnedByWrongProgram / discriminator", [
                f"  if ← isSystemKey (AccountView.ownerPtr {a}) then",
                *("  " + x for x in paid),
                f"  {make}",
                *("  " + x for x in made), *(["  else"] if there_already else []), *("  " + x for x in there_already)])
            out += load
            out += self.check(ixn, name, "init-space", "constraintSpace",
                              [f"  let there ← AccountView.dataLen {a}", f"  requireValues (there == space) space there (aerr {self.err('constraintSpace')})"])
            out += self.check(ixn, name, "init-owner", "constraintOwner",
                              f"  requireSameKey (AccountView.ownerPtr {a}) {owner} (aerr {self.err('constraintOwner')})")
            out += self.check(ixn, name, "init-rent", "constraintRentExempt",
                              f"  requireA ((← AccountView.lamports {a}) >= (← rentMinBalance space)) {self.err('constraintRentExempt')}")
        else:
            out += paid + self.check(ixn, name, "init", "system CreateAccount / accountOwnedByWrongProgram", [
                make, *made])
            out += load
        return out

    def acct_ref(self, expr, env, pre=None):
        """The account `expr` names; without `pre`, one that no statement has to open first."""
        lines = [] if pre is None else pre
        x, kd = self.lower(self.parsed(expr, env), env, lines)
        if kd != "acct" or pre is None and lines:
            raise Unsupported(f"account reference {expr}")
        return x

    def key_ref(self, expr, env, pre):
        """What `expr.key()` reads: the account `expr` names, or a view of the key the accounts hold."""
        x, kd = self.lower(self.parsed(expr, env), env, pre)
        if kd not in ("acct", "key"):
            raise Unsupported(f"account reference {expr}")
        return x if kd == "acct" else f"(keyView {x})"

    def unpack_version(self):
        """The version of Token-2022's crate that reads an `InterfaceAccount` (what counts: 9.0 or later)."""
        of = {token_2022_of({**self.m, "token_2022": x}, sizes=False) for x in (self.m.get("token_2022") or "").split(", ")}
        if len({v >= 900 for v in of}) > 1:
            self.note(f"{self.m['token_2022']}: the port refuses a token account or a mint of 166 bytes, as before 9.0")
        return min(of)

    def token_deser(self, f, a):
        if f["kind"] == "InterfaceAccount":
            return {"TokenAccount": "chkIfaceTokenAccount", "Mint": "chkIfaceMint"}[f["inner"]] + f" {a} {self.unpack_version()}"
        return {"TokenAccount": "chkSplTokenAccount", "Mint": "chkSplMint"}[f["inner"]] + f" {a}"

    def token_init_given(self, ixn, f, c, env):
        """The optional accounts an `init` of a token account or a mint needs; then its payer."""
        there = self.given(ixn, f, env, "system_program", c["args"].get("token_program", "token_program"), "rent",
                           *(["associated_token_program"] if c.get("init_kind") == "associated_token" else []),
                           *(c["args"].get(x) for x in ("authority", "mint", "freeze_authority")))
        return there, self.given(ixn, f, env, c["payer"])

    def tok_program(self, c, env):
        if c["args"].get("token_program"):
            return self.acct_ref(c["args"]["token_program"], env)
        return env["token_program"]

    def init_ata(self, ixn, f, c, a, env):
        """`init` / `init_if_needed` + `associated_token::mint/authority` (1.x and 0.32 codegen):
        `Create` through the ATA program (when System-owned, for `init_if_needed`), then
        `try_from_unchecked`, then, for `init_if_needed`, the live associated-token checks."""
        name = f["name"]
        if c["args"].get("token_program") and self.p.get("ata_classic_derivation"):
            raise Unsupported("associated_token::token_program in 0.28 (address derived with the classic Token id)")
        there, paid = self.token_init_given(ixn, f, c, env)
        payer, wallet, mint = self.payer(c, env), self.acct_ref(c["args"]["authority"], env), self.acct_ref(c["args"]["mint"], env)
        tok = self.tok_program(c, env)
        create = f"ataCreate {env['ata_program']} {payer} {a} {wallet} {mint} {env['system']} {tok} 0 0 0"
        if c["if_needed"]:
            program = next(((x["kind"], x["inner"]) for x in env["fields"] if x["name"] == "token_program"), None)
            if self.p.get("ata_classic_derivation") and program != ("Program", "Token"):
                # 0.27 does not compare the account's owner with the token program, 0.28 derives
                # the address with the classic one
                raise Unsupported("init_if_needed of an associated token account with an interface token program in 0.27–0.28")
            out = there + self.check(ixn, name, "init", "ATA Create / token account deserialization",
                                     [f"  if ← isSystemKey (AccountView.ownerPtr {a}) then", *("  " + x for x in paid), f"    {create}",
                                      f"  {self.token_deser(f, a)}"])
            out += self.check(ixn, name, "init-associated", "constraintTokenMint/Owner/TokenProgram/accountNotAssociatedTokenAccount",
                              f"  chkAssociatedInit {a} {wallet} {mint} {tok}")
            return out
        return there + paid + self.check(ixn, name, "init", "ATA Create / token account deserialization", [f"  {create}", f"  {self.token_deser(f, a)}"])

    def init_token(self, ixn, f, c, a, env):
        """`init` / `init_if_needed` + `token::mint`, `token::authority`: the account created owned by the
        token program (PDA-signed when `seeds`) with the space the mint asks for
        (`anchorInitTokenAccount`), `InitializeAccount3`, then `try_from_unchecked`, then, for
        `init_if_needed`, its mint, its owner and its program."""
        name, args = f["name"], c["args"]
        there, paid = self.token_init_given(ixn, f, c, env)
        payer = self.payer(c, env)
        tok = self.tok_program(c, env)
        auth, mint = self.acct_ref(args["authority"], env), self.acct_ref(args["mint"], env)
        out, signer = self.init_seeds(ixn, f, c, a, env)
        fn = {"anchorInitAccount": "anchorInitTokenAccount", "anchorInitAccountV1": "anchorInitTokenAccountV1"}[self.p["init_fn"]]
        make = f"{fn} {env['system']} {payer} {a} {mint} {tok} (AccountView.keyPtr {auth}) {signer} {token_2022_of(self.m)}"
        make = [*paid, f"  {self.thrown(env['origin'], make)}"]
        out += there + self.init_or_there(ixn, f, c, a, "system CreateAccount / InitializeAccount3 / token account deserialization", make)
        if c["if_needed"]:
            for arg, fn, x, err in [("mint", "chkTokenMint", mint, "constraintTokenMint"), ("authority", "chkTokenAuthority", auth, "constraintTokenOwner"),
                                    ("token_program", "chkTokenTokenProgram", tok, "constraintTokenTokenProgram")]:
                if arg != "token_program" or self.p.get("init_token_program", True):
                    out += self.check(ixn, name, "init-token", err, f"  {fn} {a} {x}")
        return out

    def init_or_there(self, ixn, f, c, a, what, make):
        """The check that makes a token account or a mint (with `init_if_needed`, when it is
        System-owned), then deserializes it."""
        if c["if_needed"]:
            make = [f"  if ← isSystemKey (AccountView.ownerPtr {a}) then", *("  " + x for x in make)]
        return self.check(ixn, f["name"], "init", what, [*make, f"  {self.token_deser(f, a)}"])

    def init_mint(self, ixn, f, c, a, env):
        """`init` / `init_if_needed` + `mint::decimals`, `mint::authority`, `mint::freeze_authority`: the
        account created owned by the token program (PDA-signed when `seeds`), `InitializeMint2`, then
        `try_from_unchecked`, then, for `init_if_needed`, the authorities, the decimals and the program."""
        args = c["args"]
        there, paid = self.token_init_given(ixn, f, c, env)
        payer = self.payer(c, env)
        tok = self.tok_program(c, env)
        out, signer = self.init_seeds(ixn, f, c, a, env)
        make = f"{self.p['init_fn']} {env['system']} {payer} {a} 82 (AccountView.keyPtr {tok}) {signer}"
        make = [*paid, f"  {self.thrown(env['origin'], make)}"]
        dec, kd = self.lower(self.parsed(args["decimals"], env), env, make)
        if kd != "u64" or getattr(dec, "ty", None) not in (None, "u8"):
            raise Unsupported(f"mint::decimals = {args['decimals']}")
        auth = self.key_ref(args["authority"], env, make)
        freeze = f"(AccountView.keyPtr {self.key_ref(args['freeze_authority'], env, make)})" if args.get("freeze_authority") else "0"
        make.append(f"  tokInitializeMint2 {tok} {a} ({dec}).toUInt8 (AccountView.keyPtr {auth}) {freeze}")
        out += there + self.init_or_there(ixn, f, c, a, "system CreateAccount / InitializeMint2 / mint deserialization", make)
        if c["if_needed"]:
            program = {"token_program": args.get("token_program") or "token_program"} if self.p.get("init_token_program", True) else {}
            out += self.mint_checks(ixn, f, a, env, {"freeze_authority": None, **args, **program},
                                    ("authority", "freeze_authority", "decimals", "token_program"), "init-mint")
        return out

    def field_fn(self, n, f, lines):
        """`con<Ix>_<field> ctx progId`: one field's constraints, its accounts read back from the
        context. When every statement is a read-only check, a theorem says what it accepts."""
        name = f"con{n}_{self.at}{f['name']}"
        used = sorted({int(x) for x in re.findall(r"\ba(\d+)\b", "\n".join(lines))})
        hdr = [f"  let a{i} ← loadU64 ctx {8 * i}" for i in used]
        if re.search(r"\bsysv\b", "\n".join(lines)):
            # an account view whose key (at +8) is 32 zero bytes: the System program's id
            hdr += ["  let sysv ← stackAlloc 40", "  memset sysv 0 40"]
        body = hoisted(hdr + lines)
        self.field_fns.append((name, body))
        return name, [f"/-- `{self.at}{f['name']}`: its constraints, in codegen order. -/",
                      f"@[noinline] def {name} (ctx progId : Ptr) : SolanaM Unit := do"] + body + [""]

    def proofs_lean(self):
        """Per-field theorems: a field's constraint function succeeds exactly when every Anchor predicate it checks
        holds, and leaves the state unchanged. Only read-only checks are covered (`Says`)."""
        L = [f"/- Generated by tools/s2l_gen.py. What the constraint functions of Gen.{self.mod}.Validate accept, exactly",
             "   (`_spec`, `_accepts`), what the record of an account is (`Read`), and what holds where the handler of an",
             "   instruction starts (`_holds`). Do not edit. -/",
             f"import Gen.{self.mod}.Validate", "import Sol2Lean.Kinds", "", "open LeanSVM", "open Sol2Lean",
             "open Sol2Lean.Spec", "", "set_option linter.unusedVariables false  -- the theorems of a kind have the same hypotheses", "",
             f"namespace {self.ns}", ""]
        skipped, said, asked = [], {}, {}  # `asked`: the cells the theorem of a function takes as pointers
        for name, body in self.field_fns:
            says = Says()
            try:
                props = says.function(body)
            except Unsupported as why:
                skipped.append((name, str(why)))
                continue
            said[name], asked[name] = props, says.cells if says.memory else set()
            if says.memory:
                L += [f"theorem {name}_accepts {{ctx progId : Ptr}} {{s : SvmState}} {{create find}} (h : Pda s create find) (at_ : Placed s ctx)",
                      f"    (ps : Points s ctx [{', '.join(map(str, sorted(says.cells)))}]) (ip : Input progId) :",
                      f"    Accepts ({name} ctx progId) s ↔", *(f"    {p}{' ∧' if i + 1 < len(props) else ''}" for i, p in enumerate(props)),
                      f"    := by derives {name} h at_ ps ip", ""]
            else:
                L += [f"theorem {name}_spec {{ctx progId : Ptr}} {{s s' : SvmState}} {{v : Unit}} :",
                      f"    {name} ctx progId s = .ok v s' ↔", *(f"    {p} ∧" for p in props), f"    s' = s := by read_only {name}", ""]
        L += [*self.skips_kept(), *self.records()]
        without = []
        for ix in self.m["instructions"]:
            try:
                L += self.holds(ix, said, asked)
            except Unsupported as why:
                without.append((ix["name"], str(why)))
        L += [f"end {self.ns}", ""]
        self.proof_stats = {"fields_with_theorem": len(self.field_fns) - len(skipped), "fields": len(self.field_fns),
                            "not_covered": [{"function": a, "why": b} for a, b in skipped],
                            "instructions_with_theorem": len(self.m["instructions"]) - len(without), "instructions": len(self.m["instructions"]),
                            "instructions_not_covered": [{"instruction": a, "why": b} for a, b in without]}
        return "\n".join(L)

    def skips_kept(self):
        """A loop that skips values keeps what `keeps` keeps, and only moves the reader: the theorems the tactics use for `T.skipN`."""
        L = []
        for t in re.findall(r"^def (\S+)\.skipN ", self.types_text, re.M):
            L += [f"theorem {t}.skipN.keeps {{Z : Zone}} {{r err n : UInt64}} (h : Off Z r 16) : Keeps Z 0 ({t}.skipN r err n) := by keeps_all {t}.skipN n",
                  f"theorem {t}.skipN.passes {{err n : UInt64}} : Passes fun r => {t}.skipN r err n := by passes_all {t}.skipN n", ""]
        return L

    def records(self):
        """What the record of each type of account is, in terms of the account's data: `T.Read`, and the theorems that `T.loadAcc` fills it so."""
        L, self.read = [], {}
        bodies = "\n".join(self.ix_fns.values())
        for t in dict.fromkeys(re.findall(r"\b(\w+)\.loadAcc a\d+ \(ctx", bodies)):
            lay, size = self.T.layout(t)
            says = Encoded()
            try:
                for f, ty, o in lay:
                    says.field(self.T, ty, o, f"{f}: {show_ty(ty)}")
            except Unsupported:
                continue
            if not says.cells:
                continue
            d = len(self.disc(next(x for x in self.m["types"] if x["name"] == t), "account"))
            self.read[t] = d, says.pointers, [o + 8 for o in says.options]
            cells = f"{says.cells} {says.pointers} {says.options}"
            L += [f"/-- The record `rec` is the `{t}` encoded at `p`: for a key, bytes or a list, where it is; for the rest, the value. -/",
                  f"def {t}.Read (s : SvmState) (p rec : Ptr) : Prop :=", *says.lean(), "",
                  f"theorem {t}.load.reads : Loads {t}.load {t}.Read {cells} := by loads {t}.load {t}.Read",
                  f"theorem {t}.loadAcc.reads : LoadsAccount {t}.loadAcc {t}.Read {d} {cells} := {t}.load.reads.account (by decide)",
                  f"theorem {t}.loadAcc.keeps {{Z : Zone}} {{a : AccountView}} {{rec : Ptr}} (h : Off Z rec {size}) : Keeps Z 24 ({t}.loadAcc a rec) := by unfold {t}.loadAcc; keeps", ""]
        return L

    # what a check of the type of an account says (Sol2Lean.Kinds)
    KINDS = {"chkSigner": "isSigner S {0}", "chkProgram": "isProgram S {0} {1} {2} {3} {4}", "chkTokenInterface": "isTokenProgram S {0}",
             "chkProgramAccount": "ProgramAccount S {0} {1} {2} {3}", "A014.chkProgramAccount": "ProgramAccount S {0} {1} {2} 0", "chkSystemAccount": "isSystemOwned S {0}",
             "chkSysvarRent": "isRent S {0}", "A014.chkRentSysvar": "isRent S {0}", "chkSplMint": "Mint S {0}", "chkSplTokenAccount": "TokenAccount S {0}",
             "chkIfaceMint": "AnyMint S {0}", "chkIfaceTokenAccount": "AnyTokenAccount S {0}"}

    def holds(self, ix, said, asked):
        """The theorem of an instruction: what the types of its accounts and its constraints say, of the state where its handler starts."""
        n = f"validate{camel(ix['name'])}"
        body = self.ix_fns[n]
        cells = re.findall(r"let (\w+) ← (?:nextAcc|A014\.next) w\n\s*storeU64 ctx (\d+) \1\n", body)
        if len(cells) != len(re.findall(r"← (?:A014\.)?next\w* w", body)):
            raise Unsupported("an optional account")
        if re.search(r"\bcon\w+ ctx progId.*? ← (?:A014\.)?next\w* w", body, re.S):
            raise Unsupported("a constraint before the last account")
        views, cells = {a: f"(S.readU64 (ctx + {k}))" for a, k in cells}, [int(k) for _, k in cells]
        fns, called = dict(self.field_fns), re.findall(r"\b(con\w+) ctx progId", body)
        for f in called:
            if f not in said:
                raise Unsupported(f"{f} has no theorem")
        bumps = sorted({int(k) for f in called for k in re.findall(r"storeU64 ctx (\d+) ", "\n".join(fns[f]))})
        read = {eval(k) for f in called for x in said[f] for k in re.findall(r"s\.readU64 \(ctx \+ (\d+|\([\d+ ]+\))\)", x)}
        if read & set(bumps):
            raise Unsupported("a constraint reads the bump of another")
        points, records = {k for f in called for x in said[f] for k in Says.addresses(x)} - set(cells), {}
        for t, a, off in re.findall(r"\b(\w+)\.loadAcc (a\d+) \(ctx \+ (\d+)\)", body):
            if t in self.read:
                d, pointers, options = self.read[t]
                name = f"{self.ns}.S" if t == "S" else t  # `S` is the state, there
                records[t, a] = f"{name}.Read S (AccountView.dataPtr {views[a]} + {d}) (ctx + {off})"
                points -= {int(off) + k for k in pointers} | {int(off) + k for k in options if not any(int(off) + k in asked[f] for f in called)}
        points = sorted(points)
        facts, of = [], None  # (what it is about, its propositions)
        for x in body.splitlines():
            about, check = re.fullmatch(r"  -- (\w+: .*)", x), re.fullmatch(r"(?:  |    )((?:A014\.)?chk\w+) (a\d+)((?: \w+)*)", x)
            of = about.group(1) if about else of
            if check and check.group(1) in self.KINDS and not check.group(3).endswith(" false"):
                facts.append((of, [self.KINDS[check.group(1)].format(views[check.group(2)], *check.group(3).split())]))
            if (m := re.search(r"\b(\w+)\.loadAcc (a\d+) \(ctx", x)) and m.groups() in records:
                facts.append((f"{of.partition(':')[0]}: its record", [records[m.groups()]]))
            facts += [(f[len("con" + camel(ix["name"])) + 1:], [re.sub(r'("[^"]*")|\bs\b', lambda m: m[1] or "S", y) for y in said[f]])
                      for f in re.findall(r"\b(con\w+) ctx progId", x)]
        if not facts:
            raise Unsupported("nothing to check")
        L = [f"/-- `{ix['name']}`: where its handler starts, its accounts are of their types and their constraints hold. -/",
             f"theorem {n}_holds {{input progId ixPtr ixLen ctx : Ptr}} {{s S : SvmState}} {{v : Unit}} {{create find}} (h : Pda s create find) (l : Laid s ctx)",
             f"    (vs : Views S ctx {cells}){f' (ps : Points S ctx {points})' if points else ''} (ip : Beyond S ctx {cells} progId)",
             f"    (ok : {n} input progId ixPtr ixLen ctx s = .ok v S) :"]
        for i, (of, props) in enumerate(facts):
            last = i + 1 == len(facts)
            around = ("(", ")") if len(props) > 1 and not last else ("", "")
            L += [f"    -- {of}", *(f"    {around[0] if j == 0 else ''}{x}{' ∧' if j + 1 < len(props) else around[1] + ('' if last else ' ∧')}" for j, x in enumerate(props))]
        return [*L, f"    := by holds {n} h l vs {'ps' if points else 'trivial'} ip ok {bumps}", ""]

    def spl_kind(self, env, name):
        """`TokenAccount` or `Mint` when the context field `name` is one (`Account` /
        `InterfaceAccount`, boxed or not), else None."""
        f = next((x for x in env.get("fields", []) if x["name"] == name), None)
        if f and f["kind"] in ("Account", "InterfaceAccount") and f["inner"] in SPL_FIELDS:
            return f["inner"]
        return None

    def scope_env(self, ix, scope, lay, resized, taken):
        """What the constraints of a struct of accounts can name. `taken`: the arguments the structs around it decoded."""
        env = {"accounts": {f["name"]: f["view"] for f in scope["named"]}, "records": {}, "args": {}, "bumps": {}, "resized": resized, "fields": scope["named"],
               "structs": scope["structs"], "origin": self.m["accounts"][scope["struct"]].get("origin"), "optional": {f["name"] for f in scope["named"] if f.get("optional")}, "opened": set()}
        if env["optional"] and self.prof_name == "0.14":
            raise Unsupported(f"optional account in {scope['struct']} (0.14)")
        for f in scope["named"]:
            rt = self.record_type(f)
            if rt:
                env["records"][f["name"]] = (rt, lay[f["cell"] + "Rec"])
            if "bump_" + f["cell"] in lay:
                env["bumps"][f["name"]] = lay["bump_" + f["cell"]]
        # `#[instruction(...)]` decodes the leading arguments by position, under names and types of its own: the
        # only ones the constraints see. A struct in another goes on where that one's stop (solana-foundation/anchor#2942)
        for i, a in enumerate(scope["ix_args"]):
            again = f"again_{scope['at']}{a['name']}"
            env["args"][a["name"]] = (lay[again] if again in lay else lay["arg_" + ix["args"][taken + i]["name"]], parse_ty(a["ty"]))
        env["system"] = next((f["view"] for f in scope["own"] if f["kind"] == "Program" and f["inner"] == "System"), "0")
        if self.p.get("program_default_id_unchecked") and env["system"] != "0":
            # 1.0.0–1.0.1 accept any executable account as `Program<System>`, and the System CPIs
            # name the System program's id, not the account's key: a view whose key is that id
            env["system"] = "sysv"
        # `init` names them so, whatever the other programs of the context
        env["token_program"] = env["accounts"].get("token_program", "0")
        env["ata_program"] = env["accounts"].get("associated_token_program", "0")
        return env

    def dup_keys(self, scope):
        """The accounts no two of which may be the same: `mut`, and written back by `exit`."""
        return [f for f in scope["own"] if any(c["kind"] == "mut" for c in f["constraints"])
                and not any(c["kind"] == "dup" for c in f["constraints"])
                and not any(c["kind"] == "init" and not c["if_needed"] for c in f["constraints"])
                and f["kind"] in ("Account", "InterfaceAccount", "LazyAccount", "Migration")] + [f for x in scope["within"].values() for f in self.dup_keys(x)]

    def names_by_key(self):
        """Whether an error may name an account by its key: that of a struct in another, given twice."""
        tops = [self.scope(ix["accounts"]) for ix in self.m["instructions"]] if self.p["dup_check"] else []
        lists = [(s, self.dup_keys(s)) for top in tops for s in (top, *self.inside(top))]
        return any(len(of) > 1 and any(f["at"] != s["at"] for f in of) for s, of in lists)

    def try_accounts(self, ix, scope, lay, resized, pre_defs, taken=0):
        """`<struct>::try_accounts`. A struct in it goes through the whole of its own before the next field."""
        n, self.at = camel(ix["name"]), scope["at"]
        env, L = self.scope_env(ix, scope, lay, resized, taken), []
        is_init = lambda f: any(c["kind"] == "init" for c in f["constraints"])
        is_zero = lambda f: any(c["kind"] == "zeroed" for c in f["constraints"])

        def if_some(f, lines, none=()):
            """What only an account that is there goes through."""
            if not f.get("optional") or all(x.strip().startswith("--") for x in lines):
                return lines
            return [f"  if {f['view']} != 0 then", *("  " + x for x in lines), *none]

        # 0. its `#[instruction(..)]`, unless they are the instruction's arguments, 1. deserialization, in field order
        if any(f"again_{scope['at']}{a['name']}" in lay for a in scope["ix_args"]):
            L += self.decoded(ix, [(a, lay[f"again_{scope['at']}{a['name']}"]) for a in scope["ix_args"]])
        own = {f["name"]: f for f in scope["own"]}
        for f in scope["fields"]:
            if f["name"] in scope["within"]:
                L.append(f"  -- {self.at}{f['name']}: {f['inner']}")
                L += self.try_accounts(ix, scope["within"][f["name"]], lay, resized, pre_defs, taken + len(scope["ix_args"]))
                self.at = scope["at"]
                continue
            f = own[f["name"]]
            a = f["view"]
            L.append(f"  -- {f['cell']}: {'optional ' if f.get('optional') else ''}{f['kind']}{'<' + f['inner'] + '>' if f['inner'] else ''}")
            raw = is_init(f) or is_zero(f)
            read = f"nextAccOpt{'Missing' if self.m.get('missing_optionals') else ''} w progId" if f.get("optional") else self.p["next_raw" if raw else "next"]
            lines = [f"  let {a} ← {read}", f"  storeU64 ctx {lay[f['cell']]} {a}"]
            if not raw:
                with self.told(f"{ix['accounts']}.{f['cell']}"):
                    lines += if_some(f, self.deser(n, f, a, env))
            if raw or self.prof_name == "0.14":  # an `init` or `zero` field that is missing is not named
                L += lines
            else:
                L += [f"  let {a} ← onAccount Acct.{f['name']} do", *("  " + x for x in lines), f"    return {a}"]

        # 2. init fields' constraints, 3. duplicate mutable accounts, 4. the other fields' constraints
        # (each field's constraints are a function of their own: `con<Ix>_<field>`, see `field_fn`)
        def field_constraints(f):
            lines = []
            for c in f["constraints"]:
                if f["kind"] == "Composite" and c["kind"] != "raw":
                    raise Unsupported(f"{c['kind']} of the struct of accounts `{f['name']}`")
                with self.told(f"{ix['accounts']}.{scope['at']}{f['name']}"):
                    lines += self.constraint(n, f, c, f.get("view"), env)
            if not any(not x.strip().startswith("--") for x in lines):
                return lines  # nothing but comments (dropped checks)
            fname, fdef = self.field_fn(n, f, lines)
            pre_defs.extend(fdef)
            unset = ["  else", f"    storeU64 ctx {resized[f['view']]} 0"] if f.get("view") in resized else []
            return if_some(f, self.named(f["name"], f"  {fname} ctx progId"), unset)

        for f in scope["own"]:
            if is_init(f):
                L += field_constraints(f)
        cand = self.dup_keys(scope) if self.p["dup_check"] else []
        if len(cand) > 1:
            L += [f"  let dups ← stackAlloc {8 * len(cand)}"]
            count = len(cand)
            if any(f.get("optional") for f in cand):
                L += [f"  let some{i + 1} ← pushSome dups {f'some{i}' if i else 0} {f['view']}" for i, f in enumerate(cand)]
                count = f"some{count}"
            else:
                L += [f"  storeU64 dups {8 * i} {f['view']}" for i, f in enumerate(cand)]
            # the later account of the two is told: the one at place `j`, not counting the `None`s
            told = [f"Acct.{f['name']}" if f["at"] == scope["at"] else "byKey" for f in cand]
            at = "".join(f"if {'j == ' + str(i) if isinstance(count, int) else f'some{i + 1} > j'} then {x} else " for i, x in enumerate(told[:-1]) if i and {*told[i:]} != {"byKey"})
            around = "onDuplicateIn dups" if "byKey" in told else "onDuplicate"
            L += self.check(n, "*", "dup-mut", "constraintDuplicateMutableAccount",
                            f"  {around} (fun {'j' if at else '_'} => {at}{told[-1]}) (chkNoDupMutArr dups {count})")
        for f in scope["fields"]:
            if not is_init(f):
                L += field_constraints(own.get(f["name"], f))
        return L

    def decoded(self, ix, args):
        """The instruction's data after its discriminator, in these cells."""
        L = ["  let r ← stackAlloc 24", f"  rdInit r (ixPtr + {len(self.disc(ix, 'global'))}) (ixPtr + ixLen)",
             f"  let err := aerr {self.err('instructionDidNotDeserialize')}"]
        return L + [x for a, cell in args for x in self.read_lines(parse_ty(a["ty"]), "r", f"ctx + {cell}", a["name"])]

    def validate_ix(self, ix):
        n = camel(ix["name"])
        lay, _ = self.ctx_layout(ix)
        scope = self.scope(ix["accounts"])
        L = [f"/-- `{ix['name']}`: arguments, then `{ix['accounts']}::try_accounts`. -/",
             f"@[noinline] def validate{n} (input progId ixPtr ixLen ctx : Ptr) : SolanaM Unit := do"]
        # arguments
        if ix["args"]:
            L += self.decoded(ix, [(a, lay["arg_" + a["name"]]) for a in ix["args"]])
        L += ["  let w := heapWalker", "  walkInitCap w input walkCap"]
        pre_defs = []
        L += self.try_accounts(ix, scope, lay, {f["view"]: lay["resized_" + f["cell"]] for f in self.resized(scope) if "resized_" + f["cell"] in lay}, pre_defs)
        L.append("")
        L = pre_defs + L
        # exit: re-serialize every `mut` / `init` record, in field order. From Anchor 0.27,
        # `Account::exit` skips an account the handler closed (`is_closed`: System-owned, no data); 0.14's `ProgramAccount::exit` always serializes.
        L.append(f"/-- `{ix['accounts']}::exit`: serialize every mutable account record, in field order. -/")
        L.append(f"@[noinline] def exit{n} (ctx : Ptr) : SolanaM Unit := do")
        ex = []
        optional = {f["cell"] for f in scope["accounts"] if f.get("optional")}
        outer = {x["cell"]: name for name, s in scope["within"].items() for x in s["accounts"]}  # `exit` of a struct in the struct names that one
        for f in scope["accounts"]:
            within = outer.get(f["cell"])
            rt = self.record_type(f) or self.loader(f)
            close = next((c for c in f["constraints"] if c["kind"] == "close"), None)
            if close:
                dest = f["at"] + close["sol_dest"]
                if dest in optional:  # tested even when nothing is to be closed
                    ex += self.named(within or close["sol_dest"], f"requireA ((← loadU64 ctx {lay[dest]}) != 0) {self.err('constraintAccountIsNone')}")
                if f.get("optional"):
                    ex.append(f"  if (← loadU64 ctx {lay[f['cell']]}) != 0 then")
                ex += [("  " if f.get("optional") else "") + x for x in self.named(within or f["name"], f"  {self.p['close_fn']} (← loadU64 ctx {lay[f['cell']]}) (← loadU64 ctx {lay[dest]})")]
            elif rt and self.T.defs[rt].get("attr") != "builtin" and not self.owner(rt) and any(c["kind"] in ("mut", "init", "zeroed") for c in f["constraints"]):
                if self.prof_name == "0.14":
                    ex.append(f"  {rt}.exit (← loadU64 ctx {lay[f['cell']]}) (ctx + {lay[f['cell'] + 'Rec']})")
                else:
                    v = f"a{len(ex)}"
                    ex.append(f"  let {v} ← loadU64 ctx {lay[f['cell']]}")
                    if f.get("optional"):
                        ex.append(f"  if {v} != 0 then")
                    run = f"{rt}.exit {v}" + ("" if self.loader(f) else f" (ctx + {lay[f['cell'] + 'Rec']})")
                    ex.append(f"  {'  ' if f.get('optional') else ''}if !(← anchorIsClosed {v}) then {self.named(within or f['name'], run)[0].strip()}")
        L += ex or ["  pure ()"]
        L.append("")
        return L

    # --- Holes / Handlers / Program / Skeleton ---
    def holes_lean(self):
        L = [f"/- Constraints `tools/s2l_gen.py` could not translate, for `{self.m['name']}`: write each body.",
             "   (Template generated once; never overwritten.) -/",
             f"import Gen.{self.mod}.Types", "", "open LeanSVM", "open Sol2Lean", "", "set_option linter.unusedVariables false  -- generated code: contexts and records are passed whole", f"namespace {self.ns}", ""]
        for h in self.holes:
            L += [f"/-- `{h['instruction']}`, account `{h['account']}`: `constraint = {h['expr']}`",
                  f"    (not translated: {h['why']}). -/",
                  f"@[noinline] def {h['name']} (ctx progId : Ptr) : SolanaM Bool := do",
                  "  pure false  -- TODO", ""]
        L += [f"end {self.ns}", ""]
        return "\n".join(L)

    def handlers_lean(self):
        L = [f"/- Handlers of `{self.m['name']}`: the instruction bodies, over the context cells of",
             f"   Gen.{self.mod}.Types (accounts, decoded records, arguments). Template generated once. -/",
             f"import Gen.{self.mod}.Types", "", "open LeanSVM", "open Sol2Lean", "", "set_option linter.unusedVariables false  -- generated code: contexts and records are passed whole", f"namespace {self.ns}", ""]
        for ix in self.m["instructions"]:
            if "idl_variant" in ix:
                continue
            if ix.get("returns"):
                L.append(f"/-- Writes its result, `{ix['returns']}`, in the cells at `ctx + Ctx{camel(ix['name'])}.returned`. -/")
            L += [f"@[noinline] def handle{camel(ix['name'])} (ctx progId : Ptr) : SolanaM Unit := do",
                  f"  SolanaM.fail (aerr {SENTINEL})  -- TODO", ""]
        if self.m.get("fallback"):
            L += [f"/-- `fn {self.m['fallback']}`: what no instruction takes, the data whole. `input` is the entrypoint's",
                  "    (the accounts); nothing is checked yet, and no account is written back after it. -/",
                  f"@[noinline] def handle{camel(self.m['fallback'])} (input progId ixPtr ixLen : Ptr) : SolanaM Unit := do",
                  f"  SolanaM.fail (aerr {SENTINEL})  -- TODO", ""]
        L += [f"end {self.ns}", ""]
        return "\n".join(L)

    def return_lean(self, ix):
        """`set_return_data` of the handler's result, in Borsh."""
        n, ty = camel(ix["name"]), parse_ty(ix["returns"])
        fixed, dyn = self.size_parts(ty, 0)
        L = [f"/-- `{ix['name']}` returns `Result<{ix['returns']}>`: its value, in Borsh, is the return data. -/",
             f"@[noinline] def return{n} (rec : Ptr) : SolanaM Unit := do"]
        if dyn or fixed > 1024:  # the syscall aborts above `MAX_RETURN_DATA`
            L += [f"  let size := {' + '.join([str(fixed)] + dyn)}", "  if size > 1024 then rustPanic"]
        return L + ["  let w ← stackAlloc 16", "  storeU64 w 0 heapScratch", "  storeU64 w 8 (heapScratch + scratchSize)",
                    *self.write_lines(ty, "w", "rec + 0", True),
                    "  setReturnData heapScratch ((← loadU64 w 0) - heapScratch)", ""]

    def entry_lean(self, sentinel):
        name = "Skeleton" if sentinel else "Program"
        L = [f"/- Generated by tools/s2l_gen.py (profile {self.prof_name}). Do not edit: regenerate.",
             "   " + ("Every handler is replaced by a sentinel failure `Custom(999999)`: the skeleton differential."
                     if sentinel else "dispatch → validate → handler → exit.") + " -/",
             f"import Gen.{self.mod}.Validate"] + ([] if sentinel else [f"import Gen.{self.mod}.Handlers"]) + \
            ([f"import Gen.{self.mod}.Idl"] if self.p["idl"] == "generated" else []) + \
            ["", "open LeanSVM", "open Sol2Lean", "", "set_option linter.unusedVariables false  -- generated code: contexts and records are passed whole", f"namespace {self.ns}.{name}", "", f"open {self.ns}", ""]
        for ix in self.m["instructions"]:
            n = camel(ix["name"])
            if ix.get("returns") and not sentinel:
                L += self.return_lean(ix)
            L.append(f"@[noinline] def run{n} (input progId ixPtr ixLen : Ptr) : SolanaM Unit := do")
            if "idl_variant" in ix:
                # Anchor's own: no dispatch log (the body logs), run in full in the skeleton too
                L += [f"  let ctx ← stackAlloc Ctx{n}.size", f"  validate{n} input progId ixPtr ixLen ctx",
                      f"  idlHandle{n} ctx progId", f"  exit{n} ctx", ""]
                continue
            if self.p["ix_log"]:
                L.append(f'  LeanSVM.log "Instruction: {log_name(ix["name"])}"')
            L += [f"  let ctx ← stackAlloc Ctx{n}.size", f"  validate{n} input progId ixPtr ixLen ctx"]
            if sentinel:
                L.append(f"  SolanaM.fail (aerr {SENTINEL})")
            else:
                L += [f"  handle{n} ctx progId", *([f"  return{n} (ctx + Ctx{n}.returned)"] if ix.get("returns") else []), f"  exit{n} ctx"]
            L.append("")
        P = self.p
        if self.event_cpi:
            L += ["/-- `__event_dispatch`: the program's own event CPI, signed by its event authority. -/",
                  "@[noinline] def runEvent (input : Ptr) : SolanaM Unit := do",
                  "  let n ← loadU64 input 0",
                  "  SolanaM.require (n != 0) Err.notEnoughAccountKeys",
                  "  let acc := input + 8  -- the first account is never a duplicate",
                  *self.named("event_authority", [
                      f"  requireA (← AccountView.isSigner acc) {self.err('constraintSigner')}",
                      f"  requireKeyConst (AccountView.keyPtr acc) {' '.join(hx(x) for x in self.event_authority()[0])} (aerr {self.err('constraintSeeds')})"]), ""]
        deep = ["set_option maxRecDepth 8192 in  -- one `if` in another for each instruction"] if len(self.m["instructions"]) > 48 else []
        L += [*deep, "@[inline] def dispatch (input : Ptr) : SolanaM Unit := do", "  let (ix, progId) ← Input.parse0 input"]
        if P["declared_id"]:
            L.append(f"  requireA (← keyIs progId programW0 programW1 programW2 programW3) {self.err('declaredProgramIdMismatch')}")
        fallback = self.m.get("fallback")
        other = f"SolanaM.fail (aerr {self.err('instructionFallbackNotFound')})"
        if fallback:
            other = f"SolanaM.fail (aerr {SENTINEL})" if sentinel else f"handle{camel(fallback)} input progId ix.ptr ix.len"
        discs = {ix["name"]: self.disc(ix, "global") for ix in self.m["instructions"] if "idl_variant" not in ix}
        fixed = all(len(d) == 8 for d in discs.values())
        if fixed:
            if fallback and P["short_ix"] == "instructionFallbackNotFound":
                L += ["  if ix.len < 8 then", f"    {other}", "    return ()"]
            else:
                L += [f"  requireA (ix.len >= 8) {self.err(P['short_ix'])}"]
            L += ["  let d ← ixDisc ix"]
        tag = lambda x: f"d == {x}" if fixed else f"← ixStartsWith ix {x}"
        starts = []
        idl_ixs = [ix for ix in self.m["instructions"] if "idl_variant" in ix]
        if idl_ixs:
            # `IdlInstruction::deserialize(&data[8..])`: the variant byte, then its fields (the
            # generated argument decoding starts 8 bytes in: shift by the variant byte)
            R = ["/-- `__idl_dispatch`: the `IdlInstruction` variant after the 8-byte tag. -/",
                 "@[noinline] def runIdl (input progId ixPtr ixLen : Ptr) : SolanaM Unit := do",
                 f"  requireA (ixLen >= 9) {self.err('instructionDidNotDeserialize')}",
                 "  let v ← loadU8 ixPtr 8"]
            for k, ix in enumerate(sorted(idl_ixs, key=lambda i: i["idl_variant"])):
                R += [f"  {'if' if k == 0 else 'else if'} v == {ix['idl_variant']} then",
                      f"    run{camel(ix['name'])} input progId (ixPtr + 1) (ixLen - 1)"]
            R += ["  else", f"    SolanaM.fail (aerr {self.err('instructionDidNotDeserialize')})", ""]
            at = L.index("@[inline] def dispatch (input : Ptr) : SolanaM Unit := do") - len(deep)
            L[at:at] = R
        first = True
        for ix in self.m["instructions"]:
            if "idl_variant" in ix:
                continue
            n = camel(ix["name"])
            test = tag(f"ix{n}")
            if len(discs[ix["name"]]) != 8:
                d = discs[ix["name"]]
                starts += [f"/-- The data starts with `{ix['name']}`'s discriminator ({len(d)} bytes). -/",
                           f"@[noinline] def starts{n} (ix : LeanSVM.ByteSlice) : SolanaM Bool := do",
                           f"  if ix.len < {len(d)} then return false", f"  return {bytes_at('ix.ptr', d)}", ""]
                test = f"← starts{n} ix"
            L += [f"  {'if' if first else 'else if'} {test} then", f"    run{n} input progId ix.ptr ix.len"]
            first = False
        at = L.index("@[inline] def dispatch (input : Ptr) : SolanaM Unit := do") - len(deep)
        L[at:at] = starts
        if P["idl"] == "generated":
            L += [f"  else if {tag('idlIxTag')} then", "    runIdl input progId ix.ptr ix.len"]
        elif P["idl"]:
            L += [f"  else if {tag('idlIxTag')} then", f"    {P['idl']}"]
        if P["event_tag"]:
            L += [f"  else if {tag('eventIxTag')} then", f"    {P['event_tag']}"]
        old = self.prof_name == "0.14"
        by_key = "do\n  if i == byKey then return p + (← fmtBase58 p 0 errValues)\n  " if self.names_by_key() else ""
        L += ["  else", f"    {other}", "",
              "/-- The strings of the errors `dispatch` can fail with. -/",
              f"@[noinline] def errorText (p e : UInt64) : SolanaM UInt64 := {'builtin_text% dispatch' if old else 'error_text% dispatch errorTexts'} p e",
              *([] if old else [f"@[noinline] def accountName (p i : UInt64) : SolanaM UInt64 := {by_key}used_text% dispatch Acct accountNames p i",
                                "@[noinline] def sourceFile (p i : UInt64) : SolanaM UInt64 := used_text% dispatch Src sourceFiles p i"]),
              "/-- What Anchor logs of a failure. -/",
              f"@[noinline] def logError (e : UInt64) : SolanaM Unit := {'logFailure014 errorText e' if old else 'logFailure accountName sourceFile errorText e'}", "",
              *deep, "def entrypoint (input : Ptr) : SolanaM Unit := reported logError (dispatch input)", "",
              f"end {self.ns}.{name}", ""]
        return "\n".join(L)


IDL_BODIES = {
    "IdlCreateAccount": [
        '  LeanSVM.log "Instruction: IdlCreateAccount"',
        "  let prog ← loadU64 ctx CtxIdlCreateAccount.program",
        "  requireA (← pubkeyEq progId (AccountView.keyPtr prog)) AErr.idlInstructionInvalidProgram",
        "  Idl.createAccount (← loadU64 ctx CtxIdlCreateAccount.from) (← loadU64 ctx CtxIdlCreateAccount.to)",
        "    (← loadU64 ctx CtxIdlCreateAccount.base) (← loadU64 ctx CtxIdlCreateAccount.system_program) progId",
        "    (← loadU64 ctx CtxIdlCreateAccount.arg_data_len)"],
    "IdlCreateBuffer": [
        '  LeanSVM.log "Instruction: IdlCreateBuffer"',
        "  storeU64 (ctx + CtxIdlCreateBuffer.bufferRec) IdlAccount.f_authority",
        "    (AccountView.keyPtr (← loadU64 ctx CtxIdlCreateBuffer.authority))"],
    "IdlWrite": [
        '  LeanSVM.log "Instruction: IdlWrite"',
        "  Idl.write (← loadU64 ctx CtxIdlWrite.idl) (ctx + CtxIdlWrite.idlRec + IdlAccount.f_data_len)",
        "    (← loadU64 ctx CtxIdlWrite.arg_data) (← loadU64 ctx (CtxIdlWrite.arg_data + 8))"],
    "IdlSetBuffer": [
        '  LeanSVM.log "Instruction: IdlSetBuffer"',
        "  Idl.setBuffer (← loadU64 ctx CtxIdlSetBuffer.buffer) (← loadU64 ctx CtxIdlSetBuffer.idl)",
        "    (ctx + CtxIdlSetBuffer.bufferRec + IdlAccount.f_data_len) (ctx + CtxIdlSetBuffer.idlRec + IdlAccount.f_data_len)"],
    "IdlSetAuthority": [
        '  LeanSVM.log "Instruction: IdlSetAuthority"',
        "  storeU64 (ctx + CtxIdlSetAuthority.idlRec) IdlAccount.f_authority (← loadU64 ctx CtxIdlSetAuthority.arg_new_authority)"],
    "IdlCloseAccount": [
        '  LeanSVM.log "Instruction: IdlCloseAccount"'],
    "IdlResizeAccount": [
        '  LeanSVM.log "Instruction: IdlResizeAccount"',
        "  Idl.resize (← loadU64 ctx CtxIdlResizeAccount.idl) (← loadU64 ctx CtxIdlResizeAccount.authority)",
        "    (← loadU64 ctx CtxIdlResizeAccount.system_program) (ctx + CtxIdlResizeAccount.idlRec + IdlAccount.f_data_len)",
        "    (← loadU64 ctx CtxIdlResizeAccount.arg_data_len)"],
}


def idl_lean(g):
    """Anchor's IDL instruction bodies over the generated contexts (`Sol2Lean.AnchorIdl`)."""
    L = [f"/- Generated by tools/s2l_gen.py. Do not edit: regenerate.",
         "   The bodies of Anchor 0.27–0.32's IDL instructions (anchor-syn 0.30.1 codegen/program/idl.rs);",
         "   validation and exit are in Validate.lean, like the program's. -/",
         f"import Gen.{g.mod}.Validate", "", "open LeanSVM", "open Sol2Lean", "", "set_option linter.unusedVariables false  -- generated code: contexts and records are passed whole", f"namespace {g.ns}", ""]
    for _, n in IDL_VARIANTS:
        body = IDL_BODIES[n] if g.p["ix_log"] else IDL_BODIES[n][1:] or ["  pure ()"]
        if g.m.get("overflow_checks") is False:  # `8 + 32 + 4 + data_len`, in the program's crate
            body = [x.replace("Idl.createAccount ", "Idl.createAccountWrapping ") for x in body]
        if n == "IdlSetBuffer" and (o := g.m.get("program_origin")) and o["file"] in g.sources():  # `require_gte!`, in the code `#[program]` makes
            i = next(i for i, x in enumerate(body) if "Idl.setBuffer" in x)
            body = [*body[:i], f"  onSource Src.{g.sources()[o['file']]} {o['line']} do", *("  " + x for x in body[i:])]
        L += [f"@[noinline] def idlHandle{n} (ctx progId : Ptr) : SolanaM Unit := do"] + body + [""]
    L += [f"end {g.ns}", ""]
    return "\n".join(L)


def main():
    a = sys.argv[1:]
    if len(a) < 2:
        raise SystemExit(__doc__)
    opt = lambda n, d=None: a[a.index(n) + 1] if n in a else d
    model = json.load(open(a[0]))
    mod = a[1]
    drop = opt("--drop", "")
    on = {"on": True, "off": False, None: None}
    try:
        g = Gen(model, mod, opt("--program-id"), [x for x in drop.split(",") if x], "--no-idl" in a,
                on[opt("--event-cpi")], on[opt("--missing-optionals")])
        g.refusals, files = [], {}
        for fn, text in (("Types.lean", g.types_lean), ("Validate.lean", g.validate_lean), ("Program.lean", lambda: g.entry_lean(False)),
                         ("Skeleton.lean", lambda: g.entry_lean(True))):
            with g.told(""):
                files[fn] = text()
        if not g.refusals:
            files["Proofs.lean"] = g.proofs_lean()
            if g.p["idl"] == "generated":
                files["Idl.lean"] = idl_lean(g)
        refusals = g.refusals
    except Unsupported as why:  # the program as a whole, or the theorems
        refusals = [("", str(why))]
    if refusals:
        places = {}  # one line for each reason, with where it is
        for where, why in refusals:
            places.setdefault(why, []).extend([where] if where else [])
        raise SystemExit("\n".join(f"Unsupported: {why}" + (f" ({', '.join(at)})" if at else "") for why, at in places.items()))
    out = os.path.join(opt("--out", "ports/Gen"), mod)
    os.makedirs(out, exist_ok=True)
    for fn, text in files.items():
        open(os.path.join(out, fn), "w").write(text)
    for fn, text in (("Holes.lean", g.holes_lean()), ("Handlers.lean", g.handlers_lean())):
        p = os.path.join(out, fn)
        old = open(p).read() if os.path.exists(p) else None
        # Holes.lean follows the generator's list of holes while nobody has written a body: every
        # hole still the template's TODO (a constraint the generator learned since would leave a
        # stale hole that nothing calls)
        holes = lambda t: re.findall(r"@\[noinline\] def (\w+)", t)
        stale = (fn == "Holes.lean" and old is not None and holes(old) != holes(text)
                 and old.count("  pure false  -- TODO\n") == len(holes(old)))
        if old is None or stale:
            open(p, "w").write(text)
    json.dump({"profile": g.prof_name, "checks": g.checks, "holes": g.holes, "proofs": g.proof_stats,
               "validation_codes": sorted(g.validation_codes), **({"notes": g.notes} if g.notes else {})},
              open(os.path.join(out, "Report.json"), "w"), indent=1)
    print(f"{mod}: profile {g.prof_name}, {len(g.checks)} checks, {len(g.holes)} holes, "
          f"theorems for {g.proof_stats['fields_with_theorem']}/{g.proof_stats['fields']} field constraint functions → {out}", *g.notes, sep="\n  ")


if __name__ == "__main__":
    main()
