//! Anchor instruction encoding: `sha256("global:<name>")[..8] ++ borsh(args)`.

use {
    sha2::{Digest, Sha256},
    solana_address::Address,
    solana_instruction::{account_meta::AccountMeta, Instruction},
};

pub fn disc(namespace: &str, name: &str) -> [u8; 8] {
    let h = Sha256::digest(format!("{namespace}:{name}").as_bytes());
    h[..8].try_into().unwrap()
}

pub fn ix(program: Address, name: &str, args: &[u8], metas: Vec<AccountMeta>) -> Instruction {
    let mut data = disc("global", name).to_vec();
    data.extend_from_slice(args);
    Instruction { program_id: program, accounts: metas, data }
}

pub fn raw_ix(program: Address, data: Vec<u8>, metas: Vec<AccountMeta>) -> Instruction {
    Instruction { program_id: program, accounts: metas, data }
}

pub fn w(k: Address) -> AccountMeta {
    AccountMeta::new(k, false)
}
pub fn ws(k: Address) -> AccountMeta {
    AccountMeta::new(k, true)
}
pub fn r(k: Address) -> AccountMeta {
    AccountMeta::new_readonly(k, false)
}
pub fn rs(k: Address) -> AccountMeta {
    AccountMeta::new_readonly(k, true)
}
