//! `sol_keccak256` from Lean (lean-svm patch 0001): `Ports.KeccakProbe` emits the Keccak-256 of
//! its instruction data; it must equal Rust's. Build the probe first:
//!   (cd ports && lake build Ports.KeccakProbe &&
//!    lake exe lean-svm build Ports.KeccakProbe Ports.KeccakProbe.entrypoint -o ../programs/elf/probe/keccak.so)
use {
    base64::Engine,
    litesvm::LiteSVM,
    sha3::{Digest, Keccak256},
    solana_address::Address,
    solana_instruction::Instruction,
    solana_keypair::Keypair,
    solana_signer::Signer,
    solana_transaction::Transaction,
};

#[test]
fn keccak_matches_rust() {
    let elf = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../programs/elf/probe/keccak.so")).expect("build the probe first");
    let mut svm = LiteSVM::new();
    let pid = Address::new_unique();
    svm.add_program(pid, &elf).unwrap();
    let payer = Keypair::new();
    svm.airdrop(&payer.pubkey(), 1_000_000_000).unwrap();
    for (i, data) in [vec![], b"1abc".to_vec(), vec![7u8; 300], (0..=255u8).collect()].into_iter().enumerate() {
        let ix = Instruction { program_id: pid, accounts: vec![], data: data.clone() };
        let tx = Transaction::new_signed_with_payer(&[ix], Some(&payer.pubkey()), &[&payer], svm.latest_blockhash());
        let meta = svm.send_transaction(tx).unwrap_or_else(|e| panic!("case {i}: {:?}", e.meta.logs));
        let line = meta.logs.iter().find_map(|l| l.strip_prefix("Program data: ")).expect("no event");
        let got = base64::engine::general_purpose::STANDARD.decode(line).unwrap();
        assert_eq!(got, Keccak256::digest(&data).to_vec(), "case {i}");
        svm.expire_blockhash();
    }
}
