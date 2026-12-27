//! What a cluster accepts when a program is upgraded to its port, and back (docs/upgrade/REPORT.md).

use {
    litesvm::LiteSVM,
    sol2lean_harness::upgrade::{program_data, upgrade},
    solana_address::{address, Address},
};

const PROGRAM: Address = address!("7Ygt9ghxooFNu4aH8TbsNpvXVTZUxQx45Dm6dvYQHKYJ");
/// SIMD-0500, active on mainnet, testnet and devnet: no deployment of SBPF v0, v1 or v2.
const NO_OLD_SBPF: Address = address!("B8JJXCy5amZyWG9r7EnUYLwzXSXTxG7GZ1qZ1qggo83g");

fn elf(path: &str) -> Vec<u8> {
    std::fs::read(format!("{}/../programs/elf/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

/// The program as mainnet has it: an Anchor ELF in SBPF v0, deployed before SIMD-0500. LiteSVM 0.18.2
/// does not list that feature among mainnet's yet.
fn deployed(simd_0500: bool) -> (LiteSVM, Vec<u8>, Vec<u8>) {
    let mut features = LiteSVM::mainnet_feature_set();
    if simd_0500 {
        features.activate(&NO_OLD_SBPF, 0);
    } else {
        features.deactivate(&NO_OLD_SBPF);
    }
    let mut svm = LiteSVM::new().with_feature_set(features).with_builtins();
    let (original, port) = (elf("v0/anchor_vault.so"), elf("stub/noop.so"));
    assert_eq!((original[48], port[48]), (0, 3), "SBPF versions");
    svm.add_program(PROGRAM, &original).unwrap();
    (svm, original, port)
}

#[test]
fn an_sbpf_v0_program_is_upgraded_but_does_not_come_back() {
    let (mut svm, original, port) = deployed(true);
    let size = svm.get_account(&program_data(&PROGRAM)).unwrap().data.len();
    upgrade(&mut svm, &PROGRAM, &port).unwrap();
    assert_eq!(svm.get_account(&program_data(&PROGRAM)).unwrap().data.len(), size, "ProgramData keeps its length");
    let refused = upgrade(&mut svm, &PROGRAM, &original).unwrap_err();
    assert!(refused.contains("InvalidAccountData"), "{refused}");
    // only an SBPF v3 build can take the port's place
    upgrade(&mut svm, &PROGRAM, &port).unwrap();
}

#[test]
fn simd_0500_alone_forbids_the_way_back() {
    let (mut svm, original, port) = deployed(false);
    upgrade(&mut svm, &PROGRAM, &port).unwrap();
    upgrade(&mut svm, &PROGRAM, &original).unwrap();
}
