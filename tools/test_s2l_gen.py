#!/usr/bin/env python3
"""Unit tests of tools/s2l_gen.py: what it refuses and what it still translates.
Run: python3 -I tools/test_s2l_gen.py. The constructs themselves are compared with Anchor's
ELFs by scripts/gen-cases.sh."""
import hashlib, os, re, sys, unittest

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from s2l_gen import b58dec, byte_string, bytes_at, find_pda, hoisted, on_curve, Gen, Num, Parser, Says, Unsupported, merge_idl, strip_paths, anchor_of, arith_range, idl_lean, int_literal, key_words, least, log_name, num_cell, parse_ty, profile_of, replaced, token_2022_of

PID = "GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap"


def lower(expr, fields="n: u64, k: u8, w: u16, d: i64, big: u128, f: f64, v: Vec < u8 >", pre=None, types=(), **model):
    """`expr` as a constraint on an account record `s` with these fields."""
    fs = [dict(zip(("name", "ty"), x.strip().split(": "))) for x in fields.split(",")]
    g = Gen({"anchor": "1.2.2", "name": "t", "program_id": PID, "instructions": [], "accounts": {}, "errors": None, "consts": {}, "fns": {},
             "types": [{"name": "S", "attr": "account", "init_space": True, "fields": fs, "variants": None}, *types], **model}, "T")
    env = {"accounts": {"s": "a0"}, "records": {"s": ("S", 8)}, "args": {}, "fields": [], "optional": set(), "opened": set()}
    return g.lower(Parser(expr).parse(), env, [] if pre is None else pre, want="bool")[0]


def program(fields, anchor="1.2.2", said=False, option=None, types=(), **model):
    """A program with one instruction, whose accounts are these: name (`name?`: an optional one), kind,
    inner type, constraints."""
    fields = [{"name": n.rstrip("?"), "kind": k, "inner": i, "boxed": False, "optional": n[-1] == "?", "constraints": cs} for n, k, i, *cs in fields]
    return Gen({"anchor": anchor, "name": "t", "program_id": PID, "errors": None, "consts": {}, "fns": {}, "types": list(types), "event_cpi": said,
                "accounts": {"Go": {"ix_args": None, "fields": fields}}, "instructions": [{"name": "go", "args": [], "accounts": "Go"}], **model}, "T", event_cpi=option)


def with_features(anchor, *features, **model):
    """An empty program built with these features of its own."""
    return Gen({"anchor": anchor, "name": "t", "program_id": PID, "errors": None, "consts": {}, "fns": {}, "types": [], "event_cpi": False,
                "features": features, "accounts": {"Go": {"ix_args": None, "fields": []}}, "instructions": [{"name": "go", "args": [], "accounts": "Go"}], **model}, "T")


def event_cpi(*a, **k):
    """`#[event_cpi]` on an empty accounts struct."""
    address = {"kind": "address", "address": "crate :: EVENT_AUTHORITY_AND_BUMP . 0", "error": None}
    return program([("event_authority", "UncheckedAccount", None, address), ("program", "UncheckedAccount", None)], *a, **k)


class Refusals(unittest.TestCase):
    def refused(self, reason, f, *a, **k):
        with self.assertRaises(Unsupported) as e:
            f(*a, **k)
        self.assertIn(reason, str(e.exception))

    def test_versions(self):
        of = lambda v, lock=None: profile_of(anchor_of({"anchor": v, "anchor_lock": lock}))
        self.assertEqual(of("1.0.0"), "1.2")
        self.assertEqual(of("1", "1.2.2"), "1.2")
        for v in ("1.3.0", "1.2.3", "2.0.0", "0.26.0"):  # with or without a lock
            for lock in (None, v):
                self.assertRaises(SystemExit, of, v, lock)

    def test_all_told(self):
        """What is refused in one account does not hide what is refused in the next."""
        g = lambda: program([("a", "Program", "Foo"), ("b", "Signer", None), ("c", "Interface", "Bar"), ("d", "Sysvar", "Baz")])
        self.refused("Program<Foo>", g().validate_lean)
        every = g()
        every.refusals = []
        every.validate_lean()
        self.assertEqual(every.refusals, [("Go.a", "Program<Foo>"), ("Go.c", "Interface<Bar>"), ("Go.d", "Sysvar<Baz>")])

    def test_no_instruction(self):
        idl = {"name": "idl_write", "args": [], "accounts": "Go", "idl_variant": 2}
        for ixs in ([], [idl]):  # Anchor's own do not make a program
            self.refused("no instruction", program([], instructions=ixs).validate_lean)
        self.assertIn("validateGo", program([]).validate_lean())

    def test_version_quirks(self):
        s = {"name": "S", "attr": "account", "init_space": True, "fields": [{"name": "n", "ty": "u64"}], "variants": None}
        for anchor, unique in (("0.30.1", 0), ("0.31.0", 1), ("0.31.3", 1), ("0.32.1", 1), ("1.0.0", 1), ("1.2.2", 1)):
            g = program([(x, "Account", "S", {"kind": "zeroed"}, {"kind": "mut", "error": None}) for x in "ab"], anchor, types=[s])
            self.assertEqual(sum("requireA (!(← pubkeyEq" in x and "constraintZero" in x for x in g.validate_lean().split("\n")), unique, anchor)

    def test_least(self):
        for x, n in (("7", 7), ("(8 + 73)", 81), ("((8 + 4) + (← loadU64 ctx 64))", 12), ("(8 + (32 * (← loadU64 ctx (8 + 16))))", 8),
                     ("((8 + 4) * (← loadU64 ctx 64))", 0), ("n0", 0), ("(8 - (← loadU64 ctx 64))", 0)):
            self.assertEqual(least(x), n, x)

    def test_crate_features(self):
        for f in ("no-entrypoint", "anchor-debug"):
            self.refused(f, with_features, "1.2.2", f)
        for anchor in ("0.14.0", "0.27.0", "0.32.1"):
            self.assertNotIn("idlInstructionStub", with_features(anchor).entry_lean(False))
            self.assertIn("idlInstructionStub", with_features(anchor, "no-idl").entry_lean(False))
        for features, logs in (((), True), (("no-log-ix-name",), False)):
            g = with_features("0.32.1", *features)
            self.assertEqual("Instruction: Go" in g.entry_lean(False), logs)
            self.assertEqual("Instruction: Idl" in idl_lean(g), logs)

    def test_log_names(self):
        # what heck 0.3.3 and 0.5.0 give
        for name, logged in (("go", "Go"), ("swap_v2", "SwapV2"), ("createATA", "CreateAta"), ("swapV2_EXACT", "SwapV2Exact"),
                             ("ATAinit", "AtAinit"), ("NFTMint", "NftMint"), ("a1B", "A1B"), ("_x__y_", "XY")):
            self.assertEqual(log_name(name), logged)

    def test_fallback(self):
        # until 0.30, less than 8 bytes do not reach it
        for anchor, calls in (("0.14.0", 1), ("0.30.1", 1), ("0.31.0", 2), ("1.2.2", 2)):
            g = with_features(anchor, fallback="other_ix")
            self.assertEqual(g.entry_lean(False).count("    handleOtherIx input progId ix.ptr ix.len\n"), calls, anchor)
            self.assertNotIn("handleOtherIx", g.entry_lean(True))
            self.assertIn("def handleOtherIx (input progId ixPtr ixLen : Ptr)", g.handlers_lean())

    def test_nan(self):
        s = {"name": "S", "attr": "account", "init_space": True, "fields": [{"name": "f", "ty": "f64"}], "variants": None}
        for anchor, panics in (("0.32.1", True), ("1.2.2", False)):  # Borsh 0.x asserts, 1.x returns an error
            lean = program([("a", "Account", "S")], anchor, types=[s]).types_lean()
            self.assertEqual("<= 0x7ff0000000000000) then rustPanic" in lean, panics, anchor)
        for ty in ("Vec < f64 >", "[f32 ; 2]"):
            of = lambda anchor: program([("a", "Account", "S")], anchor, types=[{**s, "fields": [{"name": "f", "ty": ty}]}]).types_lean()
            self.assertEqual(of("1.2.2").count(".skipN r (aerr AErr.accountDidNotSerialize) "), 1)  # what `exit` writes
            self.refused("NaN panics", of, "0.32.1")
            self.refused("NaN panics", lambda: program([], types=[s]).return_lean({"name": "go", "returns": ty}))
        self.refused("NaN panics", lambda: program([], types=[s]).return_lean({"name": "go", "returns": "Vec < S >"}))

    def test_idl_overflow(self):
        for checks, name in ((True, "createAccount "), (None, "createAccount "), (False, "createAccountWrapping ")):  # `None`: not known
            self.assertIn(f"  Idl.{name}(", idl_lean(with_features("0.32.1", overflow_checks=checks)), checks)

    def test_anchor_syn(self):
        with_features("0.32.1", anchor_lock="0.32.1", anchor_syn="0.32.3")  # the same code
        for lang, syn in (("1.0.0", "1.2.2"), ("1.1.2", "1.2.0"), ("0.30.1", "0.31.0")):
            self.refused(f"anchor-syn {syn}", with_features, lang, anchor_lock=lang, anchor_syn=syn)

    def test_event_cpi(self):
        # the authority's check changed in 1.0: a PDA before, an address since
        for anchor, code in (("0.32.1", "constraintSeeds"), ("1.0.0", "constraintAddress")):
            g = event_cpi(anchor, said=True)
            self.assertIn(f"AErr.{code}", g.validate_lean(), anchor)
            self.assertIn("then\n    runEvent input\n", g.entry_lean(False))
        self.assertIn("eventInstructionStub", event_cpi(said=False).entry_lean(False))
        self.refused("--event-cpi", event_cpi, said=None)
        for option, event in ((True, "runEvent input"), (False, "eventInstructionStub")):
            self.assertIn(event, event_cpi(said=None, option=option).entry_lean(False))

    def test_optional_accounts(self):
        s = {"name": "S", "attr": "account", "init_space": True, "fields": [{"name": "n", "ty": "u64"}], "variants": None}
        raw = lambda e: {"kind": "raw", "expr": e, "error": None}
        go = lambda *fields, **k: program([*fields, ("system_program", "Program", "System")], types=[s], **k)
        a, b = lambda *cs: ("a", "Account", "S", *cs), ("b?", "Account", "S")
        # not an expression of Rust: left to write by hand
        for e in ("b . n > 1", "b . key () == a . key ()"):
            g = go(a(raw(e)), b)
            g.validate_lean()
            self.assertEqual(len(g.holes), 1, e)
        g = go(a(raw("b . is_none () || b . as_ref () . unwrap () . n > 1")), b)
        self.assertIn("  if a1 == 0 then rustPanic", g.validate_lean())
        self.assertEqual(g.holes, [])
        # its tests of the payer and of the System program come between others
        resize = {"kind": "realloc", "space": "16", "payer": "p", "zero": "false"}
        go(a(resize), ("p", "Signer", None)).validate_lean()
        self.refused("realloc of a with the optional account p", go(a(resize), ("p?", "Signer", None)).validate_lean)
        # the feature that lets them be left out
        next_b = lambda **k: next(x.strip() for x in go(a(), b, **k).validate_lean().split("\n") if "← nextAcc" in x and "a1" in x)
        self.assertEqual(next_b(), "let a1 ← nextAccOpt w progId")
        self.assertEqual(next_b(missing_optionals=True), "let a1 ← nextAccOptMissing w progId")
        self.refused("--missing-optionals", next_b, missing_optionals=None)

    def test_pda(self):
        self.assertTrue(on_curve(bytes([0x58] + [0x66] * 31)))  # the base point
        self.assertEqual(find_pda([b"__event_authority"], b58dec(PID)),
                         (bytes.fromhex("8c86f9b9c1aa004a4a7fc91242bada7f48d29d354a09b1d5a96938ffce3855c6"), 255))

    def test_arithmetic_that_can_panic(self):
        def pre(e, checks=True):
            p = []
            return [lower(e, pre=p, overflow_checks=checks), *p]
        for e, call in (("s.n + 1 > 0", "addChk"), ("s.n - 1 > 0", "subChk"), ("s.n * 2 > 0", "mulChk"), ("s.k + 1 > 0", "addChkMax"),
                        ("s.w * s.w > 0", "mulChkMax"), ("s.k - s.k == 0", "subChk"), ("7 / s.n == 0", "divChk"), ("7 % s.n == 0", "remChk")):
            x, line = pre(e)
            self.assertIn(f"let n0 ← {call} (", line, e)
            self.assertRegex(x, r"^\(n0 (>|==) 0\)$")
        self.assertIn(" 65535", pre("s.w * s.w > 0")[1])
        # wrapping: nothing to run, but for a zero divisor
        self.assertEqual(pre("s.k + 1 > 0", False), ["(((" + "(← loadU64 ctx (8 + 8)) + 1) &&& 255) > 0)"])
        self.assertEqual(len(pre("s.n * s.n > 0", False)), 1)
        self.assertIn("divChk", pre("7 / s.n == 0", False)[1])
        # a result keeps its bounds: what follows is not checked again
        self.assertEqual(len(pre("(s.k + 1) / 2 + 100 > 0")), 2)
        # evaluated only when Rust does
        x, *lines = pre("s.n != 0 && 7 / s.n > 1")
        self.assertEqual((x, lines[0].split(" ← ")[1][:3], lines[-1].strip()), ("sc0", "if ", "else pure false"))
        self.refused("does not say", lower, "s.n + 1 > 0")
        self.refused("literals can overflow", pre, "1 - 2 == s.n")

    def test_arithmetic_that_cannot(self):
        for e in ("s.n / 2 > 0", "s.n % 10 == 0", "8 + 32 == 40", "s.v.len() + 8 <= 64", "s.k / 2 + 100 < 200"):
            p = []
            lower(e, pre=p)
            self.assertEqual(p, [])
        self.assertEqual([arith_range(op, Num("x", "u8"), Num("10", None, 10, 10)) for op in "%/-*"], [(0, 9), (0, 25), (-10, 245), (0, 2550)])

    def test_types_a_uint64_does_not_model(self):
        for t in ("u128", "i128", "f32", "f64"):
            self.refused(t, num_cell, "x", t)
        self.refused("f64", lower, "s.f > s.f")

    def test_128_bits(self):
        pre = lambda e, checks=True: (lambda p: [lower(e, "big: u128, net: i128, n: u64", pre=p, overflow_checks=checks), *p])([])
        lo, hi = "(← loadU64 ctx (8 + 0 + 0))", "(← loadU64 ctx (8 + 0 + 8))"
        self.assertEqual(pre("s.big > 5"), [f"(lt128 0 5 {hi} {lo})"])
        self.assertEqual(pre(f"s.big != {3 * 2**64 + 7}"), [f"(!({lo} == 7 && {hi} == 3))"])
        self.assertIn(f"lt128 ({2**64 - 1} ^^^ 0x8000000000000000) {2**64 - 5}", pre("s.net > -5")[0])
        self.assertIn(f"== {2**64 - 1}", pre("s.big == u128::MAX", )[0])
        for e, call in (("s.big + 1 > 5", "add128Chk"), ("s.big - s.big > 5", "sub128Chk"), ("2 * s.big > 5", "mul128Chk"), ("s.big / 2 > 5", "divRem128"), ("s.big % 2 > 5", "divRem128")):
            self.assertIn(call, pre(e)[-1])
        self.assertEqual(pre("s.big % 2 == 1")[0], "((← loadU64 w0 16) == 1 && (← loadU64 w0 24) == 0)")
        self.assertIn("(16 == 16)", pre("s.big.to_le_bytes().len() == 16")[0])
        for why, e, checks in (("u128 and u64", "s.big > s.n", True), ("without overflow checks", "s.big + 1 > 5", False), ("`+` on i128", "s.net + 1 > 5", True), ("literal above 64 bits", f"s.n == {2**64}", True)):
            self.refused(why, pre, e, checks)

    def test_signed(self):
        pre = lambda e, checks=True: (lambda p: [lower(e, "d: i64, t: i32, v: i8", pre=p, overflow_checks=checks), *p])([])
        d, t = "(← loadU64 ctx (8 + 0))", "(signExt 32 (← loadU64 ctx (8 + 8)))"
        self.assertEqual(pre("s.d > -5"), [f"(sGt ({d}) ({2**64 - 5}))"])
        self.assertEqual(pre("s.t == -1"), [f"({t} == {2**64 - 1})"])
        for e, calls in (("s.d + 1 > 0", ["addChkI64"]), ("s.d * s.d > 0", ["mulChkI64"]), ("-s.d > 0", ["subChkI64 (0)"]), ("s.d / s.d > 0", ["divChkI64"]),
                         ("s.t - 1 > 0", ["fitChkI 32"]), ("s.t / s.t > 0", ["divChkI64", "fitChkI 32"]), ("s.t % s.t > 0", ["divChkI64", "fitChkI 32"]),
                         ("s.d / 2 > 0", []), ("s.t % 7 > 0", []), ("s.t / 4 * 3 - 1 > 0", [])):
            _, *lines = pre(e)
            self.assertEqual([x.split(" ← ")[1].startswith(c) for x, c in zip(lines, calls)], [True] * len(lines), e)
            self.assertEqual(len(lines), len(calls), e)
        self.assertEqual(pre("s.t - 1 > 0", False), [f"(sGt ((signExt 32 ({t} - 1))) (0))"])
        self.refused("operands of types i32 and i64", pre, "s.t > s.d")
        self.refused("`-` on u64", lower, "-s.n == 0")
        at = lambda a, b, c, e: (Num("a", "i64", a, b), Num("b", "i64", c, e))
        for op, f in (("/", lambda x, y: int(x / y)), ("%", lambda x, y: x - y * int(x / y)), ("*", lambda x, y: x * y), ("-", lambda x, y: x - y), ("+", lambda x, y: x + y)):
            for r in ((-9, 9, 2, 5), (-9, -4, 1, 3), (4, 9, 2, 5), (-9, 9, -5, -2), (4, 9, -5, 5), (-9, 2, -5, 5)):
                lo, hi = arith_range(op, *at(*r))
                got = [f(x, y) for x in range(r[0], r[1] + 1) for y in range(r[2], r[3] + 1) if y]
                self.assertTrue(lo <= min(got) and max(got) <= hi, (op, r))

    def test_literals(self):
        for lit, v in (("0xFF_ffu64", 65535), ("0b1_1", 3), ("0o17", 15), ("007", 7), ("1_000_000", 1000000)):
            self.assertTrue(lower(f"s.n == {lit}").endswith(f"== {v})"), lit)
        self.assertEqual(int_literal("0x1fi8"), (31, "i8"))
        for lit in ("1e3", "1f64", "0b12", "0xg"):
            self.refused("literal", lower, f"s.n == {lit}")

    def test_byte_strings(self):
        for src, b in ((r"\012\x01a", b"\0" b"12\x01a"), (r"\n\r\t\\\'\"", b"\n\r\t\\'\""), ("plain", b"plain")):
            self.assertEqual(byte_string(f'b"{src}"'), b)
        for src in (r"\u{41}", r"\101", "a\\\n   b"):
            self.refused("byte string", byte_string, f'b"{src}"')

    def test_error_enums(self):
        e = lambda n, off, *vs: {"name": n, "offset": off, "codes": [{"name": v, "code": off + i, "msg": None} for i, v in enumerate(vs)]}
        g = Gen({"anchor": "1.2.2", "name": "t", "program_id": PID, "instructions": [], "accounts": {}, "consts": {}, "fns": {}, "types": [],
                 "errors": e("A", 6000, "X", "Small"), "more_errors": [e("B", 6000, "Small", "Y"), e("C", 500, "Z")]}, "T")
        for x, code in (("A::Small", 6001), ("crate::errors::B :: Small", 6000), ("C::Z", 500), ("Y", 6001)):
            self.assertEqual(g.user_err(x), f"(aerr {code})")
        for x in ("Small", "ErrorCode::ConstraintMut", "D::Small", "A::Y"):
            self.refused(f"error {x}", g.user_err, x)

    def test_discriminators(self):
        consts = {"TAG": {"ty": "& [u8]", "expr": '& [1 , 2]'}, "EIGHT": {"ty": "[u8 ; 8]", "expr": "[8 ; 8]"}, "N": {"ty": "u8", "expr": "7"}}
        ev = {"name": "Ev", "attr": "event", "init_space": False, "variants": None, "fields": [], "discriminator": "& [1 , 2 , 3 , 4 , 5]"}
        g = Gen({"anchor": "1.2.2", "name": "t", "program_id": PID, "instructions": [], "accounts": {}, "errors": None, "consts": consts, "modules": ["tags"], "fns": {}, "types": [ev]}, "T")
        of = lambda x: g.disc({"name": "go", "discriminator": x}, "global")
        for x, b in ((None, b"\xc8\x02"), ("& [7]", b"\x07"), ("TAG", b"\x01\x02"), ("& tags :: EIGHT", b"\x08" * 8), (r'b"a\n"', b"a\n"), ("& [0x0b , 2u8]", b"\x0b\x02")):
            self.assertTrue(of(x).startswith(b) and len(of(x)) == (len(b) if x else 8), x)
        for x in ("& [256]", "& [1u16]", "disc ()", "OTHER", "N", "& [N]", "TAG . as_slice ()"):
            self.refused("", of, x)
        self.assertIn("  wrU32 w 0x4030201\n  wrU8 w 0x5\n  Ev.store w rec", "\n".join(g.layouts()))
        self.assertEqual(bytes_at("p", b"\x01\0\0\0\x02\0\x03"), "(← loadU32 p 0) == 0x1 && (← loadU16 p 4) == 0x2 && (← loadU8 p 6) == 0x3")

    def test_mint_init_bump(self):
        g = Gen({"anchor": "1.2.2", "name": "t", "program_id": PID, "instructions": [], "accounts": {}, "errors": None, "consts": {}, "fns": {}, "types": []}, "T")
        env = {"accounts": {"m": "a0", "payer": "a1"}, "records": {}, "args": {"x": (8, ("prim", "u8"))}, "bumps": {"m": 16}, "fields": [], "system": "a2", "token_program": "a3", "optional": set(), "origin": None}
        for bump, checks in ((None, 0), ("x", 1)):
            c = {"if_needed": False, "payer": "payer", "space": None, "args": {"decimals": "6", "authority": "payer"}, "seeds": {"list": ['b"m"'], "bump": bump}}
            lines = g.init_mint("Go", {"name": "m", "kind": "Account", "inner": "Mint", "constraints": []}, c, "a0", env)
            self.assertEqual(sum("requireValues (bump.toUInt64 == ((← loadU64 ctx 8)))" in x for x in lines), checks)

    def test_key_literals(self):
        g = Gen({"anchor": "1.2.2", "name": "t", "program_id": PID, "instructions": [], "accounts": {}, "errors": None, "consts": {}, "fns": {}, "types": []}, "T")
        for b in ("[0x11, 17u8, " + "0b10001," * 30 + "]", "[0x11u8; 32]"):
            self.assertEqual(g.key_const(f"Pubkey::new_from_array({b})"), [0x1111111111111111] * 4)

    def test_to_le_bytes_width(self):
        for e, w in (("s.k", 1), ("s.w", 2), ("s.w / 2", 2), ("7u32", 4), ("s.d", 8), ("s.v.len()", 8), ("KIND", 2)):
            self.assertEqual(f"({w} == 99)", lower(f"({e}).to_le_bytes().len() == 99", consts={"KIND": {"ty": "u16", "expr": "7"}}), e)
        self.refused("to_le_bytes", lower, "(7).to_le_bytes().len() == 4")

    def test_names(self):
        fee = {"FEE": {"ty": "u64", "expr": "100"}, "MAX": {"ty": "u64", "expr": "5"}}
        self.assertIn("100", lower("s.n > a::FEE", consts=fee, modules=["a"]))
        self.assertIn("100", lower("s.n > crate::a::FEE", consts=fee, modules=["a"]))
        self.refused("name other::FEE", lower, "s.n > other::FEE", consts=fee, modules=["a"])
        self.refused("name Pool::FEE", lower, "s.n > Pool::FEE", consts=fee, modules=["a"])
        for c, v in (("u64::MAX", 2**64 - 1), ("u8::MAX", 255), ("std::u16::MAX", 65535), ("u32::MIN", 0)):
            self.assertIn(f"== {v})", lower(f"{c} == {c}", consts=fee, modules=[]))
        self.assertIn("== 32)", lower("u32::BITS == 32", consts=fee, modules=[]))
        self.assertIn(str(2**63), lower("s.d > i64::MIN", consts=fee, modules=[]))
        self.assertIn(str(2**64 - 7), lower("s.d > LOW", consts={"LOW": {"ty": "i64", "expr": "- 7"}}))

    def test_names_declared_several_times(self):
        u = lambda v: {"ty": "u64", "expr": str(v)}
        m = dict(consts={"crate::FEE": u(1), "a::FEE": u(2), "x::b::FEE": u(3), "y::b::FEE": u(4), "x::c::FEE": u(5)}, modules=["a", "b", "c", "x", "y"],
                 ambiguous={"FEE": "declared several times", "y::c::FEE": "declared under #[cfg(..)]"})
        for e, v in (("a::FEE", 2), ("crate::a::FEE", 2), ("crate::FEE", 1), ("x::b::FEE", 3), ("crate::x::c::FEE", 5)):
            self.assertIn(f"> {v})", lower(f"s.n > {e}", **m), e)
        for e in ("FEE", "self::FEE", "super::FEE", "b::FEE", "crate::b::FEE", "c::FEE", "y::c::FEE", "x::FEE"):
            self.refused("several times", lower, f"s.n > {e}", **m)

    def test_instruction_attribute(self):
        def validate(seen, args):
            m = {"anchor": "0.30.1", "name": "t", "program_id": PID, "errors": None, "consts": {}, "fns": {}, "types": [],
                 "instructions": [{"name": "go", "accounts": "Go", "args": [dict(name=n, ty=t) for n, t in args]}],
                 "accounts": {"Go": {"ix_args": [dict(name=n, ty=t) for n, t in seen], "fields": [
                     {"name": "u", "kind": "UncheckedAccount", "inner": None, "constraints": [{"kind": "raw", "expr": "b == 1", "error": None}]}]}}}
            g = Gen(m, "T", no_idl=True)
            g.validate_ix(m["instructions"][0])
            return g
        g = validate([("b", "u64")], [("a", "u64"), ("b", "u64")])
        self.assertIn("(← loadU64 ctx 8) == 1", "\n".join(sum((b for _, b in g.field_fns), [])))
        # an argument the attribute does not name is not in scope
        self.assertEqual(validate([("a", "u64")], [("a", "u64"), ("b", "u64")]).holes[0]["why"], "name b")
        # more, or of other types: decoded again, in cells of their own
        for seen, args, cell in (([("a", "u64"), ("b", "u64")], [("a", "u64")], 24), ([("b", "u64")], [("b", "u32")], 16)):
            self.assertIn(f"(← loadU64 ctx {cell}) == 1", "\n".join(sum((b for _, b in validate(seen, args).field_fns), [])))

    def test_bool_operands(self):
        self.assertIn("!= 0) &&", lower("s.on && s.n > 1", fields="n: u64, on: bool"))
        self.refused("`&&` on u64", lower, "s.n && s.n > 1")

    def test_helper_arguments_keep_their_value(self):
        key = lambda b: {"ty": "Pubkey", "expr": f"Pubkey::new_from_array([{b}; 32])"}
        pre, m = [], dict(consts={"K1": key(1), "K2": key(2)}, fns={"same": {"params": ["k", "on"], "body": "on && k == K2 && k != K1"}})
        said = lower("same(K1, s.n > 0)", pre=pre, **m)
        words = lambda b: " ".join([f"{int.from_bytes(bytes([b] * 8), 'little'):#018x}"] * 4)
        names = re.findall(r"let (kc\d+) ←", "\n".join(pre))
        self.assertEqual(len(names), 1)  # the argument, used twice; what it is compared to takes no buffer
        for b in (1, 2):
            self.assertIn(f"keyIs {names[0]} {words(b)}", said + "\n".join(pre))

    def test_ranges_of_bytes(self):
        of = lambda e, **k: (lower(e, pre=(pre := []), fields="v: Vec < u8 >, a: [u8; 32], k: Pubkey, n: u64, i: u8", **k), "\n".join(pre))
        self.assertEqual(of("s.a[4..12].len() == 8"), ("(8 == 8)", ""))
        self.assertEqual(of("s.k.as_ref()[4..].len() == 28"), ("(28 == 28)", ""))
        for e, panics in [("s.a[4..33].len() == 8", "(32) < (33)"), ("s.a[5..4].len() == 8", "(4) < (5)"), ("s.v[..8].len() == 8", " < (8)"), ("s.v[8..].len() == 8", " < (8)"),
                          ("s.a[..s.n as usize].len() == 8", "(32) < (v")]:
            self.assertRegex(of(e)[1], f"if .*{re.escape(panics)}.* then rustPanic", e)
        for e in ("s.a[..=3]", "s.a[..s.i]", "s.n[..3]"):
            self.refused("a range", of, f"{e}.len() == 3")

    def test_integers_of_bytes(self):
        of = lambda e: (lower(e, pre=(pre := []), fields="v: Vec < u8 >, a: [u8; 32], n: u64, w: u16, d: i32"), "\n".join(pre))
        self.assertIn("swapBytes ((← loadU16 at", of("u16::from_be_bytes(s.a[4..6].try_into().unwrap()) == s.w")[0])
        self.assertIn("signExt 32", of("i32::from_be_bytes(s.a[4..8].try_into().unwrap()) == s.d")[0])
        self.assertIn("(3) != 8 then rustPanic", of("u64::from_le_bytes(s.a[..3].try_into().unwrap()) == s.n")[1])
        self.assertIn("!= 8 then rustPanic", of("u64::from_le_bytes(s.v[..].try_into().unwrap()) == s.n")[1])
        self.refused("of a value that may fail", of, "u64::from_le_bytes(s.v[..8].try_into()?) == s.n")

    def test_filled_arrays(self):
        def of(body, ret="[u8; 32]"):
            pre = []
            x = lower("f(&s.v).len() == 32", pre=pre, fields="v: Vec < u8 >", overflow_checks=True, fns={"f": {"params": ["x"], "types": ["&[u8]"], "ret": ret, "body": body}})
            return x, "\n".join(pre)
        x, pre = of("{ let mut b = [0u8; 16 + 16]; b[32 - x.len()..].copy_from_slice(x); b }")
        self.assertEqual(x, "(32 == 32)")
        self.assertRegex(pre, r"stackAlloc 32\n  memset buf\d+ 0 32\n")
        self.assertNotIn("memset", of("{ let mut b: [u8; 32] = [0; 32]; b.copy_from_slice(&x[..32]); b }")[1])
        self.assertIn("(4) != 32 then rustPanic", of("{ let mut b = [0; 32]; b.copy_from_slice(&x[..4]); b }")[1])
        for body in ("{ let mut b = [0; 32]; b }", "{ let mut b = [0u32; 32]; b.copy_from_slice(x); b }", "{ let mut b: [u16; 32] = [0; 32]; b.copy_from_slice(x); b }"):
            self.refused("an array of 32", of, body)
        # what changes it later, or something else
        for body in ("{ let mut b = [0u8; 32]; let c = b; b.copy_from_slice(x); c }", "{ let mut b = [0u8; 32]; b.reverse(); b }", "{ let mut b = x; b }"):
            self.assertRaises((Unsupported, SyntaxError, IndexError), of, body)

    def test_decimal_text(self):
        for ty, fmt in [("u8", "fmtU64"), ("i32", "fmtI64")]:
            pre = []
            lower("s.n.to_string().as_bytes().len() == 3", pre=pre, fields=f"n: {ty}")
            self.assertIn(f"← {fmt} text", "\n".join(pre))
        self.refused("to_string of a value of type u128", lower, "s.n.to_string().len() == 3", fields="n: u128")
        self.refused("to_string of a value of type key", lower, "s.k.to_string().len() == 3", fields="k: Pubkey")

    def test_size_of_extra_metas(self):
        call = "spl_tlv_account_resolution::state::ExtraAccountMetaList::size_of"
        for get in ("?", ".unwrap()"):
            self.assertIn("== 86", lower(f"s.n == {call}(N as usize){get} as u64", consts={"N": {"ty": "u8", "expr": "2"}}))
        self.refused("constant", lower, f"s.n == {call}(s.n as usize)? as u64")
        self.refused("call ExtraAccountMetaList::size_of", lower, "s.n == ExtraAccountMetaList::size_of(2)? as u64")

    def test_types_of_other_crates(self):
        m = {"types": [{"name": "Pool", "fields": [{"name": "x", "ty": "Vec < amm :: Config >"}]}], "modules": ["state"], "accounts": {},
             "instructions": [{"args": [{"name": "a", "ty": "Option < state :: Pool >"}]}]}
        self.assertEqual(strip_paths(m)["instructions"][0]["args"][0]["ty"], "Option < Pool >")
        m["types"][0]["fields"][0]["ty"] = "Vec < amm :: state :: Pool >"
        self.refused("amm::state::Pool of another crate", strip_paths, m)
        # SPL's mint, in the accounts of an instruction and in a program that has accounts `Mint`; accounts of another crate
        m["types"], field = [], lambda kind: {"name": "m", "kind": kind, "inner": "anchor_spl :: token :: Mint"}
        m["accounts"] = {"Mint": {"fields": [field("Account")]}}
        self.assertEqual(strip_paths(m)["accounts"]["Mint"]["fields"][0]["inner"], "Mint")
        m["accounts"]["Mint"]["fields"] = [field("Composite")]
        self.refused("anchor_spl::token::Mint of another crate", strip_paths, m)

    def test_accounts_of_another_program(self):
        theirs = "SharedSharedSharedSharedSharedSharedSharedS"
        pool = lambda owner="common_ID": {"name": "CommonPool", "attr": "account", "init_space": True, "fields": [{"name": "n", "ty": "u64"}], "variants": None,
                                          "of": {"crate": "common", "name": "Pool", "owner": owner}}
        key = lambda k: {"ty": "Pubkey", "expr": f'pubkey ! ("{k}")'}

        def go(*cs, id=theirs, kind="Account", inner="CommonPool", types=(pool(),), **model):
            return program([("a", kind, inner, *cs), ("p", "Signer", None), ("s", "Program", "System")], types=types, consts={"common_ID": key(id)}, **model)
        mut = {"kind": "mut", "error": None}
        text = lambda g: g.types_lean() + g.validate_lean()
        lean = text(go(mut))
        self.assertIn("CommonPool.chkOwned a0", lean)
        self.assertIn(hashlib.sha256(b"account:Pool").digest()[:8][::-1].hex(), lean)  # its name in its crate
        self.assertNotIn("CommonPool.exit", lean)
        # the same id as this program's: an account of its own
        own = text(go(mut, id=PID))
        self.assertNotIn("chkOwned", own)
        self.assertIn("CommonPool.exit", own)
        seeds = {"list": ['b"x"'], "expr": None, "bump": None, "program": None}
        init = {"kind": "init", "if_needed": False, "init_kind": "program", "payer": "p", "space": "16", "args": {}, "seeds": seeds}
        for c in (init, {"kind": "zeroed"}, {"kind": "close", "sol_dest": "p"}, {"kind": "realloc", "space": "16", "payer": "p", "zero": "false"}):
            self.refused("an account of another program", lambda: text(go(mut, c)))
            text(go(mut, c, id=PID))
        self.refused("the id of the crate common", lambda: text(go(types=[pool(None)])))
        # a program type: by its `Id`, whatever the generator knows under this name
        amm = lambda **k: text(go(kind="Program", inner="Token", types=(), **k))
        self.assertIn(f"{key_words(theirs)[0]:016x}", amm(programs={"Token": "common_ID"}))
        self.assertNotIn(f"{key_words(theirs)[0]:016x}", amm())
        self.refused("Program<Amm>", lambda: text(go(kind="Program", inner="Amm", types=())))

    def test_casts(self):
        cell = lambda i: f"(← loadU64 ctx (8 + {8 * i}))"
        for e, lean in (("s.k as u64 == s.n", f"({cell(1)} == {cell(0)})"), ("s.n as u8 == s.k", f"(({cell(0)} &&& 0x00000000000000ff) == {cell(1)})"),
                        ("s.d as u64 == s.n", f"({cell(3)} == {cell(0)})"), ("s.k as i64 == s.d", f"({cell(1)} == {cell(3)})"), ("300 as u16 == s.w", f"(300 == {cell(2)})"),
                        ("(s.n == 1) as u8 == s.k", f"((if ({cell(0)} == 1) then 1 else 0) == {cell(1)})"), ("s.n as i32 == -1", f"((signExt 32 {cell(0)}) == {2**64 - 1})"),
                        ("s.big as u64 == s.n", f"((← loadU64 ctx (8 + 32 + 0)) == {cell(0)})")):
            self.assertEqual(lower(e), lean, e)
        for e, reason in (("s.n as f64 == 1", "u64 as f64"), ("s.big as f64 == 1", "u64 as f64"),
                          ("s.n as u64 == s.k", "operands of types u64 and u8")):
            self.refused(reason, lower, e)

    def test_seed_forms(self):
        seed = lambda e: lower(f"{e}.len() == 4")
        for e, n in (('"text".as_bytes()', 4), ("s.w.to_be_bytes()[..]", 2), ("s.big.to_be_bytes().as_ref()", 16)):
            self.assertEqual(seed(e), f"({n} == 4)", e)
        for e in ('"a\\n".as_bytes()', '"é".as_bytes()', "s.v[..=2]", "s.v[..s.k]", "s.f.to_be_bytes()", "s.w.to_bytes()"):
            self.assertRaises(Unsupported, seed, e)

    def test_program_id(self):
        m = {"anchor": "1.2.2", "name": "t", "program_id": "", "errors": None, "consts": {}, "fns": {}, "types": [], "accounts": {}, "instructions": []}
        self.refused("pass --program-id", Gen, m, "T")
        self.assertEqual(Gen(m, "T", program_id=PID).pid, PID)

    def test_ids(self):
        of = lambda expr, **m: program([], **m).key_const(expr)
        ids = {"Metadata": "metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s", "Token": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA",
               "clock": "SysvarC1ock11111111111111111111111111111111", "2022": "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb"}
        for expr, name in (("metadata :: ID", "Metadata"), ("mpl_token_metadata :: ID", "Metadata"), ("anchor_spl :: metadata :: mpl_token_metadata :: ID", "Metadata"),
                           ("token :: ID", "Token"), ("anchor_spl :: token :: spl_token :: id ()", "Token"), ("spl_token_interface :: ID", "Token"),
                           ("spl_token_2022_interface :: ID", "2022"), ("anchor_lang :: solana_program :: sysvar :: clock :: ID", "clock")):
            self.assertEqual(of(expr), key_words(ids[name]), expr)
        # of a crate, or a module, that only has the name of one that is known
        for expr in ("another_crate :: ID", "another_crate :: clock :: ID", "evil :: clock :: ID", "crate :: memo :: ID", "token_interface :: ID", "crate :: Token :: id ()", "other :: ID", "my_ID"):
            self.refused("address", of, expr)
        # the program's own, whatever constant of a module has this name
        other = {"consts": {"ID": {"ty": "Pubkey", "expr": 'pubkey ! ("%s")' % ids["clock"]}}, "fns": {"id": {"params": [], "body": 'pubkey ! ("%s")' % ids["clock"]}}}
        for expr in ("ID", "crate :: ID", "id ()", "crate :: id ()", "super :: super :: ID"):
            for m in ({}, other):
                self.assertEqual(of(expr, **m), key_words(PID), expr)
                pre = []
                said = lower(f"s.p == {expr}", "p: Pubkey", pre, **m)
                self.assertIn(f"{key_words(PID)[0]:#018x}", said, expr)

    def test_any_program(self):
        lean = program([("p", "Program", "__SolanaProgramUnitType")]).validate_lean()
        self.assertIn("AErr.invalidProgramExecutable", lean)
        self.assertNotIn("AErr.invalidProgramId", lean)

    def test_computed_addresses(self):
        def of(expr, **m):
            pre = []
            lower(f"s.p == {expr}", "p: Pubkey, n: u16, v: Vec < u8 >", pre, **m)
            return "\n".join(pre)
        lean = of('Pubkey :: find_program_address (& [b"a" , s.p.as_ref () , & s.n.to_le_bytes ()] , & ID) . 0')
        self.assertRegex(lean, r"let sd(\d+) ← stackAlloc 80\n  seedAt sd\1 0 lit\d+ 1\n  seedAt sd\1 1 .* 32\n  seedAt sd\1 2 .* 2\n  let bump\d+ ← findPda sd\1 3 kc\d+ \(sd\1 \+ 48\)$")
        fns = {"T::pda": {"params": ["k"], "body": "Self :: at (k , Self :: SEED)"}, "T::at": {"params": ["k", "s"], "body": "Pubkey :: find_program_address (& [s , k . as_ref ()] , & crate :: ID)"}}
        self.assertIn("findPda", of("T :: pda (& s.p) . 0", fns=fns, consts={"T::SEED": {"ty": "& [u8]", "expr": 'b"x"'}}))
        ata = "get_associated_token_address"
        self.assertIn(" ← stackAlloc 32\n  ataAddress ", of(f"anchor_spl :: associated_token :: {ata} (& s.p , & ID)"))
        for expr in (f"another_crate :: {ata} (& s.p , & ID)", f"crate :: T :: {ata} (& s.p , & ID)", f"{ata} (& s.p)", f"{ata} (& s.p , & s.n)", f"{ata}_with_program_id (& s.p , & ID)",
                     "Pubkey :: find_program_address (s.v , & ID) . 0", "Pubkey :: find_program_address (& [b\"a\"] , & ID) . 2", "Pubkey :: find_program_address (& [b\"a\"] , s.v) . 0",
                     "Pubkey :: find_program_address (& [b\"a\"] , & ID)", "* s.n"):
            with self.assertRaises(Unsupported, msg=expr):
                of(expr)

    def test_names_of_other_crates(self):
        """A path of another crate, whose last segments are those of an item of the program."""
        key = lambda x: {"ty": "Pubkey", "expr": f'pubkey ! ("{x}")'}
        m = {"modules": ["instructions", "clock"], "consts": {"ID": key(PID), "FEE": {"ty": "u64", "expr": "3"}, "Mint::LEN": {"ty": "u64", "expr": "5"}},
             "fns": {"fee": {"params": [], "body": "3"}, "Mint::len": {"params": [], "body": "5"}}, "types": [{"name": "State", "variants": [["Frozen", []], ["Open", []]]}]}
        sysvar = "anchor_lang :: solana_program :: sysvar :: instructions :: ID"
        self.assertEqual(program([], **m).key_const(sysvar), key_words("Sysvar1nstructions1111111111111111111111111"))
        for ours, theirs in (("clock :: FEE", "anchor_lang :: solana_program :: clock :: FEE"), ("Mint :: LEN", "anchor_spl :: token :: Mint :: LEN"),
                             ("clock :: fee ()", "other :: clock :: fee ()"), ("Mint :: len ()", "anchor_spl :: token :: Mint :: len ()"),
                             ("State :: Frozen as u64", "spl_token :: state :: State :: Frozen as u64")):
            lower(f"s.n == {ours}", "n: u64", [], **m)
            self.refused("", lower, f"s.n == {theirs}", "n: u64", [], **m)

    def test_names_of_functions(self):
        fns = {"over": {"params": ["x"], "body": "x > 5"}, "S::over": {"params": ["x"], "body": "x > Self :: N"}}
        k = dict(fns=fns, consts={"S::N": {"ty": "u64", "expr": "7"}}, modules=["a", "b"])
        for call, n in (("over", 5), ("a :: over", 5), ("crate :: a :: b :: over", 5), ("S :: over", 7), ("crate :: a :: S :: over", 7)):
            self.assertRegex(lower(f"{call} (s.n)", **k), rf"> {n}\)$", call)
        for call in ("other :: over", "T :: over", "Self :: over"):
            self.refused("call", lower, f"{call} (s.n)", **k)
        # one of the two is not translated: by its name alone, not by its type
        self.refused("over: twice", lower, "a :: over (s.n)", ambiguous={"over": "twice"}, **k)
        lower("S :: over (s.n)", ambiguous={"over": "twice"}, **k)

    def test_error_origins(self):
        """What the log says of an error (its text and lines: gen/cases, against Anchor's)."""
        raw = {"kind": "raw", "expr": "p.key() == ID", "error": None}
        init = {"kind": "init", "if_needed": False, "init_kind": "program", "payer": "p", "space": "8", "args": {}, "seeds": None}
        fields = [("p", "Signer", None, raw), ("a", "UncheckedAccount", None, init), ("system_program", "Program", "System")]
        files = ["programs/t/src/ix/mod.rs", "programs/t/src/ix.rs", "programs/t/src/lib.rs"]
        g = program(fields, files=files)
        lean = g.validate_lean()
        self.assertIn("  onAccount Acct.p (conGo_p ctx progId)", lean)
        self.assertRegex(lean, r"let a0 ← onAccount Acct\.p do\n(    .*\n)*    chkSigner a0\n(    .*\n)*    return a0\n")
        self.assertIn("  let a1 ← nextAcc w\n", lean)  # `init`: a missing account is not named
        self.assertRegex(lean, r"  unnamed \(anchorInitAccount")  # a model that does not say the line
        types = g.types_lean()
        self.assertIn("abbrev Acct.a : UInt64 := 1\n", types)
        self.assertEqual(re.findall(r"abbrev (Src\.\w+)", types), ["Src.ix", "Src.ix_", "Src.lib"])
        g.m["accounts"]["Go"]["origin"] = {"file": files[2], "line": 12}
        self.assertRegex(g.validate_lean(), r"  onSource Src\.lib 12 \(anchorInitAccount")
        many = program(fields, files=[f"src/f{i}.rs" for i in range(130)])  # the origin has 7 bits for the file
        many.m["accounts"]["Go"]["origin"] = {"file": "src/f129.rs", "line": 1}
        self.assertRegex(many.validate_lean(), r"  unnamed \(anchorInitAccount")
        self.assertIn("abbrev Src.f127 : UInt64 := 127\n", many.types_lean() + "\n")
        self.assertEqual([x[:16] for x in many.notes], ["130 source files"])
        # 0.14 logs numbers alone
        old = program([("p", "Signer", None, raw)], "0.14.0")
        self.assertNotIn("onAccount", old.validate_lean())
        self.assertNotIn("errorTexts", old.types_lean())
        # `#[msg]` is a format string, or left out; before 0.31 Anchor had other words
        code = lambda n, name, msg=None: {"code": n, "name": name, "msg": msg}
        errors = {"name": "E", "codes": [code(6000, "A", "100% {{x}} \"y\""), code(6001, "B")]}
        g = program([], more_errors=[{"name": "F", "codes": [code(6000, "C", "c")]}])
        g.m["errors"] = errors
        self.assertEqual(g.error_texts(), [(6000, "A", '100% {x} "y"'), (6001, "B", "B"), (6000, "C", "c")])
        self.assertIn("error 6000 has several names (A, C): the log says the first", g.notes)
        self.assertIn('  (6000, "A", "100% {x} \\"y\\""),', g.types_lean())
        words = lambda anchor: dict((n, m) for n, _, m in program([], anchor).error_texts()).get(100)
        self.assertEqual((words("0.30.1"), words("0.31.1")), ("8 byte instruction identifier not provided", None))
        # `token::` without `init` names no account before 1.2
        token = {"kind": "token_account", "mint": None, "authority": "p", "token_program": None}
        for anchor, named in (("1.1.2", False), ("1.2.2", True)):
            lean = program([("p", "Signer", None), ("t", "InterfaceAccount", "TokenAccount", token), ("token_program", "Interface", "TokenInterface")], anchor, anchor_lock=anchor).validate_lean()
            self.assertEqual("  unnamed (chkTokenAuthority a1 a0)" not in lean, named, anchor)

    def test_lines_of_macros(self):
        """`require!` and the like in a function: their file and line, and the two values (gen/cases/error_lines)."""
        errors = {"name": "E", "codes": [{"code": 6000, "name": "A", "msg": None}]}
        at = lambda *lines: [{"file": "src/a/mod.rs", "line": n} for n in lines]

        def of(body, throws, anchor="1.2.2", fields="n: u64, i: i64, k: Pubkey, big: u128, o: Option < u64 >"):
            fs, pre = [dict(zip(("name", "ty"), x.split(": "))) for x in fields.split(", ")], []
            g = Gen({"anchor": anchor, "name": "t", "program_id": PID, "instructions": [], "accounts": {}, "errors": errors, "consts": {}, "files": ["src/a/mod.rs"],
                     "types": [{"name": "S", "attr": "account", "init_space": True, "fields": fs, "variants": None}],
                     "fns": {"f": {"params": ["s"], "types": ["& S"], "ret": "Result < bool >", "body": body, "throws": throws}}}, "T")
            env = {"accounts": {"s": "a0"}, "records": {"s": ("S", 8)}, "args": {}, "fields": [], "optional": set(), "opened": set()}
            g.lower(Parser("f(&s)?").parse(), env, pre, want="bool")
            return "\n".join(pre), g.notes
        two = "{ require ! (s.n > 1 , E :: A) ; if s.n == 9 { return Err (error ! (E :: A)) ; } Ok (s.n != 5) }"
        lean, notes = of(two, at(3, 7))
        self.assertEqual((re.findall(r"errAt 6000 Src\.a (\d+)", lean), notes), (["3", "7"], []))
        for throws in ([], at(3)):  # not all of them are known: none is told
            lean, notes = of(two, throws)
            self.assertEqual((lean.count("bareErr 6000"), "errAt" in lean, len(notes)), (2, False, 1))
        self.assertIn("bareErr", of(two, at(3, 7), "0.14.0")[0])
        self.assertIn("(errAt 6000 Src.a 4)", of("{ let n = s.o.ok_or(error ! (E :: A)) ? ; Ok (n == 1) }", at(4))[0])
        self.assertIn("(bareErr 6000)", of("{ let n = s.o.ok_or(E :: A) ? ; Ok (n == 1) }", [])[0])
        for macro, a, b, said in (("eq", "s.n", "3", "requireValues ("), ("gt", "s.i", "-3", "requireValuesI64 ("), ("keys_eq", "s.k", "ID", "failKeys "), ("keys_neq", "s.k", "ID", "failKeys ")):
            self.assertRegex(of(f"{{ require_{macro} ! ({a} , {b} , E :: A) ; Ok (true) }}", at(2))[0], rf"{re.escape(said)}.*\(errAt 6000 Src\.a 2\)$")
        lean, notes = of("{ require_eq ! (s.big , 3 , E :: A) ; Ok (true) }", at(2))
        self.assertRegex(lean, r"SolanaM\.require .*errAt")
        self.assertRegex(notes[0], "the values that a `require_eq!` compares")

    def test_interface_accounts(self):
        """The version of Token-2022's crate counts for an account of 166 bytes."""
        of = lambda crate, anchor="1.2.2": program([("m", "InterfaceAccount", "Mint")], anchor, token_2022=crate)
        for crate, anchor, v in ((None, "1.2.2", 1201), (None, "0.31.1", 600), ("spl-token-2022 10.0.0", "0.32.1", 1000), ("spl-token-2022 6.0.0, spl-token-2022 8.0.1", "0.31.1", 600)):
            g = of(crate, anchor)
            self.assertIn(f"chkIfaceMint a0 {v}\n", g.validate_lean())
            self.assertEqual(g.notes, [])
        g = of("spl-token-2022 6.0.0, spl-token-2022-interface 2.1.0", "0.31.1")
        self.assertIn("chkIfaceMint a0 600\n", g.validate_lean())
        self.assertEqual(len(g.notes), 1)

    def test_keys_the_accounts_hold(self):
        s = {"name": "S", "attr": "account", "init_space": True, "fields": [{"name": "p", "ty": "Pubkey"}, {"name": "n", "ty": "u64"}], "variants": None}
        for kind, ptr, e in (("address", "keyPtr", "constraintAddress"), ("owner", "ownerPtr", "constraintOwner")):
            of = lambda expr: program([("s", "Account", "S"), ("a", "UncheckedAccount", None, {"kind": kind, kind: expr, "error": None})], types=[s]).validate_lean()
            self.assertRegex(of("s . p"), rf"requireSameKey \(AccountView.{ptr} a1\) .* \(aerr AErr.{e}\)")
            self.assertRegex(of("ID"), rf"requireKeyConst \(AccountView.{ptr} a1\) .* \(aerr AErr.{e}\)")
            for expr in ("s . n", "s . none", "b . p"):
                with self.assertRaises(Unsupported, msg=expr):
                    of(expr)

    def test_array_lengths(self):
        const = lambda ty, expr: {"ty": ty, "expr": expr}
        consts = {"N": const("usize", "4"), "W": const("u8", "3"), "FAR": const("u16", "300"), "T::HALF": const("usize", "Self :: FULL / 2"),
                  "T::FULL": const("usize", "2 * N"), "LOOP": const("usize", "LOOP + 1"), "I": const("i32", "4")}

        def of(ty, **model):
            """The type as the generator reads it, and its `INIT_SPACE`."""
            t = {"name": "S", "attr": "account", "init_space": True, "fields": [{"name": "x", "ty": ty}], "variants": None}
            g = program([], types=[t], consts=consts, **model).T
            return parse_ty(g.defs["S"]["fields"][0]["ty"]), g.init_space(("named", "S"))
        u8, u16 = ("prim", "u8"), ("prim", "u16")
        for ty, read, space in (("[u8 ; N]", ("arr", u8, 4), 4), ("[u8 ; { N }]", ("arr", u8, 4), 4), ("[u8 ; W as usize + 1]", ("arr", u8, 4), 4), ("[u8 ; crate :: a :: N]", ("arr", u8, 4), 4),
                                ("[u16 ; T :: HALF]", ("arr", u16, 4), 8), ("[u8 ; 0x_10]", ("arr", u8, 16), 16), ("[u8 ; FAR as usize % 7]", ("arr", u8, 6), 6),
                                # Anchor's `N + 1 * 2`, `N - 1 * 2`, `(N + 1) * 2`; `N + 1 * (3 * 2)`; `3 * (N + 1 * 2)`
                                ("[u16 ; N + 1]", ("arr", u16, 5), 6), ("[u16 ; N - 1]", ("arr", u16, 3), 2), ("[u16 ; (N + 1)]", ("arr", u16, 5), 10),
                                ("[[u16 ; W as usize] ; N + 1]", ("arr", ("arr", u16, 3), 5), 10), ("[[u16 ; N + 1] ; 3]", ("arr", ("arr", u16, 5), 3), 18)):
            self.assertEqual(of(ty, modules=["a"]), (read, space), ty)
        # not the crate's constant, not one value, not computed: the type stays refused
        for ty in ("[u8 ; other :: N]", "[u8 ; T :: NONE]", "[u8 ; FAR as u8 as usize]", "[u8 ; LOOP]", "[u8 ; I as usize]", "[u8 ; N - 5]", "[u8 ; N / 0]", "[u8 ; size_of(N)]"):
            self.refused("(array length)", of, ty, modules=["a"])
        self.refused("(array length)", of, "[u8 ; N]", ambiguous={"N": "also imported from another crate (other::N)"})

    def test_names_of_the_idl_instructions(self):
        m = {"types": [], "accounts": {}, "instructions": [], "consts": {}}
        self.assertEqual(len(merge_idl(m)["instructions"]), 7)
        self.refused("IdlAccount", merge_idl, {**m, "types": [{"name": "IdlAccount", "fields": []}]})
        self.refused("ERASED_AUTHORITY", merge_idl, {**m, "consts": {"ERASED_AUTHORITY": {"ty": "u8", "expr": "1"}}})

    def test_theorems(self):
        """What a constraint function accepts, as its theorem says it (the proofs are built with `ports`)."""
        says = lambda *lines: Says().function(["  let a0 ← loadU64 ctx 0", *("  " + x for x in lines)])
        key = "(AccountView.keyPtr a0)"
        for line, props in (("chkMut a0", ["isWritable s (s.readU64 (ctx + 0))"]), ("-- check x", []), ("if (← loadU64 ctx 8) != 1 then rustPanic", ["¬ ((s.readU64 (ctx + 8)) ≠ 1)"]),
                            (f"requireA (!(← pubkeyEq {key} (← loadU64 ctx (8 + 0)))) AErr.constraintRaw", ["¬ keyEq s (AccountView.keyPtr (s.readU64 (ctx + 0))) (s.readU64 (ctx + (8 + 0)))"]),
                            ("SolanaM.require ((← loadU64 ctx 8) <= 3 && (← AccountView.isSigner a0)) (aerr 1)", ["((s.readU64 (ctx + 8)) ≤ 3 ∧ isSigner s (s.readU64 (ctx + 0)))"])):
            self.assertEqual(says(line), props, line)
        both = ["let sc0 ← if (← loadU64 ctx 8) == 1 then do", f"    pubkeyEq {key} progId", "  else pure false"]
        self.assertEqual(says(*both, "SolanaM.require sc0 (aerr 1)"), ["(s.readU64 (ctx + 8)) = 1 ∧ keyEq s (AccountView.keyPtr (s.readU64 (ctx + 0))) progId"])
        for lines in (["storeU64 a0 0 1"], ["storeU64 ctx 8 1"], ["chkAnything a0"], both[:2], ["SolanaM.require (a0 + 1) (aerr 1)"], ["chkMut a1"], ["SolanaM.require (a0 % 2 == 1) (aerr 1)"]):
            self.refused("", says, *lines)
        g = program([("x", "AccountInfo", None, {"kind": "mut"})])
        g.validate_lean()
        self.assertIn("conGo_x ctx progId s = .ok v s' ↔\n    isWritable s (s.readU64 (ctx + 0)) ∧\n    s' = s := by read_only conGo_x\n", g.proofs_lean())
        self.assertEqual(g.proof_stats["fields_with_theorem"], 1)

    def test_theorems_of_addresses(self):
        """The seeds a function writes, as its theorem gives them, and the cells of the context that must be pointers."""
        a0, x, prog = "(AccountView.keyPtr a0)", "(AccountView.keyPtr (s.readU64 (ctx + 0)))", "(keyAt s progId)"
        start = ["let a0 ← loadU64 ctx 0", "let lit0 ← stackAlloc 16", "storeU64 lit0 0 0x6e6f697461746f72", "storeU64 lit0 8 0x000000000000612d", "let sd ← stackAlloc 112"]
        create, compared = "requireA (← createPda sd {} progId (sd + 64)) AErr.constraintSeeds", f"requireSameKey {a0} (sd + 64) (aerr AErr.constraintSeeds)"

        def says(*lines):
            of = Says()
            return of.function(["  " + y for y in (*start, *lines)]), sorted(of.cells)
        for lines, seed, cells in (
                (["seedAt sd 0 lit0 10"], 'text "rotation-a"', [0]), (["seedAt sd 0 lit0 3"], 'text "rot"', [0]),
                (["seedAt sd 0 (AccountView.keyPtr a0) 32"], f"(keyAt s {x}).1", [0]), (["seedAt sd 0 (← loadU64 ctx (8 + 16)) 32"], "(keyAt s (s.readU64 (ctx + (8 + 16)))).1", [0, 24]),
                (["seedAt sd 0 (AccountView.dataPtr a0 + 40) 4"], "s.readBytes (AccountView.dataPtr (s.readU64 (ctx + 0)) + 40) 4", [0]),
                (["storeU8 (sd + 104) 0 ((← loadU64 ctx (8 + 24))).toUInt8", "seedAt sd 0 (sd + 104) 1"], "[((s.readU64 (ctx + (8 + 24)))).toUInt8]", [0]),
                (["let le2 ← stackAlloc 8", "storeU64 le2 0 (← loadU64 ctx 40)", "seedAt sd 0 le2 8"], "le (s.readU64 (ctx + 40))", [0]),
                (["let le2 ← stackAlloc 8", "storeU64 le2 0 (← loadU64 ctx 40)", "seedAt sd 0 le2 2"], "(le (s.readU64 (ctx + 40))).take 2", [0]),
                (["storeU64 lit0 0 0x00000000000000ff", "seedAt sd 0 lit0 2"], "[0xff, 0x0]", [0])):
            self.assertEqual(says(*lines, create.format(1), compared, "chkMut a0"),
                             ([f"create [{seed}] {prog} = some (keyAt s {x})", "isWritable s (s.readU64 (ctx + 0))"], cells), lines)
        bump = ["seedAt sd 0 lit0 10", "let bump ← findPda sd 1 progId (sd + 64)", "storeU64 ctx 48 bump.toUInt64"]
        self.assertEqual(says(*bump, compared)[0], [f'(∃ b, find [text "rotation-a"] {prog} = some (keyAt s {x}, b))'])
        for lines in (["seedAt sd 0 lit0 10", create.format(1)], ["seedAt sd 0 lit0 10", create.format(2), compared], ["seedAt sd 0 lit0 24", create.format(1), compared],
                      ["seedAt sd 0 a0 (← loadU64 ctx 8)", create.format(1), compared], [compared], [*bump, compared, "SolanaM.require ((← loadU64 ctx 48) == 1) (aerr 1)"]):
            self.refused("", says, *lines)

    def test_theorems_of_instructions(self):
        """What holds where the handler starts: the types of the accounts, then the constraints of each field."""
        for prop, cells in (("isWritable s (s.readU64 (ctx + 8))", {8}), ("(s.readU64 (ctx + 8)) = (s.readU64 (ctx + 16))", set()), ("¬ keyEq s (s.readU64 (ctx + (8 + 16))) progId", {24}),
                            ("keyEq s (tokMintPtr (s.readU64 (ctx + 8))) (AccountView.keyPtr (s.readU64 (ctx + 0)))", {0, 8}), ("keyConst s (s.readU64 (ctx + 8)) 0 0 0 0 ∧ (s.readU64 (ctx + 40)) ≤ 3", {8}),
                            ("create [(keyAt s (s.readU64 (ctx + 24))).1, [((s.readU64 (ctx + 48))).toUInt8]] (keyAt s progId) = some (keyAt s (AccountView.keyPtr (s.readU64 (ctx + 0))))", {0, 24})):
            self.assertEqual(Says.addresses(prop), cells, prop)
        g = program([("who", "Signer", None), ("x", "Account", "Data", {"kind": "mut"}, {"kind": "has_one", "target": "owner", "error": None}), ("owner", "AccountInfo", None)],
                    types=[{"name": "Data", "attr": "account", "init_space": False, "variants": None, "fields": [{"name": "owner", "ty": "Pubkey"}]}])
        g.types_lean(), g.validate_lean()
        text = g.proofs_lean()
        a = ["(S.readU64 (ctx + 0))", "(S.readU64 (ctx + 8))", "(S.readU64 (ctx + 16))"]
        self.assertIn(f"    -- who: Signer\n    isSigner S {a[0]} ∧\n    -- x: Account<Data>\n    ProgramAccount S {a[1]} progId acctData 0 ∧\n    -- x: its record\n"
                      f"    Data.Read S (AccountView.dataPtr {a[1]} + 8) (ctx + 24) ∧\n    -- x\n    isWritable S {a[1]} ∧\n"
                      f"    keyEq S (S.readU64 (ctx + (24 + 0))) (AccountView.keyPtr {a[2]})\n    := by holds validateGo h l vs trivial ip ok []\n", text)
        self.assertIn("(vs : Views S ctx [0, 8, 16]) (ip : Beyond S ctx [0, 8, 16] progId)", text)
        self.assertEqual((g.proof_stats["instructions_with_theorem"], g.proof_stats["instructions_not_covered"]), (1, []))
        g = program([("x", "AccountInfo", None)])
        g.types_lean(), g.validate_lean(), g.proofs_lean()
        self.assertEqual(g.proof_stats["instructions_not_covered"], [{"instruction": "go", "why": "nothing to check"}])

    def test_what_a_record_holds(self):
        """`T.Read`: where each field is, after an `Option`, a list or a string that comes before it."""
        def said(*fields):
            g = program([("x", "Account", "Data")], types=[{"name": "Data", "attr": "account", "init_space": False, "variants": None, "fields": [{"name": n, "ty": t} for n, t in fields]},
                                                           {"name": "Pair", "attr": None, "init_space": False, "variants": None, "fields": [{"name": "a", "ty": "u16"}, {"name": "b", "ty": "bool"}]}])
            g.types_lean(), g.validate_lean()
            text = g.proofs_lean()
            return [x.strip() for x in text[text.index("def Data.Read"):text.index("theorem Data.load.reads")].splitlines()[1:] if x and "--" not in x], text
        lines, text = said(("a", "Pubkey"), ("b", "Option<Pubkey>"), ("c", "Vec<u32>"), ("d", "bool"), ("e", "u128"))
        self.assertEqual(lines, ["let q1 := if s.readU8 (p + 32) == 1 then p + 65 else p + 33", "let q2 := q1 + 4 + 4 * (s.readU32 q1).toUInt64", "s.readU64 (rec + 0) = p ∧",
                                 "s.readU64 (rec + 8) = (s.readU8 (p + 32)).toUInt64 ∧ (s.readU8 (p + 32) == 1 → s.readU64 (rec + 16) = p + 33) ∧",
                                 "s.readU64 (rec + 24) = q1 + 4 ∧ s.readU64 (rec + 32) = (s.readU32 q1).toUInt64 ∧ s.readU64 (rec + 40) = 4 * (s.readU32 q1).toUInt64 ∧",
                                 "s.readU64 (rec + 48) = (if s.readU8 q2 == 1 then 1 else 0) ∧", "s.readU64 (rec + 56) = s.readU64 (q2 + 1) ∧ s.readU64 (rec + 64) = s.readU64 (q2 + 9)"])
        self.assertIn("Loads Data.load Data.Read [0, 8, 16, 24, 32, 40, 48, 56, 64] [0, 24] [8] :=", text)
        lines, _ = said(("a", "String"), ("b", "Vec<Pair>"), ("c", "u8"))  # the length of `b`: that of the record
        self.assertEqual(lines[:2], ["let q1 := p + 4 + (s.readU32 p).toUInt64", "let q2 := s.readU64 (rec + 24) + s.readU64 (rec + 40)"])
        self.assertEqual(lines[-1], "s.readU64 (rec + 48) = (s.readU8 q2).toUInt64")
        g = program([("x", "Account", "Data")], types=[{"name": "Data", "attr": "account", "init_space": False, "variants": None, "fields": [{"name": "a", "ty": "Vec<String>"}]}])
        g.types_lean(), g.validate_lean()
        self.assertNotIn("Data.Read", g.proofs_lean())

    def test_types(self):
        self.assertEqual(parse_ty("Option < [u8 ; 32] >"), ("opt", ("arr", ("prim", "u8"), 32)))
        for t in ("(u64 , u64)", "Wrapper < u64 >", "[u8 ; LEN]", "BTreeMap < u64 , u64 >"):
            self.refused("type", parse_ty, t)

    def test_elements(self):
        t = lambda name, variants=None, **fields: {"name": name, "attr": None, "init_space": False, "variants": variants, "fields": [{"name": n, "ty": x} for n, x in fields.items()]}
        kinds = [t("Kind", [["A", []], ["B", []]]), t("Only", [["A", []]]), t("Flag", on="bool"), t("Text", x="Vec < u8 >"), t("Unit"), t("Units", a="Unit", b="[u8 ; 0]")]
        lean = lambda ty: program([], types=[*kinds, t("S", x=ty)]).types_lean()
        for ty, skip in (("Vec < Kind >", "Elements.Kind.skipN r err n"), ("Vec < Text >", "Text.skipN r err n"), ("Vec < Vec < Vec < u8 > > >", "Elements.vec_vec_u8.skipN r err n"),
                         ("Vec < Option < Flag > >", "Elements.opt_Flag.skipN r err n"), ("Vec < [Kind ; 2] >", "Elements.arr2_Kind.skipN r err n"), ("[Flag ; 3]", "Flag.skipN r err 3"),
                         ("[bool ; 3]", "rdBools r err 3"), ("Option < [Kind ; 3] >", "Elements.Kind.skipN r err 3")):
            text = lean(ty)
            self.assertIn(f"  {skip}\n", text, ty)
            uses = re.findall(r"([\w.]+)\.skipN r err", text)
            for name in uses:  # defined once, before its uses
                self.assertEqual(text.count(f"def {name}.skipN "), 1, name)
                self.assertLess(text.index(f"def {name}.skip "), text.index(f"{name}.skipN r err"), name)
        # a skip has no buffer: called in a loop, each turn would take a new one
        for ty in ("Vec < String >", "Vec < f32 >", "Vec < bool >", "Vec < Option < Vec < Text > > >", "Vec < Option < Kind > >"):
            types = program([], types=[*kinds, t("S", a="u64", b="Pubkey", x=ty, c="bool"), t("Outer", x="Vec < S >")]).types_lean()
            for body in re.findall(r"def [\w.]+\.skip \(.*?\n\n", types, re.S):
                self.assertNotIn("stackAlloc", body, ty)
            self.assertIn("def S.skip (r : Ptr) (err : UInt64) : SolanaM Unit := do\n  let _ ← rdBytes r 40 err\n", types)
        for ty in ("Vec < Unit >", "Vec < Only >", "Vec < Units >", "Vec < [u64 ; 0] >", "Option < Vec < Vec < Unit > > >"):
            self.refused("takes no memory", lean, ty)
        lean("Vec < Option < Only > >")  # one byte
        for ty in ("[Text ; 2]", "[Option < u8 > ; 2]"):
            self.refused("array", lean, ty)
        self.refused("type S, which contains itself", lean, "Vec < S >")

    def test_enums_with_values(self):
        field = lambda ty, n="0", **k: {"name": n, "ty": ty, **k}
        t = lambda name, attr=None, variants=None, *fields, **k: {"name": name, "attr": attr, "init_space": True, "variants": variants, "fields": list(fields), **k}
        rule = t("Rule", None, [["Free", []], ["Cap", [field("u64"), field("Kind", "1")]], ["Text", [field("String", max_len=[20])]]])
        rate = t("Rate", None, [["Live", [field("f32")]]])
        types = [rule, rate, t("Kind", None, [["A", []], ["B", []]])]
        of = lambda ty, attr="account", anchor="1.2.2": program([], anchor, types=[t("S", attr, None, field(ty, "x"), field("u8", "y")), *types])
        for ty, cells, space in (("Rule", 3, 26), ("Option < Rule >", 4, 27), ("Rate", 3, 6)):
            g = of(ty)
            self.assertEqual((g.T.cells(parse_ty(ty)), g.T.init_space(("named", "S")), g.T.fixed(parse_ty(ty))), (cells, space, None), ty)
        lean = of("Rule").types_lean()
        for x in ("    1: Cap(u64, Kind)\n", "  if tag == 1 then\n", "  else if tag == 2 then\n", "SolanaM.require (tag.toUInt64 < 3) err\n  Rule.skipValues r err tag.toUInt64\n", "p0 == c0 + 1)"):
            self.assertIn(x, lean)
        self.assertLess(lean.index("def Rule.skip "), lean.index("def S.load "))
        # a NaN: checked where the account is written, refused where it would be a panic
        self.assertIn("Rate.skipValues r (aerr AErr.accountDidNotSerialize) (← loadU64 (rec + 0) 0)", of("Rate").types_lean())
        self.assertNotIn("Rule.skipValues r (aerr", lean)
        self.refused("floats", of("Rate", anchor="0.32.1").types_lean)
        self.refused("floats", of("Rate", "event").types_lean)
        self.refused("array", of("[Rule ; 2]").types_lean)
        self.refused("which contains itself", program([], types=[t("Tree", None, [["Leaf", []], ["Node", [field("Vec < Tree >")]]])]).types_lean)
        self.refused("size_of", of("Rule").rust_size, "Rule")

    def test_rust_sizes(self):
        """The sizes of gen/cases/rust_sizes, which Anchor's ELF confirms, and what is refused."""
        t = lambda name, *tys, repr=None: {"name": name, "attr": None, "init_space": False, "variants": None, "repr": repr, "fields": [{"name": f"f{i}", "ty": x} for i, x in enumerate(tys)]}
        e = lambda name, n, repr=None, discriminants=None: {**t(name, repr=repr), "variants": [[f"V{i}", []] for i in range(n)], "discriminants": discriminants}
        types = [t("Inner", "u32", "u8", repr="zero_copy(unsafe)"), t("Packed", "u8", "u64", "Inner", "bool", repr="zero_copy(unsafe)"), t("Padded", "u8", "u64", "Inner", "u8", repr="C"),
                 t("Free", "u8", "u64", "u16", "bool"), t("Ordered", "u8", "u64", "u16", repr="C"), t("Zero", "u8", "u64", "u16", repr="zero_copy"), t("Tight", "u8", "u64", repr="C,packed"),
                 t("Empty"), t("Wrapped", "Free", repr="transparent"), t("Aligned", "u8", repr="align(16)"), t("Two", "u8", "u32", repr="packed(2)"),
                 e("Only", 1), e("Kind", 2), e("Wide", 2, "u32"), e("InC", 2, "C"), e("Full", 2, None, ["0", "255"]), e("Big", 2, None, ["255", None]), e("Named", 2, None, ["FIRST", None])]
        g = program([], types=types)
        for ty, size in (("Inner", 5), ("Packed", 15), ("Padded", 24), ("Free", 16), ("Ordered", 24), ("Zero", 24), ("Tight", 9), ("Empty", 0), ("Wrapped", 16), ("Only", 0), ("Kind", 1), ("Wide", 4), ("InC", 4), ("Full", 1),
                         ("Option < Free >", 16), ("Option < Ordered >", 32), ("Option < Packed >", 15), ("Option < Inner >", 6), ("Option < Option < bool > >", 1), ("Option < [Kind ; 3] >", 3), ("Option < [Kind ; 0] >", 1),
                         ("Option < Option < u32 > >", 8), ("Option < Full >", 2), ("Option < Vec < u8 > >", 24), ("Option < Option < String > >", 32), ("Option < Pubkey >", 33), ("u128", 16)):
            self.assertEqual(g.rust_size(ty), size, ty)
            self.assertEqual(g.const_int(Parser(f"8 + core :: mem :: size_of :: < {ty} > ()").parse()), 8 + size, ty)
        for ty in ("Aligned", "Two", "Big", "Named", "Elsewhere", "(u8, u32)"):
            self.refused("size_of", g.rust_size, ty)
        self.refused("size_of", program([], types=types, anchor="0.14.0").rust_size, "Zero")
        for x in ("size_of::<u8>(1)", "size_of::<u8", "size_of::<u8>", "sized::<u8>()"):
            self.refused("expression", Parser(x).parse)

    def test_loader(self):
        """What gen/cases/zero_copy does not show of an `AccountLoader`: the versions, and what is refused."""
        t = lambda name, *fs, repr="zero_copy", attr="account", **k: {"name": name, "attr": attr, "init_space": False, "variants": None, "repr": repr, "zero_copy": True, **k,
                                                                      "fields": [dict(zip(("name", "ty"), x.split(": "))) for x in fs]}
        part = t("Part", "x: u64", "on: bool", "k: u16", attr="zero_copy", repr="C")
        z = lambda **k: t("Z", "n: u64", "p: Pubkey", "parts: [Part ; 2]", "f: f64", "w: [u16 ; 2]", **k)
        of = lambda *cs, anchor="1.2.2", types=None, kind="AccountLoader", inner="Z", **m: program([("z", kind, inner, *cs)], anchor, types=types or [part, z()], overflow_checks=True, **m)
        raw = lambda expr, **k: of({"kind": "raw", "expr": expr, "error": None}, **k)
        self.assertEqual(of().memory_fields("Part"), {"x": ("u64", 0), "on": ("bool", 8), "k": ("u16", 10)})
        for expr, lean in (("z . load () ? . parts [1] . x == 1", "(← loadU64 at0 56) == 1"), ("z . load () ? . parts [1] . on", "(← loadU8 at0 64).toUInt64 != 0"), ("z . load_mut () ? . n == 1", "← unnamed (Z.loadMut a0)"),
                           ("(& z . load () ?) . p == ID", "keyIs (at0 + 8)")):
            self.assertIn(lean, raw(expr).validate_lean(), expr)
        for expr, why in (("z . load () ? . parts [2] . x == 1", "element"), ("z . load () ? . none == 1", "field none"), ("z . load () ? . f == z . load () ? . f", "f64"), ("z . load () ? . w [0] == 1", None),
                          ("z . load () ? . parts [z . n] . x == 1", "element"), ("z . n == 1", "field n"), ("z . load () . n == 1", ""), ("other . load () ? . n == 1", "")):
            g = raw(expr)
            g.validate_lean()
            self.assertEqual(len(g.holes), 0 if why is None else 1, expr)
            if why:
                self.assertIn(why, g.holes[0]["why"], expr)
        # too short: an error since 1.2, a panic before, and `exit` then writes the discriminator all the same
        self.assertIn("< 96 then SolanaM.fail (aerr AErr.accountDidNotDeserialize)\n  storeU64", of({"kind": "mut", "error": None}).types_lean())
        old = of(anchor_lock="1.1.2").types_lean()
        self.assertIn("< 96 then rustPanic\n  return", old)
        self.assertIn("< 8 then rustPanic\n  storeU64", old)
        # rustc puts the `bool` of a packed struct first: its size is known, not where the fields are
        g = of({"kind": "mut", "error": None}, types=[t("Z", "n: u64", "on: bool", repr="zero_copy(unsafe)")])
        self.assertIn("Not known: the order rustc gives to the fields of Z", g.types_lean())
        self.assertIn("< 17 then", g.types_lean())
        self.refused("the order rustc gives", g.memory_fields, "Z")
        self.refused("the order rustc gives", of(types=[t("Z", "n: u64", repr="transparent")]).memory_fields, "Z")
        self.refused("not a `#[account(zero_copy)]`", of(types=[{**z(), "zero_copy": False}, part]).validate_lean)
        self.refused("not a `#[account(zero_copy)]`", of(inner="Part").validate_lean)
        self.refused("not 8 bytes", of(types=[z(discriminator="& [1]"), part]).validate_lean)
        self.refused("of a zero-copy type", of(kind="Account").validate_lean)
        self.refused("0.14", of(anchor="0.14.0").validate_lean)
        self.refused("realloc", of({"kind": "realloc", "space": "80", "payer": "z", "zero": False}).validate_lean)

    def test_tokens(self):
        """What gen/cases/token_constraints does not show: the other versions, and what is refused."""
        v = lambda anchor, crate=None: token_2022_of({"anchor": anchor, "token_2022": crate})
        self.assertEqual([v(x) for x in ("0.27.0", "0.28.0", "0.29.0", "0.30.1", "0.31.1", "0.32.1", "1.0.0", "1.2.2")], [5, 6, 9, 300, 600, 800, 1201, 1201])
        self.assertEqual((v("0.29.0", "spl-token-2022 0.9.0"), v("1.2.2", "spl-token-2022-interface 3.1.2")), (9, 1301))
        for crate in ("spl-token-2022 0.4.3", "spl-token-2022 10.0.0", "spl-token-2022-interface 5.0.0", "spl-token-2022 6.0.0, spl-token-2022 8.0.1"):
            self.refused(crate, v, "1.2.2", crate)

        def lean(name, kind, *cs, anchor="1.2.2", tok=("Interface", "TokenInterface"), first=(), of="InterfaceAccount", **m):
            s = {"name": "S", "attr": "account", "init_space": True, "variants": None, "fields": [{"name": "k", "ty": "Pubkey"}, {"name": "n", "ty": "u16"}]}
            g = program([("p", "Signer", None), ("s", "Account", "S"), ("m", "InterfaceAccount", "Mint"), *first, ("token_program", *tok),
                         ("associated_token_program", "Program", "AssociatedToken"), ("system_program", "Program", "System"), (name, of, kind, *cs)], anchor, types=[s], **m)
            text = g.validate_lean()
            text = text if isinstance(text, str) else "\n".join(text)
            return re.search(rf"def conGo_{name} .*?\n\n", text, re.S).group(0)
        init = lambda kind, needed=False, **args: {"kind": "init", "if_needed": needed, "init_kind": kind, "payer": "p", "space": None if kind != "program" else "8", "args": args, "seeds": None}
        ata = {"kind": "associated_token", "wallet": "s . k", "mint": "m", "token_program": None}
        token = {"mint": "m", "authority": "p"}
        # an operand that can fail is evaluated after the test of the one before
        some = [("o?", "UncheckedAccount", None)]
        text = lean("t", "TokenAccount", {**ata, "mint": "o . as_ref () . unwrap ()", "token_program": "token_program"}, first=some)
        self.assertLess(text.index("chkAssociatedProgram"), text.index("chkTokenAuthority"))
        self.assertLess(text.index("chkTokenAuthority"), text.index("rustPanic"))
        self.assertLess(text.index("rustPanic"), text.index("chkAssociated a"))
        self.refused("account reference", lean, "t", "TokenAccount", init("token", mint="o . as_ref () . unwrap ()", authority="p"), first=some)
        self.refused("account reference", lean, "t", "TokenAccount", init("token", mint="s . k", authority="p"))  # no account to give the CPI
        self.refused("account reference", lean, "t", "TokenAccount", {"kind": "token_account", "mint": "s . n", "authority": None, "token_program": None})
        self.refused("mint::decimals", lean, "t", "Mint", {"kind": "mint", "args": {"decimals": "s . n"}})
        self.refused("mint::decimals", lean, "t", "Mint", init("mint", decimals="s . n", authority="p"))
        # the program by its name in the context, not the first one
        two = [("other", "Program", "Token2022")]
        self.assertRegex(lean("t", "TokenAccount", init("token", **token), first=two), r"anchorInitTokenAccountV1 a6 a0 a7 a2 a4 ")
        for anchor, fn, number in (("1.2.1", "anchorInitTokenAccount", 1201), ("0.29.0", "anchorInitTokenAccount", 9), ("0.27.0", "anchorInitTokenAccount", 5)):
            text = lean("t", "TokenAccount", init("token", True, **token), anchor=anchor, anchor_lock=anchor)
            self.assertRegex(text, rf"{fn} .* 0 {number}\)\n")
            self.assertEqual("chkTokenTokenProgram" in text, anchor != "0.27.0")  # 0.27 does not compare it
            text = lean("t", "Mint", init("mint", True, decimals="6", authority="s . k"), anchor=anchor, anchor_lock=anchor)
            self.assertIn("anchorInitAccount a", text)
            self.assertEqual("chkMintTokenProgram" in text, anchor != "0.27.0")
        # 0.27 and 0.28 derive the address with the classic program: the same only for `Program<Token>`
        for tok, ok in ((("Program", "Token"), True), (("Program", "Token2022"), False), (("Interface", "TokenInterface"), False)):
            go = lambda: lean("t", "TokenAccount", init("associated_token", True, **token), anchor="0.28.0", tok=tok, of="Account")
            self.assertIn("ataCreate", go()) if ok else self.refused("0.27–0.28", go)
        # another owner: of an account without a type only
        self.assertIn("space (← loadU64 ctx ", lean("t", None, init("program", owner="s . k"), of="UncheckedAccount"))
        self.refused("with an owner", lean, "t", "S", init("program", owner="s . k"), of="Account")
        self.refused("init with owner", lean, "t", None, init("program", owner="s . n"), of="UncheckedAccount")
        self.refused("init of Signer", lean, "t", None, init("program"), of="Signer")
        self.refused("seeds::program", lean, "t", "Mint", {**init("mint", decimals="6", authority="p"), "seeds": {"list": ['b"x"'], "expr": None, "bump": None, "program": "p . key ()"}})

    def test_account_reads(self):
        """What gen/cases/account_reads does not show: what is refused, and where a name is the crate's own."""
        t = {"name": "S", "attr": "account", "init_space": True, "variants": None, "fields": [{"name": "k", "ty": "Option < Pubkey >"}, {"name": "w", "ty": "Option < u128 >"}, {"name": "n", "ty": "Option < u16 >"}, {"name": "on", "ty": "bool"}]}

        def why(expr, types=(), fns=None, **m):
            g = program([("a", "Account", "S", {"kind": "raw", "expr": expr, "error": None}), ("b", "UncheckedAccount", None), ("m", "Account", "Mint"), ("o?", "UncheckedAccount", None),
                         ("r", "Sysvar", "Rent"), ("c", "Sysvar", "Clock")], types=[t, *types], fns=fns or {}, **m)
            g.validate_lean()
            return g.holes[0]["why"] if g.holes else None
        clock = {"name": "Clock", "attr": None, "init_space": False, "variants": None, "fields": [{"name": "slot", "ty": "u64"}]}
        for expr in ("Clock :: get () ? . slot > 1", "anchor_lang :: solana_program :: clock :: Clock :: get () ? . slot > 1", "a . get_lamports () > 1", "a . to_account_info () . lamports () > 1",
                     "a . on", "! a . on", "a . on == b . is_signer", "c . slot > 1", "o . as_ref () . unwrap () . lamports () > 1", "Rent :: get () ? . minimum_balance (b . data_len ()) > 1"):
            self.assertIsNone(why(expr), expr)
        for expr, reason in (("a . lamports () > 1", "method lamports"), ("a . owner == b . key ()", "field owner"), ("a . is_signer", "field is_signer"), ("o . lamports () > 1", "method lamports"),
                             ("their :: Clock :: get () ? . slot > 1", ""), ("a . w . unwrap_or (1) > 1", "unwrap_or"), ("a . n . unwrap_or (b . lamports ()) > 1", "u16 and u64"),
                             ("a . k . unwrap_or (1) == b . key ()", "unwrap_or"), ("Rent :: get () ? . minimum_balance (b . lamports () as usize) > 1", "any number"),
                             ("r . burn_percent > 1", "burn_percent"), ("a . n . unwrap_or_default ()", "of kind u64"), ("b . rent_epoch > 1", "rent_epoch")):
            self.assertIn(reason, why(expr) or "translated", expr)
        self.assertIsNotNone(why("Clock :: get () ? . slot > 1", types=[clock]))
        self.assertIsNotNone(why("Clock :: get () ? . slot > 1", fns={"Clock::get": {"params": [], "body": "1"}}))
        of = lambda inner, **k: program([("x", "Sysvar", inner)], **k).validate_lean()
        self.assertIn("chkSysvar a0 0x", of("LastRestartSlot"))
        for inner, anchor in (("StakeHistory", "1.2.2"), ("EpochRewards", "1.2.2"), ("Clock", "0.14.0"), ("SlotHashes", "0.14.0")):
            self.refused(f"Sysvar<{inner}>", of, inner, anchor=anchor)

    def test_bytes(self):
        of = lambda expr: lower(expr, fields="a: [u8 ; 3], b: [u8 ; 3], v: Vec < u8 >, w: [u16 ; 2]", pre=[])
        self.assertIn("bytesEq (← loadU64 ctx (8 + 0)) lit0 3", of("s . a == [1, 2u8, 3]"))
        self.assertIn("(!(← bytesEq", of("s . a != s . b"))
        self.assertIn("sliceEq", of("s . v == s . a"))
        for expr in ("s . w == [1, 2]", "s . a == [1, 2, 256]", "s . a == [1, 2, 3u16]", "s . a < s . b"):
            with self.assertRaises(Unsupported, msg=expr):
                of(expr)

    def test_tuples(self):
        t = {"name": "S", "attr": "account", "init_space": True, "variants": None}
        of = lambda ty, types=(), **f: program([], types=[{**t, "fields": [{"name": "x", "ty": ty, **f}]}, *types])
        for ty, cells, fixed, space in (("(u64 , bool)", 2, 9, 9), ("((u16 , bool) , [(u8 , u8) ; 2])", 3, 7, 7), ("Option < (Pubkey ,) >", 2, None, 33), ("(u8)", 1, 1, 1), ("(u128 , Option < u128 >)", 5, None, 33)):
            g = of(ty)
            x = parse_ty(g.T.named("S")["fields"][0]["ty"])
            self.assertEqual((g.T.cells(x), g.T.fixed(x), g.T.init_space(("named", "S"))), (cells, fixed, space), ty)
            g.types_lean()
        g = of("(u8 , Vec < (Option < u8 > , u16) >)", max_len=[3])
        self.assertEqual([(d["name"], [f["ty"] for f in d["fields"]]) for d in g.T.defs.values() if d["name"].startswith("Tuple")],
                         [("Tuple_Option_u8_u16", ["Option < u8 >", "u16"]), ("Tuple_u8_Vec_Tuple_Option_u8_u16", ["u8", "Vec < Tuple_Option_u8_u16 >"])])
        self.refused("max_len", g.T.init_space, ("named", "S"))
        self.assertEqual(of("Vec < (u8 , u16) >", max_len=[3]).T.init_space(("named", "S")), 13)
        # the name of a type of the program, two tuples of the same words
        mine = {**t, "name": "Tuple_u8_u8", "fields": []}
        self.assertEqual([d for d in of("(u8 , u8)", [mine]).T.defs if d.startswith("Tuple")], ["Tuple_u8_u8", "Tuple_u8_u8_"])
        self.assertEqual(len([d for d in of("((u8 , [u8 ; 2]) , (u8 , u8 , u8))").T.defs if d.startswith("Tuple_u8")]), 2)
        self.refused("type", lambda: of("Option < () >").types_lean())
        n = {"N": {"ty": "usize", "expr": "4"}}
        self.refused("array length", program, [], types=[{**t, "fields": [{"name": "x", "ty": "([u16 ; N + 1] , u8)"}]}], consts=n)

    def test_functions(self):
        fn = lambda body, *params, ret="bool": {"params": [n for n, _ in params], "types": [t for _, t in params], "ret": ret, "body": body}
        n = ("n", "u64")

        def of(f, call="f (s . n)", pre=None, **more):
            return lower(call, fields="n: u64, k: u8, o: Option < u64 >, t: Pubkey", pre=pre, fns={"f": f, **more})
        self.assertEqual(of(fn("n > 3", n)), "((← loadU64 ctx (8 + 0)) > 3)")
        for body, why in (("if n > 3 { true }", "expression"), ("n > { if n > 3 { return true ; } 5 }", "a `return` inside an expression"),
                          ("{ let x = if n > 3 { return true } else { return false } ; x }", "a `return` inside an expression"), ("{ let mut x = n ; x > 1 }", "expression"),
                          ("{ require ! (n > 3 , E :: X) ; true }", "in a function called without `?`"), ("Ok (n > 3)", "Ok without `?`"), ("g (n) ?", "in a function called without `?`"),
                          ("f (n)", "too deep"), ("s . n > n", "a function that reads s"), ("n . pow (2) > 3", "method pow"), ("n + 1 > 3", "the model does not say")):
            self.refused(why, of, fn(body, n), g=fn("Ok (true)", n))
        self.refused("`?` on some", of, fn("Some (n)", n), "f (s . n) ? == 3")
        self.refused("a call with 2 arguments", of, fn("n > 3", n), "f (s . n , 2)")
        self.refused("a function of ((a , b))", of, fn("a > b", ("(a , b)", "(u64 , u64)")), "f ((s . n , 2))")
        # what an argument reads is not what a name of the function is
        t, new = ("path", ["t"]), ("path", ["t'"])
        for body, out in (("{ let t = b ; a == t }", ("let", "t'", "", ("path", ["b"]), ("bin", "==", t, new))), ("| t | a == t", ("closure", ["t'"], ("bin", "==", t, new))),
                          ("match b { t if t == a => t , _ => a }", ("match", ("path", ["b"]), [(("bind", "t'"), ("bin", "==", new, t), new), (("wild",), None, t)])),
                          ("{ let a = a ; a }", ("let", "a", "", t, ("path", ["a"])))):
            self.assertEqual(replaced(Parser(body).parse(True), {"a": t}), out)
        # a literal takes the type of the parameter, or of what the function returns
        pre = []
        lower("f (200)", pre=pre, fns={"f": fn("n + 100 > 5", ("n", "u8"))}, overflow_checks=True)
        self.assertIn("addChkMax (200) (100) 255", "".join(pre))
        self.refused("operands of types u16 and u8", of, fn("300", ret="u16"), "f () == s . k")
        self.refused("literals beyond u8", lower, "300 == s . k")

    def test_matches(self):
        unit = {"name": "Mode", "attr": None, "init_space": False, "fields": [], "variants": [["A", []], ["B", []]]}
        data = {**unit, "name": "Rule", "variants": [["Free", []], ["Min", [{"name": "0", "ty": "u64"}]], ["Named", [{"name": "x", "ty": "String"}, {"name": "y", "ty": "u8"}]]]}
        of = lambda e, *types, **k: lower(e, fields="m: Mode, r: Rule, q: Rule, n: u64, o: Option < u64 >", types=types or [unit, data], **k)
        self.assertEqual(of("s.m == Mode::B"), "((← loadU64 ctx (8 + 0 + 0)) == 1)")
        self.assertEqual(of("matches!(s.m, Mode::B)"), "((← loadU64 ctx (8 + 0 + 0)) == 1)")
        self.assertIn("== 2)", of("s.r == Rule::Free || s.n == 2"))
        for e, why in (("s.r == s.q", "of two Rule"), ("s.r == Rule::Min(3)", "call Rule::Min"), ("Rule::Min == s.r", "without its values"), ("s.r as u8 == 1", "Rule as a number"),
                       ("match s.r { Rule::Named { y, .. } => y == 1, _ => false }", "after one of no fixed size"), ("match s.r { Rule::Other => true, _ => false }", "pattern Rule::Other"),
                       ("match s.m { A => true, _ => false }", "pattern A on enum"), ("match s.n { 1..=5 => true, _ => false }", "expression"), ("match s.o { Some(1) | None => true, x => x.is_some() }", None),
                       ("match s.o { Some(x) | None => x == 1, _ => false }", "names in a pattern"), ("if s.n { true } else { false }", "`if` on u64"),
                       ("if s.n > 1 { s.n } else { s.o } == s.n", "between u64 and opt"), ("if s.n > 1 { panic!(\"no\") } else { panic!(\"{}\", (1)) }", "only fails")):
            self.refused(why, of, e) if why else of(e)
        self.refused("of two Mode", of, "s.m == Mode::B", {**unit, "own_eq": True}, data)
        numbered = {**unit, "discriminants": ["5", None]}
        self.assertEqual(of("Mode::B as u8 == 6", numbered, data), "(6 == 6)")
        self.refused("with discriminants of its own", of, "s.m as u8 == 6", numbered, data)

    def test_number_methods(self):
        for e, why in (("s.d.saturating_sub(1) == 1", "saturating_sub on i64"), ("s.big.min(1) == 1", "min on wide"), ("s.n.min(s.k) == 1", "types u64 and u8"),
                       ("s.n.checked_pow(2) == Some(1)", "method checked_pow"), ("s.n << s.k == 1", "not constant"), ("s.k << 8 == 1", "too large"), ("s.d >> 1 == 1", "`>>` of i64"),
                       ("s.d & 1 == 1", "`&` on i64"), ("s.n & s.k == 1", "types u64 and u8"), ("u8::from(s.n) == 1", "u8::from(u64)"), ("i64::try_from(s.d).unwrap() == 1", "try_from(i64)"),
                       ("s.n.checked_add(1)? == 1", "`?` on opt"), ("s.v[s.k] == 1", "an element by a u8"), ("s.big[0] == 1", "an element of wide"), ("(1 << 31) as u64 == s.n", "on a literal")):
            self.refused(why, lower, e)
        self.assertIn(f"&&& {1 << 40}", lower("s.n & (1 << 40) != 0"))

    def test_loops(self):
        one = {"name": "In", "attr": None, "init_space": False, "variants": None, "fields": [{"name": "n", "ty": "u8"}, {"name": "k", "ty": "Pubkey"}, {"name": "s", "ty": "String"}]}
        rule = {**one, "name": "Rule", "fields": [], "variants": [["Free", []], ["Min", [{"name": "0", "ty": "u64"}]]]}
        of = lambda e: lower(e, types=[one, rule], fields="v: Vec < u64 >, d: Vec < i64 >, b: Vec < u8 >, t: String, w: Vec < u128 >, i: Vec < In >, r: Vec < Rule >, a: [u16 ; 3], n: u64, one: In, k: Pubkey, o: Vec < Option < u8 > >")
        for e, why in (("s.t.contains(\"a\")", "method contains"), ("s.d.iter().sum::<i64>() == 1", "not unsigned"), ("s.w.iter().sum::<u128>() == 1", "not unsigned"),
                       ("s.v.iter().filter(|x| **x > 1).map(|x| *x + 1).sum::<u64>() == 1", "map after filter"), ("s.r.contains(&Rule::Free)", "the size of a value"), ("s.a.contains(&s.n)", "types u16 and u64"),
                       ("s.a.iter().any(|x| *x == 70000)", "beyond u16"), ("s.v.contains(&s.d[0])", "types u64 and i64"), ("s.v.get(s.n) == Some(&3)", "get by a u64"),
                       ("s.o.get(1) == Some(&None)", "get of elements"), ("s.i[0].k == s.k", "no fixed size"), ("s.v == s.v", "on vec and vec"),
                       ("s.v.iter().any(|x| { require!(*x == 1, Oops::Unknown); true })", "without `?`"), ("s.v.iter().any(|x| s.v.first()? == x)", "without `?`"),
                       *((f"s.v.iter().{m}.any(|x| *x == 1)", "method any") for m in ("rev()", "skip(1)", "take(1)")), ("s.v.iter().position(|x| *x == 1) == Some(1)", "method position")):
            self.refused(why, of, e)
        for e in ("s.w.contains(&1)", "s.i.iter().any(|x| x.s == s.t)", "s.i.contains(&s.one)", "s.i.iter().any(|x| *x == s.one)", "s.o.iter().any(|x| x.is_none())", "s.d.contains(&-1)", "s.b.iter().any(|&x| x == 1)"):
            self.assertRegex(of(e), r"^ok\d+$")

    def test_methods_of_a_type(self):
        t = lambda name, *fields, **more: {"name": name, "attr": None, "init_space": False, "variants": None, "fields": [{"name": n, "ty": x} for n, x in fields], **more}
        types = [t("Hash", ("0", "[u8 ; 32]")), t("Kind", variants=[["A", []], ["B", []]])]
        fn = lambda body, ret="u64": {"params": [], "types": [], "ret": ret, "body": body}
        fns = {"Hash::deref": fn("& self . 0", "& [u8 ; 32]"), "Hash::n": fn("self . 0 . len () as u64"), "Pubkey::same": fn("* self", "Pubkey"), "Kind::name": fn('match self { Kind :: A => b"a" , Kind :: B => b"bc" }', "& [u8]")}
        of = lambda e, more={}, **k: lower(e, types=types, fields="h: Hash, m: Kind, k: Pubkey, n: u64", fns={**fns, **more}, **k)
        h, k = "(← loadU64 ctx (8 + 0 + 0 + 0))", "(← loadU64 ctx (8 + 16))"
        self.assertEqual(of("s.h.as_ref() == s.k.as_ref()"), f"(← bytesEq {h} {k} 32)")
        self.assertEqual(of("s.h.n() == s.n"), "(32 == (← loadU64 ctx (8 + 24)))")
        self.assertEqual(of("s.k.same().same() == s.k"), f"(← pubkeyEq {k} {k})")
        self.assertIn("loadU64", of("Kind::B.name().len() == 2"))
        # `as_ref` of its own is another; a method that a `derive` gives is the type's, not that of what it holds
        self.assertNotIn(h, of("s.h.as_ref() == s.k.as_ref()", {"Hash::as_ref": fn("Pubkey :: default () . as_ref ()")}))
        for e, why, more in (("s.h.clone() == s.k.as_ref()", "on struct and key", {}), ("*s.h == s.k.to_bytes()", "gives another value", {}), ("(*s.h).0 == s.k.to_bytes()", "gives another value", {}),
                             ("s.h[..] == s.k.to_bytes()", "an `Index` of its own", {"Hash::index": fn("& self . 0")}), ("s.h.other() == 1", "method other", {})):
            self.refused(why, of, e, more)
        self.refused("n: twice", of, "s.h.n() == 1", ambiguous={"Hash::n": "twice"})
        self.refused("deref: no", lambda: lower("s.h.as_ref() == s.k.as_ref()", types=types, fields="h: Hash, k: Pubkey", ambiguous={"Hash::deref": "no"}))

    def test_named_values(self):
        t = lambda name, *fields, **more: {"name": name, "attr": None, "init_space": False, "variants": None, "fields": [{"name": n, "ty": x} for n, x in fields], **more}
        mode, stage = t("Mode", variants=[["Slow", []], ["Fast", []]]), t("Stage", variants=[["New", []], ["Done", []]], ordered=True)
        const = lambda expr, ty="usize": {"ty": ty, "expr": expr}
        of = lambda e, types=(stage, t("Hash", ("0", "[u8 ; 32]"), ("n", "u16"))), **k: lower(e, types=types, fields="n: u64, s: Stage, h: Hash, o: Hash, v: Vec < u16 >", enums={"Mode": mode}, **k)
        # a constant of Solana's crates, unless the program has one of this name; its path says whose it is
        own = {"consts": {"HASH_BYTES": const("5")}, "modules": ["hash"]}
        self.assertEqual(of("s.n as usize == HASH_BYTES"), "((← loadU64 ctx (8 + 0)) == 32)")
        self.assertIn("== 5)", of("s.n as usize == HASH_BYTES", **own))
        self.assertIn("== 5)", of("s.n as usize == crate::hash::HASH_BYTES", **own))
        self.assertIn("== 32)", of("s.n as usize == solana_program::hash::HASH_BYTES", **own))
        self.refused("name another_crate::a::HASH_BYTES", of, "s.n as usize == another_crate::a::HASH_BYTES")
        self.assertIn("== 1)", of("s.n == Mode::Fast as u64"))
        self.refused("Mode: twice", of, "s.n == Mode::Fast as u64", ambiguous={"Mode": "twice"})
        for constraints in ([], [{"kind": "zeroed"}]):
            self.refused("Account<S>: its own", lambda: program([("a", "Account", "S", *constraints)], ambiguous={"S": "its own"}).validate_lean())
        self.assertEqual(of("s.s >= Stage::Done"), "((← loadU64 ctx (8 + 8 + 0)) >= 1)")
        for more in ({"ordered": False}, {"discriminants": ["7", "3"]}):
            self.refused("`<` of two Stage", of, "s.s < Stage::Done", [{**stage, **more}, t("Hash")])
        self.assertEqual(of("s.h != s.o").count("loadU64"), 4)
        self.refused("derives no `PartialEq`", of, "s.h == s.o", [stage, t("Hash", ("0", "u8"), own_eq=True)])
        # `size_of_val` of a slice, not of the vector itself
        fn = lambda ty: {"fns": {"size": {"params": ["x"], "types": [ty], "ret": "usize", "body": "std :: mem :: size_of_val (x)"}}}
        self.assertIn(" * 2) == 4)", of("size(&s.v) == 4", **fn("& [u16]")))
        self.assertEqual(of("size(&[]) == 4", **fn("& [[u8 ; 20]]")), "((0 * 20) == 4)")
        self.refused("size_of_val", of, "size(&s.v) == 4", **fn("& Vec < u16 >"))
        # one of several functions, by its module
        two = {f"{m}::fits": {"params": [], "types": [], "ret": "bool", "body": b} for m, b in (("a", "true"), ("b", "false"))}
        self.assertEqual(of("crate::b::fits()", fns=two, modules=["a", "b"], ambiguous={"fits": "twice"}), "false")
        self.refused("fits: twice", of, "fits()", fns=two, modules=["a", "b"], ambiguous={"fits": "twice"})

    def test_hashes(self):
        # by the whole path, which `gen/src/link.rs` writes
        for path, syscall in (("solana_program::hash::hash", "sha256"), ("anchor_lang::solana_program::keccak::hash", "keccak256"),
                              ("solana_sha256_hasher::hash", "sha256"), ("solana_keccak_hasher::hash", "keccak256")):
            pre = []
            lower(f"{path}(&s.v).to_bytes() == {path}(&[]).to_bytes()[..]", pre=pre)
            self.assertEqual(sum(f"let _ ← {syscall} " in x for x in pre), 2, path)
        for path in ("hash", "keccak::hash", "another_crate::x::hash::hash", "solana_program::blake3::hash", "solana_hash_512::hash"):
            self.refused("call " + path, lower, f"{path}(&s.v).to_bytes() == {path}(&s.v).to_bytes()")
        self.refused("hashv of something else than a list", lower, "solana_sha256_hasher::hashv(s.v).to_bytes() == solana_sha256_hasher::hash(&s.v).to_bytes()")
        self.assertIn("== 3", lower("hash(&s.v)", fns={"hash": {"params": ["x"], "types": ["& [u8]"], "ret": "bool", "body": "x.len() == 3"}}))

    def test_own_space(self):
        t = lambda name, ty, own, **more: {"name": name, "attr": "account", "init_space": not own, "variants": None, "fields": [{"name": "x", "ty": ty, **more}]}
        size = lambda consts: program([], types=[t("S", "Vec < Text >", False, max_len=[3]), t("Text", "Vec < u8 >", True)], consts=consts).T.init_space(("named", "S"))
        self.assertEqual(size({"Text::INIT_SPACE": {"ty": "usize", "expr": "4 + 3"}}), 25)
        self.refused("INIT_SPACE", size, {})

    def test_nested_accounts(self):
        raw = lambda e: {"kind": "raw", "expr": e, "error": None}
        f = lambda name, kind, inner=None, *cs, **more: {"name": name, "kind": kind, "inner": inner, "boxed": False, "optional": False, "constraints": list(cs), **more}
        s = {"name": "S", "attr": "account", "init_space": True, "fields": [{"name": "n", "ty": "u64"}], "variants": None}

        def of(outer, inner=(f("s", "Account", "S"),), args=((), (), ()), anchor="1.2.2", type="Pay", **more):
            of_ix, of_outer, of_inner = ([dict(zip(("name", "ty"), x.split(": "))) for x in y] for y in args)
            return program([], anchor, types=[s], instructions=[{"name": "go", "args": of_ix, "accounts": "Go"}], accounts={
                "Go": {"ix_args": of_outer, "fields": [f("pay", "Composite", type), *outer]}, "Pay": {"ix_args": of_inner, "fields": list(inner)}}, **more).validate_lean()
        # the accounts of the struct, then its constraints, then what follows it
        lean = of([f("last", "Signer")], [f("s", "Account", "S", raw("s.n > 1")), f("t", "UncheckedAccount")])
        at = [lean.index(x) for x in ("storeU64 ctx 0 a0", "storeU64 ctx 8 a1", "onAccount Acct.s (conGo_pay_s ctx progId)", "chkSigner a2")]
        self.assertEqual(at, sorted(at))
        self.assertIn("-- check Go.pay_s.raw", lean)
        self.assertIn("SolanaM.require ((← loadU64 ctx (16 + 0)) == 2)", of([f("last", "Signer", None, raw("pay.s.n == 2"))]))
        # its arguments are those that follow the arguments of the struct around it
        some = ["a: u64", "b: u8", "c: u16"]
        test = (f("s", "Account", "S", raw("s.n == x as u64")),)
        for outer, inner, cell in (([], ["x: u64"], 16), (["n: u64"], ["x: u8"], 24), (["n: u64", "m: u8"], ["x: u16"], 32)):
            self.assertIn(f"== (← loadU64 ctx {cell})", of([], test, (some, outer, inner)))
        for outer in (["n: u64"], some):
            self.refused("after", of, [], test, (some, outer, ["x: u64"]))
        self.refused("whose own are not the arguments of `go`", of, [], test, (some, ["n: u32"], ["x: u64"]))
        lean = of([f("last", "Signer")], test, (some, [], ["x: u32"]))  # decoded where the struct starts
        self.assertEqual((lean.count("rdInit"), lean.index("rdU32 r err") < lean.index("nextAcc w")), (2, True))
        # what is not one of its accounts, or is hidden
        hidden = of([f("x", "Signer", None, raw("s.n == 2")), f("y", "Signer", None, raw("Some(1u64).map_or(true, |pay| pay.s == 1)"))])
        self.assertEqual(hidden.count("(← holeGo"), 2)
        self.refused("two accounts of `Go` would be `pay_s`", of, [f("pay_s", "Signer")])
        self.refused("accounts struct Other", of, [], type="Other")
        self.refused("type another_crate::Pay of another crate", of, [], type="another_crate::Pay", modules=["pay"])
        self.assertIn("conGo", of([], test, (some, [], ["x: u64"]), type="crate::pay::Pay"))
        self.refused("(0.14)", of, [], anchor="0.14.0")
        self.refused("signer of the struct of accounts `more`", of, [f("more", "Composite", "Pay", {"kind": "signer", "error": None})])
        # an error of `exit` names the struct, and that of an account given twice the key of one in the struct
        mut, two = {"kind": "mut", "error": None}, lambda *own, **k: of([f(x, "Account", "S", mut) for x in own], [f("s", "Account", "S", mut), f("t", "Account", "S", mut)], **k)
        self.assertRegex(two(), r"onAccount Acct\.pay \(S\.exit ")
        self.assertNotRegex(two(), r"onAccount Acct\.s \(S\.exit ")
        self.assertIn("onDuplicate (fun _ => Acct.t) (chkNoDupMutArr dups 2)", two())  # in the struct's own `try_accounts`
        self.assertIn("onDuplicateIn dups (fun _ => byKey) (chkNoDupMutArr dups 2)", two())
        self.assertIn("onDuplicateIn dups (fun j => if j == 1 then Acct.y else byKey) (chkNoDupMutArr dups 4)", two("x", "y"))
        self.assertNotIn("onDuplicate", two("x", anchor="0.32.1"))

    def test_many_instructions(self):
        # past what Lean goes down by itself in one chain of `if`
        many = lambda n: with_features("1.2.2", instructions=[{"name": f"go{i}", "args": [], "accounts": "Go"} for i in range(n)]).entry_lean(False)
        self.assertEqual(["set_option maxRecDepth 8192 in" in many(n) for n in (10, 100)], [False, True])

    def test_stack_first(self):
        # what is taken on the stack after four joins is taken at the top, each under a name of its own
        body = ["  let a1 ← loadU64 ctx 8", *("  SolanaM.require (a || b) e" for _ in range(4)), "  let sc0 ← if c then do", "      let kc1 ← stackAlloc 32", "      storeU64 kc1 0 1", "      pure (← pubkeyEq kc1 a1)",
                "    else do", "      let kc1 ← stackAlloc 16", "      storeU64 kc1 0 2", "      let kc1 := kc1 + 8", "      pure (← pubkeyEq kc1 a1)", "  f kc1"]
        self.assertEqual(hoisted(body[3:]), body[3:])
        self.assertEqual(hoisted(body), ["  let mem0 ← stackAlloc 32", "  let mem1 ← stackAlloc 16", *body[:6], "      storeU64 mem0 0 1", "      pure (← pubkeyEq mem0 a1)",
                                                 "    else do", "      storeU64 mem1 0 2", "      let kc1 := mem1 + 8", "      pure (← pubkeyEq kc1 a1)", "  f kc1"])

    def test_detach(self):
        t = lambda name, attr=None, **fields: {"name": name, "attr": attr, "init_space": False, "variants": None, "fields": [{"name": n, "ty": x} for n, x in fields.items()]}
        kind = {**t("Kind"), "variants": [["A", []], ["B", [{"name": "0", "ty": "Pubkey"}]]]}
        lean = program([], types=[t("S", "account", a="u64", b="In", c="Option < Option < In > >", d="Kind", e="Option < u8 >"), t("In", n="u8", k="Pubkey", v="Vec < u16 >"), kind]).types_lean()
        self.assertEqual(re.search(r"def S\.detach .*?do\n(.*?)\n\n", lean, re.S).group(1).split("\n"), [
            "  detachCell (rec + 16) 32", "  detachCell (rec + 24) (← loadU64 rec 40)",
            "  if (← loadU64 rec 48) == 1 then", "    if (← loadU64 rec 56) == 1 then", "      detachCell (rec + 72) 32", "      detachCell (rec + 80) (← loadU64 rec 96)",
            "  detachCell (rec + 112) (← loadU64 rec 120)"])
        self.assertIn("if n > heapUser - dst then rustPanic", lean)

    def test_every_test_runs(self):
        with open(__file__) as f:
            names = re.findall(r"^    def (test_\w+)", f.read(), re.M)
        self.assertEqual(len(names), len(set(names)), "a test has the name of another, which it hides")


if __name__ == "__main__":
    unittest.main()
