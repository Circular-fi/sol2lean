//! A program upgraded in place, by the upgradeable loader itself: the new ELF goes into a buffer,
//! then `Upgrade` verifies it under the cluster's rules and copies it over the old one. The program
//! keeps its id and its accounts, and here its `ProgramData` keeps the old ELF's length: a shorter ELF is
//! followed by zeros.

use {
    litesvm::LiteSVM,
    solana_account::Account,
    solana_address::{address, Address},
    solana_instruction::{AccountMeta, Instruction},
    solana_keypair::Keypair,
    solana_message::Message,
    solana_signer::Signer,
    solana_transaction::Transaction,
};

pub const LOADER: Address = address!("BPFLoaderUpgradeab1e11111111111111111111111");
const RENT: Address = address!("SysvarRent111111111111111111111111111111111");
const CLOCK: Address = address!("SysvarC1ock11111111111111111111111111111111");
/// Headers before the ELF: a buffer's (tag, authority), a `ProgramData`'s (tag, slot, authority).
const BUFFER_META: usize = 37;
const PROGRAMDATA_META: usize = 45;
/// Bytes of the ELF in one transaction.
const CHUNK: usize = 1000;

pub fn program_data(program: &Address) -> Address {
    Address::find_program_address(&[program.as_ref()], &LOADER).0
}

fn loader_ix(tag: u32, args: &[&[u8]], accounts: Vec<AccountMeta>) -> Instruction {
    let mut data = tag.to_le_bytes().to_vec();
    args.iter().for_each(|a| data.extend_from_slice(a));
    Instruction { program_id: LOADER, accounts, data }
}

/// The blockhash stays the same: the other side of a comparison sends none of these, and a program
/// may read it (durable nonces).
fn send(svm: &mut LiteSVM, ix: Instruction, by: &Keypair) -> Result<(), String> {
    let hash = svm.latest_blockhash();
    let tx = Transaction::new(&[by], Message::new_with_blockhash(&[ix], Some(&by.pubkey()), &hash), hash);
    svm.send_transaction(tx).map(|_| ()).map_err(|f| format!("{:?}: {}", f.err, f.meta.logs.join(" | ")))
}

/// Upgrade `program` to `elf`. LiteSVM deploys programs without an upgrade authority, and a scenario
/// may have set one: ours takes its place for the upgrade only. Two slots pass, as on a cluster: one
/// since the last deployment, one before the new version runs.
pub fn upgrade(svm: &mut LiteSVM, program: &Address, elf: &[u8]) -> Result<(), String> {
    let authority = Keypair::new_from_array([0xA7; 32]);
    // one buffer per upgrade: the same transactions would be refused the second time
    let mut seed = [0xA8; 32];
    seed[..8].copy_from_slice(&svm.get_sysvar::<solana_clock::Clock>().slot.to_le_bytes());
    let buffer = Keypair::new_from_array(seed).pubkey();
    let who = authority.pubkey();
    if svm.get_balance(&who).unwrap_or(0) < 1_000_000_000 {
        svm.airdrop(&who, 10_000_000_000).map_err(|f| format!("{:?}", f.err))?;
    }
    let pd = program_data(program);
    let mut acc = svm.get_account(&pd).ok_or("the program has no ProgramData")?;
    let before: [u8; 33] = acc.data[12..PROGRAMDATA_META].try_into().unwrap();
    acc.data[12] = 1;
    acc.data[13..PROGRAMDATA_META].copy_from_slice(who.as_ref());
    // rent-exempt, as on a cluster: a replay changes the rent after it loads the program
    acc.lamports = acc.lamports.max(svm.minimum_balance_for_rent_exemption(acc.data.len()));
    svm.set_account(pd, acc).map_err(|e| format!("{e:?}"))?;

    let size = BUFFER_META + elf.len();
    let lamports = svm.minimum_balance_for_rent_exemption(size);
    let empty = Account { lamports, data: vec![0; size], owner: LOADER, executable: false, rent_epoch: 0 };
    svm.set_account(buffer, empty).map_err(|e| format!("{e:?}"))?;
    let w = |k| AccountMeta::new(k, false);
    let r = |k| AccountMeta::new_readonly(k, false);
    let signs = AccountMeta::new_readonly(who, true);
    send(svm, loader_ix(0, &[], vec![w(buffer), r(who)]), &authority)?;
    for (i, part) in elf.chunks(CHUNK).enumerate() {
        let (offset, len) = ((i * CHUNK) as u32, part.len() as u64);
        send(svm, loader_ix(1, &[&offset.to_le_bytes(), &len.to_le_bytes(), part], vec![w(buffer), signs.clone()]), &authority)?;
    }
    next_slot(svm);
    let done = send(svm, loader_ix(3, &[], vec![w(pd), w(*program), w(buffer), w(who), r(RENT), r(CLOCK), signs]), &authority);
    next_slot(svm);

    let mut acc = svm.get_account(&pd).unwrap();
    if done.is_ok() {
        let (now, rest) = acc.data[PROGRAMDATA_META..].split_at(elf.len());
        if now != elf || rest.iter().any(|b| *b != 0) {
            return Err("ProgramData does not hold the new ELF followed by zeros".into());
        }
    }
    acc.data[12..PROGRAMDATA_META].copy_from_slice(&before);
    svm.set_account(pd, acc).map_err(|e| format!("{e:?}"))?;
    done
}

/// The other side of a comparison follows the clock of an upgrade with two of these.
pub fn next_slot(svm: &mut LiteSVM) {
    let slot = svm.get_sysvar::<solana_clock::Clock>().slot;
    svm.warp_to_slot(slot + 1);
}
