//! token-swap (program-examples tokens/token-swap/anchor, Anchor 1.2.1, classic SPL Token):
//! the original tests (create, deposit ratios and minimums, one-sided reserves, swaps both ways,
//! withdraw everything) plus validation paths and u64/u128 extremes.

use {
    crate::{anchor::*, spl::*, Pair},
    solana_address::{address, Address},
    solana_instruction::Instruction,
    solana_keypair::Keypair,
    solana_signer::Signer,
};

pub const PROGRAM_ID: Address = address!("UPxp2moQFWsGqfFd3ynqG2W9mj9CTjH68NN2bYUAqV1");
const SUPPLY: u64 = 1_000_000_000_000;

fn kp(n: u8) -> Keypair {
    Keypair::new_from_array([n; 32])
}

fn pda(seeds: &[&[u8]]) -> Address {
    Address::find_program_address(seeds, &PROGRAM_ID).0
}

#[derive(Clone, Copy)]
struct Pool {
    amm: Address,
    mint_a: Address,
    mint_b: Address,
    pool: Address,
    auth: Address,
    lp: Address,
    pool_a: Address,
    pool_b: Address,
}

fn pool_keys(amm: Address, mint_a: Address, mint_b: Address) -> Pool {
    let pool = pda(&[amm.as_ref(), mint_a.as_ref(), mint_b.as_ref()]);
    let auth = pda(&[amm.as_ref(), mint_a.as_ref(), mint_b.as_ref(), b"authority"]);
    let lp = pda(&[amm.as_ref(), mint_a.as_ref(), mint_b.as_ref(), b"liquidity"]);
    Pool { amm, mint_a, mint_b, pool, auth, lp, pool_a: ata(&auth, &mint_a, &TOKEN_ID), pool_b: ata(&auth, &mint_b, &TOKEN_ID) }
}

fn create_amm(id: &Address, admin: &Address, payer: &Address, fee: u16) -> Instruction {
    let mut args = id.as_ref().to_vec();
    args.extend_from_slice(&fee.to_le_bytes());
    ix(PROGRAM_ID, "create_amm", &args, vec![w(pda(&[id.as_ref()])), r(*admin), ws(*payer), r(SYSTEM_ID)])
}

fn create_pool(p: &Pool, payer: &Address) -> Instruction {
    ix(PROGRAM_ID, "create_pool", &[], vec![
        r(p.amm), w(p.pool), r(p.auth), w(p.lp), r(p.mint_a), r(p.mint_b), w(p.pool_a), w(p.pool_b),
        ws(*payer), r(TOKEN_ID), r(ATA_ID), r(SYSTEM_ID),
    ])
}

fn deposit(p: &Pool, who: &Address, payer: &Address, a: u64, b: u64) -> Instruction {
    let mut args = a.to_le_bytes().to_vec();
    args.extend_from_slice(&b.to_le_bytes());
    ix(PROGRAM_ID, "deposit_liquidity", &args, vec![
        r(p.pool), r(p.auth), rs(*who), w(p.lp), r(p.mint_a), r(p.mint_b), w(p.pool_a), w(p.pool_b),
        w(ata(who, &p.lp, &TOKEN_ID)), w(ata(who, &p.mint_a, &TOKEN_ID)), w(ata(who, &p.mint_b, &TOKEN_ID)),
        ws(*payer), r(TOKEN_ID), r(ATA_ID), r(SYSTEM_ID),
    ])
}

fn withdraw(p: &Pool, who: &Address, payer: &Address, amount: u64) -> Instruction {
    ix(PROGRAM_ID, "withdraw_liquidity", &amount.to_le_bytes(), vec![
        r(p.amm), r(p.pool), r(p.auth), rs(*who), w(p.lp), w(p.mint_a), w(p.mint_b), w(p.pool_a), w(p.pool_b),
        w(ata(who, &p.lp, &TOKEN_ID)), w(ata(who, &p.mint_a, &TOKEN_ID)), w(ata(who, &p.mint_b, &TOKEN_ID)),
        ws(*payer), r(TOKEN_ID), r(ATA_ID), r(SYSTEM_ID),
    ])
}

fn swap_raw(p: &Pool, who: &Address, payer: &Address, swap_byte: u8, input: u64, min_out: u64) -> Instruction {
    let mut args = vec![swap_byte];
    args.extend_from_slice(&input.to_le_bytes());
    args.extend_from_slice(&min_out.to_le_bytes());
    ix(PROGRAM_ID, "swap_exact_tokens_for_tokens", &args, vec![
        r(p.amm), r(p.pool), r(p.auth), rs(*who), r(p.mint_a), r(p.mint_b), w(p.pool_a), w(p.pool_b),
        w(ata(who, &p.mint_a, &TOKEN_ID)), w(ata(who, &p.mint_b, &TOKEN_ID)),
        ws(*payer), r(TOKEN_ID), r(ATA_ID), r(SYSTEM_ID),
    ])
}

fn swap(p: &Pool, who: &Address, payer: &Address, a_to_b: bool, input: u64, min_out: u64) -> Instruction {
    swap_raw(p, who, payer, a_to_b as u8, input, min_out)
}

fn transfer(src: Address, dst: Address, owner: Address, amount: u64) -> Instruction {
    let mut d = vec![3u8];
    d.extend_from_slice(&amount.to_le_bytes());
    raw_ix(TOKEN_ID, d, vec![w(src), w(dst), rs(owner)])
}

pub fn run(p: &mut Pair) {
    let payer = kp(1);
    let admin = kp(2);
    let trader = kp(3);
    let whale = kp(4);
    let (pk, ak, tk, wk) = (payer.pubkey(), admin.pubkey(), trader.pubkey(), whale.pubkey());
    for k in [&payer, &admin, &trader, &whale] {
        p.airdrop(&k.pubkey(), 100_000_000_000);
    }
    let (ma, mb, mc) = (kp(11).pubkey(), kp(12).pubkey(), kp(13).pubkey());
    for m in [ma, mb, mc] {
        let acc = account(&p.a, TOKEN_ID, mint_data(&ak, 3 * SUPPLY, 6));
        p.set_account(m, acc);
        for (who, amt) in [(ak, SUPPLY), (tk, SUPPLY / 1000), (wk, SUPPLY / 1000)] {
            let acc = account(&p.a, TOKEN_ID, token_account_data(&m, &who, amt));
            p.set_account(ata(&who, &m, &TOKEN_ID), acc);
        }
    }
    let id = kp(20).pubkey();
    let id2 = kp(21).pubkey();
    let amm = pda(&[id.as_ref()]);
    let amm2 = pda(&[id2.as_ref()]);
    let pl = pool_keys(amm, ma, mb);
    let pl2 = pool_keys(amm, ma, mc);
    let same = pool_keys(amm, ma, ma);
    for q in [pl, pl2, same] {
        for k in [q.pool, q.auth, q.lp, q.pool_a, q.pool_b, ata(&ak, &q.lp, &TOKEN_ID), ata(&tk, &q.lp, &TOKEN_ID), ata(&wk, &q.lp, &TOKEN_ID)] {
            p.watch(k);
        }
    }
    p.watch(amm);
    p.watch(amm2);

    // --- create ---
    p.step("create_amm, fee 10000 (InvalidFee)", &[create_amm(&id, &ak, &pk, 10_000)], &payer, &[]);
    p.step("create_amm, fee 30", &[create_amm(&id, &ak, &pk, 30)], &payer, &[]);
    p.step("create_amm again", &[create_amm(&id, &ak, &pk, 30)], &payer, &[]);
    p.step("create_amm 2, fee 9999", &[create_amm(&id2, &ak, &pk, 9_999)], &payer, &[]);
    let mut short = create_amm(&id, &ak, &pk, 1);
    short.data.truncate(41);
    p.step("create_amm, 1-byte fee", &[short], &payer, &[]);
    p.step("create_pool, identical mints", &[create_pool(&same, &pk)], &payer, &[]);
    p.step("create_pool A/B", &[create_pool(&pl, &pk)], &payer, &[]);
    p.step("create_pool A/B again", &[create_pool(&pl, &pk)], &payer, &[]);
    let mut wrong_auth = create_pool(&pl2, &pk);
    wrong_auth.accounts[2] = r(pl.auth);
    p.step("create_pool A/C, authority of A/B", &[wrong_auth], &payer, &[]);
    p.step("create_pool A/C", &[create_pool(&pl2, &pk)], &payer, &[]);

    // --- deposits ---
    p.step("deposit at the locked minimum (100/100)", &[deposit(&pl, &ak, &pk, 100, 100)], &payer, &[&admin]);
    p.step("deposit below the minimum (99/99)", &[deposit(&pl, &ak, &pk, 99, 99)], &payer, &[&admin]);
    p.step("deposit 1e6 / 1e6 (creation)", &[deposit(&pl, &ak, &pk, 1_000_000, 1_000_000)], &payer, &[&admin]);
    p.step("deposit 5e5 / 5e5 (same ratio)", &[deposit(&pl, &ak, &pk, 500_000, 500_000)], &payer, &[&admin]);
    p.step("deposit 3e5 / 9e5 (limited by A)", &[deposit(&pl, &ak, &pk, 300_000, 900_000)], &payer, &[&admin]);
    p.step("deposit 9e5 / 1e5 (limited by B)", &[deposit(&pl, &ak, &pk, 900_000, 100_000)], &payer, &[&admin]);
    p.step("deposit 1 / 1 (rounds to 0 shares)", &[deposit(&pl, &ak, &pk, 1, 1)], &payer, &[&admin]);
    p.step("whale deposit u64::MAX / u64::MAX (clipped to balances)", &[deposit(&pl, &wk, &pk, u64::MAX, u64::MAX)], &payer, &[&whale]);
    p.step("trader deposit 1e5 / 3e5", &[deposit(&pl, &tk, &pk, 100_000, 300_000)], &payer, &[&trader]);
    p.step("one-sided: send 1000 A to the A/C pool", &[transfer(ata(&ak, &ma, &TOKEN_ID), pl2.pool_a, ak, 1_000)], &admin, &[]);
    p.step("deposit into one-sided reserves", &[deposit(&pl2, &ak, &pk, 1_000, 1_000)], &payer, &[&admin]);
    let mut swapped_mints = deposit(&pl, &ak, &pk, 10, 10);
    swapped_mints.accounts.swap(4, 5);
    p.step("deposit, mints swapped", &[swapped_mints], &payer, &[&admin]);
    let mut dup = deposit(&pl, &ak, &pk, 10, 10);
    dup.accounts[10] = w(ata(&ak, &ma, &TOKEN_ID));
    p.step("deposit, depositor B account = A account", &[dup], &payer, &[&admin]);
    let mut foreign = deposit(&pl, &ak, &pk, 10, 10);
    foreign.accounts[9] = w(ata(&tk, &ma, &TOKEN_ID));
    p.step("deposit from the trader's A account", &[foreign], &payer, &[&admin]);
    let mut extra = deposit(&pl, &ak, &pk, 7, 7);
    extra.data.truncate(20);
    p.step("deposit, 12-byte arguments", &[extra], &payer, &[&admin]);

    // --- swaps (trader has no LP / maybe no ATAs: init_if_needed) ---
    p.step("swap A→B 10000", &[swap(&pl, &tk, &pk, true, 10_000, 1)], &payer, &[&trader]);
    p.step("swap B→A 20000", &[swap(&pl, &tk, &pk, false, 20_000, 1)], &payer, &[&trader]);
    p.step("swap A→B, min output too high", &[swap(&pl, &tk, &pk, true, 10_000, 10_000)], &payer, &[&trader]);
    p.step("swap A→B more than held (clipped)", &[swap(&pl, &tk, &pk, true, u64::MAX, 0)], &payer, &[&trader]);
    p.step("swap B→A 0", &[swap(&pl, &tk, &pk, false, 0, 0)], &payer, &[&trader]);
    p.step("swap, bool byte = 2", &[swap_raw(&pl, &tk, &pk, 2, 10, 0)], &payer, &[&trader]);
    let mut other_amm = swap(&pl, &tk, &pk, true, 10, 0);
    other_amm.accounts[0] = r(amm2);
    p.step("swap with another AMM (has_one amm)", &[other_amm], &payer, &[&trader]);
    let mut bad_auth = swap(&pl, &tk, &pk, true, 10, 0);
    bad_auth.accounts[2] = r(pl2.auth);
    p.step("swap, pool authority of another pool", &[bad_auth], &payer, &[&trader]);
    let mut steal = swap(&pl, &tk, &pk, true, 10, 0);
    steal.accounts[9] = w(pl.pool_b);
    p.step("swap, trader B account = pool B account", &[steal], &payer, &[&trader]);
    let mut fake_pool_a = swap(&pl, &tk, &pk, true, 10, 0);
    fake_pool_a.accounts[6] = w(ata(&ak, &ma, &TOKEN_ID));
    p.step("swap, pool A account is the admin's", &[fake_pool_a], &payer, &[&trader]);
    let mut c_pool = swap(&pl2, &tk, &pk, true, 10, 0);
    c_pool.accounts[1] = r(pl.pool);
    p.step("swap, A/B pool with A/C accounts", &[c_pool], &payer, &[&trader]);

    // Deposits after the swaps: fees moved the ratio, so the two share counts differ by rounding.
    p.step("deposit after swaps 123457 / 987654", &[deposit(&pl, &ak, &pk, 123_457, 987_654)], &payer, &[&admin]);
    // Exactly at the pool ratio, with a remainder: `a * pb / pa == b` but `b * pa / pb < a`.
    let (pa, pb) = (token_amount(&p.get(&pl.pool_a).unwrap()), token_amount(&p.get(&pl.pool_b).unwrap()));
    let mut a = 1_000_003u64;
    while (a as u128 * pb as u128).is_multiple_of(pa as u128) {
        a += 1;
    }
    let b = (a as u128 * pb as u128 / pa as u128) as u64;
    p.step(&format!("deposit at the exact pool ratio {a} / {b}"), &[deposit(&pl, &ak, &pk, a, b)], &payer, &[&admin]);

    // --- withdraws ---
    p.step("withdraw 100000 LP", &[withdraw(&pl, &ak, &pk, 100_000)], &payer, &[&admin]);
    p.step("withdraw u64::MAX LP (u128 quotient truncated)", &[withdraw(&pl, &ak, &pk, u64::MAX)], &payer, &[&admin]);
    let lp_left = p.get(&ata(&ak, &pl.lp, &TOKEN_ID)).map(|a| token_amount(&a)).unwrap_or(0);
    p.step("withdraw more than held (+1)", &[withdraw(&pl, &ak, &pk, lp_left + 1)], &payer, &[&admin]);
    p.step("withdraw everything", &[withdraw(&pl, &ak, &pk, lp_left)], &payer, &[&admin]);
    let tlp = p.get(&ata(&tk, &pl.lp, &TOKEN_ID)).map(|a| token_amount(&a)).unwrap_or(0);
    p.step("trader withdraws everything", &[withdraw(&pl, &tk, &pk, tlp)], &payer, &[&trader]);
    let wlp = p.get(&ata(&wk, &pl.lp, &TOKEN_ID)).map(|a| token_amount(&a)).unwrap_or(0);
    p.step("whale withdraws everything", &[withdraw(&pl, &wk, &pk, wlp)], &payer, &[&whale]);
    p.step("swap on the drained pool", &[swap(&pl, &tk, &pk, true, 1_000, 0)], &payer, &[&trader]);
    p.step("deposit again 7e5 / 3e5", &[deposit(&pl, &ak, &pk, 700_000, 300_000)], &payer, &[&admin]);

    // --- instruction data ---
    p.step("unknown discriminator", &[raw_ix(PROGRAM_ID, vec![7; 8], vec![])], &payer, &[]);
    p.step("no data", &[raw_ix(PROGRAM_ID, vec![], vec![])], &payer, &[]);
}
