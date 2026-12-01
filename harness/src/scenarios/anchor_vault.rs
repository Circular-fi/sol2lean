//! anchor-vault: the happy path of MidTermDev/lean-Solana-client tests/anchor.lean, then one step
//! per validation path (signer, owner, discriminator, seeds, has_one, token constraints, mut,
//! duplicates, short data, unknown instruction, pre-funded PDA init).

use {
    crate::{anchor::*, spl::*, Pair},
    solana_address::{address, Address},
    solana_keypair::Keypair,
    solana_signer::Signer,
};

pub const PROGRAM_ID: Address = address!("7Ygt9ghxooFNu4aH8TbsNpvXVTZUxQx45Dm6dvYQHKYJ");

fn kp(n: u8) -> Keypair {
    Keypair::new_from_array([n; 32])
}

struct Who {
    owner: Keypair,
    mint: Address,
    vault: Address,
    vault_tokens: Address,
    owner_tokens: Address,
}

fn who(owner: Keypair, mint: Address) -> Who {
    let o = owner.pubkey();
    let vault = Address::find_program_address(&[b"vault", mint.as_ref(), o.as_ref()], &PROGRAM_ID).0;
    Who { vault, vault_tokens: ata(&vault, &mint, &TOKEN_ID), owner_tokens: ata(&o, &mint, &TOKEN_ID), owner, mint }
}

fn init_ix(x: &Who) -> solana_instruction::Instruction {
    ix(PROGRAM_ID, "initialize", &[], vec![
        ws(x.owner.pubkey()), r(x.mint), w(x.vault), w(x.vault_tokens), r(TOKEN_ID), r(ATA_ID), r(SYSTEM_ID),
    ])
}

fn move_ix(name: &str, x: &Who, amount: u64) -> solana_instruction::Instruction {
    ix(PROGRAM_ID, name, &amount.to_le_bytes(), vec![
        rs(x.owner.pubkey()), r(x.mint), w(x.vault), w(x.vault_tokens), w(x.owner_tokens), r(TOKEN_ID),
    ])
}

pub fn run(p: &mut Pair) {
    let mint_auth = kp(9);
    let mint = kp(8).pubkey();
    let owner = kp(1);
    let stranger = kp(2);
    let late = kp(3);
    let ro = kp(4);
    let x = who(owner.insecure_clone(), mint);
    let s = who(stranger.insecure_clone(), mint);
    let l = who(late.insecure_clone(), mint);
    let o = who(ro.insecure_clone(), mint);

    for k in [&owner, &stranger, &late, &ro, &mint_auth] {
        p.airdrop(&k.pubkey(), 10_000_000_000);
    }
    let mint_acc = account(&p.a, TOKEN_ID, mint_data(&mint_auth.pubkey(), 10_000_000, 6));
    p.set_account(mint, mint_acc);
    for (wallet, amt) in [(&owner, 5_000_000u64), (&stranger, 1_000_000), (&late, 1_000_000)] {
        let acc = account(&p.a, TOKEN_ID, token_account_data(&mint, &wallet.pubkey(), amt));
        p.set_account(ata(&wallet.pubkey(), &mint, &TOKEN_ID), acc);
    }
    for k in [x.vault, x.vault_tokens, s.vault, s.vault_tokens, l.vault, l.vault_tokens, o.vault, o.vault_tokens] {
        p.watch(k);
    }

    // --- happy path (tests/anchor.lean) ---
    p.step("initialize", &[init_ix(&x)], &owner, &[]);
    p.step("initialize again", &[init_ix(&x)], &owner, &[]);
    p.step("deposit 1500000", &[move_ix("deposit", &x, 1_500_000)], &owner, &[]);
    p.step("withdraw 400000", &[move_ix("withdraw", &x, 400_000)], &owner, &[]);
    p.step("withdraw 2000000 (TooMuch)", &[move_ix("withdraw", &x, 2_000_000)], &owner, &[]);
    p.step("deposit more than held (token error)", &[move_ix("deposit", &x, 9_000_000)], &owner, &[]);
    p.step("deposit u64::MAX", &[move_ix("deposit", &x, u64::MAX)], &owner, &[]);

    // --- signer / seeds / has_one ---
    let mut by_stranger = move_ix("withdraw", &x, 1);
    by_stranger.accounts[0] = rs(stranger.pubkey());
    by_stranger.accounts[4] = w(s.owner_tokens);
    p.step("withdraw by a stranger (seeds)", &[by_stranger], &stranger, &[]);

    let mut unsigned = move_ix("deposit", &x, 1);
    unsigned.accounts[0] = r(owner.pubkey());
    p.step("deposit, owner not signer", &[unsigned], &stranger, &[]);

    let mut wrong_ata = init_ix(&s);
    wrong_ata.accounts[3] = w(s.owner_tokens);
    p.step("initialize, vault_tokens not the vault's ATA", &[wrong_ata], &stranger, &[]);
    p.step("initialize stranger vault", &[init_ix(&s)], &stranger, &[]);
    let mut other_vault = move_ix("withdraw", &x, 1);
    other_vault.accounts[2] = w(s.vault);
    p.step("withdraw from another owner's vault", &[other_vault], &owner, &[]);

    // --- account types ---
    let mut mint_is_token = move_ix("deposit", &x, 1);
    mint_is_token.accounts[1] = r(x.owner_tokens);
    p.step("mint is a token account", &[mint_is_token], &owner, &[]);

    let mut vault_is_mint = move_ix("deposit", &x, 1);
    vault_is_mint.accounts[2] = w(mint);
    p.step("vault is the mint (wrong owner)", &[vault_is_mint], &owner, &[]);

    let mut vault_missing = move_ix("deposit", &x, 1);
    vault_missing.accounts[2] = w(l.vault);
    p.step("vault not initialized", &[vault_missing], &owner, &[]);

    let mut bad_prog = move_ix("deposit", &x, 1);
    bad_prog.accounts[5] = r(SYSTEM_ID);
    p.step("token program is System", &[bad_prog], &owner, &[]);

    // --- token constraints, mut, duplicates ---
    let mut swapped = move_ix("deposit", &x, 1);
    swapped.accounts[3] = w(x.owner_tokens);
    p.step("vault_tokens is the owner's account", &[swapped], &owner, &[]);

    let mut foreign_src = move_ix("deposit", &x, 1);
    foreign_src.accounts[4] = w(s.owner_tokens);
    p.step("owner_tokens belongs to the stranger", &[foreign_src], &owner, &[]);

    let mut dup = move_ix("deposit", &x, 1);
    dup.accounts[4] = w(x.vault_tokens);
    p.step("owner_tokens duplicates vault_tokens", &[dup], &owner, &[]);

    let mut ro_vault = move_ix("deposit", &x, 1);
    ro_vault.accounts[2] = r(x.vault);
    p.step("vault read-only (ConstraintMut)", &[ro_vault], &owner, &[]);

    // The fee payer is always writable, so the read-only payer must not pay the fee.
    let mut ro_owner_init = init_ix(&o);
    ro_owner_init.accounts[0] = rs(ro.pubkey());
    p.step("initialize, payer read-only (not fee payer)", &[ro_owner_init], &stranger, &[&ro]);
    let mut owner_not_signer_init = init_ix(&o);
    owner_not_signer_init.accounts[0] = w(ro.pubkey());
    p.step("initialize, owner not signer", &[owner_not_signer_init], &stranger, &[]);

    // --- instruction data ---
    let mut short_arg = move_ix("deposit", &x, 1);
    short_arg.data.truncate(12);
    p.step("deposit, 4-byte argument", &[short_arg], &owner, &[]);
    let mut extra_arg = move_ix("deposit", &x, 7);
    extra_arg.data.extend_from_slice(&[1, 2, 3]);
    p.step("deposit, trailing bytes", &[extra_arg], &owner, &[]);
    p.step("unknown discriminator", &[raw_ix(PROGRAM_ID, vec![1, 2, 3, 4, 5, 6, 7, 8], vec![])], &owner, &[]);
    p.step("data shorter than 8 bytes", &[raw_ix(PROGRAM_ID, vec![0xaf, 0xaf], vec![])], &owner, &[]);
    p.step("no data", &[raw_ix(PROGRAM_ID, vec![], vec![])], &owner, &[]);
    let mut few = move_ix("deposit", &x, 1);
    few.accounts.truncate(3);
    p.step("deposit with 3 accounts", &[few], &owner, &[]);
    let mut event_tag = 0x1d9acb512ea545e4u64.to_le_bytes().to_vec();
    event_tag.extend_from_slice(&[0; 8]);
    p.step("event-cpi tag", &[raw_ix(PROGRAM_ID, event_tag, vec![])], &owner, &[]);
    let mut idl_tag = 0x0a69e9a778bcf440u64.to_le_bytes().to_vec();
    idl_tag.push(0);
    p.step_ext("IDL instruction tag", &[raw_ix(PROGRAM_ID, idl_tag, vec![rs(owner.pubkey())])], &owner, &[],
        Some("IDL management instructions are not ported (IdlInstructionStub)"));

    // --- synthetic states (not reachable through this program; they exercise checks that
    //     only matter for forged or foreign accounts) ---
    for (n, label) in [(6u8, "foreign discriminator"), (7u8, "stored mint differs")] {
        let k = kp(n);
        p.airdrop(&k.pubkey(), 10_000_000_000);
        let acc = account(&p.a, TOKEN_ID, token_account_data(&mint, &k.pubkey(), 1_000_000));
        p.set_account(ata(&k.pubkey(), &mint, &TOKEN_ID), acc);
        let f = who(k.insecure_clone(), mint);
        let bump = Address::find_program_address(&[b"vault", mint.as_ref(), k.pubkey().as_ref()], &PROGRAM_ID).1;
        let mut data = crate::anchor::disc("account", "Vault").to_vec();
        data.extend_from_slice(k.pubkey().as_ref());
        data.extend_from_slice(if n == 7 { TOKEN_ID.as_ref() } else { mint.as_ref() });
        data.extend_from_slice(&0u64.to_le_bytes());
        data.push(bump);
        if n == 6 {
            data[0] ^= 0xff;
        }
        let acc = account(&p.a, PROGRAM_ID, data);
        p.set_account(f.vault, acc);
        let acc = account(&p.a, TOKEN_ID, token_account_data(&mint, &f.vault, 0));
        p.set_account(f.vault_tokens, acc);
        p.step(&format!("synthetic: vault with {label}"), &[move_ix("deposit", &f, 1)], &k, &[]);
    }

    // --- init on a pre-funded PDA (transfer + allocate + assign path) ---
    // 1_000_000 is above the 0-byte rent minimum but below the vault's: Anchor tops it up.
    // 5_000_000 is above the vault's minimum: no transfer, only allocate + assign.
    let rich = kp(5);
    p.airdrop(&rich.pubkey(), 10_000_000_000);
    let acc = account(&p.a, TOKEN_ID, token_account_data(&mint, &rich.pubkey(), 1_000_000));
    p.set_account(ata(&rich.pubkey(), &mint, &TOKEN_ID), acc);
    let rr = who(rich.insecure_clone(), mint);
    p.watch(rr.vault);
    p.watch(rr.vault_tokens);
    for (who_, payer, lamports) in [(&l, &late, 1_000_000u64), (&rr, &rich, 5_000_000)] {
        let fund = solana_instruction::Instruction {
            program_id: SYSTEM_ID,
            accounts: vec![ws(payer.pubkey()), w(who_.vault)],
            data: {
                let mut d = 2u32.to_le_bytes().to_vec();
                d.extend_from_slice(&lamports.to_le_bytes());
                d
            },
        };
        p.step(&format!("pre-fund vault with {lamports}"), &[fund], payer, &[]);
        p.step(&format!("initialize vault pre-funded {lamports}"), &[init_ix(who_)], payer, &[]);
        p.step(&format!("deposit 250000 (pre-funded {lamports})"), &[move_ix("deposit", who_, 250_000)], payer, &[]);
        p.step(&format!("withdraw all (pre-funded {lamports})"), &[move_ix("withdraw", who_, 250_000)], payer, &[]);
    }
}
