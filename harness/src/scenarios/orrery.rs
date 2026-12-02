//! orrery (orrery-node/orrery @6c04e0f, Anchor 1.2.0, MIT): every instruction, from a fresh
//! deployment. Its mainnet history (blind trial, docs/blind/orrery) exercises 8 of the 16
//! instructions; this scenario adds the other 8 (`set_params`, `propose_admin`, `accept_admin`,
//! `update_provider`, `attest`, `bond`, `unbond`, `withdraw_bond`) and the error paths of all of
//! them: bounds, signers, a moved endpoint (`String` of another length), a Token-2022 bond mint,
//! the unbonding delay, and vouchers signed by the right key, the wrong key, or over other bytes.

use {
    crate::{anchor::*, spl::*, Pair},
    solana_address::{address, Address},
    solana_clock::Clock,
    solana_instruction::Instruction,
    solana_keypair::Keypair,
    solana_signer::Signer,
};

pub const PROGRAM_ID: Address = address!("7UHevY47LgbJv9hz4iymecR8FURy27jX55KYb1sxytZS");
const LOADER: Address = address!("BPFLoaderUpgradeab1e11111111111111111111111");
const ED25519: Address = address!("Ed25519SigVerify111111111111111111111111111");
const IX_SYSVAR: Address = address!("Sysvar1nstructions1111111111111111111111111");
const T0: i64 = 1_764_000_000;

fn kp(n: u8) -> Keypair {
    Keypair::new_from_array([n; 32])
}

fn pda(seeds: &[&[u8]]) -> Address {
    Address::find_program_address(seeds, &PROGRAM_ID).0
}

fn config() -> Address {
    pda(&[b"config"])
}

fn provider_of(authority: &Address) -> Address {
    pda(&[b"provider", authority.as_ref()])
}

fn channel_of(payer: &Address, provider: &Address, id: u64) -> Address {
    pda(&[b"channel", payer.as_ref(), provider.as_ref(), &id.to_le_bytes()])
}

fn params(grace: i64, unbond: i64, min_deposit: u64) -> Vec<u8> {
    let mut d = grace.to_le_bytes().to_vec();
    d.extend_from_slice(&unbond.to_le_bytes());
    d.extend_from_slice(&min_deposit.to_le_bytes());
    d
}

fn borsh_string(s: &str) -> Vec<u8> {
    let mut d = (s.len() as u32).to_le_bytes().to_vec();
    d.extend_from_slice(s.as_bytes());
    d
}

fn initialize(admin: &Address, settle: &Address, args: Vec<u8>) -> Instruction {
    let pd = Address::find_program_address(&[PROGRAM_ID.as_ref()], &LOADER).0;
    ix(PROGRAM_ID, "initialize", &args, vec![ws(*admin), r(PROGRAM_ID), r(pd), w(config()), r(*settle), r(SYSTEM_ID)])
}

fn admin_only(name: &str, admin: &Address, args: &[u8]) -> Instruction {
    ix(PROGRAM_ID, name, args, vec![rs(*admin), w(config())])
}

fn set_bond_mint(admin: &Address, mint: &Address) -> Instruction {
    ix(PROGRAM_ID, "set_bond_mint", &[], vec![rs(*admin), w(config()), r(*mint)])
}

fn accept_admin(who: &Address) -> Instruction {
    ix(PROGRAM_ID, "accept_admin", &[], vec![rs(*who), w(config())])
}

fn register(authority: &Address, node: &Address, endpoint: &str, manifest: [u8; 32]) -> Instruction {
    let mut args = node.as_ref().to_vec();
    args.extend_from_slice(&borsh_string(endpoint));
    args.extend_from_slice(&manifest);
    ix(PROGRAM_ID, "register_provider", &args, vec![ws(*authority), w(config()), w(provider_of(authority)), r(SYSTEM_ID)])
}

fn update(authority: &Address, node: Option<&Address>, endpoint: Option<&str>, manifest: Option<[u8; 32]>, active: Option<bool>) -> Instruction {
    let mut args = vec![];
    match node {
        Some(k) => {
            args.push(1);
            args.extend_from_slice(k.as_ref());
        }
        None => args.push(0),
    }
    match endpoint {
        Some(e) => {
            args.push(1);
            args.extend_from_slice(&borsh_string(e));
        }
        None => args.push(0),
    }
    match manifest {
        Some(h) => {
            args.push(1);
            args.extend_from_slice(&h);
        }
        None => args.push(0),
    }
    match active {
        Some(a) => args.extend_from_slice(&[1, a as u8]),
        None => args.push(0),
    }
    ix(PROGRAM_ID, "update_provider", &args, vec![rs(*authority), w(provider_of(authority))])
}

fn attest(signer: &Address, provider: &Address, kind: u8, report: [u8; 32], key: [u8; 32], expires_at: i64) -> Instruction {
    let mut args = vec![kind];
    args.extend_from_slice(&[kind.wrapping_mul(7); 48]);
    args.extend_from_slice(&report);
    args.extend_from_slice(&key);
    args.extend_from_slice(&expires_at.to_le_bytes());
    ix(PROGRAM_ID, "attest", &args, vec![rs(*signer), w(*provider)])
}

struct Bond {
    authority: Address,
    mint: Address,
    tp: Address,
}

impl Bond {
    fn provider(&self) -> Address {
        provider_of(&self.authority)
    }
    fn vault(&self) -> Address {
        ata(&self.provider(), &self.mint, &self.tp)
    }
    fn wallet_tokens(&self) -> Address {
        ata(&self.authority, &self.mint, &self.tp)
    }
    fn bond(&self, amount: u64) -> Instruction {
        ix(PROGRAM_ID, "bond", &amount.to_le_bytes(), vec![
            ws(self.authority), r(config()), w(self.provider()), r(self.mint), w(self.wallet_tokens()), w(self.vault()),
            r(self.tp), r(ATA_ID), r(SYSTEM_ID),
        ])
    }
    fn unbond(&self, amount: u64) -> Instruction {
        ix(PROGRAM_ID, "unbond", &amount.to_le_bytes(), vec![rs(self.authority), r(config()), w(self.provider())])
    }
    fn withdraw(&self) -> Instruction {
        ix(PROGRAM_ID, "withdraw_bond", &[], vec![
            ws(self.authority), r(config()), w(self.provider()), r(self.mint), w(self.wallet_tokens()), w(self.vault()),
            r(self.tp), r(ATA_ID), r(SYSTEM_ID),
        ])
    }
}

struct Chan {
    payer: Address,
    provider: Address,
    provider_authority: Address,
    id: u64,
    mint: Address,
}

impl Chan {
    fn key(&self) -> Address {
        channel_of(&self.payer, &self.provider, self.id)
    }
    fn vault(&self) -> Address {
        ata(&self.key(), &self.mint, &TOKEN_ID)
    }
    fn payer_tokens(&self) -> Address {
        ata(&self.payer, &self.mint, &TOKEN_ID)
    }
    fn open(&self, deposit: u64, session: &Address) -> Instruction {
        let mut args = self.id.to_le_bytes().to_vec();
        args.extend_from_slice(&deposit.to_le_bytes());
        args.extend_from_slice(session.as_ref());
        ix(PROGRAM_ID, "open_channel", &args, vec![
            ws(self.payer), w(config()), w(self.provider), w(self.key()), r(self.mint), w(self.payer_tokens()), w(self.vault()),
            r(TOKEN_ID), r(ATA_ID), r(SYSTEM_ID),
        ])
    }
    fn top_up(&self, amount: u64) -> Instruction {
        ix(PROGRAM_ID, "top_up", &amount.to_le_bytes(), vec![rs(self.payer), w(self.key()), r(self.mint), w(self.payer_tokens()), w(self.vault()), r(TOKEN_ID)])
    }
    fn redeem(&self, caller: &Address, cumulative: u64, usage: [u8; 32]) -> Instruction {
        let mut args = cumulative.to_le_bytes().to_vec();
        args.extend_from_slice(&usage);
        ix(PROGRAM_ID, "redeem", &args, vec![
            ws(*caller), w(config()), w(self.provider), w(self.key()), r(self.mint), w(self.vault()), r(self.provider_authority),
            w(ata(&self.provider_authority, &self.mint, &TOKEN_ID)), r(IX_SYSVAR), r(TOKEN_ID), r(ATA_ID), r(SYSTEM_ID),
        ])
    }
    fn request_close(&self, who: &Address) -> Instruction {
        ix(PROGRAM_ID, "request_close", &[], vec![rs(*who), r(config()), w(self.key())])
    }
    fn close(&self, closer: &Address) -> Instruction {
        ix(PROGRAM_ID, "close_channel", &[], vec![
            ws(*closer), r(self.provider), w(self.key()), w(self.payer), r(self.mint), w(self.vault()), w(self.payer_tokens()),
            r(TOKEN_ID), r(ATA_ID), r(SYSTEM_ID),
        ])
    }
}

/// The 88 bytes a session key signs (`voucher::voucher_message`).
fn voucher(channel: &Address, cumulative: u64, usage: &[u8; 32]) -> Vec<u8> {
    let mut m = b"orrery/voucher/1".to_vec();
    m.extend_from_slice(channel.as_ref());
    m.extend_from_slice(&cumulative.to_le_bytes());
    m.extend_from_slice(usage);
    m
}

/// An ed25519 precompile instruction with one signature, every offset into itself.
fn ed25519(key: &Keypair, message: &[u8]) -> Instruction {
    let sig = key.sign_message(message);
    let (pk_at, sig_at, msg_at) = (16u16, 48u16, 112u16);
    let mut d = vec![1u8, 0];
    for v in [sig_at, u16::MAX, pk_at, u16::MAX, msg_at, message.len() as u16, u16::MAX] {
        d.extend_from_slice(&v.to_le_bytes());
    }
    d.extend_from_slice(key.pubkey().as_ref());
    d.extend_from_slice(sig.as_ref());
    d.extend_from_slice(message);
    raw_ix(ED25519, d, vec![])
}

fn set_time(p: &mut Pair, t: i64) {
    p.both(|s| {
        let mut c = s.get_sysvar::<Clock>();
        c.unix_timestamp = t;
        s.set_sysvar(&c);
    });
}

pub fn run(p: &mut Pair) {
    let admin = kp(1);
    let prov = kp(2);
    let node = kp(3);
    let user = kp(4);
    let session = kp(5);
    let stranger = kp(6);
    let admin2 = kp(7);
    let prov2 = kp(8);
    for k in [&admin, &prov, &node, &user, &session, &stranger, &admin2, &prov2] {
        p.airdrop(&k.pubkey(), 100_000_000_000);
    }
    let (ak, pk, nk, uk, sk, xk, a2k, p2k) =
        (admin.pubkey(), prov.pubkey(), node.pubkey(), user.pubkey(), session.pubkey(), stranger.pubkey(), admin2.pubkey(), prov2.pubkey());
    set_time(p, T0);
    // the program's upgrade authority is `admin` (LiteSVM deploys it with none)
    p.both(|s| {
        let pd = Address::find_program_address(&[PROGRAM_ID.as_ref()], &LOADER).0;
        let mut acc = s.get_account(&pd).unwrap();
        acc.data[12] = 1;
        acc.data[13..45].copy_from_slice(ak.as_ref());
        s.set_account(pd, acc).unwrap();
    });
    // the settlement mint (classic Token, 6 decimals) and a Token-2022 bond mint (9 decimals)
    let settle = kp(20).pubkey();
    let bond_mint = kp(21).pubkey();
    let other = kp(22).pubkey();
    for m in [settle, other] {
        let acc = account(&p.a, TOKEN_ID, mint_data(&xk, 1_000_000_000, 6));
        p.set_account(m, acc);
    }
    let acc = account(&p.a, TOKEN_2022_ID, mint_data(&xk, 1_000_000_000, 9));
    p.set_account(bond_mint, acc);
    for (who, mint, amt) in [(uk, settle, 50_000_000u64), (xk, settle, 50_000_000), (pk, settle, 1_000), (uk, other, 50_000_000)] {
        let acc = account(&p.a, TOKEN_ID, token_account_data(&mint, &who, amt));
        p.set_account(ata(&who, &mint, &TOKEN_ID), acc);
    }
    for (who, amt) in [(pk, 1_000_000u64), (p2k, 1_000_000)] {
        let acc = account(&p.a, TOKEN_2022_ID, token_account_data(&bond_mint, &who, amt));
        p.set_account(ata(&who, &bond_mint, &TOKEN_2022_ID), acc);
    }
    let (pv, pv2) = (provider_of(&pk), provider_of(&p2k));
    for k in [config(), pv, pv2, ata(&pv, &bond_mint, &TOKEN_2022_ID), ata(&pk, &settle, &TOKEN_ID), ata(&nk, &settle, &TOKEN_ID)] {
        p.watch(k);
    }

    // --- initialize (only the upgrade authority), set_params ---
    p.step("initialize by a stranger (NotUpgradeAuthority)", &[initialize(&xk, &settle, params(600, 3600, 1000))], &stranger, &[]);
    p.step("initialize, grace 599 s (BadParams)", &[initialize(&ak, &settle, params(599, 3600, 1000))], &admin, &[]);
    p.step("initialize, unbond 30 d + 1 s (BadParams)", &[initialize(&ak, &settle, params(600, 30 * 86_400 + 1, 1000))], &admin, &[]);
    p.step("initialize, min deposit 0 (BadParams)", &[initialize(&ak, &settle, params(600, 3600, 0))], &admin, &[]);
    p.step("initialize", &[initialize(&ak, &settle, params(600, 3600, 1000))], &admin, &[]);
    p.step("initialize again", &[initialize(&ak, &settle, params(600, 3600, 1000))], &admin, &[]);
    p.step("set_params by a stranger (NotAdmin)", &[admin_only("set_params", &xk, &params(900, 7200, 10))], &stranger, &[]);
    p.step("set_params, grace 7 d + 1 s (BadParams)", &[admin_only("set_params", &ak, &params(7 * 86_400 + 1, 7200, 10))], &admin, &[]);
    p.step("set_params, unbond 3599 s (BadParams)", &[admin_only("set_params", &ak, &params(900, 3599, 10))], &admin, &[]);
    p.step("set_params 7 d / 30 d / 1 (the upper bounds)", &[admin_only("set_params", &ak, &params(7 * 86_400, 30 * 86_400, 1))], &admin, &[]);
    p.step("set_params 600 / 3600 / 1000", &[admin_only("set_params", &ak, &params(600, 3600, 1000))], &admin, &[]);

    // --- admin hand-over ---
    p.step("propose_admin by a stranger (NotAdmin)", &[admin_only("propose_admin", &xk, a2k.as_ref())], &stranger, &[]);
    p.step("accept_admin with no pending admin (NotAdmin)", &[accept_admin(&a2k)], &admin2, &[]);
    p.step("propose_admin admin2", &[admin_only("propose_admin", &ak, a2k.as_ref())], &admin, &[]);
    p.step("accept_admin by a stranger (NotAdmin)", &[accept_admin(&xk)], &stranger, &[]);
    p.step("accept_admin by admin2", &[accept_admin(&a2k)], &admin2, &[]);
    p.step("accept_admin by admin2 again (pending is now default)", &[accept_admin(&a2k)], &admin2, &[]);
    p.step("set_params by the old admin (NotAdmin)", &[admin_only("set_params", &ak, &params(600, 3600, 1000))], &admin, &[]);
    p.step("propose_admin back to admin, by admin2", &[admin_only("propose_admin", &a2k, ak.as_ref())], &admin2, &[]);
    p.step("propose_admin overwritten with the default key", &[admin_only("propose_admin", &a2k, Address::default().as_ref())], &admin2, &[]);
    p.step("propose_admin admin, again", &[admin_only("propose_admin", &a2k, ak.as_ref())], &admin2, &[]);
    p.step("accept_admin by admin", &[accept_admin(&ak)], &admin, &[]);

    // --- bond mint ---
    p.step("set_bond_mint by a stranger (NotAdmin)", &[set_bond_mint(&xk, &bond_mint)], &stranger, &[]);
    p.step("set_bond_mint, a token account as mint", &[set_bond_mint(&ak, &ata(&uk, &settle, &TOKEN_ID))], &admin, &[]);
    p.step("set_bond_mint (Token-2022)", &[set_bond_mint(&ak, &bond_mint)], &admin, &[]);
    p.step("set_bond_mint again (BondMintSet)", &[set_bond_mint(&ak, &settle)], &admin, &[]);

    // --- providers ---
    let m1 = [1u8; 32];
    let long = format!("https://{}", "a".repeat(112)); // 120 bytes
    for (name, e) in [
        ("empty endpoint", ""),
        ("ftp:// endpoint", "ftp://node.example"),
        ("endpoint with a space", "https://node .example"),
        ("endpoint with a non-ASCII byte", "https://nöde.example"),
        ("bare http:/", "http:/"),
    ] {
        p.step(&format!("register_provider, {name} (BadEndpoint)"), &[register(&pk, &nk, e, m1)], &prov, &[]);
    }
    p.step("register_provider, 121-byte endpoint (BadEndpoint)", &[register(&pk, &nk, &format!("{long}a"), m1)], &prov, &[]);
    p.step("register_provider, 120-byte endpoint", &[register(&pk, &nk, &long, m1)], &prov, &[]);
    p.step("register_provider again", &[register(&pk, &nk, "https://node.example", m1)], &prov, &[]);
    p.step("register_provider 2, http://", &[register(&p2k, &p2k, "http://b", [2; 32])], &prov2, &[]);

    // --- update_provider: every option, a moved endpoint ---
    p.step("update_provider by a stranger", &[update(&xk, None, None, None, Some(false))], &stranger, &[]);
    p.step("update_provider, nothing", &[update(&pk, None, None, None, None)], &prov, &[]);
    p.step("update_provider, shorter endpoint (fields after it move)", &[update(&pk, None, Some("https://n.example/v1"), None, None)], &prov, &[]);
    p.step("update_provider, the same manifest (no new sequence)", &[update(&pk, None, None, Some(m1), None)], &prov, &[]);
    p.step("update_provider, new manifest", &[update(&pk, None, None, Some([3; 32]), None)], &prov, &[]);
    p.step("update_provider, node key then a bad endpoint (all rolled back)", &[update(&pk, Some(&xk), Some("gopher://x"), None, None)], &prov, &[]);
    p.step("update_provider, everything, longer endpoint", &[update(&pk, Some(&nk), Some(&long), Some([4; 32]), Some(true))], &prov, &[]);
    p.step("update_provider, inactive", &[update(&pk, None, None, None, Some(false))], &prov, &[]);

    // --- attest ---
    let (rh, tk) = ([9u8; 32], [8u8; 32]);
    p.step("attest by a stranger (NotProvider)", &[attest(&xk, &pv, 1, rh, tk, T0 + 86_400)], &stranger, &[]);
    p.step("attest kind 4 (BadAttestation)", &[attest(&nk, &pv, 4, rh, tk, T0 + 86_400)], &node, &[]);
    p.step("attest, expiring now (BadAttestation)", &[attest(&nk, &pv, 1, rh, tk, T0)], &node, &[]);
    p.step("attest, expiring past 30 d (BadAttestation)", &[attest(&nk, &pv, 1, rh, tk, T0 + 30 * 86_400 + 1)], &node, &[]);
    p.step("attest, zero report hash (BadAttestation)", &[attest(&nk, &pv, 2, [0; 32], tk, T0 + 86_400)], &node, &[]);
    p.step("attest, zero TEE key (BadAttestation)", &[attest(&nk, &pv, 2, rh, [0; 32], T0 + 86_400)], &node, &[]);
    p.step("attest kind 3 by the node key, at 30 d", &[attest(&nk, &pv, 3, rh, tk, T0 + 30 * 86_400)], &node, &[]);
    p.step("attest kind 1 by the wallet", &[attest(&pk, &pv, 1, [5; 32], [6; 32], T0 + 3600)], &prov, &[]);
    p.step("attest kind 0 clears (bounds not checked)", &[attest(&pk, &pv, 0, [0; 32], [0; 32], 0)], &prov, &[]);
    p.step("attest, provider 2 by provider 1's node key (NotProvider)", &[attest(&nk, &pv2, 1, rh, tk, T0 + 60)], &node, &[]);

    // --- bonds (Token-2022 mint) ---
    let b1 = Bond { authority: pk, mint: bond_mint, tp: TOKEN_2022_ID };
    let b_wrong_mint = Bond { authority: pk, mint: settle, tp: TOKEN_ID };
    let b_wrong_tp = Bond { authority: pk, mint: bond_mint, tp: TOKEN_ID };
    p.step("bond 0 (ZeroAmount)", &[b1.bond(0)], &prov, &[]);
    p.step("bond with the settlement mint (has_one bond_mint)", &[b_wrong_mint.bond(10)], &prov, &[]);
    p.step("bond with the classic Token program (no such wallet account)", &[b_wrong_tp.bond(10)], &prov, &[]);
    p.step("bond more than the wallet holds", &[b1.bond(1_000_001)], &prov, &[]);
    p.step("bond 5000 (creates the vault)", &[b1.bond(5000)], &prov, &[]);
    p.step("bond 3000 (vault exists)", &[b1.bond(3000)], &prov, &[]);
    p.step("unbond 0 (ZeroAmount)", &[b1.unbond(0)], &prov, &[]);
    p.step("unbond more than bonded (InsufficientBond)", &[b1.unbond(8001)], &prov, &[]);
    p.step("withdraw_bond with nothing unbonding (ZeroAmount)", &[b1.withdraw()], &prov, &[]);
    p.step("unbond 2000", &[b1.unbond(2000)], &prov, &[]);
    set_time(p, T0 + 1800);
    p.step("unbond 1000 more (resets the delay)", &[b1.unbond(1000)], &prov, &[]);
    set_time(p, T0 + 3600 + 60);
    p.step("withdraw_bond before the reset delay (TooEarly)", &[b1.withdraw()], &prov, &[]);
    set_time(p, T0 + 1800 + 3600);
    p.step("withdraw_bond at the delay", &[b1.withdraw()], &prov, &[]);
    p.step("withdraw_bond again (ZeroAmount)", &[b1.withdraw()], &prov, &[]);
    p.step("unbond everything left", &[b1.unbond(5000)], &prov, &[]);

    // --- channels and vouchers ---
    let c = Chan { payer: uk, provider: pv, provider_authority: pk, id: 7, mint: settle };
    let c_bad_mint = Chan { payer: uk, provider: pv, provider_authority: pk, id: 8, mint: other };
    for k in [c.key(), c.vault(), c.payer_tokens()] {
        p.watch(k);
    }
    p.step("open_channel to an inactive provider (ProviderInactive)", &[c.open(10_000, &sk)], &user, &[]);
    p.step("update_provider, active again", &[update(&pk, None, None, None, Some(true))], &prov, &[]);
    p.step("open_channel below the minimum (DepositTooSmall)", &[c.open(999, &sk)], &user, &[]);
    p.step("open_channel, default session key (BadVoucher)", &[c.open(10_000, &Address::default())], &user, &[]);
    p.step("open_channel with another mint (WrongMint)", &[c_bad_mint.open(10_000, &sk)], &user, &[]);
    p.step("open_channel 10000", &[c.open(10_000, &sk)], &user, &[]);
    p.step("top_up 0 (ZeroAmount)", &[c.top_up(0)], &user, &[]);
    p.step("top_up 500", &[c.top_up(500)], &user, &[]);
    let u1 = [0x11u8; 32];
    p.step("redeem without a voucher (BadVoucher)", &[c.redeem(&nk, 1500, u1)], &node, &[]);
    p.step("redeem, voucher by the wrong key (BadVoucher)", &[ed25519(&stranger, &voucher(&c.key(), 1500, &u1)), c.redeem(&nk, 1500, u1)], &node, &[]);
    p.step("redeem, voucher over another usage hash (BadVoucher)", &[ed25519(&session, &voucher(&c.key(), 1500, &[0x12; 32])), c.redeem(&nk, 1500, u1)], &node, &[]);
    p.step("redeem 0 (NothingToRedeem)", &[ed25519(&session, &voucher(&c.key(), 0, &u1)), c.redeem(&nk, 0, u1)], &node, &[]);
    p.step("redeem 1500 (creates the payout account)", &[ed25519(&session, &voucher(&c.key(), 1500, &u1)), c.redeem(&nk, 1500, u1)], &node, &[]);
    p.step("redeem the same voucher (NothingToRedeem)", &[ed25519(&session, &voucher(&c.key(), 1500, &u1)), c.redeem(&nk, 1500, u1)], &node, &[]);
    let u2 = [0x22u8; 32];
    p.step(
        "redeem 4000, the check after another ed25519 instruction",
        &[ed25519(&stranger, b"unrelated"), ed25519(&session, &voucher(&c.key(), 4000, &u2)), c.redeem(&xk, 4000, u2)],
        &stranger,
        &[],
    );
    p.step("redeem past the deposit (pays the deposit)", &[ed25519(&session, &voucher(&c.key(), 99_999, &u2)), c.redeem(&nk, 99_999, u2)], &node, &[]);
    p.step("redeem with nothing left (NothingToRedeem)", &[ed25519(&session, &voucher(&c.key(), 100_000, &u2)), c.redeem(&nk, 100_000, u2)], &node, &[]);

    let c2 = Chan { payer: uk, provider: pv, provider_authority: pk, id: 9, mint: settle };
    for k in [c2.key(), c2.vault()] {
        p.watch(k);
    }
    p.step("open_channel 2, 20000", &[c2.open(20_000, &sk)], &user, &[]);
    p.step("request_close by a stranger (ConstraintSeeds: the seeds use the signer)", &[c2.request_close(&xk)], &stranger, &[]);
    p.step("close_channel by a stranger (NotPayer)", &[c2.close(&xk)], &stranger, &[]);
    p.step("close_channel by the payer before request_close (TooEarly)", &[c2.close(&uk)], &user, &[]);
    p.step("request_close", &[c2.request_close(&uk)], &user, &[]);
    p.step("request_close again (ChannelClosing)", &[c2.request_close(&uk)], &user, &[]);
    p.step("top_up a closing channel (ChannelClosing)", &[c2.top_up(1)], &user, &[]);
    let u3 = [0x33u8; 32];
    p.step("redeem during the grace period", &[ed25519(&session, &voucher(&c2.key(), 2500, &u3)), c2.redeem(&nk, 2500, u3)], &node, &[]);
    p.step("close_channel by the payer during the grace period (TooEarly)", &[c2.close(&uk)], &user, &[]);
    set_time(p, T0 + 1800 + 3600 + 600);
    p.step("close_channel by the payer after the grace period (refund)", &[c2.close(&uk)], &user, &[]);
    p.step("close_channel 1 by the provider's node key at once", &[c.close(&nk)], &node, &[]);
    let c3 = Chan { payer: uk, provider: pv, provider_authority: pk, id: 10, mint: settle };
    p.watch(c3.key());
    p.step("open_channel 3, 1000", &[c3.open(1000, &sk)], &user, &[]);
    p.step("close_channel 3 by the provider's wallet (full refund)", &[c3.close(&pk)], &prov, &[]);
}
