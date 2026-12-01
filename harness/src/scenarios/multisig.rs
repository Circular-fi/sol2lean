//! multisig (solana-foundation/anchor tests/multisig, the Serum multisig, Anchor 1.2.2):
//! the original JS test flow, then in-place collection mutations (owners growing, overflowing the
//! account, shrinking under the threshold; approve on a transaction whose signers no longer
//! cover the owners), the cached-copy write-back of `execute_transaction`, `zero` accounts,
//! Borsh bools, and a sweep of large stored transactions (Rust heap exhaustion).

use {
    crate::{anchor::*, spl::*, Pair},
    solana_address::{address, Address},
    solana_instruction::Instruction,
    solana_keypair::Keypair,
    solana_signer::Signer,
};

pub const PROGRAM_ID: Address = address!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

fn kp(n: u8) -> Keypair {
    Keypair::new_from_array([n; 32])
}

fn signer_of(ms: &Address) -> (Address, u8) {
    Address::find_program_address(&[ms.as_ref()], &PROGRAM_ID)
}

fn create_account(p: &Pair, payer: &Address, new: &Address, space: u64) -> Instruction {
    let mut d = 0u32.to_le_bytes().to_vec();
    d.extend_from_slice(&p.a.minimum_balance_for_rent_exemption(space as usize).to_le_bytes());
    d.extend_from_slice(&space.to_le_bytes());
    d.extend_from_slice(PROGRAM_ID.as_ref());
    raw_ix(SYSTEM_ID, d, vec![ws(*payer), ws(*new)])
}

fn enc_keys(keys: &[Address]) -> Vec<u8> {
    let mut v = (keys.len() as u32).to_le_bytes().to_vec();
    for k in keys {
        v.extend_from_slice(k.as_ref());
    }
    v
}

fn create_multisig(ms: &Address, owners: &[Address], threshold: u64, nonce: u8) -> Instruction {
    let mut a = enc_keys(owners);
    a.extend_from_slice(&threshold.to_le_bytes());
    a.push(nonce);
    ix(PROGRAM_ID, "create_multisig", &a, vec![w(*ms)])
}

/// (pubkey, is_signer, is_writable)
fn create_tx_raw(ms: &Address, tx: &Address, proposer: &Address, pid: &Address, accs: &[(Address, u8, u8)], data: &[u8]) -> Instruction {
    let mut a = pid.as_ref().to_vec();
    a.extend_from_slice(&(accs.len() as u32).to_le_bytes());
    for (k, s, wr) in accs {
        a.extend_from_slice(k.as_ref());
        a.push(*s);
        a.push(*wr);
    }
    a.extend_from_slice(&(data.len() as u32).to_le_bytes());
    a.extend_from_slice(data);
    ix(PROGRAM_ID, "create_transaction", &a, vec![r(*ms), w(*tx), rs(*proposer)])
}

fn approve(ms: &Address, tx: &Address, owner: &Address) -> Instruction {
    ix(PROGRAM_ID, "approve", &[], vec![r(*ms), w(*tx), rs(*owner)])
}

fn execute(ms: &Address, tx: &Address, remaining: Vec<solana_instruction::account_meta::AccountMeta>) -> Instruction {
    let mut metas = vec![r(*ms), r(signer_of(ms).0), w(*tx)];
    metas.extend(remaining);
    ix(PROGRAM_ID, "execute_transaction", &[], metas)
}

fn set_owners_data(owners: &[Address]) -> Vec<u8> {
    let mut d = disc("global", "set_owners").to_vec();
    d.extend(enc_keys(owners));
    d
}

fn change_threshold_data(t: u64) -> Vec<u8> {
    let mut d = disc("global", "change_threshold").to_vec();
    d.extend_from_slice(&t.to_le_bytes());
    d
}

/// The Auth accounts of a self-CPI (`set_owners` / `change_threshold`) as stored and as passed.
fn auth_accs(ms: &Address) -> Vec<(Address, u8, u8)> {
    vec![(*ms, 0, 1), (signer_of(ms).0, 1, 0)]
}

fn auth_remaining(ms: &Address) -> Vec<solana_instruction::account_meta::AccountMeta> {
    vec![w(*ms), r(signer_of(ms).0), r(PROGRAM_ID)]
}

pub fn run(p: &mut Pair) {
    let payer = kp(1);
    let pk = payer.pubkey();
    p.airdrop(&pk, 100_000_000_000);
    let o: Vec<Keypair> = (10..18u8).map(kp).collect(); // owners A..H
    let ok: Vec<Address> = o.iter().map(|k| k.pubkey()).collect();
    for k in &o {
        p.airdrop(&k.pubkey(), 1_000_000_000);
    }
    let msk = kp(30);
    let ms = msk.pubkey();
    let (sig, nonce) = signer_of(&ms);
    p.watch(ms);
    p.watch(sig);
    let txk: Vec<Keypair> = (40..60u8).map(kp).collect();
    for t in &txk {
        p.watch(t.pubkey());
    }
    let tx = |i: usize| txk[i].pubkey();

    // --- original test: create, propose set_owners, approve, execute (self-CPI) ---
    p.step("create_multisig A,B,C threshold 2 (200 B account)",
        &[create_account(p, &pk, &ms, 200), create_multisig(&ms, &ok[0..3], 2, nonce)], &payer, &[&msk]);
    let new1 = [ok[0], ok[1], ok[3]];
    p.step("create_transaction T0: set_owners A,B,D (proposer A)",
        &[create_account(p, &pk, &tx(0), 1000), create_tx_raw(&ms, &tx(0), &ok[0], &PROGRAM_ID, &auth_accs(&ms), &set_owners_data(&new1))],
        &payer, &[&txk[0], &o[0]]);
    p.step("approve T0 by B", &[approve(&ms, &tx(0), &ok[1])], &payer, &[&o[1]]);
    p.step("execute T0 (owners → A,B,D)", &[execute(&ms, &tx(0), auth_remaining(&ms))], &payer, &[]);
    p.step("execute T0 again (AlreadyExecuted)", &[execute(&ms, &tx(0), auth_remaining(&ms))], &payer, &[]);

    // --- in-place mutations of `owners` (threshold and nonce move) ---
    let five = [ok[0], ok[1], ok[3], ok[4], ok[5]];
    p.step("T1 created while owners = 3 (signers len 3)",
        &[create_account(p, &pk, &tx(1), 1000), create_tx_raw(&ms, &tx(1), &ok[0], &PROGRAM_ID, &auth_accs(&ms), &change_threshold_data(3))],
        &payer, &[&txk[1], &o[0]]);
    p.step("T2: set_owners to 5 owners (grow)",
        &[create_account(p, &pk, &tx(2), 1000), create_tx_raw(&ms, &tx(2), &ok[0], &PROGRAM_ID, &auth_accs(&ms), &set_owners_data(&five))],
        &payer, &[&txk[2], &o[0]]);
    p.step("approve T2 by D", &[approve(&ms, &tx(2), &ok[3])], &payer, &[&o[3]]);
    p.step("execute T2 (owners grow 3 → 5)", &[execute(&ms, &tx(2), auth_remaining(&ms))], &payer, &[]);
    p.step("approve T1 by F (index 4 ≥ signers len 3: Rust panics)", &[approve(&ms, &tx(1), &ok[5])], &payer, &[&o[5]]);
    p.step("approve T1 by B (index 1, still in range)", &[approve(&ms, &tx(1), &ok[1])], &payer, &[&o[1]]);
    p.step("execute T1 (change_threshold 3)", &[execute(&ms, &tx(1), auth_remaining(&ms))], &payer, &[]);
    let six = [ok[0], ok[1], ok[3], ok[4], ok[5], ok[6]];
    p.step("T3: set_owners to 6 owners (213 B > 200 B account)",
        &[create_account(p, &pk, &tx(3), 1000), create_tx_raw(&ms, &tx(3), &ok[0], &PROGRAM_ID, &auth_accs(&ms), &set_owners_data(&six))],
        &payer, &[&txk[3], &o[0]]);
    p.step("approve T3 by B", &[approve(&ms, &tx(3), &ok[1])], &payer, &[&o[1]]);
    p.step("approve T3 by D", &[approve(&ms, &tx(3), &ok[3])], &payer, &[&o[3]]);
    p.step("execute T3 (inner AccountDidNotSerialize)", &[execute(&ms, &tx(3), auth_remaining(&ms))], &payer, &[]);
    p.step("T4: set_owners to [A] (below threshold 3)",
        &[create_account(p, &pk, &tx(4), 1000), create_tx_raw(&ms, &tx(4), &ok[0], &PROGRAM_ID, &auth_accs(&ms), &set_owners_data(&[ok[0]]))],
        &payer, &[&txk[4], &o[0]]);
    p.step("approve T4 by D", &[approve(&ms, &tx(4), &ok[3])], &payer, &[&o[3]]);
    p.step("execute T4 with 2 of 3 signatures (NotEnoughSigners)", &[execute(&ms, &tx(4), auth_remaining(&ms))], &payer, &[]);
    p.step("approve T4 by E", &[approve(&ms, &tx(4), &ok[4])], &payer, &[&o[4]]);
    p.step("execute T4 (owners → [A], threshold → 1)", &[execute(&ms, &tx(4), auth_remaining(&ms))], &payer, &[]);
    p.step("T5: change_threshold 2 with 1 owner",
        &[create_account(p, &pk, &tx(5), 1000), create_tx_raw(&ms, &tx(5), &ok[0], &PROGRAM_ID, &auth_accs(&ms), &change_threshold_data(2))],
        &payer, &[&txk[5], &o[0]]);
    p.step("execute T5 (inner InvalidThreshold)", &[execute(&ms, &tx(5), auth_remaining(&ms))], &payer, &[]);
    p.step("T6: set_owners back to A,B,C",
        &[create_account(p, &pk, &tx(6), 1000), create_tx_raw(&ms, &tx(6), &ok[0], &PROGRAM_ID, &auth_accs(&ms), &set_owners_data(&ok[0..3]))],
        &payer, &[&txk[6], &o[0]]);
    p.step("execute T6 (owners shrink-then-grow 1 → 3)", &[execute(&ms, &tx(6), auth_remaining(&ms))], &payer, &[]);

    // --- validation paths ---
    p.step("approve by a non-owner", &[approve(&ms, &tx(6), &ok[7])], &payer, &[&o[7]]);
    p.step("create_transaction by a non-owner",
        &[create_account(p, &pk, &tx(7), 1000), create_tx_raw(&ms, &tx(7), &ok[7], &PROGRAM_ID, &[], &[])], &payer, &[&txk[7], &o[7]]);
    p.step("create_multisig on a used account (ConstraintZero)", &[create_multisig(&ms, &ok[0..2], 1, nonce)], &payer, &[]);
    let small = kp(31);
    p.watch(small.pubkey());
    p.step("create_multisig on a 4-byte account", &[create_account(p, &pk, &small.pubkey(), 4), create_multisig(&small.pubkey(), &ok[0..2], 1, 0)], &payer, &[&small]);
    let tight = kp(32);
    p.watch(tight.pubkey());
    p.step("create_multisig, 3 owners in a 30-byte account", &[create_account(p, &pk, &tight.pubkey(), 30), create_multisig(&tight.pubkey(), &ok[0..3], 1, 0)], &payer, &[&tight]);
    let sysacc = kp(33).pubkey();
    p.airdrop(&sysacc, 10_000_000);
    p.step("create_multisig on a System account", &[create_multisig(&sysacc, &ok[0..2], 1, 0)], &payer, &[]);
    let mut bad_bool = create_tx_raw(&ms, &tx(8), &ok[0], &PROGRAM_ID, &[(ms, 2, 1)], &[]);
    bad_bool.data[8 + 32 + 4 + 32] = 2;
    p.step("create_transaction, is_signer = 2", &[create_account(p, &pk, &tx(8), 1000), bad_bool], &payer, &[&txk[8], &o[0]]);
    let mut wrong_signer = execute(&ms, &tx(6), auth_remaining(&ms));
    wrong_signer.accounts[1] = r(ok[0]);
    p.step("execute with a wrong multisig signer", &[wrong_signer], &payer, &[]);
    let direct = ix(PROGRAM_ID, "set_owners", &enc_keys(&ok[0..2]), vec![w(ms), r(sig)]);
    p.step("set_owners called directly (signer not signing)", &[direct], &payer, &[]);
    p.step("T10: set_owners A,B,C (threshold 1: proposer suffices)",
        &[create_account(p, &pk, &tx(10), 1000), create_tx_raw(&ms, &tx(10), &ok[0], &PROGRAM_ID, &auth_accs(&ms), &set_owners_data(&ok[0..3]))],
        &payer, &[&txk[10], &o[0]]);
    let mut no_prog = execute(&ms, &tx(10), auth_remaining(&ms));
    no_prog.accounts.pop();
    p.step("execute T10 without the program among remaining accounts", &[no_prog], &payer, &[]);

    // The signer stored as writable (forced to read-only by execute), remaining accounts with the
    // program first; then a threshold equal to the number of owners.
    p.step("T11: set_owners A,B,C, signer stored writable",
        &[create_account(p, &pk, &tx(11), 1000),
          create_tx_raw(&ms, &tx(11), &ok[0], &PROGRAM_ID, &[(ms, 0, 1), (sig, 1, 1)], &set_owners_data(&ok[0..3]))],
        &payer, &[&txk[11], &o[0]]);
    p.step("execute T11, remaining = [program, signer, multisig]",
        &[execute(&ms, &tx(11), vec![r(PROGRAM_ID), r(sig), w(ms)])], &payer, &[]);
    p.step("T12: change_threshold 3 with 3 owners",
        &[create_account(p, &pk, &tx(12), 1000), create_tx_raw(&ms, &tx(12), &ok[0], &PROGRAM_ID, &auth_accs(&ms), &change_threshold_data(3))],
        &payer, &[&txk[12], &o[0]]);
    p.step("execute T12 (threshold = owners)", &[execute(&ms, &tx(12), auth_remaining(&ms))], &payer, &[]);

    // --- a second multisig whose own signer is an owner: self-approval through execute ---
    let m2k = kp(34);
    let m2 = m2k.pubkey();
    let (s2, n2) = signer_of(&m2);
    p.watch(m2);
    p.step("create_multisig M2 [A, S2] threshold 1", &[create_account(p, &pk, &m2, 200), create_multisig(&m2, &[ok[0], s2], 1, n2)], &payer, &[&m2k]);
    let mut appr = disc("global", "approve").to_vec();
    appr.truncate(8);
    p.step("T9 on M2: approve(T9 itself) as S2",
        &[create_account(p, &pk, &tx(9), 1000),
          create_tx_raw(&m2, &tx(9), &ok[0], &PROGRAM_ID, &[(m2, 0, 0), (tx(9), 0, 1), (s2, 1, 0)], &appr)],
        &payer, &[&txk[9], &o[0]]);
    p.step("execute T9 (inner approve is overwritten by the cached copy)",
        &[execute(&m2, &tx(9), vec![r(m2), w(tx(9)), r(s2), r(PROGRAM_ID)])], &payer, &[]);
    p.step("approve T9 (of M2) against multisig M (has_one)", &[approve(&ms, &tx(9), &ok[0])], &payer, &[&o[0]]);
    p.step("approve on M2 with a duplicated account list",
        &[ix(PROGRAM_ID, "approve", &[], vec![r(m2), w(tx(9)), rs(ok[0]), r(m2), w(tx(9))])], &payer, &[&o[0]]);

    // --- stored transactions with invalid content (synthetic) ---
    let tdisc = disc("account", "Transaction").to_vec();
    let stored_tx = |d: usize, did: u8| -> Vec<u8> {
        let mut data = tdisc.clone();
        data.extend_from_slice(ms.as_ref());
        data.extend_from_slice(PROGRAM_ID.as_ref());
        data.extend_from_slice(&0u32.to_le_bytes());
        data.extend_from_slice(&(d as u32).to_le_bytes());
        data.extend(std::iter::repeat_n(7u8, d));
        data.extend_from_slice(&3u32.to_le_bytes());
        data.extend_from_slice(&[1, 0, 0]);
        data.push(did);
        data
    };
    let bad = kp(69).pubkey();
    let acc = account(&p.a, PROGRAM_ID, stored_tx(4, 2));
    p.set_account(bad, acc);
    p.step("synthetic: stored did_execute = 2", &[approve(&ms, &bad, &ok[1])], &payer, &[&o[1]]);

    // --- large stored transactions: Rust deserializes them into its 32 KiB heap ---
    // Known gap: the bump allocator runs out (ProgramFailedToComplete) where the zero-copy port,
    // which allocates nothing, succeeds. The probes bisect the frontier for `approve`.
    let gap = "Rust heap exhaustion (32 KiB bump allocator); the zero-copy port does not allocate";
    let probe = |p: &mut Pair, d: usize, n: u8| -> bool {
        let tk = kp(n).pubkey();
        let acc = account(&p.a, PROGRAM_ID, stored_tx(d, 0));
        p.set_account(tk, acc);
        let r = p.step_ext(&format!("heap: approve a stored transaction with {d} data bytes"),
            &[approve(&ms, &tk, &ok[1])], &payer, &[&o[1]], Some(gap));
        r.a.result == "ok"
    };
    let mut n = 70u8;
    for d in [1_000usize, 16_000, 30_000, 40_000, 100_000] {
        probe(p, d, n);
        n += 1;
    }
    let (mut lo, mut hi) = (30_000usize, 40_000usize);
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        if probe(p, mid, n) { lo = mid } else { hi = mid }
        n += 1;
    }
    println!("heap frontier for approve: Rust succeeds up to {lo} data bytes, fails from {hi}");

    // Same question for `accounts: Vec<TransactionAccount>` (34-byte elements, grown by Borsh).
    let stored_accs = |k: usize| -> Vec<u8> {
        let mut data = tdisc.clone();
        data.extend_from_slice(ms.as_ref());
        data.extend_from_slice(PROGRAM_ID.as_ref());
        data.extend_from_slice(&(k as u32).to_le_bytes());
        for _ in 0..k {
            data.extend_from_slice(ms.as_ref());
            data.extend_from_slice(&[0, 1]);
        }
        data.extend_from_slice(&0u32.to_le_bytes());
        data.extend_from_slice(&3u32.to_le_bytes());
        data.extend_from_slice(&[1, 0, 0]);
        data.push(0);
        data
    };
    let probe_k = |p: &mut Pair, k: usize, n: u8| -> bool {
        let tk = kp(n).pubkey();
        let acc = account(&p.a, PROGRAM_ID, stored_accs(k));
        p.set_account(tk, acc);
        let r = p.step_ext(&format!("heap: approve a stored transaction with {k} accounts ({} B)", 34 * k),
            &[approve(&ms, &tk, &ok[1])], &payer, &[&o[1]], Some(gap));
        r.a.result == "ok"
    };
    let (mut lo, mut hi) = (1usize, 1000usize);
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        if probe_k(p, mid, n) { lo = mid } else { hi = mid }
        n += 1;
    }
    println!("heap frontier for approve: Rust succeeds up to {lo} stored accounts ({} B), fails from {hi}", 34 * lo);

    p.step("unknown discriminator", &[raw_ix(PROGRAM_ID, vec![3; 8], vec![])], &payer, &[]);
}
