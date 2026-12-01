//! escrow (program-examples tokens/escrow/anchor, Anchor 1.2.1, Token-2022): the original tests
//! (make / take / refund / refund by non-maker), then one step per validation path.

use {
    crate::{anchor::*, spl::*, Pair},
    solana_address::{address, Address},
    solana_instruction::Instruction,
    solana_keypair::Keypair,
    solana_signer::Signer,
};

pub const PROGRAM_ID: Address = address!("3o3jk7aj2aGCGsbChkgeNdHcBmeEmGA7BtpnTXdVSgtr");
const TOK: Address = TOKEN_2022_ID;

fn kp(n: u8) -> Keypair {
    Keypair::new_from_array([n; 32])
}

fn ata22(wallet: &Address, mint: &Address) -> Address {
    ata(wallet, mint, &TOK)
}

fn offer_address(maker: &Address, id: u64) -> Address {
    Address::find_program_address(&[b"offer", maker.as_ref(), &id.to_le_bytes()], &PROGRAM_ID).0
}

/// Mint with 6 decimals owned by `authority`, and `amount` minted to the authority's ATA,
/// through real System / Token-2022 / ATA instructions.
fn mint_setup(mint: &Keypair, authority: &Keypair, amount: u64, lamports: u64) -> Vec<Instruction> {
    let a = authority.pubkey();
    let m = mint.pubkey();
    let mut create = 0u32.to_le_bytes().to_vec();
    create.extend_from_slice(&lamports.to_le_bytes());
    create.extend_from_slice(&82u64.to_le_bytes());
    create.extend_from_slice(TOK.as_ref());
    let mut init = vec![20u8, 6];
    init.extend_from_slice(a.as_ref());
    init.push(0);
    let mut mint_to = vec![7u8];
    mint_to.extend_from_slice(&amount.to_le_bytes());
    vec![
        raw_ix(SYSTEM_ID, create, vec![ws(a), ws(m)]),
        raw_ix(TOK, init, vec![w(m)]),
        ata_idempotent(&a, &a, &m),
        raw_ix(TOK, mint_to, vec![w(m), w(ata22(&a, &m)), rs(a)]),
    ]
}

fn ata_idempotent(payer: &Address, wallet: &Address, mint: &Address) -> Instruction {
    raw_ix(ATA_ID, vec![1], vec![ws(*payer), w(ata22(wallet, mint)), r(*wallet), r(*mint), r(SYSTEM_ID), r(TOK)])
}

struct Env {
    mint_a: Address,
    mint_b: Address,
}

fn make_offer(e: &Env, maker: &Address, id: u64, offered: u64, wanted: u64) -> Instruction {
    let offer = offer_address(maker, id);
    let mut args = id.to_le_bytes().to_vec();
    args.extend_from_slice(&offered.to_le_bytes());
    args.extend_from_slice(&wanted.to_le_bytes());
    ix(PROGRAM_ID, "make_offer", &args, vec![
        ws(*maker), r(e.mint_a), r(e.mint_b), w(ata22(maker, &e.mint_a)), w(offer),
        w(ata22(&offer, &e.mint_a)), r(ATA_ID), r(TOK), r(SYSTEM_ID),
    ])
}

fn take_offer(e: &Env, taker: &Address, maker: &Address, offer: Address) -> Instruction {
    ix(PROGRAM_ID, "take_offer", &[], vec![
        ws(*taker), w(*maker), r(e.mint_a), r(e.mint_b), w(ata22(taker, &e.mint_a)), w(ata22(taker, &e.mint_b)),
        w(ata22(maker, &e.mint_b)), w(offer), w(ata22(&offer, &e.mint_a)), r(ATA_ID), r(TOK), r(SYSTEM_ID),
    ])
}

fn refund_offer(e: &Env, maker: &Address, offer: Address) -> Instruction {
    ix(PROGRAM_ID, "refund_offer", &[], vec![
        ws(*maker), r(e.mint_a), w(ata22(maker, &e.mint_a)), w(offer), w(ata22(&offer, &e.mint_a)), r(TOK),
    ])
}

pub fn run(p: &mut Pair) {
    let alice = kp(1);
    let bob = kp(2);
    let carol = kp(3);
    let (ma, mb) = (kp(11), kp(12));
    for k in [&alice, &bob, &carol] {
        p.airdrop(&k.pubkey(), 10_000_000_000);
    }
    let e = Env { mint_a: ma.pubkey(), mint_b: mb.pubkey() };
    let (a, b, c) = (alice.pubkey(), bob.pubkey(), carol.pubkey());
    let mint_lamports = p.a.minimum_balance_for_rent_exemption(82);
    for k in [e.mint_a, e.mint_b, ata22(&a, &e.mint_a), ata22(&a, &e.mint_b), ata22(&b, &e.mint_a), ata22(&b, &e.mint_b),
        ata22(&c, &e.mint_a), ata22(&c, &e.mint_b)] {
        p.watch(k);
    }
    for id in 1..=12u64 {
        for m in [&a, &b] {
            let o = offer_address(m, id);
            p.watch(o);
            p.watch(ata22(&o, &e.mint_a));
        }
    }

    // --- setup through real instructions (both sides must agree here too) ---
    p.step("setup: mint A, 1e9 to alice", &mint_setup(&ma, &alice, 1_000_000_000, mint_lamports), &alice, &[&ma]);
    p.step("setup: mint B, 1e9 to bob", &mint_setup(&mb, &bob, 1_000_000_000, mint_lamports), &bob, &[&mb]);
    p.step("setup: carol empty ATA B", &[ata_idempotent(&c, &c, &e.mint_b)], &carol, &[]);

    // --- original tests ---
    p.step("make_offer 1", &[make_offer(&e, &a, 1, 1_000_000, 1_000_000)], &alice, &[]);
    p.step("make_offer 1 again", &[make_offer(&e, &a, 1, 1_000_000, 1_000_000)], &alice, &[]);
    p.step("take_offer 1 by bob (creates ATAs)", &[take_offer(&e, &b, &a, offer_address(&a, 1))], &bob, &[]);
    p.step("take_offer 1 again (offer closed)", &[take_offer(&e, &b, &a, offer_address(&a, 1))], &bob, &[]);
    p.step("make_offer 2", &[make_offer(&e, &a, 2, 500_000, 7)], &alice, &[]);
    p.step("refund_offer 2", &[refund_offer(&e, &a, offer_address(&a, 2))], &alice, &[]);
    p.step("make_offer 3", &[make_offer(&e, &a, 3, 300_000, 42)], &alice, &[]);
    p.step("refund_offer 3 by bob (non-maker)", &[refund_offer(&e, &b, offer_address(&a, 3))], &bob, &[]);

    // --- take_offer validation paths (offer 3 is open) ---
    let o3 = offer_address(&a, 3);
    p.step("take_offer by carol, no B tokens", &[take_offer(&e, &c, &a, o3)], &carol, &[]);
    let mut wrong_maker = take_offer(&e, &b, &a, o3);
    wrong_maker.accounts[1] = w(c);
    wrong_maker.accounts[6] = w(ata22(&c, &e.mint_b));
    p.step("take_offer, wrong maker", &[wrong_maker], &bob, &[]);
    let mut wrong_mint_b = take_offer(&e, &b, &a, o3);
    wrong_mint_b.accounts[3] = r(e.mint_a);
    p.step("take_offer, mint B replaced by mint A", &[wrong_mint_b], &bob, &[]);
    let mut dup = take_offer(&e, &b, &a, o3);
    dup.accounts[5] = w(ata22(&b, &e.mint_a));
    p.step("take_offer, taker B account = taker A account", &[dup], &bob, &[]);
    let mut bad_vault = take_offer(&e, &b, &a, o3);
    bad_vault.accounts[8] = w(ata22(&a, &e.mint_a));
    p.step("take_offer, vault is the maker's ATA", &[bad_vault], &bob, &[]);
    let mut ro_offer = take_offer(&e, &b, &a, o3);
    ro_offer.accounts[7] = r(o3);
    p.step("take_offer, offer read-only", &[ro_offer], &bob, &[]);
    let mut maker_is_offer = take_offer(&e, &b, &a, o3);
    maker_is_offer.accounts[1] = w(o3);
    p.step("take_offer, maker is the offer account", &[maker_is_offer], &bob, &[]);
    let mut classic = take_offer(&e, &b, &a, o3);
    classic.accounts[10] = r(TOKEN_ID);
    p.step("take_offer, classic token program", &[classic], &bob, &[]);
    // A third mint C held by bob: paying with C instead of B must hit `has_one = token_mint_b`.
    let mc = kp(13);
    p.watch(mc.pubkey());
    p.watch(ata22(&a, &mc.pubkey()));
    p.step("setup: mint C, 1e9 to bob", &mint_setup(&mc, &bob, 1_000_000_000, mint_lamports), &bob, &[&mc]);
    let mut pay_with_c = take_offer(&e, &b, &a, o3);
    pay_with_c.accounts[3] = r(mc.pubkey());
    pay_with_c.accounts[5] = w(ata22(&b, &mc.pubkey()));
    pay_with_c.accounts[6] = w(ata22(&a, &mc.pubkey()));
    p.step("take_offer paying with mint C (has_one mint B)", &[pay_with_c], &bob, &[]);
    // Refund into someone else's token account must hit the maker ATA constraint.
    let mut refund_to_bob = refund_offer(&e, &a, o3);
    refund_to_bob.accounts[2] = w(ata22(&b, &e.mint_a));
    p.step("refund_offer into bob's account", &[refund_to_bob], &alice, &[]);
    p.step("take_offer 3 by bob", &[take_offer(&e, &b, &a, o3)], &bob, &[]);

    // --- make_offer validation paths ---
    let mut short = make_offer(&e, &a, 4, 1, 1);
    short.data.truncate(28);
    p.step("make_offer, 20-byte arguments", &[short], &alice, &[]);
    let mut not_ata = make_offer(&e, &a, 4, 1, 1);
    let loose = kp(40).pubkey();
    p.watch(loose);
    let acc = account(&p.a, TOK, token_account_data(&e.mint_a, &a, 5));
    p.set_account(loose, acc);
    not_ata.accounts[3] = w(loose);
    p.step("make_offer, maker account not an ATA", &[not_ata], &alice, &[]);
    let mut seeds = make_offer(&e, &a, 4, 1, 1);
    seeds.accounts[4] = w(offer_address(&a, 5));
    p.step("make_offer, offer address of another id", &[seeds], &alice, &[]);
    let mut classic_mk = make_offer(&e, &a, 4, 1, 1);
    classic_mk.accounts[7] = r(TOKEN_ID);
    p.step("make_offer, classic token program", &[classic_mk], &alice, &[]);
    // Mint B owned by the classic Token program while token_program is Token-2022.
    let classic_mint = kp(41).pubkey();
    p.watch(classic_mint);
    let acc = account(&p.a, TOKEN_ID, mint_data(&b, 0, 6));
    p.set_account(classic_mint, acc);
    let mut classic_b = make_offer(&e, &a, 4, 1, 1);
    classic_b.accounts[2] = r(classic_mint);
    p.step("make_offer, mint B is a classic Token mint", &[classic_b], &alice, &[]);
    p.step("make_offer, more than held", &[make_offer(&e, &a, 6, u64::MAX, 1)], &alice, &[]);
    let mut b_signs = make_offer(&e, &a, 4, 1, 1);
    b_signs.accounts[0] = w(a);
    p.step("make_offer, maker not signer", &[b_signs], &bob, &[]);

    // --- pre-funded offer PDA (CreateAccountAllowPrefund path) ---
    for (id, lamports) in [(8u64, 1_000_000u64), (9, 5_000_000)] {
        let mut d = 2u32.to_le_bytes().to_vec();
        d.extend_from_slice(&lamports.to_le_bytes());
        p.step(&format!("pre-fund offer {id} with {lamports}"), &[raw_ix(SYSTEM_ID, d, vec![ws(a), w(offer_address(&a, id))])], &alice, &[]);
        p.step(&format!("make_offer {id} (pre-funded)"), &[make_offer(&e, &a, id, 10, 10)], &alice, &[]);
        p.step(&format!("refund_offer {id}"), &[refund_offer(&e, &a, offer_address(&a, id))], &alice, &[]);
    }

    // --- synthetic: an offer account with a foreign discriminator ---
    p.step("make_offer 10", &[make_offer(&e, &a, 10, 10, 10)], &alice, &[]);
    let o10 = offer_address(&a, 10);
    let mut forged = p.get(&o10).unwrap();
    forged.data[0] ^= 0xff;
    p.set_account(o10, forged);
    p.step("synthetic: refund an offer with a foreign discriminator", &[refund_offer(&e, &a, o10)], &alice, &[]);

    // --- instruction data ---
    p.step("unknown discriminator", &[raw_ix(PROGRAM_ID, vec![9; 8], vec![])], &alice, &[]);
    p.step("no data", &[raw_ix(PROGRAM_ID, vec![], vec![])], &alice, &[]);
}
