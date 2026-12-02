//! ncn-snapshot (solana-foundation/solana-governance @2cc40ba, Anchor 0.31.1, Apache-2.0): every
//! instruction, from a fresh deployment. Its mainnet history (blind trial 2, docs/blind) never runs
//! `remove_vote`, `set_tie_breaker`, `reset_ballot_box` or `close_meta_merkle_proof`. This scenario
//! runs them, and the error paths of all 13:
//!
//! - the operator whitelist: duplicates, an overlap, removal order, 64 entries;
//! - the authority handover;
//! - two ballot boxes: one reaches consensus by vote; the other fills its 64 tallies (and a 65th),
//!   is reset, then expires and is decided by the tie-breaker;
//! - Merkle proofs over two-leaf trees, right and wrong, and their closing.
//!
//! `init_ballot_box` needs the governance program's proposal PDA as a signer. The step gives it an
//! empty signature, with verification off: the program sees what the governance program's
//! `invoke_signed` gives it.

use {
    crate::{anchor::*, Pair},
    sha2::{Digest, Sha256},
    solana_address::{address, Address},
    solana_clock::Clock,
    solana_instruction::Instruction,
    solana_keypair::Keypair,
    solana_signer::Signer,
};

pub const PROGRAM_ID: Address = address!("ncnwF8AgynRcdEnGLcprSQNaKvgSMTgk3yPRc8cf9Zf");
const SYSTEM: Address = address!("11111111111111111111111111111111");
const T0: i64 = 1_764_000_000;
const S0: u64 = 1_000;
const DURATION: i64 = 1_000;

fn kp(n: u8) -> Keypair {
    Keypair::new_from_array([n; 32])
}

fn pda(seeds: &[&[u8]]) -> Address {
    Address::find_program_address(seeds, &PROGRAM_ID).0
}

fn config() -> Address {
    pda(&[b"ProgramConfig"])
}

fn ballot_box(snapshot: u64) -> Address {
    pda(&[b"BallotBox", &snapshot.to_le_bytes()])
}

fn consensus(snapshot: u64) -> Address {
    pda(&[b"ConsensusResult", &snapshot.to_le_bytes()])
}

fn proof_account(cr: &Address, vote: &Address) -> Address {
    pda(&[b"MetaMerkleProof", cr.as_ref(), vote.as_ref()])
}

/// The governance program's proposal PDA (`seeds::program = program_config.svmgov_program_pubkey`).
fn proposal(gov: &Address, seed: u64, vote: &Address) -> Address {
    Address::find_program_address(&[b"proposal", &seed.to_le_bytes(), vote.as_ref()], gov).0
}

fn set_clock(p: &mut Pair, slot: u64, t: i64) {
    p.both(|s| {
        let mut c = s.get_sysvar::<Clock>();
        c.slot = slot;
        c.unix_timestamp = t;
        s.set_sysvar(&c);
    });
}

// --- Borsh ---

fn opt_keys(v: Option<&[Address]>) -> Vec<u8> {
    match v {
        None => vec![0],
        Some(ks) => {
            let mut b = vec![1];
            b.extend((ks.len() as u32).to_le_bytes());
            for k in ks {
                b.extend_from_slice(k.as_ref());
            }
            b
        }
    }
}

fn opt_key(k: Option<&Address>) -> Vec<u8> {
    match k {
        None => vec![0],
        Some(k) => {
            let mut b = vec![1];
            b.extend_from_slice(k.as_ref());
            b
        }
    }
}

fn vec32(v: &[[u8; 32]]) -> Vec<u8> {
    let mut b = (v.len() as u32).to_le_bytes().to_vec();
    for x in v {
        b.extend_from_slice(x);
    }
    b
}

fn ballot(root: [u8; 32], snapshot_hash: [u8; 32]) -> [u8; 64] {
    let mut b = [0u8; 64];
    b[..32].copy_from_slice(&root);
    b[32..].copy_from_slice(&snapshot_hash);
    b
}

// --- Merkle trees (merkle_helper.rs: leaves prefixed 0, nodes 1, the smaller first) ---

fn sha(parts: &[&[u8]]) -> [u8; 32] {
    let mut h = Sha256::new();
    for x in parts {
        h.update(x);
    }
    h.finalize().into()
}

fn leaf_node(content: &[u8; 32]) -> [u8; 32] {
    sha(&[&[0], content])
}

fn join(a: &[u8; 32], b: &[u8; 32]) -> [u8; 32] {
    if a <= b { sha(&[&[1], a, b]) } else { sha(&[&[1], b, a]) }
}

/// `MetaMerkleLeaf { voting_wallet, vote_account, stake_merkle_root, active_stake }`: its Borsh
/// bytes, which are also what its `hash()` hashes.
fn meta_leaf(wallet: &Address, vote: &Address, stake_root: &[u8; 32], stake: u64) -> Vec<u8> {
    let mut b = wallet.as_ref().to_vec();
    b.extend_from_slice(vote.as_ref());
    b.extend_from_slice(stake_root);
    b.extend(stake.to_le_bytes());
    b
}

/// `StakeMerkleLeaf { voting_wallet, stake_account, active_stake }`, likewise.
fn stake_leaf(wallet: &Address, account: &Address, stake: u64) -> Vec<u8> {
    let mut b = wallet.as_ref().to_vec();
    b.extend_from_slice(account.as_ref());
    b.extend(stake.to_le_bytes());
    b
}

// --- instructions ---

fn init_config(payer: &Address, authority: &Address, gov: &Address) -> Instruction {
    ix(PROGRAM_ID, "init_program_config", gov.as_ref(), vec![ws(*payer), rs(*authority), w(config()), r(SYSTEM)])
}

fn whitelist(authority: &Address, add: Option<&[Address]>, remove: Option<&[Address]>) -> Instruction {
    let mut a = opt_keys(add);
    a.extend(opt_keys(remove));
    ix(PROGRAM_ID, "update_operator_whitelist", &a, vec![rs(*authority), w(config())])
}

fn update_config(authority: &Address, proposed: Option<&Address>, bps: Option<u16>, tie: Option<&Address>, duration: Option<i64>, gov: Option<&Address>) -> Instruction {
    let mut a = opt_key(proposed);
    match bps {
        None => a.push(0),
        Some(x) => {
            a.push(1);
            a.extend(x.to_le_bytes());
        }
    }
    a.extend(opt_key(tie));
    match duration {
        None => a.push(0),
        Some(x) => {
            a.push(1);
            a.extend(x.to_le_bytes());
        }
    }
    a.extend(opt_key(gov));
    ix(PROGRAM_ID, "update_program_config", &a, vec![rs(*authority), w(config())])
}

fn finalize_authority(who: &Address) -> Instruction {
    ix(PROGRAM_ID, "finalize_proposed_authority", &[], vec![rs(*who), w(config())])
}

fn init_box(payer: &Address, prop: &Address, prop_signs: bool, snapshot: u64, seed: u64, vote: &Address) -> Instruction {
    let mut a = snapshot.to_le_bytes().to_vec();
    a.extend(seed.to_le_bytes());
    a.extend_from_slice(vote.as_ref());
    let prop = if prop_signs { rs(*prop) } else { r(*prop) };
    ix(PROGRAM_ID, "init_ballot_box", &a, vec![ws(*payer), prop, w(ballot_box(snapshot)), r(config()), r(SYSTEM)])
}

fn cast(op: &Address, bb: &Address, b: &[u8; 64]) -> Instruction {
    ix(PROGRAM_ID, "cast_vote", b, vec![rs(*op), w(*bb)])
}

fn uncast(op: &Address, bb: &Address) -> Instruction {
    ix(PROGRAM_ID, "remove_vote", &[], vec![rs(*op), w(*bb)])
}

fn tie_break(admin: &Address, bb: &Address, b: &[u8; 64]) -> Instruction {
    ix(PROGRAM_ID, "set_tie_breaker", b, vec![rs(*admin), w(*bb), r(config())])
}

fn reset(admin: &Address, bb: &Address) -> Instruction {
    ix(PROGRAM_ID, "reset_ballot_box", &[], vec![rs(*admin), w(*bb), r(config())])
}

fn finalize(payer: &Address, snapshot: u64) -> Instruction {
    ix(PROGRAM_ID, "finalize_ballot", &[], vec![ws(*payer), r(ballot_box(snapshot)), w(consensus(snapshot)), r(SYSTEM)])
}

fn init_proof(payer: &Address, cr: &Address, leaf: &[u8], vote: &Address, proof: &[[u8; 32]], close_at: i64) -> Instruction {
    let mut a = leaf.to_vec();
    a.extend(vec32(proof));
    a.extend(close_at.to_le_bytes());
    ix(PROGRAM_ID, "init_meta_merkle_proof", &a, vec![ws(*payer), w(proof_account(cr, vote)), r(*cr), r(SYSTEM)])
}

fn verify(mp: &Address, cr: &Address, stake_proof: Option<&[[u8; 32]]>, stake: Option<&[u8]>) -> Instruction {
    let mut a = match stake_proof {
        None => vec![0],
        Some(v) => {
            let mut b = vec![1];
            b.extend(vec32(v));
            b
        }
    };
    match stake {
        None => a.push(0),
        Some(l) => {
            a.push(1);
            a.extend_from_slice(l);
        }
    }
    ix(PROGRAM_ID, "verify_merkle_proof", &a, vec![r(*mp), r(*cr)])
}

fn close(payer: &Address, payer_signs: bool, mp: &Address) -> Instruction {
    let payer = if payer_signs { ws(*payer) } else { w(*payer) };
    ix(PROGRAM_ID, "close_meta_merkle_proof", &[], vec![payer, w(*mp), r(SYSTEM)])
}

pub fn run(p: &mut Pair) {
    // proposal PDAs sign with an empty signature (see the module doc)
    p.a = p.a.clone().with_sigverify(false);
    p.b = p.b.clone().with_sigverify(false);
    let auth = kp(1);
    let auth2 = kp(2);
    let tie = kp(3);
    let stranger = kp(4);
    let payer = kp(5);
    let ops: Vec<Keypair> = (10..15).map(kp).collect();
    let voters: Vec<Keypair> = (40..104).map(kp).collect();
    for k in [&auth, &auth2, &tie, &stranger, &payer].into_iter().chain(ops.iter()).chain(voters.iter()) {
        p.airdrop(&k.pubkey(), 100_000_000_000);
    }
    let (ak, a2k, tk, xk, pk) = (auth.pubkey(), auth2.pubkey(), tie.pubkey(), stranger.pubkey(), payer.pubkey());
    let o: Vec<Address> = ops.iter().map(|k| k.pubkey()).collect();
    let vk: Vec<Address> = voters.iter().map(|k| k.pubkey()).collect();
    let gov = kp(30).pubkey();
    let (v1, v2) = (kp(31).pubkey(), kp(32).pubkey());
    p.watch(config());
    set_clock(p, S0, T0);

    // --- the program config ---
    p.step("update_program_config before any config", &[update_config(&ak, None, Some(5000), None, None, None)], &auth, &[]);
    p.step("init_program_config", &[init_config(&pk, &ak, &gov)], &payer, &[&auth]);
    p.step("init_program_config again (in use)", &[init_config(&xk, &ak, &gov)], &stranger, &[&auth]);
    p.step("update_program_config by a stranger (has_one authority)", &[update_config(&xk, Some(&xk), None, None, None, None)], &stranger, &[]);
    p.step("update_program_config: threshold 0 (require_gt)", &[update_config(&ak, None, Some(0), None, None, None)], &auth, &[]);
    p.step("update_program_config: threshold 10001 (require_gte)", &[update_config(&ak, None, Some(10_001), None, None, None)], &auth, &[]);
    p.step("update_program_config: vote duration 0 (require_gt)", &[update_config(&ak, None, None, None, Some(0), None)], &auth, &[]);
    p.step("update_program_config: vote duration -1 (require_gt)", &[update_config(&ak, None, None, None, Some(-1), None)], &auth, &[]);
    p.step(
        "update_program_config: threshold 6000, tie-breaker, duration, proposed authority",
        &[update_config(&ak, Some(&a2k), Some(6000), Some(&tk), Some(DURATION), None)],
        &auth,
        &[],
    );
    p.step("update_program_config: threshold 10000, then 6000 again", &[update_config(&ak, None, Some(10_000), None, None, Some(&gov)), update_config(&ak, None, Some(6000), None, None, None)], &auth, &[]);
    p.step("finalize_proposed_authority by a stranger (constraint)", &[finalize_authority(&xk)], &stranger, &[]);
    p.step("finalize_proposed_authority by the proposed authority", &[finalize_authority(&a2k)], &auth2, &[]);
    p.step("finalize_proposed_authority again (none proposed)", &[finalize_authority(&a2k)], &auth2, &[]);
    p.step("update_program_config by the old authority (has_one)", &[update_config(&ak, None, Some(7000), None, None, None)], &auth, &[]);

    // --- the operator whitelist ---
    p.step("whitelist by the old authority (has_one)", &[whitelist(&ak, Some(&o[..1]), None)], &auth, &[]);
    let mut five_and_dup = o.clone();
    five_and_dup.push(o[0]);
    p.step("whitelist: add 5 operators and a duplicate", &[whitelist(&a2k, Some(&five_and_dup), None)], &auth2, &[]);
    p.step("whitelist: one key added and removed (overlap)", &[whitelist(&a2k, Some(&[xk, o[0]]), Some(&[xk]))], &auth2, &[]);
    p.step("whitelist: remove the 2nd operator and an unknown key", &[whitelist(&a2k, None, Some(&[o[1], kp(33).pubkey()]))], &auth2, &[]);
    p.step("whitelist: add the 2nd back (at the end) and the 1st again", &[whitelist(&a2k, Some(&[o[1], o[0]]), None)], &auth2, &[]);
    p.step("whitelist: nothing to add or remove", &[whitelist(&a2k, None, None)], &auth2, &[]);

    // --- ballot box 1: consensus by vote ---
    // the meta Merkle tree: two vote accounts; the first's stake tree: two stake accounts
    let (w1, w2) = (kp(34).pubkey(), kp(35).pubkey());
    let (sa1, sa2) = (kp(36).pubkey(), kp(37).pubkey());
    let s1 = stake_leaf(&w1, &sa1, 500);
    let s2 = stake_leaf(&w1, &sa2, 700);
    let (sn1, sn2) = (leaf_node(&sha(&[&s1])), leaf_node(&sha(&[&s2])));
    let stake_root = join(&sn1, &sn2);
    let l1 = meta_leaf(&w1, &v1, &stake_root, 1_200);
    let l2 = meta_leaf(&w2, &v2, &[9; 32], 50);
    let (mn1, mn2) = (leaf_node(&sha(&[&l1])), leaf_node(&sha(&[&l2])));
    let meta_root = join(&mn1, &mn2);
    let b1 = ballot([0x11; 32], [0; 32]);
    let b2 = ballot(meta_root, [0xab; 32]);
    let snap1 = S0 + 100;
    let bb1 = ballot_box(snap1);
    let prop7 = proposal(&gov, 7, &v1);
    p.watch(bb1);
    p.step("init_ballot_box: snapshot slot not after the clock", &[init_box(&pk, &prop7, true, S0, 7, &v1)], &payer, &[]);
    p.step("init_ballot_box: proposal of another seed (seeds::program)", &[init_box(&pk, &proposal(&gov, 8, &v1), true, snap1, 7, &v1)], &payer, &[]);
    p.step("init_ballot_box: proposal of this program, not the governance one", &[init_box(&pk, &Address::find_program_address(&[b"proposal", &7u64.to_le_bytes(), v1.as_ref()], &PROGRAM_ID).0, true, snap1, 7, &v1)], &payer, &[]);
    p.step("init_ballot_box: proposal not signing", &[init_box(&pk, &prop7, false, snap1, 7, &v1)], &payer, &[]);
    p.step("init_ballot_box (5 voters)", &[init_box(&pk, &prop7, true, snap1, 7, &v1)], &payer, &[]);
    p.step("init_ballot_box again (in use)", &[init_box(&xk, &prop7, true, snap1, 7, &v1)], &stranger, &[]);
    p.step("cast_vote before the snapshot slot", &[cast(&o[0], &bb1, &b1)], &ops[0], &[]);
    set_clock(p, S0 + 200, T0 + 10);
    p.step("cast_vote by a stranger", &[cast(&xk, &bb1, &b1)], &stranger, &[]);
    p.step("cast_vote with an empty root", &[cast(&o[0], &bb1, &ballot([0; 32], [7; 32]))], &ops[0], &[]);
    p.step("cast_vote: operator 1 for ballot 1", &[cast(&o[0], &bb1, &b1)], &ops[0], &[]);
    p.step("cast_vote: operator 1 again", &[cast(&o[0], &bb1, &b2)], &ops[0], &[]);
    p.step("cast_vote: operator 3 for ballot 2", &[cast(&o[2], &bb1, &b2)], &ops[2], &[]);
    p.step("remove_vote: operator 4 has not voted", &[uncast(&o[3], &bb1)], &ops[3], &[]);
    p.step("remove_vote by a stranger", &[uncast(&xk, &bb1)], &stranger, &[]);
    p.step("remove_vote: operator 1 (the first vote; its tally stays, at 0)", &[uncast(&o[0], &bb1)], &ops[0], &[]);
    p.step("cast_vote: operator 1 for ballot 2 (2/5, under 6000 bps)", &[cast(&o[0], &bb1, &b2)], &ops[0], &[]);
    p.step("finalize_ballot before consensus", &[finalize(&pk, snap1)], &payer, &[]);
    p.step("set_tie_breaker before expiry", &[tie_break(&tk, &bb1, &b1)], &tie, &[]);
    set_clock(p, S0 + 210, T0 + 20);
    p.step("cast_vote: operator 4 for ballot 2: consensus (3/5 = 6000 bps)", &[cast(&o[3], &bb1, &b2)], &ops[3], &[]);
    p.step("cast_vote: operator 5 for ballot 1 after consensus", &[cast(&o[4], &bb1, &b1)], &ops[4], &[]);
    p.step("remove_vote after consensus", &[uncast(&o[4], &bb1)], &ops[4], &[]);
    p.step("reset_ballot_box after consensus", &[reset(&tk, &bb1)], &tie, &[]);
    p.step("set_tie_breaker after consensus, before expiry", &[tie_break(&tk, &bb1, &b1)], &tie, &[]);
    p.step("finalize_ballot", &[finalize(&pk, snap1)], &payer, &[]);
    p.step("finalize_ballot again (in use)", &[finalize(&xk, snap1)], &stranger, &[]);

    // --- ballot box 2: 64 voters, 64 tallies (and a 65th), a reset, then the tie-breaker ---
    p.step("whitelist: remove the 5 operators", &[whitelist(&a2k, None, Some(&o))], &auth2, &[]);
    for (i, chunk) in vk.chunks(25).enumerate() {
        p.step(&format!("whitelist: add voters, part {}", i + 1), &[whitelist(&a2k, Some(chunk), None)], &auth2, &[]);
    }
    p.step("whitelist: a 65th operator (VecFull)", &[whitelist(&a2k, Some(&[xk]), None)], &auth2, &[]);
    p.step("whitelist: a known one again (no change, still 64)", &[whitelist(&a2k, Some(&vk[..1]), None)], &auth2, &[]);
    set_clock(p, S0 + 250, T0 + 30);
    let snap2 = S0 + 300;
    let bb2 = ballot_box(snap2);
    let prop9 = proposal(&gov, 9, &v2);
    p.watch(bb2);
    p.step("init_ballot_box (64 voters)", &[init_box(&pk, &prop9, true, snap2, 9, &v2)], &payer, &[]);
    set_clock(p, S0 + 400, T0 + 40);
    p.step("finalize_ballot without consensus", &[finalize(&pk, snap2)], &payer, &[]);
    p.step("reset_ballot_box by a stranger (has_one tie_breaker_admin)", &[reset(&xk, &bb2)], &stranger, &[]);
    p.step("reset_ballot_box with fewer than 64 tallies", &[reset(&tk, &bb2)], &tie, &[]);
    p.step("set_tie_breaker by a stranger (has_one)", &[tie_break(&xk, &bb2, &b1)], &stranger, &[]);
    // 64 votes for 64 different ballots: compared, without variants (they repeat the votes above)
    let variants = p.variants;
    p.variants = 0;
    for (i, v) in voters.iter().enumerate() {
        p.step(&format!("cast_vote: voter {} for ballot {}", i + 1, i + 1), &[cast(&vk[i], &bb2, &ballot([i as u8 + 1; 32], [0; 32]))], v, &[]);
    }
    p.variants = variants;
    p.step("remove_vote: voter 1 (64 tallies stay)", &[uncast(&vk[0], &bb2)], &voters[0], &[]);
    p.step("cast_vote: voter 1 for a 65th ballot (VecFull)", &[cast(&vk[0], &bb2, &ballot([0xee; 32], [0; 32]))], &voters[0], &[]);
    p.step("reset_ballot_box with 64 tallies", &[reset(&tk, &bb2)], &tie, &[]);
    p.step("cast_vote after the reset: voter 2 for ballot 2", &[cast(&vk[1], &bb2, &b2)], &voters[1], &[]);
    p.step("cast_vote after the reset: voter 1 for ballot 1", &[cast(&vk[0], &bb2, &b1)], &voters[0], &[]);
    // the vote expires at T0 + 30 + DURATION
    set_clock(p, S0 + 500, T0 + 30 + DURATION);
    p.step("cast_vote at expiry", &[cast(&vk[2], &bb2, &b2)], &voters[2], &[]);
    p.step("remove_vote at expiry", &[uncast(&vk[1], &bb2)], &voters[1], &[]);
    p.step("reset_ballot_box at expiry", &[reset(&tk, &bb2)], &tie, &[]);
    p.step("set_tie_breaker", &[tie_break(&tk, &bb2, &ballot([0x33; 32], [0x44; 32]))], &tie, &[]);
    p.step("set_tie_breaker again (consensus reached)", &[tie_break(&tk, &bb2, &b1)], &tie, &[]);
    p.step("finalize_ballot (tie-breaker)", &[finalize(&pk, snap2)], &payer, &[]);

    // --- Merkle proofs, against ballot box 1's consensus (its root is the meta tree's) ---
    let (cr1, cr2) = (consensus(snap1), consensus(snap2));
    let (mp1, mp2) = (proof_account(&cr1, &v1), proof_account(&cr1, &v2));
    p.watch(mp1);
    p.watch(mp2);
    let now = T0 + 30 + DURATION;
    p.step("init_meta_merkle_proof: the other leaf's proof", &[init_proof(&pk, &cr1, &l1, &v1, &[mn1], now + 100)], &payer, &[]);
    p.step("init_meta_merkle_proof: no proof", &[init_proof(&pk, &cr1, &l1, &v1, &[], now + 100)], &payer, &[]);
    p.step("init_meta_merkle_proof: a proof one node too long", &[init_proof(&pk, &cr1, &l1, &v1, &[mn2, mn1], now + 100)], &payer, &[]);
    p.step("init_meta_merkle_proof: against the tie-breaker's consensus", &[init_proof(&pk, &cr2, &l1, &v1, &[mn2], now + 100)], &payer, &[]);
    p.step("init_meta_merkle_proof: leaf 1", &[init_proof(&pk, &cr1, &l1, &v1, &[mn2], now + 100)], &payer, &[]);
    p.step("init_meta_merkle_proof: leaf 1 again (in use)", &[init_proof(&xk, &cr1, &l1, &v1, &[mn2], now + 100)], &stranger, &[]);
    p.step("init_meta_merkle_proof: leaf 2, closable now", &[init_proof(&xk, &cr1, &l2, &v2, &[mn1], now - 1)], &stranger, &[]);
    p.step("verify_merkle_proof: the meta leaf alone", &[verify(&mp1, &cr1, None, None)], &payer, &[]);
    p.step("verify_merkle_proof: a stake proof without its leaf", &[verify(&mp1, &cr1, Some(&[sn2]), None)], &payer, &[]);
    p.step("verify_merkle_proof: a stake leaf without its proof", &[verify(&mp1, &cr1, None, Some(&s1))], &payer, &[]);
    p.step("verify_merkle_proof: stake leaf 1", &[verify(&mp1, &cr1, Some(&[sn2]), Some(&s1))], &payer, &[]);
    p.step("verify_merkle_proof: stake leaf 2", &[verify(&mp1, &cr1, Some(&[sn1]), Some(&s2))], &payer, &[]);
    p.step("verify_merkle_proof: stake leaf 2 with leaf 1's proof", &[verify(&mp1, &cr1, Some(&[sn2]), Some(&s2))], &payer, &[]);
    p.step("verify_merkle_proof: an empty stake proof", &[verify(&mp1, &cr1, Some(&[]), Some(&s1))], &payer, &[]);
    p.step("verify_merkle_proof: leaf 2's account (another stake root)", &[verify(&mp2, &cr1, Some(&[sn2]), Some(&s1))], &payer, &[]);
    p.step("verify_merkle_proof: the other consensus (has_one)", &[verify(&mp1, &cr2, None, None)], &payer, &[]);
    p.step("close_meta_merkle_proof to another payer (has_one)", &[close(&xk, true, &mp1)], &stranger, &[]);
    p.step("close_meta_merkle_proof unsigned, before its time (require_gte)", &[close(&pk, false, &mp1)], &stranger, &[]);
    p.step("close_meta_merkle_proof signed by its payer", &[close(&pk, true, &mp1)], &payer, &[]);
    p.step("close_meta_merkle_proof unsigned, after its time", &[close(&xk, false, &mp2)], &payer, &[]);
    p.step("verify_merkle_proof: a closed proof", &[verify(&mp1, &cr1, None, None)], &payer, &[]);
}
