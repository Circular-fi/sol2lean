//! The token state the replay synthesizes (rules 20 and 21, `src/replay/tokens.rs`) against the
//! token programs it runs (LiteSVM's Token, Token-2022 and associated-token ELFs):
//! * the bytes the replay writes for a mint, a token account, a wrapped-SOL account and a
//!   Token-2022 associated token account are the bytes those programs write themselves;
//! * the fields the replay infers (mint authority, delegate, close authority, wrapped SOL's
//!   reserve) are the ones those programs then honour.
use {
    litesvm::LiteSVM,
    sol2lean_harness::spl::*,
    solana_account::Account,
    solana_address::Address,
    solana_instruction::{account_meta::AccountMeta, Instruction},
    solana_keypair::Keypair,
    solana_signer::Signer,
    solana_transaction::Transaction,
};

fn send(svm: &mut LiteSVM, payer: &Keypair, ix: Instruction, signers: &[&Keypair]) -> Result<(), String> {
    let mut all = vec![payer];
    all.extend_from_slice(signers);
    let tx = Transaction::new_signed_with_payer(&[ix], Some(&payer.pubkey()), &all, svm.latest_blockhash());
    let r = svm.send_transaction(tx).map(|_| ()).map_err(|e| format!("{:?} {:?}", e.err, e.meta.logs));
    svm.expire_blockhash();
    r
}

fn ix(program: Address, accounts: Vec<(Address, bool, bool)>, data: Vec<u8>) -> Instruction {
    Instruction {
        program_id: program,
        accounts: accounts.into_iter().map(|(pubkey, is_signer, is_writable)| AccountMeta { pubkey, is_signer, is_writable }).collect(),
        data,
    }
}

fn amount_ix(tag: u8, amount: u64) -> Vec<u8> {
    let mut d = vec![tag];
    d.extend_from_slice(&amount.to_le_bytes());
    d
}

fn blank(svm: &mut LiteSVM, owner: Address, len: usize, extra: u64) -> Address {
    let k = Address::new_unique();
    svm.set_account(k, Account { lamports: rent_exempt(svm, len) + extra, data: vec![0; len], owner, executable: false, rent_epoch: 0 }).unwrap();
    k
}

fn init_mint(svm: &mut LiteSVM, payer: &Keypair, program: Address, authority: &Address, decimals: u8) -> Address {
    let mint = blank(svm, program, 82, 0);
    let mut d = vec![20, decimals];
    d.extend_from_slice(authority.as_ref());
    d.push(0); // no freeze authority
    send(svm, payer, ix(program, vec![(mint, false, true)], d), &[]).unwrap();
    mint
}

#[test]
fn synthesized_bytes_are_the_programs_own() {
    let mut svm = LiteSVM::new();
    let payer = Keypair::new();
    svm.airdrop(&payer.pubkey(), 100_000_000_000).unwrap();
    let auth = Address::new_unique();
    let owner = Address::new_unique();
    for program in [TOKEN_ID, TOKEN_2022_ID] {
        // a mint: InitializeMint2
        let mint = init_mint(&mut svm, &payer, program, &auth, 6);
        let synth = MintState { mint_authority: Some(auth), supply: 0, decimals: 6, freeze_authority: None };
        assert_eq!(svm.get_account(&mint).unwrap().data, synth.pack(), "{program} mint");
        assert_eq!(MintState::unpack(&svm.get_account(&mint).unwrap()), Some(synth));
        // a token account: InitializeAccount3
        let acc = blank(&mut svm, program, 165, 0);
        let mut d = vec![18];
        d.extend_from_slice(owner.as_ref());
        send(&mut svm, &payer, ix(program, vec![(acc, false, true), (mint, false, false)], d), &[]).unwrap();
        let synth = TokenAccountState::new(mint, owner, 0);
        assert_eq!(svm.get_account(&acc).unwrap().data, synth.pack(false), "{program} account");
        assert_eq!(TokenAccountState::unpack(&svm.get_account(&acc).unwrap()), Some(synth));
    }
    // a Token-2022 associated token account: the associated-token program's Create
    let mint = init_mint(&mut svm, &payer, TOKEN_2022_ID, &auth, 6);
    let wallet = Address::new_unique();
    let at = ata(&wallet, &mint, &TOKEN_2022_ID);
    let create = ix(
        ATA_ID,
        vec![(payer.pubkey(), true, true), (at, false, true), (wallet, false, false), (mint, false, false), (SYSTEM_ID, false, false), (TOKEN_2022_ID, false, false)],
        vec![],
    );
    send(&mut svm, &payer, create, &[]).unwrap();
    let got = svm.get_account(&at).unwrap();
    assert_eq!(got.data, TokenAccountState::new(mint, wallet, 0).pack(true), "Token-2022 ATA with ImmutableOwner");
    // wrapped SOL: InitializeAccount3 on the native mint keeps the rent-exempt reserve aside
    let reserve = rent_exempt(&svm, 165);
    let wsol = blank(&mut svm, TOKEN_ID, 165, 1_000_000);
    let mut d = vec![18];
    d.extend_from_slice(owner.as_ref());
    send(&mut svm, &payer, ix(TOKEN_ID, vec![(wsol, false, true), (NATIVE_MINT, false, false)], d), &[]).unwrap();
    let mut synth = TokenAccountState::new(NATIVE_MINT, owner, 1_000_000);
    synth.is_native = Some(reserve);
    assert_eq!(svm.get_account(&wsol).unwrap().data, synth.pack(false), "wrapped SOL");
}

#[test]
fn inferred_fields_are_honoured() {
    let mut svm = LiteSVM::new();
    let payer = Keypair::new();
    svm.airdrop(&payer.pubkey(), 100_000_000_000).unwrap();
    let (auth, owner, delegate, closer) = (Keypair::new(), Keypair::new(), Keypair::new(), Keypair::new());
    for program in [TOKEN_ID, TOKEN_2022_ID] {
        let put = |svm: &mut LiteSVM, owner_prog: Address, data: Vec<u8>| {
            let k = Address::new_unique();
            svm.set_account(k, Account { lamports: rent_exempt(svm, data.len()), data, owner: owner_prog, executable: false, rent_epoch: 0 }).unwrap();
            k
        };
        // a synthesized mint whose authority was inferred from a MintTo: the MintTo succeeds
        let mint = put(&mut svm, program, MintState { mint_authority: Some(auth.pubkey()), supply: 500, decimals: 6, freeze_authority: None }.pack());
        let mut st = TokenAccountState::new(mint, owner.pubkey(), 500);
        st.delegate = Some(delegate.pubkey());
        st.delegated_amount = 100;
        let src = put(&mut svm, program, st.pack(false));
        let dst = put(&mut svm, program, TokenAccountState::new(mint, Address::new_unique(), 0).pack(false));
        send(&mut svm, &payer, ix(program, vec![(mint, false, true), (src, false, true), (auth.pubkey(), true, false)], amount_ix(7, 50)), &[&auth]).unwrap();
        let got = TokenAccountState::unpack(&svm.get_account(&src).unwrap()).unwrap();
        assert_eq!((got.amount, MintState::unpack(&svm.get_account(&mint).unwrap()).unwrap().supply), (550, 550));
        // a delegate inferred for what the transaction moves: the delegate transfers it, and the
        // delegation is used up (cleared at zero) as on chain
        let transfer = |amount: u64| {
            let mut d = amount_ix(12, amount);
            d.push(6);
            ix(program, vec![(src, false, true), (mint, false, false), (dst, false, true), (delegate.pubkey(), true, false)], d)
        };
        send(&mut svm, &payer, transfer(60), &[&delegate]).unwrap();
        assert_eq!(TokenAccountState::unpack(&svm.get_account(&src).unwrap()).unwrap().delegated_amount, 40);
        assert!(send(&mut svm, &payer, transfer(50), &[&delegate]).is_err(), "{program}: beyond the delegation");
        send(&mut svm, &payer, transfer(40), &[&delegate]).unwrap();
        assert_eq!(TokenAccountState::unpack(&svm.get_account(&src).unwrap()).unwrap().delegate, None);
        // a close authority inferred from a CloseAccount signed by someone other than the owner
        let mut st = TokenAccountState::new(mint, owner.pubkey(), 0);
        st.close_authority = Some(closer.pubkey());
        let empty = put(&mut svm, program, st.pack(false));
        let close = |by: &Keypair| ix(program, vec![(empty, false, true), (payer.pubkey(), false, true), (by.pubkey(), true, false)], vec![9]);
        assert!(send(&mut svm, &payer, close(&delegate), &[&delegate]).is_err());
        send(&mut svm, &payer, close(&closer), &[&closer]).unwrap();
        assert!(svm.get_account(&empty).is_none_or(|a| a.lamports == 0));
    }
    // wrapped SOL synthesized with its reserve: SyncNative counts the lamports above it, and the
    // owner's CloseAccount pays everything out
    let reserve = rent_exempt(&svm, 165);
    let mut st = TokenAccountState::new(NATIVE_MINT, owner.pubkey(), 1_000);
    st.is_native = Some(reserve);
    let wsol = Address::new_unique();
    svm.set_account(wsol, Account { lamports: reserve + 1_000 + 7_000, data: st.pack(false), owner: TOKEN_ID, executable: false, rent_epoch: 0 }).unwrap();
    send(&mut svm, &payer, ix(TOKEN_ID, vec![(wsol, false, true)], vec![17]), &[]).unwrap();
    assert_eq!(TokenAccountState::unpack(&svm.get_account(&wsol).unwrap()).unwrap().amount, 8_000);
    let dest = Address::new_unique();
    send(&mut svm, &payer, ix(TOKEN_ID, vec![(wsol, false, true), (dest, false, true), (owner.pubkey(), true, false)], vec![9]), &[&owner]).unwrap();
    assert_eq!(svm.get_account(&dest).unwrap().lamports, reserve + 8_000);
    // a Token-2022 ATA synthesized with ImmutableOwner: the owner cannot be reassigned
    let mint = init_mint(&mut svm, &payer, TOKEN_2022_ID, &auth.pubkey(), 6);
    let at = ata(&owner.pubkey(), &mint, &TOKEN_2022_ID);
    let data = TokenAccountState::new(mint, owner.pubkey(), 0).pack(true);
    svm.set_account(at, Account { lamports: rent_exempt(&svm, data.len()), data, owner: TOKEN_2022_ID, executable: false, rent_epoch: 0 }).unwrap();
    let mut d = vec![6, 2, 1];
    d.extend_from_slice(Address::new_unique().as_ref());
    let err = send(&mut svm, &payer, ix(TOKEN_2022_ID, vec![(at, false, true), (owner.pubkey(), true, false)], d), &[&owner]).unwrap_err();
    assert!(err.contains("Custom(34)") && err.contains("The owner authority cannot be changed"), "{err}"); // TokenError::ImmutableOwner
    // ... and the associated-token program accepts it as the wallet's ATA (CreateIdempotent)
    let create = ix(
        ATA_ID,
        vec![(payer.pubkey(), true, true), (at, false, true), (owner.pubkey(), false, false), (mint, false, false), (SYSTEM_ID, false, false), (TOKEN_2022_ID, false, false)],
        vec![1],
    );
    send(&mut svm, &payer, create, &[]).unwrap();
}
