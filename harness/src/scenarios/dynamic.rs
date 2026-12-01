//! Programs with dynamic Borsh data (the phase-0 gate):
//! favorites (`String` + `Vec<String>` in a PDA and in the arguments) and
//! realloc (`String` with an account whose size follows it).

use {
    crate::{anchor::*, spl::*, Pair},
    solana_address::{address, Address},
    solana_instruction::Instruction,
    solana_keypair::Keypair,
    solana_signer::Signer,
};

pub const FAVORITES_ID: Address = address!("ww9C83noARSQVBnqmCUmaVdbJjmiwcV9j2LkXYMoUCV");
pub const REALLOC_ID: Address = address!("Fod47xKXjdHVQDzkFPBvfdWLm8gEAV4iMSXkfUzCHiSD");

fn kp(n: u8) -> Keypair {
    Keypair::new_from_array([n; 32])
}

fn enc_str(s: &[u8]) -> Vec<u8> {
    let mut v = (s.len() as u32).to_le_bytes().to_vec();
    v.extend_from_slice(s);
    v
}

fn enc_vec(items: &[&[u8]]) -> Vec<u8> {
    let mut v = (items.len() as u32).to_le_bytes().to_vec();
    for i in items {
        v.extend(enc_str(i));
    }
    v
}

fn fav_pda(user: &Address) -> Address {
    Address::find_program_address(&[b"favorites", user.as_ref()], &FAVORITES_ID).0
}

fn set_fav_raw(user: &Address, args: Vec<u8>) -> Instruction {
    ix(FAVORITES_ID, "set_favorites", &args, vec![ws(*user), w(fav_pda(user)), r(SYSTEM_ID)])
}

fn set_fav(user: &Address, number: u64, color: &[u8], hobbies: &[&[u8]]) -> Instruction {
    let mut a = number.to_le_bytes().to_vec();
    a.extend(enc_str(color));
    a.extend(enc_vec(hobbies));
    set_fav_raw(user, a)
}

pub fn run_favorites(p: &mut Pair) {
    let user = kp(1);
    let guy = kp(2);
    let (u, g) = (user.pubkey(), guy.pubkey());
    for k in [&user, &guy] {
        p.airdrop(&k.pubkey(), 10_000_000_000);
    }
    p.watch(fav_pda(&u));
    p.watch(fav_pda(&g));
    let s50 = [b'x'; 50];
    let s51 = [b'y'; 51];

    // original tests
    p.step("set: purple, 3 hobbies (create)", &[set_fav(&u, 7, b"purple", &[b"skiing", b"skydiving", b"biking"])], &user, &[]);
    p.step("set: 4 hobbies (update)", &[set_fav(&u, 7, b"purple", &[b"skiing", b"skydiving", b"biking", b"swimming"])], &user, &[]);
    let mut other = set_fav(&g, 1, b"red", &[b"coding"]);
    other.accounts[1] = w(fav_pda(&u));
    p.step("someone else's PDA (seeds)", &[other], &guy, &[]);

    // sizes: max_len is only used for space, never enforced
    p.step("shrink: red, no hobbies (stale bytes stay)", &[set_fav(&u, 1, b"red", &[])], &user, &[]);
    p.step("exactly the space: 50-byte color, 5 × 50-byte hobbies", &[set_fav(&u, u64::MAX, &s50, &[&s50, &s50, &s50, &s50, &s50])], &user, &[]);
    p.step("one byte over the space (AccountDidNotSerialize)", &[set_fav(&u, 2, &s51, &[&s50, &s50, &s50, &s50, &s50])], &user, &[]);
    p.step("200-byte color, no hobbies (over max_len, fits)", &[set_fav(&u, 3, &[b'c'; 200], &[])], &user, &[]);
    p.step("7 short hobbies (over max_len(5), fits)", &[set_fav(&u, 4, b"x", &[b"a", b"b", b"c", b"d", b"e", b"f", b"g"])], &user, &[]);
    let empties: Vec<&[u8]> = vec![b"" as &[u8]; 250];
    p.step("250 empty hobbies (too big to store)", &[set_fav(&u, 5, b"", &empties)], &user, &[]);
    p.step("1000-byte color (log 1 KB, too big to store)", &[set_fav(&u, 6, &[b'z'; 1000], &[])], &user, &[]);

    // UTF-8 (core::str::from_utf8)
    for (label, bytes) in [
        ("color: 0xff", &[0x61u8, 0xff][..]),
        ("color: overlong 0xc0 0x80", &[0xc0, 0x80][..]),
        ("color: overlong 3-byte e0 80 80", &[0xe0, 0x80, 0x80][..]),
        ("color: overlong 4-byte f0 80 80 80", &[0xf0, 0x80, 0x80, 0x80][..]),
        ("color: surrogate ed a0 80", &[0xed, 0xa0, 0x80][..]),
        ("color: truncated e2 82", &[0xe2, 0x82][..]),
        ("color: above U+10FFFF f4 90 80 80", &[0xf4, 0x90, 0x80, 0x80][..]),
        ("color: lone continuation 0x80", &[0x80][..]),
        ("color: valid é and 😀", "é😀".as_bytes()),
        ("color: valid U+10FFFF", &[0xf4, 0x8f, 0xbf, 0xbf][..]),
    ] {
        p.step(label, &[set_fav(&u, 8, bytes, &[b"ok"])], &user, &[]);
    }
    p.step("hobby with invalid UTF-8", &[set_fav(&u, 8, b"blue", &[b"ok", &[0xfe]])], &user, &[]);

    // Borsh framing
    let mut a = 9u64.to_le_bytes().to_vec();
    a.extend(enc_str(b"blue"));
    a.extend_from_slice(&u32::MAX.to_le_bytes());
    a.extend(enc_str(b"one"));
    p.step("hobbies count u32::MAX, one present", &[set_fav_raw(&u, a)], &user, &[]);
    let mut a = 9u64.to_le_bytes().to_vec();
    a.extend_from_slice(&100u32.to_le_bytes());
    a.extend_from_slice(b"short");
    p.step("color length beyond the data", &[set_fav_raw(&u, a)], &user, &[]);
    let mut a = 9u64.to_le_bytes().to_vec();
    a.extend(enc_str(b"blue"));
    a.extend(enc_vec(&[b"x"]));
    a.extend_from_slice(b"trailing");
    p.step("trailing bytes after the arguments", &[set_fav_raw(&u, a)], &user, &[]);
    p.step("only the number", &[set_fav_raw(&u, 9u64.to_le_bytes().to_vec())], &user, &[]);

    // formatting: Display of the color, Debug of the hobbies
    p.step("log escapes: quotes, backslash, \\n \\t \\r \\0, controls", &[set_fav(&u, 10, b"a\"b\\c\nd",
        &[b"q\"uote", b"back\\slash", b"nl\ntab\tcr\rnul\0", b"\x01\x1f\x7f", b"it's"])], &user, &[]);
    p.step("log: non-ASCII printable", &[set_fav(&u, 11, "rouge".as_bytes(), &["café".as_bytes(), "日本".as_bytes(), "😀".as_bytes()])], &user, &[]);
    p.step_ext("log: combining mark first (U+0301)", &[set_fav(&u, 12, b"x", &["\u{301}a".as_bytes()])], &user, &[],
        if p.strict_logs { Some("<str as Debug> escapes grapheme extenders (Unicode tables); the port copies non-ASCII bytes") } else { None });

    // accounts
    let mut unsigned = set_fav(&u, 1, b"x", &[]);
    unsigned.accounts[0] = w(u);
    p.step("user not signer", &[unsigned], &guy, &[]);
    let mut bad_sys = set_fav(&u, 1, b"x", &[]);
    bad_sys.accounts[2] = r(TOKEN_ID);
    p.step("system program replaced", &[bad_sys], &user, &[]);
    let mut short = set_fav(&u, 1, b"x", &[]);
    short.accounts.truncate(2);
    p.step("two accounts", &[short], &user, &[]);

    // pre-funded PDA (CreateAccountAllowPrefund)
    let mut d = 2u32.to_le_bytes().to_vec();
    d.extend_from_slice(&1_000_000u64.to_le_bytes());
    p.step("pre-fund guy's PDA", &[raw_ix(SYSTEM_ID, d, vec![ws(g), w(fav_pda(&g))])], &guy, &[]);
    p.step("guy: create on the pre-funded PDA", &[set_fav(&g, 1, b"green", &[b"go"])], &guy, &[]);

    // synthetic states on extra users
    let mk = |n: u8| kp(n);
    let disc = crate::anchor::disc("account", "Favorites").to_vec();
    let mut body = disc.clone();
    body.extend_from_slice(&5u64.to_le_bytes());
    body.extend(enc_str(b"teal"));
    body.extend(enc_vec(&[b"a"]));
    for (n, label) in [(10u8, "stored size 100"), (11, "stored color invalid UTF-8"), (12, "stored account under-funded"),
        (13, "stored foreign discriminator"), (14, "stored length past the end")] {
        let k = mk(n);
        p.airdrop(&k.pubkey(), 10_000_000_000);
        let pda = fav_pda(&k.pubkey());
        let mut data = body.clone();
        data.resize(if n == 10 { 100 } else { 344 }, 0);
        match n {
            11 => data[8 + 8 + 4] = 0xff,
            13 => data[0] ^= 1,
            14 => data[16..20].copy_from_slice(&400u32.to_le_bytes()),
            _ => {}
        }
        let mut acc = account(&p.a, FAVORITES_ID, data);
        if n == 12 {
            acc.lamports = 1_000_000;
        }
        p.set_account(pda, acc);
        p.step(&format!("synthetic: {label}"), &[set_fav(&k.pubkey(), 1, b"x", &[])], &k, &[]);
    }

    p.step("unknown discriminator", &[raw_ix(FAVORITES_ID, vec![1; 8], vec![])], &user, &[]);
}

fn rinit(payer: &Address, msg: &Address, input: &[u8]) -> Instruction {
    ix(REALLOC_ID, "initialize", &enc_str(input), vec![ws(*payer), ws(*msg), r(SYSTEM_ID)])
}

fn rupdate(payer: &Address, msg: &Address, input: &[u8]) -> Instruction {
    ix(REALLOC_ID, "update", &enc_str(input), vec![ws(*payer), w(*msg), r(SYSTEM_ID)])
}

pub fn run_realloc(p: &mut Pair) {
    let payer = kp(1);
    let m1 = kp(21);
    let poor = kp(3);
    let (pk, a1) = (payer.pubkey(), m1.pubkey());
    p.airdrop(&pk, 10_000_000_000);
    p.airdrop(&poor.pubkey(), 2_000_000);
    for n in 21..=30u8 {
        p.watch(kp(n).pubkey());
    }

    // original test
    p.step("initialize \"hello\"", &[rinit(&pk, &a1, b"hello")], &payer, &[&m1]);
    p.step("update \"hello world\" (grow)", &[rupdate(&pk, &a1, b"hello world")], &payer, &[]);
    p.step("update \"hi\" (shrink)", &[rupdate(&pk, &a1, b"hi")], &payer, &[]);
    // more sizes
    p.step("update \"ho\" (same size)", &[rupdate(&pk, &a1, b"ho")], &payer, &[]);
    p.step("update \"\" (empty)", &[rupdate(&pk, &a1, b"")], &payer, &[]);
    p.step("update 1000 bytes", &[rupdate(&pk, &a1, &[b'm'; 1000])], &payer, &[]);
    p.step("update 3 bytes after 1000", &[rupdate(&pk, &a1, b"abc")], &payer, &[]);
    p.step("update invalid UTF-8", &[rupdate(&pk, &a1, &[0xff, 0xfe])], &payer, &[]);
    p.step("update valid multi-byte", &[rupdate(&pk, &a1, "naïve 🚀".as_bytes())], &payer, &[]);
    let mut short = rupdate(&pk, &a1, b"abc");
    short.data.truncate(10);
    p.step("update, truncated argument", &[short], &payer, &[]);
    // accounts
    let m2 = kp(22);
    let mut not_signer = rinit(&pk, &m2.pubkey(), b"x");
    not_signer.accounts[1] = w(m2.pubkey());
    p.step("initialize, message account not signer", &[not_signer], &payer, &[]);
    p.step("initialize, payer is the message account", &[rinit(&m2.pubkey(), &m2.pubkey(), b"x")], &payer, &[&m2]);
    p.step("initialize m2 \"x\"", &[rinit(&pk, &m2.pubkey(), b"x")], &payer, &[&m2]);
    p.step("initialize m2 again", &[rinit(&pk, &m2.pubkey(), b"x")], &payer, &[&m2]);
    p.airdrop(&m2.pubkey(), 1_000_000_000);
    // m2 holds data so it cannot pay fees: `payer` pays, m2 signs as the instruction's payer.
    p.step("update, payer is the message account (grow)", &[rupdate(&m2.pubkey(), &m2.pubkey(), b"longer")], &payer, &[&m2]);
    p.step("update, payer is the message account (same size)", &[rupdate(&m2.pubkey(), &m2.pubkey(), b"y")], &payer, &[&m2]);
    p.step("update \"same\" (4 bytes, setup)", &[rupdate(&pk, &a1, b"same")], &payer, &[]);
    for (label, msg) in [("same size", &b"SAME"[..]), ("shrink", &b"s"[..])] {
        let mut ro = rupdate(&pk, &a1, msg);
        ro.accounts[1] = r(a1);
        p.step(&format!("update, message read-only ({label})"), &[ro], &payer, &[]);
    }
    let mut ro = rupdate(&pk, &a1, b"read only grow");
    ro.accounts[1] = r(a1);
    p.step("update, message read-only", &[ro], &payer, &[]);
    p.step("update by a payer without funds (grow 1000)", &[rupdate(&poor.pubkey(), &a1, &[b'p'; 1000])], &poor, &[]);
    let mut wrong = rupdate(&pk, &a1, b"x");
    wrong.accounts[1] = w(pk);
    p.step("update a System account", &[wrong], &payer, &[]);
    let fresh = kp(23).pubkey();
    p.step("update an account that does not exist", &[rupdate(&pk, &fresh, b"x")], &payer, &[]);
    // pre-funded message account
    let m4 = kp(24);
    let mut d = 2u32.to_le_bytes().to_vec();
    d.extend_from_slice(&5_000_000u64.to_le_bytes());
    p.step("pre-fund m4", &[raw_ix(SYSTEM_ID, d, vec![ws(pk), w(m4.pubkey())])], &payer, &[]);
    p.step("initialize pre-funded m4", &[rinit(&pk, &m4.pubkey(), b"prefunded")], &payer, &[&m4]);
    p.step("shrink m4 (refund to payer)", &[rupdate(&pk, &m4.pubkey(), b"p")], &payer, &[]);
    // synthetic states
    let disc = crate::anchor::disc("account", "Message").to_vec();
    for (n, label) in [(25u8, "stored length past the end"), (26, "stored invalid UTF-8")] {
        let k = kp(n).pubkey();
        let mut data = disc.clone();
        data.extend(enc_str(b"stored"));
        if n == 25 {
            data[8..12].copy_from_slice(&99u32.to_le_bytes());
        } else {
            data[12] = 0xff;
        }
        let acc = account(&p.a, REALLOC_ID, data);
        p.set_account(k, acc);
        p.step(&format!("synthetic: {label}"), &[rupdate(&pk, &k, b"new")], &payer, &[]);
    }
    let k = kp(27).pubkey();
    let mut data = disc.clone();
    data.extend(enc_str(b"underfunded message"));
    let mut acc = account(&p.a, REALLOC_ID, data);
    acc.lamports = 1;
    p.set_account(k, acc);
    p.step("synthetic: shrink an under-funded account (Rust panics)", &[rupdate(&pk, &k, b"u")], &payer, &[]);
}
