//! The IDL instructions Anchor 0.27–0.32 compiles into every program (`idl.rs` of anchor-lang): the
//! life of an IDL account and of a buffer, then one step per validation path and per limit of the
//! bodies. It needs nothing of the program: any of these versions, `--program <id>`.

use {
    crate::{anchor::*, spl::*, Pair},
    sha2::{Digest, Sha256},
    solana_address::Address,
    solana_instruction::{AccountMeta, Instruction},
    solana_keypair::Keypair,
    solana_signer::Signer,
};

const CREATE: u8 = 0;
const CREATE_BUFFER: u8 = 1;
const WRITE: u8 = 2;
const SET_BUFFER: u8 = 3;
const SET_AUTHORITY: u8 = 4;
const CLOSE: u8 = 5;
const RESIZE: u8 = 6;

/// `ERASED_AUTHORITY`, which no one can sign for on chain: here signatures are not verified.
const ERASED: Address = Address::new_from_array([0; 32]);

fn kp(n: u8) -> Keypair {
    Keypair::new_from_array([n; 32])
}

/// `IDL_IX_TAG`, the `IdlInstruction` variant, its fields.
fn idl(program: Address, variant: u8, args: &[u8], metas: Vec<AccountMeta>) -> Instruction {
    let mut data = 0x0a69e9a778bcf440u64.to_le_bytes().to_vec();
    data.push(variant);
    data.extend_from_slice(args);
    raw_ix(program, data, metas)
}

fn bytes(b: &[u8]) -> Vec<u8> {
    [&(b.len() as u32).to_le_bytes(), b].concat()
}

/// An `IdlAccount` with room for `room` bytes, whose `data_len` says `len`.
fn idl_data(authority: &Address, len: u32, room: usize) -> Vec<u8> {
    let mut d = disc("internal", "IdlAccount").to_vec();
    d.extend_from_slice(authority.as_ref());
    d.extend_from_slice(&len.to_le_bytes());
    d.extend((0..room).map(|i| i as u8 | 1));
    d
}

pub fn run(p: &mut Pair) {
    p.a = p.a.clone().with_sigverify(false);
    p.b = p.b.clone().with_sigverify(false);
    let id = p.program_id;
    let (auth, other, dest, poor) = (kp(21), kp(22), kp(23), kp(24));
    let (a, o, d) = (auth.pubkey(), other.pubkey(), dest.pubkey());
    for k in [&auth, &other, &dest] {
        p.airdrop(&k.pubkey(), 10_000_000_000);
    }
    p.airdrop(&poor.pubkey(), 1_000_000);
    let base = Address::find_program_address(&[], &id).0;
    let seed: [u8; 32] = Sha256::new().chain_update(base).chain_update("anchor:idl").chain_update(id).finalize().into();
    let canonical = Address::from(seed);
    p.watch(canonical);
    // an account of the program with these bytes, rent-exempt
    let put = |p: &mut Pair, n: u8, data: Vec<u8>| {
        let k = kp(n).pubkey();
        let acc = account(&p.a, id, data);
        p.set_account(k, acc);
        k
    };

    let create = |len: u64| idl(id, CREATE, &len.to_le_bytes(), vec![ws(a), w(canonical), r(base), r(SYSTEM_ID), r(id)]);
    let create_buffer = |b: Address, by: Address| idl(id, CREATE_BUFFER, &[], vec![w(b), rs(by)]);
    let write = |to: Address, by: Address, b: &[u8]| idl(id, WRITE, &bytes(b), vec![w(to), rs(by)]);
    let set_buffer = |b: Address, to: Address, by: Address| idl(id, SET_BUFFER, &[], vec![w(b), w(to), rs(by)]);
    let set_authority = |of: Address, by: Address, new: Address| idl(id, SET_AUTHORITY, new.as_ref(), vec![w(of), rs(by)]);
    let close = |of: Address, by: Address, to: Address| idl(id, CLOSE, &[], vec![w(of), rs(by), w(to)]);
    let resize = |of: Address, by: Address, len: u64| idl(id, RESIZE, &len.to_le_bytes(), vec![w(of), ws(by), r(SYSTEM_ID)]);
    let with = |mut ix: Instruction, i: usize, m: AccountMeta| {
        ix.accounts[i] = m;
        ix
    };

    // --- the program's IDL account ---
    p.step("create, not the base PDA", &[with(create(500), 2, r(o))], &auth, &[]);
    p.step("create, program not executable", &[with(create(500), 4, r(o))], &auth, &[]);
    p.step("create, another program", &[with(create(500), 4, r(TOKEN_ID))], &auth, &[]);
    p.step("create, not the derived address", &[with(create(500), 1, w(o))], &auth, &[]);
    p.step("create, payer without the rent", &[with(create(500), 0, ws(poor.pubkey()))], &other, &[&poor]);
    p.step("create, data_len u64::MAX", &[create(u64::MAX)], &auth, &[]);
    p.step("create, 500 bytes", &[create(500)], &auth, &[]);
    p.step("create again", &[create(500)], &auth, &[]);
    p.step("write 100 bytes", &[write(canonical, a, &[7; 100])], &auth, &[]);
    p.step("write 50 more", &[write(canonical, a, &[8; 50])], &auth, &[]);
    p.step("write nothing", &[write(canonical, a, &[])], &auth, &[]);
    p.step("write, not the authority", &[write(canonical, o, &[9; 10])], &other, &[]);
    p.step("write past the end", &[write(canonical, a, &[9; 351])], &auth, &[]);
    p.step("write up to the end", &[write(canonical, a, &[9; 350])], &auth, &[]);
    p.step("resize, not empty", &[resize(canonical, a, 1000)], &auth, &[]);

    // --- a buffer ---
    let buffer = put(p, 31, vec![0; 44 + 300]);
    let spare = put(p, 32, vec![0; 44 + 300]);
    p.step("create buffer", &[create_buffer(buffer, a)], &auth, &[]);
    p.step("create buffer again", &[create_buffer(buffer, a)], &auth, &[]);
    p.step("create buffer, another authority", &[create_buffer(spare, o)], &other, &[]);
    p.step("write to the buffer", &[write(buffer, a, &[5; 120])], &auth, &[]);
    p.step("set buffer, not its authority", &[set_buffer(spare, canonical, a)], &auth, &[]);
    p.step("set buffer, not the IDL's authority", &[set_buffer(buffer, canonical, o)], &other, &[]);
    p.step("set buffer", &[set_buffer(buffer, canonical, a)], &auth, &[]);
    p.step("set buffer, the account itself", &[set_buffer(canonical, canonical, a)], &auth, &[]);
    let big = put(p, 33, idl_data(&a, 501, 600));
    p.step("set buffer, more than the account holds", &[set_buffer(big, canonical, a)], &auth, &[]);
    let full = put(p, 34, idl_data(&a, 500, 500));
    p.step("set buffer, as much as it holds", &[set_buffer(full, canonical, a)], &auth, &[]);
    let lies = put(p, 35, idl_data(&a, 200, 100));
    p.step("set buffer, data_len past its end", &[set_buffer(lies, canonical, a)], &auth, &[]);
    p.step("write, data_len past the end", &[write(lies, a, &[1])], &auth, &[]);
    let huge = put(p, 36, idl_data(&a, u32::MAX, 100));
    p.step("write, data_len u32::MAX", &[write(huge, a, &[1])], &auth, &[]);

    // --- `zero`: what a buffer may be ---
    for (n, len) in [(41, 0), (42, 7), (43, 8), (44, 43), (45, 44)] {
        let b = put(p, n, vec![0; len]);
        p.step(&format!("create buffer of {len} bytes"), &[create_buffer(b, a)], &auth, &[]);
    }
    let unfunded = kp(46).pubkey();
    let mut acc = account(&p.a, id, vec![0; 344]);
    acc.lamports -= 1;
    p.set_account(unfunded, acc);
    p.step("create buffer, one lamport short", &[create_buffer(unfunded, a)], &auth, &[]);
    let foreign = kp(47).pubkey();
    let acc = account(&p.a, TOKEN_ID, vec![0; 344]);
    p.set_account(foreign, acc);
    p.step("create buffer, another program's account", &[create_buffer(foreign, a)], &auth, &[]);
    p.step("create buffer, no account", &[create_buffer(kp(48).pubkey(), a)], &auth, &[]);

    // --- another type of account, or none ---
    let mut data = idl_data(&a, 0, 100);
    data[0] ^= 0xff;
    let typed = put(p, 51, data);
    let short = put(p, 52, idl_data(&a, 0, 0)[..43].to_vec());
    for (what, k) in [("another type", typed), ("43 bytes", short), ("another program's", foreign)] {
        p.step(&format!("write, {what}"), &[write(k, a, &[1])], &auth, &[]);
        p.step(&format!("set buffer from {what}"), &[set_buffer(k, canonical, a)], &auth, &[]);
        p.step(&format!("set buffer to {what}"), &[set_buffer(buffer, k, a)], &auth, &[]);
        p.step(&format!("set authority, {what}"), &[set_authority(k, a, o)], &auth, &[]);
        p.step(&format!("close, {what}"), &[close(k, a, d)], &auth, &[]);
        p.step(&format!("resize, {what}"), &[resize(k, a, 1000)], &auth, &[]);
    }

    // --- resize ---
    let grows = put(p, 53, idl_data(&a, 0, 100));
    p.step("resize, not the authority", &[resize(grows, o, 300)], &other, &[]);
    p.step("resize, smaller", &[resize(grows, a, 143)], &auth, &[]);
    p.step("resize, the same", &[resize(grows, a, 144)], &auth, &[]);
    p.step("resize to 300", &[resize(grows, a, 300)], &auth, &[]);
    p.step("resize by more than 10 000", &[resize(grows, a, 30_000)], &auth, &[]);
    p.step("resize, u64::MAX", &[resize(grows, a, u64::MAX)], &auth, &[]);
    let rich = kp(54).pubkey();
    let mut acc = account(&p.a, id, idl_data(&a, 0, 100));
    acc.lamports += 1_000_000_000;
    p.set_account(rich, acc);
    p.step("resize, more lamports than the rent", &[resize(rich, a, 300)], &auth, &[]);
    let costly = put(p, 55, idl_data(&poor.pubkey(), 0, 100));
    p.step("resize, authority without the rent", &[resize(costly, poor.pubkey(), 9_000)], &other, &[&poor]);

    // --- close ---
    p.step("close, not the authority", &[close(spare, a, d)], &auth, &[]);
    p.step("close, into itself", &[close(spare, o, spare)], &other, &[]);
    p.step("close a buffer", &[close(spare, o, d)], &other, &[]);
    p.step("write to a closed buffer", &[write(spare, o, &[1])], &other, &[]);
    p.step("close, into the authority", &[close(buffer, a, a)], &auth, &[]);

    // --- authority, then none ---
    p.step("set authority, not the authority", &[set_authority(canonical, o, o)], &other, &[]);
    p.step("set authority", &[set_authority(canonical, a, o)], &auth, &[]);
    p.step("set authority back", &[set_authority(canonical, o, a)], &other, &[]);
    p.step("close the IDL account", &[close(canonical, a, d)], &auth, &[]);
    p.step("create again, more than 10 000 bytes", &[create(1_000_000)], &auth, &[]);
    p.step("erase the authority", &[set_authority(canonical, a, ERASED)], &auth, &[]);
    let erased = put(p, 61, idl_data(&ERASED, 10, 100));
    let zeroed = put(p, 62, vec![0; 144]);
    p.step("erased: create buffer", &[create_buffer(zeroed, ERASED)], &auth, &[]);
    p.step("erased: write", &[write(canonical, ERASED, &[1])], &auth, &[]);
    p.step("erased: set buffer", &[set_buffer(erased, canonical, ERASED)], &auth, &[]);
    p.step("erased: set authority", &[set_authority(canonical, ERASED, a)], &auth, &[]);
    p.step("erased: close", &[close(canonical, ERASED, d)], &auth, &[]);
    p.step("erased: resize", &[resize(canonical, ERASED, 11_000)], &auth, &[]);

    // --- the instruction's data ---
    p.step("no variant", &[raw_ix(id, 0x0a69e9a778bcf440u64.to_le_bytes().to_vec(), vec![rs(a)])], &auth, &[]);
    p.step("unknown variant", &[idl(id, 7, &[0; 8], vec![rs(a)])], &auth, &[]);
    p.step("create, 7 bytes of data_len", &[idl(id, CREATE, &[0; 7], create(0).accounts)], &auth, &[]);
    p.step("set authority, trailing bytes", &[idl(id, SET_AUTHORITY, &[3; 40], vec![w(full), rs(a)])], &auth, &[]);
}
