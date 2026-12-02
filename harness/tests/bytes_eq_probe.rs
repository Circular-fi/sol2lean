//! `Sol2Lean.bytesEq` (`sol_memcmp_`) from Lean: `Ports.BytesEqProbe` compares the two halves of
//! its instruction data and emits 1 when they are equal; it must agree with Rust's `==` on slices,
//! for empty, short, word-sized and odd-length slices at unaligned addresses. Build the probe first:
//!   (cd ports && lake build Ports.BytesEqProbe &&
//!    lake exe lean-svm build Ports.BytesEqProbe Ports.BytesEqProbe.entrypoint -o ../programs/elf/probe/bytes_eq.so)
use {
    base64::Engine,
    litesvm::LiteSVM,
    solana_address::Address,
    solana_instruction::Instruction,
    solana_keypair::Keypair,
    solana_signer::Signer,
    solana_transaction::Transaction,
};

#[test]
fn bytes_eq_matches_rust() {
    let elf = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../programs/elf/probe/bytes_eq.so")).expect("build the probe first");
    let mut svm = LiteSVM::new();
    let pid = Address::new_unique();
    svm.add_program(pid, &elf).unwrap();
    let payer = Keypair::new();
    svm.airdrop(&payer.pubkey(), 1_000_000_000).unwrap();
    let mut cases: Vec<(Vec<u8>, Vec<u8>)> = vec![];
    for n in [0usize, 1, 7, 8, 9, 32, 33, 88, 120] {
        let a: Vec<u8> = (0..n).map(|i| (i * 37 + 11) as u8).collect();
        cases.push((a.clone(), a.clone()));
        for at in [0, n / 2, n.saturating_sub(1)] {
            if n > 0 {
                let mut b = a.clone();
                b[at] ^= 0x80;
                cases.push((a.clone(), b));
            }
        }
    }
    for (i, (a, b)) in cases.iter().enumerate() {
        let mut data = vec![a.len() as u8];
        data.extend_from_slice(a);
        data.extend_from_slice(b);
        let ix = Instruction { program_id: pid, accounts: vec![], data };
        let tx = Transaction::new_signed_with_payer(&[ix], Some(&payer.pubkey()), &[&payer], svm.latest_blockhash());
        let meta = svm.send_transaction(tx).unwrap_or_else(|e| panic!("case {i}: {:?}", e.meta.logs));
        let line = meta.logs.iter().find_map(|l| l.strip_prefix("Program data: ")).expect("no event");
        let got = base64::engine::general_purpose::STANDARD.decode(line).unwrap();
        assert_eq!(got, vec![(a == b) as u8], "case {i}: n = {}", a.len());
        svm.expire_blockhash();
    }
}
