//! What the generator does with each construct of `gen/cases`: the same transaction on the ELF
//! Anchor builds (A, `gen/cases/elf`) and on the generated program (B). Build side B first:
//!   scripts/gen-cases.sh
//! Compared: the result, the lines the error logs, the instruction the dispatch logs, the events, the data of the CPIs, the return data,
//! and the accounts afterwards.
//! A construct is translated (`Equal`), or refused: by an `Unsupported` or as a hole (`Refused`).
//! `Gap` is a construct the generator still gets wrong without saying so. Any change of a case,
//! for better or worse, fails the test until its expectation here is updated.
use {
    litesvm::LiteSVM,
    serde_json::Value,
    sha2::{Digest, Sha256},
    sol2lean_harness::errors::error_lines,
    solana_account::Account,
    solana_address::Address,
    solana_instruction::{AccountMeta, Instruction},
    solana_keypair::Keypair,
    solana_signer::Signer,
    solana_transaction::Transaction,
    std::{collections::BTreeMap, path::PathBuf, str::FromStr, sync::LazyLock},
};

const PID: &str = "GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap";
/// The id of `other_crates/shared`.
const THEIRS: &str = "SharedSharedSharedSharedSharedSharedSharedS";
const TOKEN: &str = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";
const PANIC: &str = "ProgramFailedToComplete";
/// Rust's 32 KiB of heap do not hold a vector or a text whose length the data exaggerates. The port, which reads
/// them in place, says that the data is not valid: a known gap, `rust-heap` (docs/phase2/REPORT.md).
const HEAP: &str = "out of memory";

#[derive(Clone, Copy, PartialEq, Debug)]
#[allow(dead_code)]
enum Expect {
    Equal,
    Gap,
    /// the reason the generator gives contains this text
    Refused(&'static str),
}
use Expect::*;

/// The instruction's accounts: one, but for the variants that say otherwise.
enum Acc {
    Nothing,
    /// owned by the program, at any address
    State(Vec<u8>),
    ReadOnly(Vec<u8>),
    /// owned by the program, at the PDA of one seed
    Pda(Vec<u8>, Vec<u8>),
    Unsigned,
    Payer,
    Key(&'static str),
    /// the same state account twice, then the payer and the System program
    Twice(Vec<u8>),
    /// the PDA of one seed, not created without data, then the payer and the System program
    Init(&'static [u8], Option<Vec<u8>>),
    /// the payer, an account (`None`: the program's event authority) and a program
    Event(Option<&'static str>, &'static str),
    Several(Vec<One>),
}

/// One of `Several` accounts.
#[derive(Clone)]
enum One {
    /// the program's id: `None` for an optional account
    Absent,
    /// owned by the program, at any address
    State(Vec<u8>),
    /// owned by the program, at the PDA of these seeds; not created without data
    Pda(Vec<Vec<u8>>, Option<Vec<u8>>),
    /// owned by the program `THEIRS`, at the PDA of these seeds for it (none: at any address)
    Theirs(Vec<Vec<u8>>, Vec<u8>),
    /// owned by this program, at this address
    Owned(Address, Address, Vec<u8>),
    /// System-owned, at this address, with these lamports
    Funded(Address, u64),
    /// the account at this index, again
    Same(usize),
    /// a program, there
    Program(&'static str),
    Key(&'static str),
    At(Address),
    Payer,
    System,
}

struct Case {
    krate: &'static str,
    /// the instruction (snake case), as `Report.json` names it once camel-cased
    ix: &'static str,
    what: &'static str,
    data: Vec<u8>,
    acc: Acc,
    /// the result on Anchor's ELF, so that a case cannot stop testing what it says
    anchor: &'static str,
    expect: Expect,
}

fn disc(ns: &str, name: &str) -> Vec<u8> {
    Sha256::digest(format!("{ns}:{name}"))[..8].to_vec()
}

const PAYER: [u8; 32] = [7; 32];
/// Pays the fee of the variants, so that the payer can stop signing.
const OTHER_PAYER: [u8; 32] = [8; 32];

fn payer() -> Keypair {
    Keypair::new_from_array(PAYER)
}

/// A case, whichever program runs it.
#[derive(Clone)]
struct Scene {
    /// the accounts that hold something before
    there: Vec<(Address, Account)>,
    /// the other addresses where the program is
    programs: Vec<Address>,
    accounts: Vec<AccountMeta>,
    data: Vec<u8>,
    /// who pays the fee
    fee: [u8; 32],
}

/// The VM with the program, and who pays.
fn machine(elf: &[u8]) -> LiteSVM {
    let mut svm = LiteSVM::new().with_transaction_history(0);
    svm.add_program(Address::from_str(PID).unwrap(), elf).unwrap();
    for k in [PAYER, OTHER_PAYER] {
        svm.airdrop(&Keypair::new_from_array(k).pubkey(), 1_000_000_000).unwrap();
    }
    svm
}

/// The rent of so many bytes.
fn rent(bytes: usize) -> u64 {
    static VM: LazyLock<LiteSVM> = LazyLock::new(LiteSVM::new);
    VM.minimum_balance_for_rent_exemption(bytes)
}

fn scene(c: &Case) -> Scene {
    let pid = Address::from_str(PID).unwrap();
    let payer = payer();
    let (mut there, mut programs) = (vec![], vec![]);
    if let Acc::Several(list) = &c.acc {
        for x in list {
            match x {
                One::Program(k) => programs.push(Address::from_str(k).unwrap()),
                One::Funded(k, lamports) => there.push((*k, Account { lamports: *lamports, rent_epoch: u64::MAX, ..Default::default() })),
                _ => {}
            }
        }
    }
    let k = Address::new_unique();
    let mut place = |owner: Address, k: Address, data: &[u8]| {
        there.push((k, Account { lamports: rent(data.len()).max(10_000_000), data: data.to_vec(), owner, executable: false, rent_epoch: u64::MAX }));
        k
    };
    let theirs = Address::from_str(THEIRS).unwrap();
    let accounts = match &c.acc {
        Acc::Nothing => vec![],
        Acc::State(d) => vec![AccountMeta::new(place(pid, k, d), false)],
        Acc::ReadOnly(d) => vec![AccountMeta::new_readonly(place(pid, k, d), false)],
        Acc::Pda(seed, d) => vec![AccountMeta::new(place(pid, Address::find_program_address(&[seed], &pid).0, d), false)],
        Acc::Unsigned => vec![AccountMeta::new_readonly(k, false)],
        Acc::Payer => vec![AccountMeta::new(payer.pubkey(), true)],
        Acc::Key(s) => vec![AccountMeta::new_readonly(Address::from_str(s).unwrap(), false)],
        Acc::Twice(d) => {
            let s = AccountMeta::new(place(pid, k, d), false);
            vec![s.clone(), s, AccountMeta::new(payer.pubkey(), true), AccountMeta::new_readonly(Address::default(), false)]
        }
        Acc::Init(seed, d) => {
            let pda = Address::find_program_address(&[seed], &pid).0;
            if let Some(d) = d {
                place(pid, pda, d);
            }
            vec![AccountMeta::new(pda, false), AccountMeta::new(payer.pubkey(), true), AccountMeta::new_readonly(Address::default(), false)]
        }
        Acc::Event(authority, program) => {
            let authority = authority.map_or(Address::find_program_address(&[b"__event_authority"], &pid).0, |k| Address::from_str(k).unwrap());
            vec![AccountMeta::new(payer.pubkey(), true), AccountMeta::new_readonly(authority, false), AccountMeta::new_readonly(Address::from_str(program).unwrap(), false)]
        }
        Acc::Several(list) => {
            let mut metas: Vec<AccountMeta> = vec![];
            for x in list {
                metas.push(match x {
                    One::Absent => AccountMeta::new_readonly(pid, false),
                    One::State(d) => AccountMeta::new(place(pid, Address::new_unique(), d), false),
                    One::Pda(seeds, d) => {
                        let k = Address::find_program_address(&seeds.iter().map(|s| &s[..]).collect::<Vec<_>>(), &pid).0;
                        AccountMeta::new(d.as_ref().map_or(k, |d| place(pid, k, d)), false)
                    }
                    One::Theirs(seeds, d) => {
                        let seeds = seeds.iter().map(|s| &s[..]).collect::<Vec<_>>();
                        let k = if seeds.is_empty() { Address::new_unique() } else { Address::find_program_address(&seeds, &theirs).0 };
                        AccountMeta::new(place(theirs, k, d), false)
                    }
                    One::Owned(owner, k, d) => AccountMeta::new(place(*owner, *k, d), false),
                    One::Funded(k, _) => AccountMeta::new(*k, false),
                    One::Same(i) => metas[*i].clone(),
                    One::Key(k) | One::Program(k) => AccountMeta::new_readonly(Address::from_str(k).unwrap(), false),
                    One::At(k) => AccountMeta::new_readonly(*k, false),
                    One::Payer => AccountMeta::new(payer.pubkey(), true),
                    One::System => AccountMeta::new_readonly(Address::default(), false),
                });
            }
            metas
        }
    };
    Scene { there, programs, accounts, data: c.data.clone(), fee: PAYER }
}

/// The result, and what else must not differ: the error's lines, the `Instruction: …` log, the events, the data of the
/// CPIs, the return data, the accounts afterwards.
fn run(svm: &LiteSVM, elf: &[u8], s: &Scene) -> (String, Value) {
    let mut svm = svm.clone();
    for k in &s.programs {
        svm.add_program(*k, elf).unwrap();
    }
    for (k, account) in &s.there {
        if svm.set_account(*k, account.clone()).is_err() {
            return ("a sysvar the VM cannot read".into(), Value::Null);
        }
    }
    let keys: Vec<_> = s.accounts.iter().map(|m| m.pubkey).collect();
    let ix = Instruction { program_id: Address::from_str(PID).unwrap(), accounts: s.accounts.clone(), data: s.data.clone() };
    let fee = Keypair::new_from_array(s.fee);
    let mut signers = vec![&fee];
    let payer = payer();
    if s.fee != PAYER && s.accounts.iter().any(|m| m.is_signer && m.pubkey == payer.pubkey()) {
        signers.push(&payer);
    }
    let tx = Transaction::new_signed_with_payer(&[ix], Some(&fee.pubkey()), &signers, svm.latest_blockhash());
    let (result, meta) = match svm.send_transaction(tx) {
        Ok(m) => ("accepted".into(), m),
        Err(f) => {
            let e = format!("{:?}", f.err);
            (e.strip_prefix("InstructionError(0, ").and_then(|x| x.strip_suffix(')')).unwrap_or(&e).to_string(), f.meta)
        }
    };
    let result = if meta.logs.iter().any(|l| l.contains("memory allocation failed")) { HEAP.into() } else { result };
    let cpis: Vec<_> = meta.inner_instructions.iter().flatten().map(|i| i.instruction.data.clone()).collect();
    let ran = meta.logs.iter().find(|l| l.starts_with("Program log: Instruction: "));
    let events: Vec<_> = meta.logs.iter().filter(|l| l.starts_with("Program data: ")).collect();
    let after: Vec<_> = keys.iter().map(|k| svm.get_account(k).map(|a| (a.lamports, a.owner.to_string(), a.data))).collect();
    // a panic logs its own line, which the port does not write
    let error = if result == PANIC || result == HEAP { vec![] } else { error_lines(&meta.logs) };
    (result, serde_json::json!([ran, events, cpis, meta.return_data.data, after, error]))
}

fn camel(s: &str) -> String {
    s.split('_').map(|p| p[..1].to_uppercase() + &p[1..]).collect()
}

/// error_lines: `require_eq!` and the like, `err!`, `error!` in functions. The lines are compared (`error_lines`).
fn line_cases() -> Vec<Case> {
    let [who, other] = [3, 5].map(|b| Address::new_from_array([b; 32]));
    let state = |n: u64, i: i64, small: u8, who: Address, next: Option<Address>| {
        let next = next.map_or(vec![0], |k| [&[1][..], &k.to_bytes()].concat());
        [&disc("account", "State"), &n.to_le_bytes()[..], &i.to_le_bytes(), &[small], &who.to_bytes(), &next].concat()
    };
    let own = Address::from_str(PID).unwrap();
    [
        ("require_gte!, less", 0, state(4, -7, 3, who, None), who, 2, -6, "Custom(6000)"),
        ("require_gt!, the same", 0, state(5, -7, 3, who, None), who, 2, -7, "Custom(6001)"),
        ("require_gt!, less", 0, state(5, 1, 3, who, None), who, 2, i64::MIN, "Custom(6001)"),
        ("require_neq!, the same", 0, state(u64::MAX, -7, 3, who, None), who, u64::MAX, 0, "Custom(6002)"),
        ("require_eq!, another", 0, state(5, -7, 200, who, None), who, 2, 0, "Custom(6003)"),
        ("err!", 0, state(5, -7, 3, who, None), who, 1, 0, "Custom(6004)"),
        ("Ok(true)", 0, state(5, -7, 3, who, None), who, 2, 0, "accepted"),
        ("Ok(false)", 0, state(5, -7, 3, who, None), who, 9, 0, "Custom(2003)"),
        ("require_keys_eq!, another", 1, state(0, 0, 0, other, None), who, 0, 0, "Custom(6005)"),
        ("require_keys_neq!, the same", 1, state(0, 0, 0, own, None), own, 0, 0, "Custom(6006)"),
        ("ok_or(error!(..))", 1, state(0, 0, 0, who, None), who, 0, 0, "Custom(6007)"),
        ("the constraint's error", 1, state(0, 0, 0, who, Some(other)), who, 0, 0, "Custom(6008)"),
        ("the key", 1, state(0, 0, 0, who, Some(who)), who, 0, 0, "accepted"),
    ]
    .map(|(what, k, data, who, n, i, anchor): (_, u8, _, _, u64, i64, _)| Case {
        krate: "error_lines", ix: "go", what, data: [&disc("global", "go"), &[k][..], &n.to_le_bytes(), &i.to_le_bytes()].concat(), acc: Acc::Several(vec![One::State(data), One::At(who)]), anchor, expect: Equal,
    })
    .into()
}

/// control_flow: functions of the program, `if`, `match`, `let`, closures, enums.
fn flow_cases() -> Vec<Case> {
    let [who, owner, other] = [3, 200, 5].map(|b| Address::new_from_array([b; 32]));
    let some = |x: Option<Vec<u8>>| x.map_or(vec![0], |x| [vec![1], x].concat());
    let key = |k: Address| k.to_bytes().to_vec();
    let state = |phase: u8, rule: &[u8], n: u64, cap: Option<u64>, next: Option<Address>| {
        [&disc("account", "State"), &[phase][..], rule, &n.to_le_bytes(), &some(cap.map(|x| x.to_le_bytes().to_vec())), &some(next.map(key))].concat()
    };
    let (yes, no) = ("accepted", "Custom(2003)");
    let (small, closed, no_key) = ("Custom(6000)", "Custom(6001)", "Custom(6002)");
    let mut out = vec![];
    let mut c = |name: &'static str, what: &'static str, args: Vec<u8>, list: Vec<One>, anchor: &'static str| {
        out.push(Case { krate: "control_flow", ix: name, what, data: [disc("global", name), args].concat(), acc: Acc::Several(list), anchor, expect: Equal })
    };
    let args = |what: u8, n: u64| [&[what][..], &n.to_le_bytes()].concat();

    let min = |x: u64| [&[1][..], &x.to_le_bytes()].concat();
    let range = |lo: u16, hi: u64| [&[2][..], &lo.to_le_bytes(), &hi.to_le_bytes()].concat();
    let only = |on: u8, k: Option<Address>| [vec![3, on], some(k.map(key))].concat();
    let both = |phase: u8, x: u32| [&[4, phase][..], &x.to_le_bytes()].concat();
    for (what, rule, n, anchor) in [
        ("a rule without a value", vec![0], 0, yes),
        ("Min(5), 5", min(5), 5, yes),
        ("Min(5), 4", min(5), 4, no),
        ("Range from 7, by its guard", range(7, 9), 9, yes),
        ("Range from 7, not between", range(7, 9), 8, no),
        ("Range 6..9, 6", range(6, 9), 6, yes),
        ("Range 6..9, 8", range(6, 9), 8, yes),
        ("Range 6..9, 9", range(6, 9), 9, no),
        ("Range 6..9, 5", range(6, 9), 5, no),
        ("Only, this key", only(1, Some(who)), 0, yes),
        ("Only, another key", only(1, Some(owner)), 0, no),
        ("Only, on without a key", only(1, None), 0, no),
        ("Only, off without a key", only(0, None), 0, yes),
        ("Only, off with this key", only(0, Some(who)), 0, no),
        ("Both, 10", both(1, 10), 0, yes),
        ("Both, 11", both(1, 11), 0, no),
        ("Both, the last phase", both(2, 100), 0, yes),
    ] {
        c("go", what, args(0, n), vec![One::State(state(0, &rule, 0, None, None)), One::At(who), One::At(owner)], anchor);
    }
    // the phase, the state's own number, `cap`, `next`, and the arguments
    type Go = (&'static str, u8, u8, u64, Option<u64>, Option<Address>, u64, &'static str);
    let go: Vec<Go> = vec![
        ("require!, too small", 1, 0, 0, Some(20), None, 3, small),
        ("an early return", 1, 0, 0, Some(20), None, 50, no),
        ("Ok(true)", 1, 0, 0, Some(20), None, 10, yes),
        ("Ok(false)", 1, 0, 0, Some(20), None, 15, no),
        ("a subtraction that overflows", 1, 0, 0, Some(20), None, 21, PANIC),
        ("Err", 1, 2, 0, Some(20), None, 10, closed),
        ("require! before Err", 1, 2, 0, Some(20), None, 3, small),
        ("the return before Err", 1, 2, 0, Some(20), None, 50, no),
        ("the subtraction before Err", 1, 2, 0, Some(20), None, 21, PANIC),
        ("if, the option", 2, 0, 500, Some(20), None, 20, yes),
        ("else if", 2, 0, 101, None, None, 100, yes),
        ("else", 2, 0, 100, None, None, 3, yes),
        ("else, another number", 2, 0, 100, None, None, 100, no),
        ("matches!, the first", 3, 0, 0, None, None, 0, yes),
        ("matches!, the second", 3, 1, 0, None, None, 0, yes),
        ("matches!, neither", 3, 2, 0, None, None, 0, no),
        ("match, the first arm", 4, 0, 0, None, None, 1, yes),
        ("match, the second arm", 4, 1, 0, None, None, 10, yes),
        ("match, the last arm", 4, 2, 0, None, None, 100, yes),
        ("match, another arm", 4, 2, 0, None, None, 10, no),
        ("let else, there", 5, 0, 0, None, Some(owner), 0, yes),
        ("let else, not there", 5, 0, 0, None, None, 0, no),
        ("a name of the function that is an account's", 6, 0, 0, None, None, 0, no),
        ("a name of a closure that is an account's", 7, 0, 0, None, Some(owner), 0, yes),
        ("the same, another key", 7, 0, 0, None, Some(who), 0, no),
        ("the same, no key", 7, 0, 0, None, None, 0, no),
        ("map_or, None", 8, 0, 0, None, None, 0, yes),
        ("map_or, None and 1", 8, 0, 0, None, None, 1, no),
        ("map_or, this key", 8, 0, 0, None, Some(who), 1, yes),
        ("map_or, another key", 8, 0, 0, None, Some(owner), 0, no),
        ("is_some_and", 9, 0, 0, None, Some(who), 0, yes),
        ("is_none_or, the key", 9, 0, 0, None, Some(owner), 0, yes),
        ("is_none_or, None", 9, 0, 0, None, None, 0, yes),
        ("is_some_and and is_none_or, neither", 9, 0, 0, None, Some(other), 0, no),
        ("map", 10, 0, 0, Some(4), None, 5, yes),
        ("map, not applied", 10, 0, 0, Some(4), None, 4, no),
        ("map, None", 10, 0, 0, None, None, 4, yes),
        ("map, an addition that overflows", 10, 0, 0, Some(u64::MAX), None, 0, PANIC),
        ("and_then", 11, 0, 0, Some(9), None, 4, yes),
        ("and_then, None inside", 11, 0, 0, Some(4), None, 77, yes),
        ("and_then, None", 11, 0, 0, None, None, 77, yes),
        ("and_then, not the default", 11, 0, 0, Some(9), None, 77, no),
        ("ok_or, None", 12, 0, 0, None, None, 0, no_key),
        ("ok_or, this key", 12, 0, 0, None, Some(who), 0, yes),
        ("ok_or, another key", 12, 0, 0, None, Some(owner), 0, no),
        ("ok_or_else, None", 13, 0, 0, None, None, 0, no_key),
        ("ok_or_else, the number", 13, 0, 0, Some(8), None, 8, yes),
        ("ok_or_else, another number", 13, 0, 0, Some(8), None, 9, no),
        ("a pair, odd", 14, 0, 9, None, None, 4, yes),
        ("a pair, even", 14, 0, 8, None, None, 5, yes),
        ("a pair, even without the 1", 14, 0, 8, None, None, 4, no),
        ("match of a pair, both", 15, 0, 0, Some(7), None, 7, yes),
        ("match of a pair, both and another number", 15, 0, 0, Some(7), None, 1, no),
        ("match of a pair, None", 15, 0, 0, None, None, 0, yes),
        ("match of a pair, None and another number", 15, 0, 0, None, None, 2, no),
        ("match of a pair, the guard", 15, 1, 0, Some(11), None, 1, yes),
        ("match of a pair, the guard and the last arm", 15, 1, 0, Some(11), None, 2, no),
        ("match of a pair, not the guard", 15, 1, 0, Some(10), None, 2, yes),
        ("match of a pair, the last arm", 15, 2, 0, None, None, 2, yes),
        ("an enum as a number", 16, 1, 0, None, None, 1, yes),
        ("an enum as a number, not the last", 16, 2, 0, None, None, 2, no),
        ("match of a number, 0", 17, 1, 0, None, None, 0, yes),
        ("match of a number, 1", 17, 1, 0, None, None, 1, yes),
        ("match of a number, 2", 17, 0, 0, None, None, 2, yes),
        ("match of a number, 2 in another phase", 17, 1, 0, None, None, 2, no),
        ("match of a number, a constant", 17, 1, 0, None, None, 3, yes),
        ("match of a number, a constant in another phase", 17, 0, 0, None, None, 3, no),
        ("match of a number, 4", 17, 1, 0, None, None, 4, no),
        ("matches! with a guard", 20, 0, 0, None, Some(who), 0, yes),
        ("matches! with a guard, another key", 20, 0, 0, None, Some(owner), 0, no),
        ("matches! with a guard, None", 20, 0, 0, None, None, 0, no),
        ("== None or Some, None", 21, 0, 0, None, None, 1, yes),
        ("== None or Some, not None", 21, 0, 0, None, Some(who), 1, no),
        ("== None or Some, the key", 21, 0, 0, None, Some(who), 0, yes),
        ("== None or Some, no key", 21, 0, 0, None, None, 0, no),
        ("== None or Some, another key", 21, 0, 0, None, Some(owner), 0, no),
        ("ok_or in a function, None", 22, 0, 0, None, None, 0, no_key),
        ("ok_or in a function, this key", 22, 0, 0, None, Some(who), 0, yes),
        ("a panic!, not reached", 24, 0, 0, None, None, 1, yes),
        ("a panic!, not reached, another number", 24, 0, 0, None, None, 2, no),
        ("a panic!", 24, 1, 0, None, None, 1, PANIC),
        ("a u8 parameter, 0", 25, 0, 0, None, None, 0, no),
        ("a u8 parameter, 200", 25, 0, 0, None, None, 2, yes),
        ("a u8 parameter that overflows", 25, 0, 0, None, None, 3, PANIC),
        ("map_or computes its default first", 26, 0, 0, Some(7), None, 7, PANIC),
        ("map_or, the value", 26, 0, 5, Some(7), None, 7, yes),
        ("map_or, the default", 26, 0, 5, None, None, 4, yes),
        ("a name of a closure that is an argument's", 27, 0, 5, Some(5), None, 6, yes),
        ("the same, another number", 27, 0, 6, Some(5), None, 5, no),
    ];
    for (what, w, phase, own, cap, next, n, anchor) in go {
        c("go", what, args(w, n), vec![One::State(state(phase, &[0], own, cap, next)), One::At(who), One::At(owner)], anchor);
    }
    for (what, w, anchor) in [("the function's name, the same key", 6, yes), ("let else, the other key", 5, yes)] {
        c("go", what, args(w, 0), vec![One::State(state(0, &[0], 0, None, None)), One::At(who), One::Same(1)], anchor);
    }
    for (what, w, rule, n, anchor) in [
        ("== a variant without a value", 18, vec![0], 0, yes),
        ("!= a variant without a value", 18, min(5), 1, yes),
        ("== a variant without a value, another", 18, min(5), 0, no),
        ("if let", 19, min(4), 4, yes),
        ("if let, another number", 19, min(4), 9, no),
        ("if let, else", 19, vec![0], 9, yes),
        ("if let, else for a variant with a value", 19, range(4, 4), 4, no),
        ("a return in a let, not taken", 23, min(4), 8, yes),
        ("a return in a let, not taken, another number", 23, min(4), 1000, no),
        ("a return in a let", 23, vec![0], 1000, yes),
        ("a multiplication that overflows", 23, min(1 << 63), 0, PANIC),
    ] {
        c("go", what, args(w, n), vec![One::State(state(0, &rule, 0, None, None)), One::At(who), One::At(owner)], anchor);
    }

    let pool = |n: u64| One::State([&disc("account", "Pool"), &n.to_le_bytes()[..], &[1; 32]].concat());
    c("pool", "a function of a zero-copy account", 6u64.to_le_bytes().to_vec(), vec![pool(7)], yes);
    c("pool", "a function of a zero-copy account, not above", 7u64.to_le_bytes().to_vec(), vec![pool(7)], no);
    c("pool", "a function of another account", 7u64.to_le_bytes().to_vec(), vec![One::State(state(0, &[0], 9, None, None))], "Custom(3002)");

    let plain = |phase: u8, n: u64, next: Option<Address>| One::State(state(phase, &[0], n, None, next));
    for (what, w, there, n, anchor) in [
        ("map_or, no account", 0, None, 3, yes),
        ("map_or, no account and another number", 0, None, 4, no),
        ("map_or, an account", 0, Some((0, 9, None)), 4, yes),
        ("map_or, an account with another number", 0, Some((0, 8, None)), 3, no),
        ("match, an account", 1, Some((0, 101, None)), 100, yes),
        ("match, an account in another phase", 1, Some((1, 101, None)), 100, no),
        ("match, an account with another limit", 1, Some((0, 101, None)), 5, no),
        ("match, no account", 1, None, 5, yes),
        ("match, no account and another number", 1, None, 100, no),
        ("if let, an account", 2, Some((0, 0, None)), 0, yes),
        ("if let, an account with a key", 2, Some((0, 0, Some(other))), 9, no),
        ("if let, no account", 2, None, 9, yes),
        ("if let, no account and another number", 2, None, 0, no),
        ("is_some_and, an account", 3, Some((0, 6, None)), 5, yes),
        ("is_some_and, an account not above", 3, Some((0, 5, None)), 5, no),
        ("is_some_and, no account", 3, None, 0, no),
    ] {
        c("maybe", what, args(w, n), vec![there.map_or(One::Absent, |(p, n, k)| plain(p, n, k)), plain(0, 9, None)], anchor);
    }

    let pid = Address::from_str(PID).unwrap();
    let at = |phase: u8, k: Address| vec![b"at".to_vec(), vec![phase], key(k)];
    let bump = |seeds: &[Vec<u8>]| vec![Address::find_program_address(&seeds.iter().map(|s| &s[..]).collect::<Vec<_>>(), &pid).1];
    for (what, phase, n, next, seeds, to, anchor) in [
        ("seeds and address, no key", 1, 6, None, at(1, who), who, yes),
        ("seeds and address, a key", 2, 5, Some(other), at(2, other), other, yes),
        ("seeds of another phase", 1, 6, None, at(2, who), who, "Custom(2006)"),
        ("seeds of the other key", 1, 6, Some(other), at(1, who), who, "Custom(2006)"),
        ("the address of the other branch", 1, 6, Some(other), at(1, other), other, small),
        ("an error in the address", 1, 5, None, at(1, who), who, no_key),
    ] {
        c("address", what, bump(&seeds), vec![plain(phase, n, next), One::At(who), One::Pda(seeds, None), One::At(to)], anchor);
    }
    for (what, phase) in [("98 bytes", 0), ("108 bytes", 2)] {
        c("make", what, vec![phase], vec![One::Pda(vec![b"new".to_vec()], None), One::Payer, One::System], yes);
    }
    out
}

/// number_fns: the methods of the integers, bit operations, ranges, elements.
fn number_cases() -> Vec<Case> {
    const MAX: u64 = u64::MAX;
    let said = |s: String| -> &'static str { s.leak() };
    let mut out = vec![];
    // what each constraint compares `r` with, or the error
    let value = |what: u8, a: u64, b: u64| -> Result<u64, &'static str> {
        Ok(match what {
            0 => a.min(b),
            1 => a.max(b),
            2 => (a as i64).min(b as i64) as u64,
            3 => (a as i64).max(b as i64) as u64,
            5 => a.saturating_sub(b),
            6 => a.saturating_add(b),
            7 => a.saturating_mul(b),
            8 => (a as u32).saturating_sub(b as u32) as u64,
            9 => (a as u32).saturating_add(b as u32) as u64,
            10 => (a as u8).saturating_mul(b as u8) as u64,
            11 => a.checked_add(b).unwrap_or(0),
            12 => a.checked_sub(b).unwrap_or(0),
            13 => a.checked_mul(b).unwrap_or(0),
            14 => a.checked_div(b).unwrap_or(0),
            15 => a.checked_rem(b).unwrap_or(0),
            16 => (a as u16).checked_mul(b as u16).unwrap_or(0) as u64,
            18 => return a.checked_sub(b).ok_or(PANIC),
            19 => return a.checked_sub(b).ok_or("Custom(6001)"),
            20 => return a.checked_add(b).ok_or("Custom(2003)"),
            21 => u8::try_from(a).unwrap_or(9) as u64,
            22 => return i64::try_from(a).map(|x| x as u64).map_err(|_| PANIC),
            23 => return u32::try_from(a).map(|x| x as u64).map_err(|_| "Custom(6000)"),
            25 => (a as u128 * b as u128 / 1_000).try_into().unwrap_or(0),
            26 => a & b,
            27 => a | b,
            28 => a ^ b,
            34 => return if a > 5 { a } else { b }.checked_add(1).ok_or(PANIC),
            35 => (a % 10).min(b % 10) + 1,
            _ => unreachable!(),
        })
    };
    let mut c = |ix: &'static str, what: String, args: Vec<u8>, list: Vec<One>, anchor: &'static str| {
        out.push(Case { krate: "number_fns", ix, what: said(what), data: [disc("global", ix), args].concat(), acc: Acc::Several(list), anchor, expect: Equal })
    };
    let go = |what: u8, a: u64, b: u64, r: u64| [&[what][..], &a.to_le_bytes(), &b.to_le_bytes(), &r.to_le_bytes()].concat();
    let pairs = [(0, 0), (5, 9), (9, 5), (MAX, 1), (1, MAX), (1 << 32, 1 << 32), (MAX >> 32, (1 << 32) + 1), (1 << 63, 2), (300, 200), (16, 16), (255, 1), (65535, 2)];
    for what in (0..=35).filter(|n| ![4, 17, 24, 29, 30, 31, 32, 33].contains(n)) {
        for (i, (a, b)) in pairs.into_iter().enumerate() {
            let (r, anchor) = value(what, a, b).map_or_else(|e| (0, e), |r| (r, "accepted"));
            c("go", format!("{what}: {a} and {b}"), go(what, a, b, r), vec![One::Payer], anchor);
            if i % 4 == 2 && anchor == "accepted" && !(what == 25 && a as u128 * b as u128 / 1_000 > MAX as u128) {
                c("go", format!("{what}: {a} and {b}, one more"), go(what, a, b, r.wrapping_add(1)), vec![One::Payer], "Custom(2003)");
            }
        }
    }
    for (what, a, b, r, ok) in [
        (4, 9, 9, 7, false), (4, 7, 9, 7, true), (4, 9, 5, 9, false), (4, 5, 7, 7, true),
        (17, 200, 56, 0, true), (17, 200, 55, 0, false), (17, 256, 255, 0, false),
        (24, 0x1ff, 4, 0xff, true), (24, 0x1ff, 3, 0xff, false), (24, 0x1ff, 4, 0x1ff, false),
        (29, 80, 10, 10, true), (29, 87, 26, 10, true), (29, 80, 11, 10, false), (29, 88, 10, 10, false),
        (30, 0xff, 1 << 31, 0xf8, true), (30, 0xff, 1 << 30, 0xf8, false), (30, 0xff, 1 << 31, 0x7f8, false), (30, 0x21, 3 << 31, 8, true),
        (31, 1 << 40, 0, 0, true), (31, (1 << 40) + 4, 0, 0, false), (31, 1 << 39, 0, 0, false), (31, (1 << 40) + 3, 0, 0, true),
        (32, 1, 5, 5, true), (32, 9, 5, 99, true), (32, 10, 5, 50, false), (32, 0, 5, 50, false), (32, 5, 5, 4, false), (32, 5, 5, 100, false),
        (33, 9, 5, 1, true), (33, 9, 9, 1, false), (33, 1, 9, 1, false), (33, 1, 9, 0, true),
    ] {
        c("go", format!("{what}: {a}, {b} and {r}"), go(what, a, b, r), vec![One::Payer], if ok { "accepted" } else { "Custom(2003)" });
    }

    let [who, other] = [3, 5].map(|b| Address::new_from_array([b; 32]));
    let vec = |x: Vec<Vec<u8>>| [(x.len() as u32).to_le_bytes().to_vec(), x.concat()].concat();
    let state = |list: &[i32]| {
        let arr = [1u16, 500, 65535].map(|x| x.to_le_bytes()).concat();
        let list = vec(list.iter().map(|x| x.to_le_bytes().to_vec()).collect());
        [disc("account", "State"), arr, vec![5; 32], vec![3; 32], vec![9, 8, 7, 255], list, vec(vec![vec![5; 32], vec![5; 32], vec![3; 32]]), vec(vec![vec![1], vec![0], vec![1]])].concat()
    };
    for (n, i, r, anchor) in [
        (0, 0, 1, "accepted"), (0, 1, 500, "accepted"), (0, 2, 65535, "accepted"), (0, 2, 500, "Custom(2003)"), (0, 3, 0, PANIC), (0, MAX, 0, PANIC),
        (1, 0, 65535, "accepted"), (1, 0, 1, "Custom(2003)"),
        (2, 1, 0, "accepted"), (2, 0, 0, "Custom(2003)"), (2, 2, 0, PANIC),
        (3, 0, 9, "accepted"), (3, 3, 255, "accepted"), (3, 3, 7, "Custom(2003)"), (3, 4, 0, PANIC),
        (4, 0, -7, "accepted"), (4, 1, 1 << 30, "accepted"), (4, 1, -7, "Custom(2003)"), (4, 2, 0, PANIC), (4, 1 << 62, 0, PANIC),
        (5, 2, 0, "accepted"), (5, 1, 0, "Custom(2003)"), (5, 3, 0, PANIC),
        (6, 0, 0, "accepted"), (6, 1, 0, "Custom(2003)"), (6, 3, 0, PANIC),
        (7, 0, 1 << 30, "accepted"), (7, 0, -7, "Custom(2003)"),
    ] {
        c("at", format!("element {i}, constraint {n}, {r}"), [&[n][..], &i.to_le_bytes(), &(r as i64).to_le_bytes()].concat(), vec![One::State(state(&[-7, 1 << 30])), One::At(who)], anchor);
    }
    c("at", "the last element of an empty vector".into(), [vec![7], vec![0; 16]].concat(), vec![One::State(state(&[])), One::At(other)], PANIC);
    out
}

/// vectors: `contains`, `any`, `all`, `sum`, `count`, `get`, … on arrays and vectors.
fn vector_cases() -> Vec<Case> {
    const RAW: &str = "Custom(2003)";
    let said = |s: String| -> &'static str { s.leak() };
    let mut out = vec![];
    let [who, owner, other] = [3, 5, 7].map(|b| Address::new_from_array([b; 32]));
    let vec = |x: Vec<Vec<u8>>| [(x.len() as u32).to_le_bytes().to_vec(), x.concat()].concat();
    let bytes = |x: &[u8]| vec(x.iter().map(|b| vec![*b]).collect());
    let keys = |x: &[&Address]| vec(x.iter().map(|k| k.to_bytes().to_vec()).collect());
    let nums = |x: &[u64]| vec(x.iter().map(|n| n.to_le_bytes().to_vec()).collect());
    let mark = |k: &Address, n: u16, on: bool| [k.to_bytes().to_vec(), n.to_le_bytes().to_vec(), vec![on as u8]].concat();
    let row = |tags: &[u16], cap: Option<u32>, m: Vec<u8>, names: &[u8]| {
        let cap = cap.map_or(vec![0], |c| [vec![1], c.to_le_bytes().to_vec()].concat());
        [vec(tags.iter().map(|x| x.to_le_bytes().to_vec()).collect()), cap, m, bytes(names)].concat()
    };
    // the fields of `State`, in their order: a case replaces some of them
    let state = |change: Vec<(usize, Vec<u8>)>| {
        let mut f = [vec![disc("account", "State")], vec![vec![0; 4]; 2], vec![[0i16; 4].map(|x| x.to_le_bytes()).concat()], vec![vec![0; 4]; 8]].concat();
        change.into_iter().for_each(|(i, x)| f[i + 1] = x);
        f.concat()
    };
    let small = |x: [i16; 4]| vec![(2, x.map(|v| v.to_le_bytes()).concat())];
    let some = |x: &[Option<u64>]| vec(x.iter().map(|v| v.map_or(vec![0], |n| [vec![1], n.to_le_bytes().to_vec()].concat())).collect());
    const MAX: u64 = u64::MAX;
    let k = |x: &[&Address]| vec![(0, keys(x))];
    let n = |x: &[u64]| vec![(1, nums(x))];
    let m = |x: &[(&Address, u16, bool)]| vec![(3, vec(x.iter().map(|(k, n, on)| mark(k, *n, *on)).collect()))];
    let t = |x: &[&str]| vec![(4, vec(x.iter().map(|s| bytes(s.as_bytes())).collect()))];
    let remote = |x: &[usize]| vec![(5, vec(x.iter().map(|l| bytes(&vec![1; *l])).collect()))];
    let b = |x: &[u8]| vec![(6, bytes(x))];
    let modes = |x: &[u8]| vec![(7, bytes(x))];
    let rows = |x: &[Vec<u8>]| vec![(8, vec(x.to_vec()))];
    let caps = |x: &[Option<u64>]| vec![(9, some(x))];
    let grid = |x: &[[u8; 4]]| vec![(10, vec(x.iter().map(|g| g.to_vec()).collect()))];
    let list: Vec<(u8, u64, Vec<(usize, Vec<u8>)>, &'static str)> = vec![
        (0, 0, k(&[&who]), "accepted"), (0, 0, k(&[&other, &owner, &who]), "accepted"), (0, 0, k(&[]), RAW), (0, 0, k(&[&other, &owner]), RAW),
        (1, 0, k(&[&other, &who]), "accepted"), (1, 0, k(&[]), RAW), (1, 0, k(&[&other]), RAW),
        (2, 5, n(&[]), "accepted"), (2, 5, n(&[6, 7, MAX]), "accepted"), (2, 5, n(&[6, 5, 7]), RAW), (2, 5, n(&[6, 7, 0]), RAW),
        (3, 5, n(&[]), RAW), (3, 5, n(&[6, 5]), "accepted"), (3, 5, n(&[6, 4]), RAW),
        (4, 0, n(&[]), "accepted"), (4, 6, n(&[1, 2, 3]), "accepted"), (4, 7, n(&[1, 2, 3]), RAW), (4, 0, n(&[MAX, 1]), PANIC), (4, MAX, n(&[MAX - 1, 1, 0]), "accepted"),
        (5, 5, n(&[6, 5, 7, 1]), "accepted"), (5, 5, n(&[6, 5, 4]), RAW), (5, 5, n(&[6, 7, 8]), RAW), (5, 5, n(&[]), RAW),
        (6, 0, small([-3, 0, 1, 2]), "accepted"), (6, 0, small([1, 2, 32767, -3]), "accepted"), (6, 0, small([-3, -4, 0, 0]), RAW), (6, 0, small([-2, 0, 0, 3]), RAW), (6, 0, small([-3, 0, 0, i16::MIN]), RAW),
        (7, 9, m(&[(&other, 99, true), (&who, 10, true)]), "accepted"), (7, 9, m(&[(&other, 99, true), (&who, 9, true)]), RAW), (7, 9, m(&[(&who, 10, false), (&other, 10, true)]), RAW), (7, 9, m(&[]), RAW),
        (8, 0, m(&[]), "accepted"), (8, 65540, m(&[(&who, 65535, false), (&other, 5, true)]), "accepted"), (8, 65539, m(&[(&who, 65535, false), (&other, 5, true)]), RAW),
        (9, 0, t(&["", "alice", "bob"]), "accepted"), (9, 0, t(&["bobby", "bo", "bOb"]), RAW), (9, 0, t(&[]), RAW),
        (10, 0, remote(&[]), "accepted"), (10, 32, remote(&[0, 20, 0]), "accepted"), (10, 31, remote(&[0, 20, 0]), RAW),
        (11, 0, t(&[]), "accepted"), (11, 21, t(&["", "alice", "aaaa"]), "accepted"), (11, 22, t(&["", "alice", "aaaa"]), RAW),
        (12, 9, b(&[1, 9]), "accepted"), (12, 265, b(&[1, 9]), "accepted"), (12, 8, b(&[1, 9]), RAW), (12, 0, b(&[]), RAW),
        (13, 0, modes(&[0, 1]), "accepted"), (13, 0, modes(&[0, 0]), RAW), (13, 0, modes(&[]), RAW),
        (14, 0, k(&[&who, &other]), "accepted"), (14, 0, k(&[&other, &who]), RAW), (14, 0, k(&[]), RAW),
        (15, 0, n(&[]), "accepted"), (15, 1, n(&[]), RAW), (15, 9, n(&[1, 9]), "accepted"), (15, 1, n(&[1, 9]), RAW),
        (16, 0, n(&[7]), "accepted"), (16, 1, n(&[7]), RAW), (16, 1, n(&[7, 8]), RAW), (16, MAX, n(&[7]), RAW), (16, 1 << 61, n(&[7]), RAW), (16, 2, n(&[1, 1, 7]), "accepted"),
        (17, 0, vec![], "accepted"), (17, 2, n(&[5, 5]), "accepted"), (17, 1, n(&[5, 5]), RAW), (17, 0, k(&[&who]), RAW),
        (18, 1, m(&[(&other, 0, true), (&who, 0, true)]), "accepted"), (18, 0, m(&[(&other, 0, true), (&who, 0, true)]), RAW), (18, 2, m(&[(&other, 0, true), (&who, 0, true)]), PANIC),
        (19, 0, k(&[&owner, &who]), "accepted"), (19, 0, k(&[&owner, &other]), RAW), (19, 0, k(&[]), RAW),
        (20, 3, n(&[1, 9, 4]), "accepted"), (20, 3, n(&[1, 5, 9]), RAW), (20, 3, n(&[]), RAW), (20, 1, n(&[MAX, 1]), PANIC), (20, 0, n(&[MAX, 1]), "accepted"),
        (21, 6, small([-1, 0, -5, 5]), "accepted"), (21, 7, small([-1, 0, -5, 5]), RAW), (21, 4, small([-1; 4]), "accepted"), (21, 8, small([1; 4]), "accepted"),
        (22, 2, rows(&[row(&[], None, mark(&other, 0, false), &[]), row(&[1, 2], Some(5), mark(&who, 0, true), &[8, 9])]), "accepted"),
        (22, 1, rows(&[row(&[], None, mark(&other, 0, false), &[]), row(&[1, 2], Some(5), mark(&who, 0, true), &[8, 9])]), RAW),
        (22, 2, rows(&[row(&[1, 2], None, mark(&other, 0, false), &[9]), row(&[1, 2], None, mark(&who, 0, true), &[8])]), RAW), (22, 0, rows(&[]), RAW),
        (23, 4, [k(&[&other, &owner]), n(&[1, 4])].concat(), "accepted"), (23, 5, [k(&[&other, &owner]), n(&[1, 4])].concat(), RAW), (23, 5, [k(&[&who, &who]), n(&[1, 4])].concat(), "accepted"), (23, 5, [k(&[&who, &owner]), n(&[])].concat(), RAW), (23, 5, vec![], "accepted"),
        (24, 5, caps(&[Some(1), Some(5)]), "accepted"), (24, 5, caps(&[None, Some(5)]), RAW), (24, 5, caps(&[Some(5), None]), RAW), (24, 5, caps(&[Some(6)]), RAW), (24, 0, caps(&[]), RAW),
        (25, 0, grid(&[[0; 4], [1, 2, 3, 4]]), "accepted"), (25, 0, grid(&[[1, 2, 3, 5], [2, 3, 4, 1]]), RAW), (25, 0, grid(&[[0, 1, 2, 3], [4, 0, 0, 0]]), RAW),
        (26, 0, rows(&[]), "accepted"), (26, 5, rows(&[row(&[1], Some(5), mark(&who, 6, true), &[1]), row(&[], Some(5), mark(&who, 6, true), &[])]), "accepted"),
        (26, 0, rows(&[row(&[1], None, mark(&who, 6, true), &[1]), row(&[], Some(0), mark(&who, 6, true), &[])]), "accepted"),
        (26, 5, rows(&[row(&[1], Some(5), mark(&who, 6, true), &[1]), row(&[], None, mark(&who, 6, true), &[])]), RAW),
        (26, 5, rows(&[row(&[1], Some(5), mark(&who, 6, true), &[1]), row(&[], Some(5), mark(&who, 7, true), &[])]), RAW),
        (26, 0, rows(&[row(&[1], Some(5), mark(&who, 6, true), &[1]), row(&[], None, mark(&who, 6, true), &[])]), RAW),
        (27, 0, k(&[&who]), "accepted"), (27, 0, k(&[&other]), "Custom(6000)"),
    ];
    let mut c = |ix: &'static str, what: String, args: Vec<u8>, list: Vec<One>, anchor: &'static str| {
        out.push(Case { krate: "vectors", ix, what: said(what), data: [disc("global", ix), args].concat(), acc: Acc::Several(list), anchor, expect: Equal })
    };
    for (i, (what, a, change, anchor)) in list.into_iter().enumerate() {
        c("go", format!("constraint {what}, {a}, list {i}"), [&[what][..], &a.to_le_bytes()].concat(), vec![One::State(state(change)), One::At(who), One::At(owner)], anchor);
    }
    let pool = |slots: [u64; 4], owners: [&Address; 2]| [disc("account", "Pool"), slots.map(|x| x.to_le_bytes()).concat(), owners.map(|k| k.to_bytes()).concat()].concat();
    for (what, a, slots, owners, anchor) in [
        (0, 4u64, [1, 2, 3, 4], [&who; 2], "accepted"), (0, 5, [1, 2, 3, 4], [&who; 2], RAW), (1, 0, [0; 4], [&other, &who], "accepted"), (1, 0, [0; 4], [&other; 2], RAW),
        (2, 10, [1, 2, 3, 4], [&who; 2], "accepted"), (2, 11, [1, 2, 3, 4], [&who; 2], RAW), (2, 0, [MAX, 0, 0, 1], [&who; 2], PANIC),
    ] {
        c("pool", format!("constraint {what}, {a} in {slots:?}, {}", owners[1] == &who), [&[what][..], &a.to_le_bytes()].concat(), vec![One::State(pool(slots, owners)), One::At(who)], anchor);
    }
    for names in [&[][..], &["", "alice", "bob"]] {
        c("make", format!("the space of {names:?}"), t(names).remove(0).1, vec![One::Pda(vec![b"new".to_vec()], None), One::Payer, One::System], "accepted");
    }
    out
}

/// named_values: constants of Solana's crates, plain enums, renamed imports, `size_of_val`, `==` of structs.
fn named_cases() -> Vec<Case> {
    const RAW: &str = "Custom(2003)";
    let mut out = vec![];
    let mut c = |krate: &'static str, ix: &'static str, what: String, args: Vec<u8>, acc: Acc, anchor: &'static str| {
        out.push(Case { krate, ix, what: what.leak(), data: [disc("global", ix), args].concat(), acc, anchor, expect: Equal })
    };
    let list = |of: &[Vec<u8>]| [(of.len() as u32).to_le_bytes().to_vec(), of.concat()].concat();
    let text = |x: &[u8]| [(x.len() as u32).to_le_bytes().to_vec(), x.to_vec()].concat();
    let pair = |hash: u8, n: u64, stage: u8, name: &[u8], on: u8, cap: Option<u64>| {
        [vec![hash; 32], n.to_le_bytes().to_vec(), vec![stage], text(name), vec![on], cap.map_or(vec![0], |x| [vec![1], x.to_le_bytes().to_vec()].concat())].concat()
    };
    let one = || pair(1, 2, 3, b"name", 1, Some(4));
    // mode, stage, least, hash, other, two pairs, hashes, keys, tags, texts
    let state = |mode: u8, stage: u8, least: u8, hashes: [u8; 2], two: Vec<u8>, many: [usize; 4]| {
        let of = |n: usize, size: usize| list(&(0..n).map(|i| vec![i as u8 + 1; size]).collect::<Vec<_>>());
        let texts = list(&(0..many[3]).map(|i| text(&vec![b'x'; 2 * i + 1])).collect::<Vec<_>>());
        [disc("account", "State"), vec![mode, stage, least], vec![hashes[0]; 32], vec![hashes[1]; 32], one(), two, of(many[0], 32), of(many[1], 32), of(many[2], 20), texts].concat()
    };
    let plain = || state(1, 1, 2, [2, 2], one(), [3, 2, 1, 3]);
    let staged = |stage, least| state(1, stage, least, [2, 2], one(), [3, 2, 1, 3]);
    let hashed = |a, b| state(1, 1, 2, [a, b], one(), [3, 2, 1, 3]);
    let paired = |two| state(1, 1, 2, [2, 2], two, [3, 2, 1, 3]);
    let long = |many| state(1, 1, 2, [2, 2], one(), many);
    let at = |x: &str| -> Address { x.parse().unwrap() };
    let (rent, clock, pid) = (at("SysvarRent111111111111111111111111111111111"), at("SysvarC1ock11111111111111111111111111111111"), at(PID));
    let vault = Address::find_program_address(&[b"vault", pid.as_ref()], &pid).0;
    let who = Address::new_from_array([3; 32]);
    let other = {
        let mut k = [3; 32];
        k[31] = 4;
        Address::new_from_array(k)
    };
    for (i, (what, a, s, key, anchor)) in [
        (0u8, 0u64, plain(), who, "accepted"), (0, 0, state(0, 1, 2, [2, 2], one(), [3, 2, 1, 3]), who, RAW), (0, 0, state(2, 1, 2, [2, 2], one(), [3, 2, 1, 3]), who, RAW),
        (1, 10_060_500, plain(), who, "accepted"), (1, 10_060_501, plain(), who, RAW), (1, 3_020_100, plain(), who, RAW),
        (2, 0, staged(0, 0), who, RAW), (2, 0, staged(1, 0), who, "accepted"), (2, 0, staged(3, 0), who, "accepted"),
        (3, 0, staged(1, 2), who, "accepted"), (3, 0, staged(2, 2), who, RAW), (3, 0, staged(3, 2), who, RAW),
        (4, 0, hashed(2, 2), who, "accepted"), (4, 0, hashed(2, 3), who, RAW),
        (5, 0, paired(one()), who, RAW), (5, 0, paired(pair(2, 2, 3, b"name", 1, Some(4))), who, "accepted"), (5, 0, paired(pair(1, 3, 3, b"name", 1, Some(4))), who, "accepted"),
        (5, 0, paired(pair(1, 2, 2, b"name", 1, Some(4))), who, "accepted"), (5, 0, paired(pair(1, 2, 3, b"nama", 1, Some(4))), who, "accepted"), (5, 0, paired(pair(1, 2, 3, b"names", 1, Some(4))), who, "accepted"),
        (5, 0, paired(pair(1, 2, 3, b"name", 0, Some(4))), who, "accepted"), (5, 0, paired(pair(1, 2, 3, b"name", 1, Some(5))), who, "accepted"), (5, 0, paired(pair(1, 2, 3, b"name", 1, None)), who, "accepted"),
        (6, 0, hashed(3, 2), who, "accepted"), (6, 0, hashed(4, 2), who, RAW), (6, 0, long([0, 2, 1, 3]), who, RAW),
        (7, 3, hashed(3, 2), who, "accepted"), (7, 2, hashed(3, 2), who, RAW), (7, 4, hashed(4, 2), who, RAW),
        (8, 0, paired(one()), who, RAW), (8, 0, paired(pair(2, 2, 3, b"name", 1, Some(4))), who, "accepted"), (8, 0, paired(pair(1, 9, 3, b"name", 1, Some(4))), who, RAW),
        (9, 112, plain(), who, "accepted"), (9, 111, plain(), who, RAW),
        (10, 0, plain(), rent, "accepted"), (10, 0, plain(), clock, RAW),
        (11, 3, plain(), who, "accepted"), (11, 2, plain(), who, RAW),
        (12, 0, plain(), who, "accepted"), (12, 0, plain(), other, RAW), (13, 0, plain(), who, "accepted"), (13, 0, plain(), other, RAW),
        (14, 0, plain(), vault, "accepted"), (14, 0, plain(), who, RAW),
        (15, 84, plain(), who, "accepted"), (15, 83, plain(), who, RAW), (15, 0, long([0; 4]), who, "accepted"), (15, 132, long([0, 1, 5, 0]), who, "accepted"),
        (16, 10, plain(), who, "accepted"), (16, 11, plain(), who, RAW), (16, 1, plain(), who, RAW), (16, 0, plain(), who, "accepted"),
        (17, 10, plain(), who, "accepted"), (17, 20, plain(), who, RAW),
        (18, 21, plain(), who, "accepted"), (18, 9, plain(), who, RAW), (18, 0, long([0; 4]), who, "accepted"),
        (19, 6, plain(), who, "accepted"), (19, 3, plain(), who, RAW),
        (20, 0, staged(0, 0), who, "accepted"), (20, 0, staged(1, 0), who, "accepted"), (20, 0, staged(2, 0), who, RAW), (20, 0, staged(3, 0), who, "accepted"),
        (21, 1, plain(), who, "accepted"), (21, 2, plain(), who, RAW), (21, 5, plain(), who, "accepted"), (21, 1, long([0; 4]), who, RAW),
    ].into_iter().enumerate() {
        c("named_values", "go", format!("constraint {what}, {a}, state {i}"), [vec![what], a.to_le_bytes().to_vec(), vec![3; 32]].concat(), Acc::Several(vec![One::State(s), One::At(key)]), anchor);
    }
    c("named_values", "go", "a stage that is not one".into(), [vec![2], vec![0; 40]].concat(), Acc::Several(vec![One::State(staged(4, 0)), One::At(who)]), "Custom(3003)");
    c("named_values", "make", "the `INIT_SPACE` a type gives itself".into(), vec![], Acc::Init(b"held", None), "accepted");
    c("named_values_032", "make", "max_len(32 * 4) is 32".into(), vec![], Acc::Init(b"held", None), "accepted");

    let signers = |n: usize, hash: u8| One::State([disc("account", "Signers"), list(&vec![vec![9; 64]; n]), vec![hash; 32]].concat());
    for (what, a, s, anchor) in [
        ("all of them", 2_000_000_032, signers(2, 5), "accepted"), ("another hash", 2_000_000_032, signers(2, 6), RAW),
        ("another number of keys", 2_000_000_032, signers(1, 5), RAW), ("another amount", 2_000_000_031, signers(2, 5), RAW),
    ] {
        c("named_values_032", "read", what.into(), [u64::to_le_bytes(a).to_vec(), vec![5; 32]].concat(), Acc::Several(vec![s, One::State(vec![])]), anchor);
    }
    c("named_values_032", "read", "an account of another program".into(), [2_000_000_032u64.to_le_bytes().to_vec(), vec![5; 32]].concat(), Acc::Several(vec![signers(2, 5), One::At(clock)]), RAW);
    out
}

/// trait_methods: the methods a type has of its own, of a trait, or of what it dereferences to.
fn trait_cases() -> Vec<Case> {
    const RAW: &str = "Custom(2003)";
    let said = |s: String| -> &'static str { s.leak() };
    let mut out = vec![];
    let mut c = |ix: &'static str, what: String, args: Vec<u8>, list: Vec<One>, anchor: &'static str| {
        out.push(Case { krate: "trait_methods", ix, what: said(what), data: [disc("global", ix), args].concat(), acc: Acc::Several(list), anchor, expect: Equal })
    };
    let at = |x: &str| -> Address { x.parse().unwrap() };
    let (native, wrapped, me) = (at("SysvarC1ock11111111111111111111111111111111"), at("SysvarRent111111111111111111111111111111111"), at(PID));
    let [who, other] = [3, 5].map(|b| Address::new_from_array([b; 32]));
    let mut hash = [3u8; 32];
    hash[2] = 7;
    // version, hash, tagged (its hash and number), two, kind, who, at
    let state = |version: u8, hash: [u8; 32], tagged: ([u8; 32], u64), two: [[u8; 4]; 2], kind: u8, who: &Address, at: u64| {
        One::State([disc("account", "State"), vec![version], hash.to_vec(), tagged.0.to_vec(), tagged.1.to_le_bytes().to_vec(), two.concat(), vec![kind], who.to_bytes().to_vec(), at.to_le_bytes().to_vec()].concat())
    };
    let two = [[1, 0, 0, 0], [2, 0, 0, 0]];
    let of = |version, who| state(version, hash, (hash, 9), two, 1, who, 12);
    let plain = || of(5, &other);
    for (i, (what, given, a, s, anchor)) in [
        (0u8, hash, 0u64, of(5, &who), "accepted"), (0, hash, 0, of(4, &who), RAW), (0, hash, 0, of(3, &who), RAW),
        (1, hash, 0, of(5, &who), "accepted"), (1, hash, 0, of(2, &who), "accepted"), (1, hash, 0, of(1, &who), RAW), (1, hash, 0, of(6, &who), RAW),
        (2, hash, 0, of(5, &who), "accepted"), (2, hash, 0, of(5, &other), RAW), (2, hash, 0, of(5, &native), RAW),
        (3, hash, 0, of(5, &me), "accepted"), (3, hash, 0, of(5, &who), RAW),
        (4, hash, 0, plain(), "accepted"), (4, [3; 32], 0, plain(), RAW),
        (5, hash, 0, state(5, [3; 32], (hash, 9), two, 1, &who, 0), "accepted"), (5, hash, 0, plain(), RAW),
        (6, hash, 2, plain(), "accepted"), (6, hash, 3, plain(), RAW), (6, hash, 32, plain(), PANIC),
        (7, hash, 7, plain(), "accepted"), (7, hash, 263, plain(), RAW), (7, hash, 8, plain(), RAW),
        (8, hash, 9, plain(), "accepted"), (8, hash, 100, plain(), RAW),
        (9, hash, 8, plain(), "accepted"), (9, hash, 7, plain(), RAW), (9, hash, 100, plain(), RAW), (9, hash, 7, state(5, hash, (hash, 9), two, 0, &who, 0), "accepted"),
        (10, hash, 0, state(5, [1; 32], (hash, 9), two, 1, &who, 0), "accepted"), (10, hash, 0, state(5, hash, ([1; 32], 9), two, 1, &who, 0), RAW),
        (11, hash, 1, plain(), "accepted"), (11, hash, 2, plain(), RAW), (12, hash, 2, plain(), "accepted"), (12, hash, 1, plain(), RAW),
        (13, hash, 0, of(5, &who), "accepted"), (13, hash, 0, of(5, &other), RAW),
        (14, hash, 3, of(2, &who), "accepted"), (14, hash, 3, of(1, &who), RAW), (14, hash, 5, of(2, &who), RAW),
        (15, hash, 7, plain(), "accepted"), (15, hash, 12, plain(), RAW), (15, hash, 0, state(5, hash, (hash, 9), two, 1, &who, 3), "accepted"),
        (16, hash, 64, plain(), "accepted"), (16, hash, 32, plain(), RAW),
        (17, hash, 0, plain(), "accepted"), (17, hash, 0, state(5, hash, (hash, 9), two, 0, &who, 0), RAW),
        (18, hash, 7, plain(), "accepted"), (18, hash, 9, plain(), RAW),
        (19, hash, 3, plain(), "accepted"), (19, hash, 4, plain(), RAW), (19, hash, 4, state(5, hash, (hash, 9), two, 0, &who, 0), "accepted"),
    ].into_iter().enumerate() {
        c("go", format!("constraint {what}, {a}, state {i}"), [vec![what], given.to_vec(), a.to_le_bytes().to_vec()].concat(), vec![s, One::At(who)], anchor);
    }
    for (what, asked, state_who, anchor) in [("another key", native, wrapped, "accepted"), ("the same key", native, native, RAW), ("wrapped already", wrapped, wrapped, "accepted")] {
        let s = state(5, hash, (hash, 9), two, 1, &state_who, 12);
        c("go", format!("constraint 13, {what}"), [vec![13], hash.to_vec(), vec![0; 8]].concat(), vec![s, One::At(asked)], anchor);
    }

    let near = |kind: u8| if kind == 0 { b"near".to_vec() } else { b"far".to_vec() };
    let tag = [8u8; 32];
    for (what, kind, asked, wrong, d, anchor) in [
        ("right", 0, who, 9, Some(THEIRS), "accepted"), ("right, another kind", 1, who, 9, Some(THEIRS), "accepted"), ("right, the native mint", 1, native, 9, Some(THEIRS), "accepted"),
        ("another hash", 0, who, 0, Some(THEIRS), "Custom(2006)"), ("another tag", 0, who, 1, Some(THEIRS), "Custom(2006)"), ("`a` where `b` is", 0, who, 2, Some(THEIRS), "Custom(2006)"),
        ("another kind", 0, who, 3, Some(THEIRS), "Custom(2006)"), ("not the wrapped one", 0, native, 4, Some(THEIRS), "Custom(2006)"), ("another label", 0, who, 5, Some(THEIRS), "Custom(2006)"),
        ("another program", 0, who, 9, Some(PID), "Custom(2012)"),
    ] {
        let pick = |n: u8, a: Vec<u8>, b: Vec<u8>| if wrong == n { b } else { a };
        let to = if asked == native { wrapped } else { asked };
        let args = [hash.to_vec(), tag.to_vec(), vec![0; 8], two.concat(), vec![kind], asked.to_bytes().to_vec()].concat();
        let list = vec![
            One::Pda(vec![pick(0, hash.to_vec(), vec![3; 32]), pick(1, tag.to_vec(), vec![9; 32])], None),
            One::Pda(vec![pick(2, vec![2, 0, 0, 0], vec![1, 0, 0, 0]), vec![1, 0, 0, 0], pick(3, near(kind), near(1 - kind)), near(1)], None),
            One::Pda(vec![pick(4, to.to_bytes().to_vec(), asked.to_bytes().to_vec()), near(kind), pick(5, b"tagged".to_vec(), b"Tagged".to_vec())], None),
            One::Key(d.unwrap()),
        ];
        c("seeds", what.into(), args, list, anchor);
    }
    let theirs = |version: u8, id: [u8; 32]| [disc("account", "Theirs"), vec![version], id.to_vec()].concat();
    for (what, seed, data, anchor) in [
        ("right", hash, theirs(3, hash), "accepted"), ("not the latest", hash, theirs(5, hash), RAW), ("another id", hash, theirs(3, tag), RAW), ("another address", tag, theirs(3, hash), "Custom(2006)"),
    ] {
        c("theirs", what.into(), hash.to_vec(), vec![One::Theirs(vec![seed.to_vec()], data)], anchor);
    }
    out
}

/// account_reads: sysvars, the fields of `AccountInfo`, options, what a mint and a token account hold.
fn read_cases() -> Vec<Case> {
    let key = |k: &str| Address::from_str(k).unwrap();
    let (pid, spl) = (key(PID), key(TOKEN));
    let [low, high, other] = [3, 200, 5].map(|b| Address::new_from_array([b; 32]));
    let at = |k: &str, data: Vec<u8>| One::Owned(key("Sysvar1111111111111111111111111111111111111"), key(k), data);
    let clock = |slot: u64, start: i64, epoch: u64, now: i64| {
        at("SysvarC1ock11111111111111111111111111111111", [slot.to_le_bytes(), start.to_le_bytes(), epoch.to_le_bytes(), [9; 8], now.to_le_bytes()].concat())
    };
    let schedule = |warmup: u8, first: u64| at("SysvarEpochSchedu1e111111111111111111111111", [&[1; 16][..], &[warmup], &[2; 8], &first.to_le_bytes()].concat());
    let bad = "Custom(2003)";
    let mut out = vec![];
    let mut c = |name: &'static str, what: &'static str, args: &[u8], list: Vec<One>, anchor: &'static str| {
        out.push(Case { krate: "account_reads", ix: name, what, data: [&disc("global", name), args].concat(), acc: Acc::Several(list), anchor, expect: Equal })
    };
    for (what, a, b, anchor) in [
        ("two sysvars", clock(1, 5, 6, 7), schedule(0, 1), "accepted"),
        ("two sysvars, warmup", clock(1, -9, 6, -5), schedule(1, 7), "accepted"),
        ("the clock's negative time", clock(1, -9, 6, -6), schedule(0, 7), bad),
        ("the clock's slot", clock(9, 5, 6, 7), schedule(0, 7), bad),
        ("the clock's epoch start", clock(1, 7, 6, 7), schedule(0, 7), bad),
        ("the schedule's fields", clock(1, 5, 6, 7), schedule(1, 8), bad),
        ("another account than the clock", One::Owned(pid, low, vec![0; 40]), schedule(0, 7), "Custom(3015)"),
        ("the clock for the schedule", clock(1, 5, 6, 7), One::Same(0), "Custom(3015)"),
    ] {
        c("sysvars", what, &[], vec![a, b], anchor);
    }
    c("hashes", "the slot hashes, always refused", &[], vec![One::Key("SysvarS1otHashes111111111111111111111111111")], "Custom(3015)");

    let state = |until: i64, closed: u8, next: Option<Address>, fee: Option<u16>, delta: Option<i32>, on: Option<bool>| {
        let some = |x: Option<Vec<u8>>| x.map_or(vec![0], |x| [vec![1], x].concat());
        let fields = [some(next.map(|k| k.to_bytes().to_vec())), some(fee.map(|x| x.to_le_bytes().to_vec())), some(delta.map(|x| x.to_le_bytes().to_vec())), some(on.map(|x| vec![x as u8]))];
        [&disc("account", "State"), &until.to_le_bytes()[..], &[closed], &fields.concat()].concat()
    };
    for (what, late, until, epoch, now, anchor) in [
        ("Clock::get, before", 0, 10, 0, 9, "accepted"),
        ("Clock::get, too late", 0, 10, 0, 10, bad),
        ("Clock::get, negative times", 0, -1, 0, -2, "accepted"),
        ("Clock::get, after", 1, 10, 3, 10, "accepted"),
        ("Clock::get, too early", 1, 10, 3, 9, bad),
        ("Clock::get, another epoch", 1, 10, 4, 10, bad),
    ] {
        // the instruction ignores its second account, which sets the clock
        c("clock", what, &[late], vec![One::State(state(until, 0, None, None, None, None)), clock(1, 1, epoch, now)], anchor);
    }

    let any = |owner: Address, n: usize| One::Owned(owner, low, vec![1; n]);
    let (yes, no, rent) = ("accepted", bad, LiteSVM::new().minimum_balance_for_rent_exemption(0));
    for (what, n, a, b, anchor) in [
        ("lamports, enough", 0, One::Funded(low, rent), high, yes),
        ("lamports, one less", 0, One::Funded(low, rent - 1), high, no),
        ("lamports, too many", 0, One::Funded(low, 500_000_000), high, no),
        ("owner, the program", 1, any(pid, 1), high, yes),
        ("owner, another", 1, any(spl, 1), high, no),
        ("no data", 2, any(pid, 0), high, yes),
        ("one byte of data", 2, any(pid, 1), high, no),
        ("five bytes", 3, any(pid, 5), high, yes),
        ("six bytes", 3, any(pid, 6), high, yes),
        ("seven bytes", 3, any(pid, 7), high, no),
        ("signer", 4, One::Payer, high, yes),
        ("no signature", 4, any(pid, 1), high, no),
        ("writable", 5, any(pid, 1), high, yes),
        ("read only", 5, One::At(low), high, no),
        ("executable", 6, One::Key(TOKEN), high, yes),
        ("not executable", 6, any(pid, 1), high, no),
        ("the default key as owner", 7, One::Funded(low, 1_000_000), high, yes),
        ("another owner than the default key", 7, any(pid, 1), high, no),
        ("the default key", 7, One::System, high, no),
        ("key below", 8, any(pid, 1), high, yes),
        ("the same key", 8, any(pid, 1), low, no),
        ("key above", 8, any(pid, 1), Address::new_from_array([2; 32]), no),
        ("key above in its last byte", 8, any(pid, 1), last(3, 2), no),
        ("key below in its last byte", 8, any(pid, 1), last(3, 4), yes),
        ("not below, above", 9, any(pid, 1), last(3, 2), yes),
        ("not below, the same", 9, any(pid, 1), low, yes),
        ("not below, below", 9, any(pid, 1), last(3, 255), no),
        ("at most, the same", 10, any(pid, 1), low, yes),
        ("at most, below", 10, any(pid, 1), high, yes),
        ("at most, above", 10, any(pid, 1), last(3, 0), no),
    ] {
        c("info", what, &[n], vec![a, One::At(b)], anchor);
    }

    let me = low;
    let s = |data: Vec<u8>| One::Owned(pid, me, data);
    for (what, n, a, anchor) in [
        ("a bool against false", 0, state(0, 0, None, None, None, None), yes),
        ("a true bool against false", 0, state(0, 1, None, None, None, None), no),
        ("unwrap_or_default of a key", 1, state(0, 0, Some(other), None, None, None), yes),
        ("unwrap_or_default of no key", 1, state(0, 0, None, None, None, None), no),
        ("unwrap_or of a key", 2, state(0, 0, Some(other), None, None, None), yes),
        ("unwrap_or of no key", 2, state(0, 0, None, None, None, None), no),
        ("unwrap_or of a number, none", 3, state(0, 0, None, None, None, None), yes),
        ("unwrap_or of a number", 3, state(0, 0, None, Some(499), None, None), no),
        ("unwrap_or_default, negative", 4, state(0, 0, None, None, Some(-1), None), no),
        ("unwrap_or_default, none", 4, state(0, 0, None, None, None, None), yes),
        ("unwrap_or of a bool", 5, state(0, 0, None, None, None, Some(false)), no),
        ("unwrap_or of no bool", 5, state(0, 0, None, None, None, None), yes),
        ("== None", 6, state(0, 0, None, None, None, None), yes),
        ("== None, some", 6, state(0, 0, Some(other), None, None, None), no),
        ("!= None", 7, state(0, 0, None, Some(0), None, None), yes),
        ("!= None, none", 7, state(0, 0, None, None, None, None), no),
        ("true against a bool", 8, state(0, 1, None, None, None, None), yes),
        ("true against a false bool", 8, state(0, 0, None, None, None, None), no),
        ("unwrap_or_default of a bool", 9, state(0, 1, None, None, None, Some(true)), yes),
        ("unwrap_or_default of no bool", 9, state(0, 1, None, None, None, None), no),
    ] {
        c("options", what, &[n], vec![s(a), One::At(other)], anchor);
    }

    let some = |k: Option<Address>| k.map_or(vec![0; 36], |k| [&[1, 0, 0, 0], k.as_ref()].concat());
    let mint = |authority: Option<Address>, freeze: Option<Address>| One::Owned(spl, low, [&some(authority)[..], &[0; 8], &[6, 1], &some(freeze)].concat());
    let vault = |owner: Address, delegate: Option<Address>, close: Option<Address>| {
        One::Owned(spl, high, [low.as_ref(), owner.as_ref(), &[0; 8], &some(delegate), &[1], &[0; 20], &some(close)].concat())
    };
    for (what, n, a, b, anchor) in [
        ("mint_authority", 0, mint(Some(other), None), vault(low, None, None), yes),
        ("mint_authority, another", 0, mint(Some(low), None), vault(low, None, None), no),
        ("mint_authority, none", 0, mint(None, None), vault(low, None, None), no),
        ("freeze_authority is_some", 1, mint(None, Some(low)), vault(low, None, None), yes),
        ("freeze_authority is_some, none", 1, mint(None, None), vault(low, None, None), no),
        ("freeze_authority unwrap", 2, mint(None, Some(other)), vault(low, None, None), yes),
        ("freeze_authority unwrap, none", 2, mint(None, None), vault(low, None, None), PANIC),
        ("no mint_authority", 3, mint(None, None), vault(low, None, None), yes),
        ("no mint_authority, one", 3, mint(Some(low), None), vault(low, None, None), no),
        ("delegate is_none", 4, mint(None, None), vault(low, None, None), yes),
        ("delegate is_none, one", 4, mint(None, None), vault(low, Some(low), None), no),
        ("close_authority or the owner", 5, mint(None, None), vault(other, None, None), yes),
        ("close_authority", 5, mint(None, None), vault(low, None, Some(other)), yes),
        ("close_authority, another", 5, mint(None, None), vault(other, None, Some(low)), no),
        ("not the delegate", 6, mint(None, None), vault(low, Some(low), None), yes),
        ("the delegate", 6, mint(None, None), vault(low, Some(other), None), no),
    ] {
        c("tokens", what, &[n], vec![a, b, One::At(other)], anchor);
    }
    let elsewhere = One::Owned(spl, Address::new_from_array([9; 32]), [&[0; 44][..], &[6, 1], &[0; 36]].concat());
    for (what, vault, mint, anchor) in [
        ("has_one, both", vault(other, None, None), mint(None, None), yes), ("has_one, another owner", vault(low, None, None), mint(None, None), "Custom(6000)"),
        ("has_one, another mint", vault(other, None, None), elsewhere.clone(), "Custom(2001)"), ("has_one, neither", vault(low, None, None), elsewhere, "Custom(2001)"),
    ] {
        c("held", what, &[], vec![vault, mint, One::At(other)], anchor);
    }
    out
}

/// 31 times the byte `b`, then `z`.
fn last(b: u8, z: u8) -> Address {
    let mut k = [b; 32];
    k[31] = z;
    Address::new_from_array(k)
}

/// token_constraints, with Anchor 1.2.2 and with 0.31.1.
fn token_cases() -> Vec<Case> {
    const TOKEN_2022: &str = "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb";
    let key = |k: &str| Address::from_str(k).unwrap();
    let (pid, spl, t22, me) = (key(PID), key(TOKEN), key(TOKEN_2022), payer().pubkey());
    let [mint, auth, other] = [3, 4, 5].map(|b| Address::new_from_array([b; 32]));
    let pda = |seed: &[u8]| Address::find_program_address(&[seed], &pid).0;
    let ata = |wallet: Address, program: Address, mint: Address| Address::find_program_address(&[wallet.as_ref(), program.as_ref(), mint.as_ref()], &key("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL")).0;
    let config = |program: Address| One::State([&disc("account", "Config"), &[6][..], mint.as_ref(), auth.as_ref(), program.as_ref()].concat());
    let some = |k: Option<Address>| k.map_or(vec![0; 36], |k| [&[1, 0, 0, 0], k.as_ref()].concat());
    // SPL's layouts: a token account, a mint
    let token = |mint: Address, owner: Address| [mint.as_ref(), owner.as_ref(), &[0; 44], &[1], &[0; 56]].concat();
    let minted = |authority: Option<Address>, decimals: u8, freeze: Option<Address>| [&some(authority)[..], &[0; 8], &[decimals, 1], &some(freeze)].concat();
    // a Token-2022 mint with extensions: the account type at 165, then a type, a length and a value for each
    let extended = |tlv: &[(u16, usize)]| {
        let entries = tlv.iter().flat_map(|(t, n)| [&t.to_le_bytes()[..], &(*n as u16).to_le_bytes(), &vec![0; *n]].concat());
        [minted(Some(auth), 6, None), vec![0; 83], vec![1]].concat().into_iter().chain(entries).collect::<Vec<u8>>()
    };
    let any = |owner: Address, data: Vec<u8>| One::Owned(owner, Address::new_unique(), data);
    let (yes, no) = (One::At, One::Absent);
    let mut out = vec![];
    for (krate, new) in [("token_constraints", true), ("token_constraints_031", false)] {
        let mut c = |name: &'static str, what: &'static str, args: &[u8], list: Vec<One>, anchor: &'static str| {
            out.push(Case { krate, ix: name, what, data: [&disc("global", name), args].concat(), acc: Acc::Several(list), anchor, expect: Equal })
        };
        for (what, conf, vault, program, wallet, at, anchor) in [
            ("stored keys, Token", spl, (spl, mint, auth), spl, auth, ata(auth, spl, mint), "accepted"),
            ("stored keys, Token-2022", t22, (t22, mint, auth), t22, auth, ata(auth, t22, mint), "accepted"),
            ("another mint", spl, (spl, other, auth), spl, auth, ata(auth, spl, mint), "Custom(2014)"),
            ("another owner and mint", spl, (spl, other, other), spl, auth, ata(auth, spl, mint), "Custom(2015)"),
            ("another token program", t22, (spl, mint, auth), t22, auth, ata(auth, t22, mint), "Custom(2021)"),
            ("ATA of another program", t22, (t22, mint, auth), spl, other, ata(auth, t22, mint), "Custom(2023)"),
            ("ATA of another owner", spl, (spl, mint, auth), spl, other, ata(auth, spl, mint), "Custom(2015)"),
            ("ATA of the other program", t22, (t22, mint, auth), t22, auth, ata(auth, spl, mint), "Custom(2009)"),
        ] {
            c("stored", what, &[], vec![config(conf), any(vault.0, token(vault.1, vault.2)), One::Owned(program, at, token(mint, wallet))], anchor);
        }
        let state = Address::new_unique();
        for (what, at, a, b, decimals, authority, anchor) in [
            ("classic", ata(auth, spl, mint), mint, auth, 6, Some(state), "accepted"),
            ("classic, another ATA", ata(auth, t22, mint), mint, auth, 6, Some(state), "Custom(2009)"),
            ("classic, token::mint alone", ata(auth, spl, mint), other, auth, 6, Some(state), "Custom(2014)"),
            ("classic, token::authority alone", ata(auth, spl, mint), mint, other, 6, Some(state), "Custom(2015)"),
            ("classic, mint::decimals", ata(auth, spl, mint), mint, auth, 5, None, "Custom(2018)"),
            ("classic, mint::authority", ata(auth, spl, mint), mint, auth, 6, Some(auth), "Custom(2016)"),
        ] {
            let One::State(data) = config(spl) else { unreachable!() };
            c("classic", what, &[], vec![One::Owned(pid, state, data), One::Owned(spl, at, token(mint, auth)), any(spl, token(a, other)), any(spl, token(other, b)), any(spl, minted(authority, decimals, None))], anchor);
        }
        for (what, decimals, a, b, program, anchor) in [
            ("mint::…, all right", 9, (spl, minted(Some(other), 9, Some(auth))), Some(6), TOKEN, "accepted"),
            ("mint::…, no second mint", 9, (t22, minted(Some(other), 9, Some(auth))), None, TOKEN_2022, "accepted"),
            ("mint::…, the second's decimals", 9, (spl, minted(Some(other), 9, Some(auth))), Some(9), TOKEN, "Custom(2018)"),
            ("mint::decimals first", 8, (spl, minted(None, 9, None)), None, TOKEN_2022, "Custom(2018)"),
            ("then mint::authority, none", 9, (spl, minted(None, 9, None)), None, TOKEN_2022, "Custom(2016)"),
            ("mint::authority, another", 9, (spl, minted(Some(auth), 9, None)), None, TOKEN_2022, "Custom(2016)"),
            ("then mint::freeze_authority, none", 9, (spl, minted(Some(other), 9, None)), None, TOKEN_2022, "Custom(2017)"),
            ("mint::freeze_authority, another", 9, (spl, minted(Some(other), 9, Some(other))), None, TOKEN_2022, "Custom(2017)"),
            ("then mint::token_program", 9, (spl, minted(Some(other), 9, Some(auth))), None, TOKEN_2022, "Custom(2022)"),
        ] {
            let b = b.map_or(no.clone(), |d| any(spl, minted(None, d, None)));
            c("mints", what, &[decimals], vec![config(spl), yes(other), any(a.0, a.1), b, One::Key(program)], anchor);
        }
        for (what, owner, there, vault, second, anchor) in [
            ("opened options", yes(auth), true, auth, Some(mint), "accepted"),
            ("opened options, no owner", no.clone(), true, auth, None, PANIC),
            ("opened options, no mint", yes(auth), false, auth, None, PANIC),
            ("opened options, the owner before the mint", yes(auth), false, other, None, "Custom(2015)"),
            ("optional accounts, another mint", yes(auth), true, auth, Some(other), "Custom(2014)"),
        ] {
            let mint_ = if there { One::Owned(spl, mint, minted(None, 6, None)) } else { no.clone() };
            c("opened", what, &[], vec![owner, mint_, any(spl, token(mint, vault)), second.map_or(no.clone(), |m| any(spl, token(m, auth)))], anchor);
        }

        let (at_mint, at_vault, state) = (pda(b"mint"), pda(b"vault"), Address::new_unique());
        let One::State(stored) = config(spl) else { unreachable!() };
        let stored = One::Owned(pid, state, stored);
        for (what, decimals, at, program, anchor) in [
            ("new mint, freeze authority", 9, One::Funded(at_mint, 0), TOKEN, "accepted"),
            ("new mint, of the program it names", 255, One::Funded(at_mint, 0), TOKEN_2022, "accepted"),
            ("new mint, funded", 0, One::Funded(at_mint, 1_000_000), TOKEN, "accepted"),
            ("new mint, funded beyond the rent", 0, One::Funded(at_mint, 3_000_000), TOKEN, "accepted"),
            ("new mint, another address", 0, One::Funded(other, 0), TOKEN, "Custom(2006)"),
            ("new mint, there already", 0, One::Owned(spl, at_mint, minted(Some(auth), 0, None)), TOKEN, "Custom(0)"),
        ] {
            c("new_mint", what, &[decimals], vec![One::Payer, stored.clone(), at, One::Key(TOKEN), One::Key(program), One::System], anchor);
        }
        for (what, at, program, anchor) in [
            ("mint if needed, new", One::Funded(at_mint, 0), TOKEN, "accepted"),
            ("mint if needed, new, Token-2022", One::Funded(at_mint, 1), TOKEN_2022, "accepted"),
            ("mint if needed, there", One::Owned(spl, at_mint, minted(Some(me), 6, None)), TOKEN, "accepted"),
            ("mint if needed, freeze authority", One::Owned(spl, at_mint, minted(Some(me), 5, Some(me))), TOKEN, "Custom(2017)"),
            ("mint if needed, authority first", One::Owned(spl, at_mint, minted(Some(auth), 5, Some(me))), TOKEN, "Custom(2016)"),
            ("mint if needed, decimals", One::Owned(spl, at_mint, minted(Some(me), 5, None)), TOKEN_2022, "Custom(2018)"),
            ("mint if needed, program", One::Owned(spl, at_mint, minted(Some(me), 6, None)), TOKEN_2022, "Custom(2022)"),
        ] {
            c("plain_mint", what, &[], vec![One::Payer, at, One::Key(if program == TOKEN { TOKEN_2022 } else { TOKEN }), One::Key(program), One::System], anchor);
        }
        for (what, decimals, at, anchor) in [
            ("mint if needed, freeze authority, new", 7, One::Funded(at_mint, 0), "accepted"),
            ("mint if needed, freeze authority, there", 7, One::Owned(spl, at_mint, minted(Some(auth), 7, Some(state))), "accepted"),
            ("mint if needed, no freeze authority", 7, One::Owned(spl, at_mint, minted(Some(auth), 7, None)), "Custom(2017)"),
            ("mint if needed, another freeze authority", 7, One::Owned(spl, at_mint, minted(Some(auth), 7, Some(auth))), "Custom(2017)"),
        ] {
            c("need_mint", what, &[decimals], vec![One::Payer, stored.clone(), at, One::Key(TOKEN), One::System], anchor);
        }

        let plain = minted(Some(auth), 6, None);
        let refused = "InvalidAccountData";
        for (what, data, program, at, anchor) in [
            ("new token account", plain.clone(), TOKEN, One::Funded(at_vault, 0), "accepted"),
            ("new token account, funded", plain.clone(), TOKEN, One::Funded(at_vault, 1_000_000), "accepted"),
            ("new token account, there already", plain.clone(), TOKEN, One::Owned(spl, at_vault, token(mint, me)), "Custom(0)"),
            ("Token-2022, no extension", plain.clone(), TOKEN_2022, One::Funded(at_vault, 0), "accepted"),
            ("Token-2022, transfer fee", extended(&[(1, 108)]), TOKEN_2022, One::Funded(at_vault, 0), "accepted"),
            ("Token-2022, not transferable", extended(&[(9, 0)]), TOKEN_2022, One::Funded(at_vault, 0), "accepted"),
            ("Token-2022, hook and metadata pointer", extended(&[(18, 64), (14, 64)]), TOKEN_2022, One::Funded(at_vault, 5), "accepted"),
            ("Token-2022, pausable", extended(&[(26, 33)]), TOKEN_2022, One::Funded(at_vault, 0), if new { "accepted" } else { refused }),
            ("Token-2022, extension 28", extended(&[(28, 32)]), TOKEN_2022, One::Funded(at_vault, 0), refused),
            ("Token-2022, extension 25", extended(&[(25, 56)]), TOKEN_2022, One::Funded(at_vault, 0), if new { "accepted" } else { refused }),
            ("Token-2022, extension 24", extended(&[(24, 196)]), TOKEN_2022, One::Funded(at_vault, 0), "accepted"),
            ("Token-2022, an account type and no more", extended(&[]), TOKEN_2022, One::Funded(at_vault, 0), if new { "accepted" } else { refused }),
            ("Token-2022, one byte more", [extended(&[]), vec![7]].concat(), TOKEN_2022, One::Funded(at_vault, 0), "accepted"),
            ("Token-2022, a cut value", extended(&[(1, 108)])[..200].to_vec(), TOKEN_2022, One::Funded(at_vault, 0), refused),
        ] {
            let mint = One::Owned(key(program), mint, data);
            c("new_token", what, &[], vec![One::Payer, mint, at, One::Key(program), One::System], anchor);
        }
        for (what, owner, at, anchor) in [
            ("token account if needed, new", spl, One::Funded(at_vault, 0), "accepted"),
            ("token account if needed, funded", spl, One::Funded(at_vault, 3_000_000), "accepted"),
            ("token account if needed, there", spl, One::Owned(spl, at_vault, token(mint, me)), "accepted"),
            ("token account if needed, mint first", spl, One::Owned(spl, at_vault, token(other, auth)), "Custom(2014)"),
            ("token account if needed, owner", t22, One::Owned(spl, at_vault, token(mint, auth)), "Custom(2015)"),
            ("token account if needed, program", t22, One::Owned(spl, at_vault, token(mint, me)), "Custom(2021)"),
        ] {
            let programs = if owner == spl { [TOKEN_2022, TOKEN] } else { [TOKEN, TOKEN_2022] };
            c("need_token", what, &[], vec![One::Payer, One::Owned(owner, mint, plain.clone()), at, One::Key(programs[0]), One::Key(programs[1]), One::System], anchor);
        }

        let (a, b, d) = (pda(b"a"), pda(b"b"), pda(b"c"));
        for (what, space, conf, at, anchor) in [
            ("untyped accounts, new", 5, spl, 0, "accepted"),
            ("untyped accounts, empty and funded", 0, other, 2_000_000, "accepted"),
            ("untyped accounts, another address", 5, spl, 1, "Custom(2006)"),
        ] {
            let b = if at == 1 { other } else { b };
            c("slots", what, &u16::to_le_bytes(space), vec![One::Payer, config(conf), One::Funded(a, 0), One::Funded(b, 0), One::Funded(d, at), One::System], anchor);
        }
        for (what, space, at_a, at_c, anchor) in [
            ("untyped if needed, new", 5, One::Funded(a, 0), One::Funded(d, 7), "accepted"),
            ("untyped if needed, there", 5, One::Owned(pid, a, vec![1; 5]), One::Owned(other, d, vec![2; 9]), "accepted"),
            ("untyped if needed, another space", 5, One::Owned(other, a, vec![1; 4]), One::Funded(d, 0), "Custom(2019)"),
            ("untyped if needed, another owner", 5, One::Owned(other, a, vec![1; 5]), One::Funded(d, 0), "Custom(2004)"),
            ("untyped if needed, another given owner", 5, One::Funded(a, 0), One::Owned(pid, d, vec![2; 9]), "Custom(2004)"),
        ] {
            c("need_slot", what, &u16::to_le_bytes(space), vec![One::Payer, config(other), at_a, at_c, One::System], anchor);
        }
    }
    out
}

fn cases() -> Vec<Case> {
    let s = |fields: &[&[u8]]| [disc("account", "S"), fields.concat()].concat();
    let n = |v: u64| s(&[&v.to_le_bytes()]);
    let ix = |name: &str, args: &[u8]| [disc("global", name), args.to_vec()].concat();
    let arith = |balance: u64, div: u64, small: u8| Acc::State(s(&[&balance.to_le_bytes(), &div.to_le_bytes(), &[small]]));
    let one = 1u64.to_le_bytes();
    let two64 = (1u128 << 64).to_le_bytes();
    let big = |v: u128| s(&[&v.to_le_bytes()]);
    let w = |v: u16| s(&[&v.to_le_bytes()]);
    // 4 + 2 * 3 * 2 + 5 bytes of arrays, a vector of one `[u8; 4]`, a byte
    let table = |last: u8| [disc("account", "Table"), vec![7; 21], 1u32.to_le_bytes().to_vec(), vec![7; 4], vec![last]].concat();
    let space = |n: u32| [&n.to_le_bytes()[..], &vec![0; n as usize]].concat();
    let c = |krate, ix, what, data, acc, anchor, expect| Case { krate, ix, what, data, acc, anchor, expect };

    let pid = Address::from_str(PID).unwrap();
    let event_tag = 0x1d9acb512ea545e4u64.to_le_bytes().to_vec();
    use One::*;
    let some = |v: u64| State(n(v));
    let owned_by = |k: &str| State([disc("account", "O"), Address::from_str(k).unwrap().to_bytes().to_vec()].concat());
    let at = |seed: &[u8], d: Option<Vec<u8>>| Pda(vec![seed.to_vec()], d);
    let bump = |seed: &[u8]| Address::find_program_address(&[seed], &pid).1;
    let kept = |b: u8| Pda(vec![b"kept".to_vec()], Some([disc("account", "B"), vec![b]].concat()));
    let of = |k: &str| Pda(vec![b"of".to_vec(), Address::from_str(k).unwrap().to_bytes().to_vec()], Some(n(1)));
    let opt = |ix_: &'static str, what, list: Vec<One>, anchor, expect| c("optional_accounts", ix_, what, ix(ix_, &[]), Acc::Several(list), anchor, expect);
    let missing = |ix_: &'static str, what, list: Vec<One>, anchor| c("optional_missing", ix_, what, ix(ix_, &[]), Acc::Several(list), anchor, Equal);
    // seed_forms: the account's fields, whose numbers have all their bytes different
    const WIDE: u128 = 0x0102030405060708090a0b0c0d0e0f10;
    let numbers = |e: i64, f: u8| {
        let ints = [&0x0102u16.to_le_bytes()[..], &0x01020304u32.to_le_bytes(), &0x0102030405060708u64.to_le_bytes(), &WIDE.to_le_bytes(), &e.to_le_bytes(), &[f]];
        [disc("account", "N"), ints.concat()].concat()
    };
    let filled = |f: u8| numbers(-2, f);
    let pda = |seeds: &[&[u8]], d: Vec<u8>| Pda(seeds.iter().map(|s| s.to_vec()).collect(), Some(d));
    let be: [&[u8]; 5] = [&[1, 2], &[1, 2, 3, 4], &[1, 2, 3, 4, 5, 6, 7, 8], &[255, 255, 255, 255, 255, 255, 255, 254], &[9]];
    let slices = |hash: &[u8], text: &[u8]| {
        let owner = Address::from_str(TOKEN).unwrap();
        let seeds: [&[u8]; 4] = [b"the text", owner.as_ref(), hash, &[8, 7, 6, 5, 4, 3, 2, 1]];
        let n = Address::find_program_address(&seeds, &pid).0;
        vec![Key(TOKEN), pda(&seeds, filled(9)), pda(&[n.as_ref(), text], filled(9))]
    };
    let forms = |name: &'static str, what, args: &[u8], list, anchor| c("seed_forms", name, what, ix(name, args), Acc::Several(list), anchor, Equal);
    // other_crates: `Pool` and the first `Config` are the shared crate's
    let hash = [1, 2, 3, 4, 5, 6];
    let params = |kind: u8, hash: &[u8], least: u64| [&[kind], hash, &least.to_le_bytes(), &[9; 6]].concat();
    let pool = |owner: Address, amount: u64| [disc("account", "Pool"), owner.to_bytes().to_vec(), vec![1], vec![7; 6], amount.to_le_bytes().to_vec()].concat();
    let config = |v: u64| [disc("account", "Config"), v.to_le_bytes().to_vec()].concat();
    let pool_at = |hash: &[u8], d: Vec<u8>| Theirs(vec![b"pool".to_vec(), hash.to_vec(), 3u64.to_le_bytes().to_vec()], d);
    let mine = payer().pubkey();
    let shared = |ix_: &'static str, what, args: &[u8], list: Vec<One>, anchor| c("other_crates", ix_, what, ix(ix_, args), Acc::Several(list), anchor, Equal);
    // nested_values: the offsets of the values a test changes
    let list = |items: &[&[u8]]| [(items.len() as u32).to_le_bytes().to_vec(), items.concat()].concat();
    let bytes = |x: &[u8]| [(x.len() as u32).to_le_bytes().to_vec(), x.to_vec()].concat();
    let call = |data: &[u8], ids: &[&[u8]]| [bytes(data), list(ids)].concat();
    let batch = |calls: usize, roles: &[u8]| [list(&vec![&call(&[5], &[])[..]; calls]), bytes(roles)].concat();
    let book = [
        &disc("account", "Book")[..], &[1, 7, 0, 0, 8, 0, 1, 9, 0], &[1, 0], &[2, 1], &list(&[&call(b"abc", &[&[1, 2]]), &call(b"", &[])]), &list(&[&bytes(b"ab"), &bytes(b"")]),
        &list(&[&[0], &[1, 3, 4], &[0]]), &list(&[&[0, 1, 0, 1, 2, 0]]), &list(&[&batch(1, &[0, 2])]), &[9],
    ].concat();
    let (rule, flag, role, data_len, tag, grid, inner_role) = (14, 18, 20, 25, 65, 76, 101);
    let with = |i: usize, x: u8| Acc::State([&book[..i], &[x], &book[i + 1..]].concat());
    let read = |calls: usize, roles: &[u8], two: [u8; 2], last: u8| ix("read", &[batch(calls, roles), two.to_vec(), vec![last]].concat());
    let set = |names: &[&[u8]], on: u8| ix("set", &[list(&names.iter().map(|n| bytes(n)).collect::<Vec<_>>().iter().map(|n| &n[..]).collect::<Vec<_>>()), vec![0, 1, 0, 1, 2, 0, on, 3, 0]].concat());
    let nested = |name: &'static str, what, data: Vec<u8>, acc, anchor| c("nested_values", name, what, data, acc, anchor, Equal);
    let good = || read(2, &[1], [0, 2], 9);
    let room = |n: usize| Acc::State([&book[..], &vec![6; n]].concat());
    let floats = |what, pair: u32, wide: u64, point: u32, first: f32, anchor| {
        let list = |x: &[u8]| [&[1, 0, 0, 0], x].concat();
        let there = s(&[&first.to_le_bytes(), &[0; 4], &list(&[0; 8]), &list(&[0, 0, 0, 0, 7]), &[9]]);
        c("float_elements", "put", what, ix("put", &[&pair.to_le_bytes()[..], &wide.to_le_bytes(), &point.to_le_bytes()].concat()), Acc::State(there), anchor, Equal)
    };
    // imported_ids: a config that names two programs, then an account of each and one of the third
    let ids = |ix_: &'static str, what, list: Vec<One>, anchor| c("imported_ids", ix_, what, ix(ix_, &[]), Acc::Several(list), anchor, Equal);
    const SYSTEM: &str = "11111111111111111111111111111111";
    const LOADER: &str = "BPFLoaderUpgradeab1e11111111111111111111111";
    const METADATA: &str = "metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s";
    const MEMO: &str = "MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr";
    let routers = |a: &str, b: &str| State([disc("account", "Config"), Address::from_str(a).unwrap().to_bytes().to_vec(), Address::from_str(b).unwrap().to_bytes().to_vec()].concat());
    let theirs = || Theirs(vec![], vec![]);
    let of_theirs = || Theirs(vec![b"x".to_vec()], vec![]);
    let named = |s: &[u8]| [&[4u8][..], &(s.len() as u32).to_le_bytes(), s].concat();
    // cached_copy: every field that points to bytes, then those without a value
    let inner = [&[3u8][..], &[1; 32], &2u32.to_le_bytes(), &named(b"ab")[1..], &named(b"cde")[1..]].concat();
    let copied = |what, optional: bool| {
        let or = |x: &[u8]| if optional { x.to_vec() } else { vec![0] };
        let list = [&[1u8, 1][..], &named(b"list")[1..]].concat();
        let kind = [&[1u8][..], &[4; 32], &[9]].concat();
        let data = [disc("account", "S"), vec![2; 32], inner.clone(), or(&[&[1u8][..], &[3; 32]].concat()), or(&list), or(&kind), or(&[&[1u8][..], &inner].concat()), vec![1, 0, 2, 0], named(b"text")[1..].to_vec(), vec![0; 5]];
        c("cached_copy", "wipe", what, ix("wipe", &[]), Acc::State(data.concat()), "accepted", Equal)
    };
    // tuple_field: `list` holds a value per bool, and one without; then `deep`, with a bool of its first tuple and one of its array
    let tupled = |list: &[u8], first: u8, last: u8| {
        let list = [&(list.len() as u32 + 1).to_le_bytes()[..], &list.iter().flat_map(|b| [&[8, 1, *b][..], &[3; 32]].concat()).collect::<Vec<_>>(), &[9, 0]].concat();
        [&list[..], &5u16.to_le_bytes(), &[first, 1, 0, 2, last]].concat()
    };
    let duo = |n: u16, b: u8| [&n.to_le_bytes()[..], &[b]].concat();
    let pairs = [&2u32.to_le_bytes()[..], &[8, 1, 1], &[4; 32], &[9, 0], &6u64.to_le_bytes(), &7u64.to_le_bytes()].concat();
    let tuple = |ix_: &'static str, what, pair: (u64, u64), rest: &[u8], args: &[u8], room, anchor| {
        let there = s(&[&pair.0.to_le_bytes(), &pair.1.to_le_bytes(), &3u64.to_le_bytes(), &[1, 2, 3, 4, 1], rest, &vec![0; room]]);
        c("tuple_field", ix_, what, ix(ix_, args), Acc::State(there), anchor, Equal)
    };
    // data_enums: a plan with this rule, these steps, this last step, this rate, and room after it
    let plan = |rule: &[u8], steps: &[&[u8]], last: &[u8], rate: &[u8], room: usize| {
        [disc("account", "Plan"), vec![5; 32], rule.to_vec(), (steps.len() as u32).to_le_bytes().to_vec(), steps.concat(), last.to_vec(), rate.to_vec(), 7u64.to_le_bytes().to_vec(), vec![0; room]].concat()
    };
    let pay = [&[1u8][..], &9u64.to_le_bytes()].concat();
    let cap = |kind: &[u8]| [&[1u8][..], &8u64.to_le_bytes(), kind].concat();
    let between = |strict: u8, last: u8| [&[2u8][..], &3u32.to_le_bytes(), &[strict, 1, last]].concat();
    let many = |steps: &[&[u8]]| [&[5u8][..], &(steps.len() as u32).to_le_bytes(), &steps.concat()].concat();
    let only = [&[3u8][..], &[6; 32]].concat();
    let live = |bits: u32| [&[1u8][..], &bits.to_le_bytes()].concat();
    let ruled = |ix_: &'static str, what, rule: Vec<u8>, anchor| c("data_enums", ix_, what, ix(ix_, &[]), Acc::State(plan(&rule, &[&pay, &[0], &[2, 1]], &[1, 2, 0], &[0, 4, 0], 0)), anchor, Equal);
    let rest = |what, steps: &[&[u8]], last: &[u8], rate: &[u8], anchor| c("data_enums", "read", what, ix("read", &[]), Acc::State(plan(&[0], steps, last, rate, 0)), anchor, Equal);
    let put = |what, new: Vec<u8>, step: &[u8], bits: u32, old: Vec<u8>, room, anchor| {
        c("data_enums", "put", what, ix("put", &[&new, step, &bits.to_le_bytes()].concat()), Acc::State(plan(&old, &[&pay, &[2, 1]], &[1, 2, 0], &live(5), room)), anchor, Equal)
    };
    let make = |what, rule: Vec<u8>, anchor| c("data_enums", "make", what, ix("make", &rule), Acc::Init(b"plan", None), anchor, Equal);
    let ended = |ix_: &'static str| {
        let mut data = plan(&[0], &[], &[0], &[0, 4, 0], 0);
        let end = data.len() - 8;
        data[end] = 8;
        c("data_enums", ix_, "another number after them", ix(ix_, &[]), Acc::State(data), "Custom(2003)", Equal)
    };
    // known_programs: the programs `Types` takes, then the ids `Ids` compares, in their order
    const PROGRAMS: [&str; 4] = [METADATA, MEMO, "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb", "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL"];
    const IDS: [&str; 8] = [PROGRAMS[0], PROGRAMS[0], PROGRAMS[1], PROGRAMS[3], PROGRAMS[2], "So11111111111111111111111111111111111111112", LOADER, SYSTEM];
    // computed_addresses: the right accounts, but for the one at an index; `n` is 700
    let key = |k: &str| Address::from_str(k).unwrap();
    let derived = |seeds: &[&[u8]], of: &str| Address::find_program_address(seeds, &key(of));
    let config_bump = derived(&[b"config"], PID).1;
    let zc = |ix_: &'static str, what, list: Vec<One>, anchor| c("zero_copy", ix_, what, ix(ix_, &[]), Acc::Several(list), anchor, Equal);
    let zc_032 = |ix_: &'static str, what, list: Vec<One>, anchor| Case { krate: "zero_copy_032", ..zc(ix_, what, list, anchor) };
    let me = payer().pubkey();
    let z = |n: u64, k: u64| [disc("account", "Z"), n.to_le_bytes().to_vec(), k.to_le_bytes().to_vec()].concat();
    let board = |n: u64, len: usize| [&disc("account", "Board"), &[&n.to_le_bytes()[..], me.as_ref()].concat()[..len]].concat();
    let vault = |amount: u64| Address::find_program_address(&[b"vault", me.as_ref(), &amount.to_le_bytes(), &[1, 2, 3]], &pid);
    let part = |x: u64, y: i16| [&x.to_le_bytes()[..], &y.to_le_bytes(), &[9; 6]].concat();
    let zc_pool = |amount: u64, total: u128, delta: i32, y: i16, x: u64| {
        let head = [me.as_ref(), &amount.to_le_bytes(), &total.to_le_bytes(), &delta.to_le_bytes(), &[vault(11).1, 1, 2, 3]].concat();
        [disc("account", "Pool"), head, part(5, y), part(6, 0), part(x, 0)].concat()
    };
    let packed = |n: u64, m: u16| [&disc("account", "Packed")[..], &[1], me.as_ref(), &n.to_le_bytes(), &m.to_le_bytes()].concat();
    let padded = |on: u8, n: u64, k: u16| [&disc("account", "Padded")[..], &[on], &[7; 7], &n.to_le_bytes(), &k.to_le_bytes(), &[7; 6]].concat();
    let sizes = |v: &[u64]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
    let any = || Acc::State(n(0));
    let addresses = |what, n: u16, bump_: u8, wrong: Option<(usize, One)>, anchor| {
        let mut list = vec![Key(THEIRS), At(derived(&[b"config"], PID).0), At(derived(&[b"vault", key(THEIRS).as_ref(), &n.to_le_bytes()], PID).0), At(derived(&[b"other", &[bump_]], SYSTEM).0), System];
        if let Some((i, x)) = wrong { list[i] = x }
        c("computed_addresses", "pdas", what, ix("pdas", &[&n.to_le_bytes()[..], &[bump_]].concat()), Acc::Several(list), anchor, Equal)
    };
    let associated = |what, wrong: Option<(usize, One)>, anchor| {
        let of = |program: &str| At(derived(&[key(THEIRS).as_ref(), key(program).as_ref(), key(PID).as_ref()], PROGRAMS[3]).0);
        let mut list = vec![Key(THEIRS), Key(PID), Key(PROGRAMS[2]), of(TOKEN), of(PROGRAMS[2]), State(vec![])];
        if let Some((i, x)) = wrong { list[i] = x }
        c("computed_addresses", "tokens", what, ix("tokens", &[]), Acc::Several(list), anchor, Equal)
    };
    // each its own, but for the one at an index
    let known = |ix_: &'static str, what, wrong: Option<(usize, One)>, anchor| {
        let mut list: Vec<One> = if ix_ == "types" { PROGRAMS.map(Program).to_vec() } else { IDS.map(Key).to_vec() };
        if let Some((i, x)) = wrong { list[i] = x }
        c("known_programs", ix_, what, ix(ix_, &[]), Acc::Several(list), anchor, Equal)
    };
    vec![
        ids("far", "each its own", vec![System, Key(LOADER), Key(PID)], "accepted"),
        ids("far", "ID is the imported one, not ours", vec![Key(PID), Key(LOADER), Key(PID)], "Custom(2012)"),
        ids("far", "a renamed module's ID", vec![System, System, Key(PID)], "Custom(2012)"),
        ids("far", "crate::ID", vec![System, Key(LOADER), System], "Custom(2012)"),
        ids("named", "each its own", vec![System, System, Key(PID), Key(PID)], "accepted"),
        ids("named", "memo::ID of a module here", vec![Key(MEMO), System, Key(PID), Key(PID)], "Custom(2012)"),
        ids("named", "metadata::id() of a module here", vec![System, Key(METADATA), Key(PID), Key(PID)], "Custom(2003)"),
        ids("named", "ID, with another in a module", vec![System, System, System, Key(PID)], "Custom(2012)"),
        ids("named", "crate::id()", vec![System, System, Key(PID), System], "Custom(2003)"),
        ids("held", "each its owner", vec![routers(PID, THEIRS), State(vec![]), theirs(), theirs(), of_theirs(), Program(THEIRS)], "accepted"),
        ids("held", "owner = config.router", vec![routers(PID, THEIRS), theirs(), theirs(), theirs(), of_theirs(), Program(THEIRS)], "Custom(2004)"),
        ids("held", "owner = config.inner.router @ E", vec![routers(PID, THEIRS), State(vec![]), State(vec![]), theirs(), of_theirs(), Program(THEIRS)], "Custom(6000)"),
        ids("held", "owner = program.key()", vec![routers(PID, THEIRS), State(vec![]), theirs(), State(vec![]), of_theirs(), Program(THEIRS)], "Custom(2004)"),
        ids("held", "seeds::program = config.inner.router", vec![routers(PID, SYSTEM), State(vec![]), Payer, theirs(), of_theirs(), Program(THEIRS)], "Custom(2006)"),
        ids("held", "Program<'info>, not executable", vec![routers(PID, THEIRS), State(vec![]), theirs(), theirs(), of_theirs(), Key(THEIRS)], "Custom(3009)"),
        copied("every value", true),
        copied("None, an empty variant", false),
        ended("read"),
        ended("tell"),
        ruled("read", "a variant without values", vec![0], "accepted"),
        ruled("read", "a number, None", cap(&[0]), "accepted"),
        ruled("read", "a number, Some of a variant", cap(&[1, 1]), "accepted"),
        ruled("read", "a struct and an array", between(1, 0), "accepted"),
        ruled("read", "a key", only.clone(), "accepted"),
        ruled("read", "a string", named("é".as_bytes()), "accepted"),
        ruled("read", "a vector of enums", many(&[&pay, &[2, 1], &[0]]), "accepted"),
        ruled("read", "no such variant", vec![6], "Custom(3003)"),
        ruled("read", "no such option in a variant", cap(&[2, 1]), "Custom(3003)"),
        ruled("read", "no such variant in a variant", cap(&[1, 2]), "Custom(3003)"),
        ruled("read", "a bool of 2 in the struct", between(2, 0), "Custom(3003)"),
        ruled("read", "a bool of 2 in the array", between(1, 2), "Custom(3003)"),
        ruled("read", "a string not in UTF-8", named(&[0xff]), "Custom(3003)"),
        ruled("read", "no such variant in the vector", many(&[&[3]]), "Custom(3003)"),
        ruled("read", "a bool of 2 in the vector", many(&[&pay, &[2, 2]]), "Custom(3003)"),
        rest("nothing, None", &[], &[0], &live(0), "accepted"),
        rest("no such variant in the account's vector", &[&pay, &[3]], &[0], &live(0), "Custom(3003)"),
        rest("Some of no such variant", &[], &[1, 3], &live(0), "Custom(3003)"),
        rest("infinity", &[], &[0], &live(f32::INFINITY.to_bits()), "accepted"),
        rest("NaN", &[], &[0], &live(f32::NAN.to_bits()), "Custom(3003)"),
        c("data_enums", "read", "values past the end", ix("read", &[]), Acc::State([disc("account", "Plan"), vec![5; 32], vec![3; 32]].concat()), "Custom(3003)", Equal),
        put("the same length", cap(&[0]), &[2, 1], 6, cap(&[0]), 0, "accepted"),
        put("longer: what follows moves", many(&[&pay, &pay]), &pay, 6, vec![0], 40, "accepted"),
        put("shorter", vec![0], &[0], 6, only.clone(), 0, "accepted"),
        put("longer than the account", only.clone(), &pay, 6, vec![0], 38, "Custom(3004)"),
        put("just fits", only.clone(), &pay, 6, vec![0], 39, "accepted"),
        put("a NaN", vec![0], &[0], f32::NAN.to_bits(), vec![0], 0, "Custom(3004)"),
        put("an argument that is no variant", vec![6], &[0], 6, vec![0], 0, "Custom(102)"),
        put("an argument with a bool of 2", between(1, 2), &[0], 6, vec![0], 0, "Custom(102)"),
        make("the largest variant: INIT_SPACE", only.clone(), "accepted"),
        make("larger than its #[max_len]", named(&[b'a'; 150]), "Custom(3004)"),
        ruled("tell", "a variant without values", vec![0], "accepted"),
        ruled("tell", "a vector of enums", many(&[&pay, &[2, 1], &[0]]), "accepted"),
        addresses("each its own", 700, config_bump, None, "accepted"),
        addresses("Config::pda().0 @ E", 700, config_bump, Some((1, System)), "Custom(6000)"),
        addresses("vault_pda(owner, n).0, of another owner", 700, config_bump, Some((0, System)), "Custom(2012)"),
        addresses("vault_pda(owner, n).0, another account", 700, config_bump, Some((2, System)), "Custom(2012)"),
        addresses("a PDA of the System program", 700, config_bump, Some((3, Key(PID))), "Custom(2003)"),
        addresses("the same, or n == 9", 9, config_bump, Some((3, Key(PID))), "accepted"),
        addresses("Config::pda().1", 700, config_bump - 1, None, "Custom(2003)"),
        associated("each its own", None, "accepted"),
        associated("get_associated_token_address", Some((3, System)), "Custom(2012)"),
        associated("get_associated_token_address_with_program_id", Some((4, System)), "Custom(2012)"),
        associated("the first one there: another token program", Some((2, Key(TOKEN))), "Custom(2012)"),
        associated("*c.to_account_info().owner", Some((5, System)), "Custom(2003)"),
        known("types", "each its own", None, "accepted"),
        known("types", "another for Metadata", Some((0, Program(PROGRAMS[1]))), "Custom(3008)"),
        known("types", "another for Memo", Some((1, Program(PROGRAMS[0]))), "Custom(3008)"),
        known("types", "another for Token2022", Some((2, Program(PROGRAMS[0]))), "Custom(3008)"),
        known("types", "another for AssociatedToken", Some((3, Program(PROGRAMS[0]))), "Custom(3008)"),
        known("types", "not executable", Some((0, Key(PROGRAMS[0]))), "Custom(3009)"),
        known("ids", "each its own", None, "accepted"),
        known("ids", "another for mpl_token_metadata::ID", Some((0, Key(THEIRS))), "Custom(2012)"),
        known("ids", "another for metadata::ID, renamed", Some((1, Key(THEIRS))), "Custom(2012)"),
        known("ids", "another for memo::ID", Some((2, Key(THEIRS))), "Custom(2012)"),
        known("ids", "another for associated_token::ID", Some((3, Key(THEIRS))), "Custom(2012)"),
        known("ids", "another for token_2022::ID", Some((4, Key(THEIRS))), "Custom(2012)"),
        known("ids", "another for native_mint::ID", Some((5, Key(THEIRS))), "Custom(2012)"),
        known("ids", "another for bpf_loader_upgradeable::ID", Some((6, Key(THEIRS))), "Custom(2012)"),
        known("ids", "another for System::id()", Some((7, Key(THEIRS))), "Custom(2012)"),
        nested("read", "every value as it must be", good(), room(0), "accepted"),
        nested("read", "another last field", read(2, &[1], [0, 2], 8), room(0), "Custom(2003)"),
        nested("read", "another number of calls", read(1, &[1], [0, 2], 9), room(0), "Custom(2003)"),
        nested("read", "more batches than roles", read(2, &[], [0, 2], 9), room(0), "Custom(2003)"),
        nested("read", "[Rule; 3]: a bool of 2", good(), with(rule, 2), "Custom(3003)"),
        nested("read", "[bool; 2]: 2", good(), with(flag, 2), "Custom(3003)"),
        nested("read", "[Role; 2]: 3", good(), with(role, 3), "Custom(3003)"),
        nested("read", "Vec<Call>: bytes beyond the end", good(), with(data_len, 200), "Custom(3003)"),
        nested("read", "Vec<Call>: 2^24 calls more", good(), with(data_len - 1, 1), "Custom(3003)"),
        nested("read", "Vec<Option<u16>>: a tag of 2", good(), with(tag, 2), "Custom(3003)"),
        nested("read", "Vec<[Rule; 2]>: a bool of 2", good(), with(grid, 2), "Custom(3003)"),
        nested("read", "Vec<Batch>: a role of 3", good(), with(inner_role, 3), "Custom(3003)"),
        nested("read", "one byte short", good(), Acc::State(book[..102].to_vec()), "Custom(3003)"),
        nested("read", "argument: a role of 3 in a vector", read(2, &[1, 3], [0, 2], 9), room(0), "Custom(102)"),
        nested("read", "argument: a role of 3 in an array", read(2, &[1], [0, 3], 9), room(0), "Custom(102)"),
        nested("read", "argument: one byte short", good()[..good().len() - 1].to_vec(), room(0), "Custom(102)"),
        nested("add", "written back in place", ix("add", &[]), room(3), "accepted"),
        nested("set", "shorter names", set(&[b"x"], 1), room(0), "accepted"),
        nested("set", "longer names, in the room left", set(&[b"xyz", b"", b"0123456789"], 0), room(30), "accepted"),
        nested("set", "no room for them", set(&[b"xyz", b"", b"0123456789"], 0), room(3), "Custom(3004)"),
        nested("set", "argument: a bool of 2", set(&[b"x"], 2), room(0), "Custom(102)"),
        floats("read back, then written", 1.5f32.to_bits(), 2.5f64.to_bits(), 3.5f32.to_bits(), 0.5, "accepted"),
        floats("infinities", f32::INFINITY.to_bits(), f64::NEG_INFINITY.to_bits(), f32::MAX.to_bits(), f32::INFINITY, "accepted"),
        floats("a NaN in the array read", 0, 0, 0, f32::NAN, "Custom(3003)"),
        floats("a NaN written in the array", f32::NAN.to_bits(), 0, 0, 0.5, "Custom(3004)"),
        floats("a NaN written in the vector", 0, f64::NAN.to_bits(), 0, 0.5, "Custom(3004)"),
        floats("a NaN written in a struct of a vector", 0, 0, f32::NAN.to_bits(), 0.5, "Custom(3004)"),
        c("empty_elements", "go", "a vector of no element", ix("go", &[]), Acc::State(s(&[&[0, 0, 0, 0, 1]])), "Custom(3003)", Refused("which takes no memory")),
        shared("pool", "a pool of the other program", &params(1, &hash, 50), vec![Payer, pool_at(&hash, pool(mine, 50))], "accepted"),
        shared("pool", "a pool of this program", &params(1, &hash, 50), vec![Payer, State(pool(mine, 50))], "Custom(3007)"),
        shared("pool", "another type", &params(1, &hash, 50), vec![Payer, pool_at(&hash, config(50))], "Custom(3002)"),
        shared("pool", "one byte short", &params(1, &hash, 50), vec![Payer, pool_at(&hash, pool(mine, 50)[..54].to_vec())], "Custom(3003)"),
        shared("pool", "kind 2 in the arguments", &params(2, &hash, 50), vec![Payer, pool_at(&hash, pool(mine, 50))], "Custom(102)"),
        shared("pool", "arguments one byte short", &params(1, &hash, 50)[..20], vec![Payer, pool_at(&hash, pool(mine, 50))], "Custom(102)"),
        shared("pool", "seeds: another hash", &params(1, &[6; 6], 50), vec![Payer, pool_at(&hash, pool(mine, 50))], "Custom(2006)"),
        shared("pool", "has_one: SharedError::Zero", &params(1, &hash, 50), vec![Payer, pool_at(&hash, pool(pid, 50))], "Custom(6000)"),
        shared("pool", "at_least: fewer", &params(1, &hash, 51), vec![Payer, pool_at(&hash, pool(mine, 50))], "Custom(6001)"),
        shared("pool", "at_least: 999, below their TOP", &params(1, &hash, 50), vec![Payer, pool_at(&hash, pool(mine, 999))], "accepted"),
        shared("pool", "at_least: their TOP", &params(1, &hash, 50), vec![Payer, pool_at(&hash, pool(mine, 1000))], "Custom(6001)"),
        shared("pool", "our TOP, our LANES: 7", &params(1, &hash, 0), vec![Payer, pool_at(&hash, pool(mine, 7))], "Custom(2003)"),
        shared("pool", "8, below Pool::LEAST", &params(1, &hash, 0), vec![Payer, pool_at(&hash, pool(mine, 8))], "Custom(6001)"),
        shared("pool", "Pool::LEAST", &params(1, &hash, 0), vec![Payer, pool_at(&hash, pool(mine, 10))], "accepted"),
        shared("board", "a zero-copy account of the other program", &[], vec![Theirs(vec![], board(5, 40)), Payer], "accepted"),
        shared("board", "n: 6", &[], vec![Theirs(vec![], board(6, 40)), Payer], "Custom(2003)"),
        shared("board", "too short", &[], vec![Theirs(vec![], board(5, 39)), Payer], "Custom(3003)"),
        shared("board", "of this program", &[], vec![State(board(5, 40)), Payer], "Custom(3007)"),
        shared("configs", "ours is written back, not theirs", &[], vec![State(config(5)), Theirs(vec![], config(8))], "accepted"),
        shared("configs", "theirs for ours", &[], vec![Theirs(vec![], config(5)), Theirs(vec![], config(8))], "Custom(3007)"),
        shared("configs", "ours for theirs", &[], vec![State(config(5)), State(config(8))], "Custom(3007)"),
        shared("programs", "each its own", &[], vec![Program(THEIRS), Key(TOKEN), Theirs(vec![], vec![]), Key(THEIRS)], "accepted"),
        shared("programs", "another for the shared one", &[], vec![Key(TOKEN), Key(TOKEN), Theirs(vec![], vec![]), Key(THEIRS)], "Custom(3008)"),
        shared("programs", "the shared one, not executable", &[], vec![Key(THEIRS), Key(TOKEN), Theirs(vec![], vec![]), Key(THEIRS)], "Custom(3009)"),
        shared("programs", "another for the nested id", &[], vec![Program(THEIRS), Key(THEIRS), Theirs(vec![], vec![]), Key(THEIRS)], "Custom(3008)"),
        shared("programs", "owner = common::ID", &[], vec![Program(THEIRS), Key(TOKEN), State(vec![]), Key(THEIRS)], "Custom(2004)"),
        shared("programs", "address = common::id()", &[], vec![Program(THEIRS), Key(TOKEN), Theirs(vec![], vec![]), Key(TOKEN)], "Custom(2012)"),
        opt("read", "both there", vec![some(5), Payer, some(1)], "accepted", Equal),
        opt("read", "both absent", vec![Absent, Absent, some(1)], "accepted", Equal),
        opt("read", "its constraint", vec![some(6), Absent, some(1)], "Custom(2003)", Equal),
        opt("read", "another type", vec![kept(1), Absent, some(1)], "Custom(3002)", Equal),
        opt("read", "not a signer", vec![Absent, Key(TOKEN), some(1)], "Custom(3010)", Equal),
        opt("read", "the program for a required one", vec![Absent, Absent, Absent], "Custom(3007)", Equal),
        opt("read", "none left for the required one", vec![Absent, Absent], "Custom(3005)", Equal),
        opt("read", "none left for an optional one", vec![Absent], "Custom(3005)", Equal),
        opt("owned", "has_one, there", vec![owned_by(TOKEN), Key(TOKEN), owned_by(TOKEN)], "accepted", Equal),
        opt("owned", "has_one, target absent", vec![owned_by(TOKEN), Absent, Absent], "Custom(2020)", Equal),
        opt("owned", "has_one, another", vec![owned_by(PID), Key(TOKEN), Absent], "Custom(2001)", Equal),
        opt("owned", "has_one of an optional one", vec![owned_by(TOKEN), Key(TOKEN), owned_by(PID)], "Custom(6000)", Equal),
        opt("named", "has_one with an error, target absent", vec![owned_by(TOKEN), Absent], "Custom(2020)", Equal),
        opt("named", "has_one with an error, both absent", vec![Absent, Absent], "accepted", Equal),
        opt("either", "is_some, there", vec![some(1), some(1), Absent], "accepted", Equal),
        opt("either", "is_some, absent", vec![some(1), Absent, Absent], "Custom(2003)", Equal),
        opt("either", "is_some or 5", vec![some(5), Absent, Absent], "accepted", Equal),
        opt("either", "is_none, there", vec![some(5), some(1), Payer], "Custom(2003)", Equal),
        opt("either", "is_none of an absent one's", vec![some(5), Absent, Payer], "accepted", Equal),
        opt("opened", "unwrap, there", vec![some(1), some(2), Same(1)], "accepted", Equal),
        opt("opened", "unwrap, too small", vec![some(2), some(2), Same(1)], "Custom(2003)", Equal),
        opt("opened", "unwrap, another key", vec![some(1), some(2), Same(0)], "Custom(2003)", Equal),
        opt("opened", "unwrap, absent", vec![some(1), Absent, Same(0)], PANIC, Equal),
        opt("required", "ok_or in a seed, there", vec![of(TOKEN), Key(TOKEN)], "accepted", Equal),
        opt("required", "ok_or in a seed, another", vec![of(TOKEN), Payer], "Custom(2006)", Equal),
        opt("required", "ok_or in a seed, absent", vec![of(TOKEN), Absent], "Custom(6001)", Equal),
        opt("found", "seeds, both there", vec![at(b"pda", Some(n(5))), kept(bump(b"kept"))], "accepted", Equal),
        opt("found", "seeds, both absent", vec![Absent, Absent], "accepted", Equal),
        opt("found", "seeds, another address", vec![some(5), Absent], "Custom(2006)", Equal),
        opt("found", "seeds, then its constraint", vec![at(b"pda", Some(n(6))), Absent], "Custom(2003)", Equal),
        opt("found", "seeds, a wrong bump", vec![Absent, kept(bump(b"kept") - 1)], "Custom(2006)", Equal),
        opt("add", "written back", vec![some(1), some(2), some(3)], "accepted", Equal),
        opt("add", "absent, nothing written", vec![Absent, some(2), some(3)], "accepted", Equal),
        opt("add", "both absent", vec![Absent, Absent, some(3)], "accepted", Equal),
        opt("add", "twice, the first and the last", vec![some(1), Absent, Same(0)], "Custom(2040)", Equal),
        opt("add", "twice, the last two", vec![Absent, some(2), Same(1)], "Custom(2040)", Equal),
        opt("add", "twice, both optional", vec![some(1), Same(0), some(3)], "Custom(2040)", Equal),
        opt("shut", "close", vec![some(1), Payer], "accepted", Equal),
        opt("shut", "close, absent", vec![Absent, Payer], "accepted", Equal),
        opt("shut", "close to an absent one", vec![some(1), Absent], "Custom(2020)", Equal),
        opt("shut", "close, both absent", vec![Absent, Absent], "Custom(2020)", Equal),
        opt("shut", "close to itself", vec![some(1), Same(0)], "Custom(2011)", Equal),
        opt("create", "init", vec![at(b"new", None), Payer, System], "accepted", Equal),
        opt("create", "init, absent", vec![Absent, Absent, Absent], "accepted", Equal),
        opt("create", "init, no payer", vec![at(b"new", None), Absent, System], "Custom(2020)", Equal),
        opt("create", "init, no System program", vec![at(b"new", None), Payer, Absent], "Custom(2020)", Equal),
        opt("create", "init, the address first", vec![at(b"old", None), Absent, Absent], "Custom(2006)", Equal),
        opt("ensure", "init_if_needed, new", vec![at(b"new", None), Payer, System], "accepted", Equal),
        opt("ensure", "init_if_needed, new, no payer", vec![at(b"new", None), Absent, System], "Custom(2020)", Equal),
        opt("ensure", "init_if_needed, there, no payer", vec![at(b"new", Some(n(1))), Absent, System], "accepted", Equal),
        opt("ensure", "init_if_needed, no System program", vec![at(b"new", Some(n(1))), Payer, Absent], "Custom(2020)", Equal),
        opt("fresh", "zero", vec![State(vec![0; 16]), State(vec![0; 16])], "accepted", Equal),
        opt("fresh", "zero, absent", vec![Absent, State(vec![0; 16])], "accepted", Equal),
        opt("fresh", "zero twice", vec![State(vec![0; 16]), Same(0)], "Custom(2013)", Equal),
        opt("fresh", "zero, the other not zero", vec![State(vec![0; 16]), some(1)], "Custom(2013)", Equal),
        opt("fresh", "zero, not zero", vec![some(1), State(vec![0; 16])], "Custom(2013)", Equal),
        opt("grow", "realloc", vec![some(1), some(2), Payer, System], "accepted", Equal),
        opt("grow", "realloc, absent", vec![Absent, some(2), Payer, System], "accepted", Equal),
        opt("grow", "realloc twice", vec![some(1), Same(0), Payer, System], "Custom(3017)", Equal),
        missing("go", "all there", vec![some(1), some(6), State(vec![0; 16])], "accepted"),
        missing("go", "all there, the optional one wrong", vec![some(1), some(7), State(vec![0; 16])], "Custom(2003)"),
        missing("go", "the last left out", vec![some(1), some(6)], "accepted"),
        missing("go", "both left out", vec![some(5)], "accepted"),
        missing("go", "left out is `None`", vec![some(1)], "Custom(2003)"),
        missing("go", "absent, then left out", vec![some(5), Absent], "accepted"),
        missing("between", "a required one left out", vec![some(1)], "Custom(3005)"),
        missing("between", "absent, then the required one", vec![Absent, some(1)], "accepted"),
        c("checked_arith", "sub", "500 - 1 >= 100", ix("sub", &1u64.to_le_bytes()), arith(500, 1, 1), "accepted", Equal),
        c("checked_arith", "sub", "50 - 1 >= 100", ix("sub", &1u64.to_le_bytes()), arith(50, 1, 1), "Custom(2003)", Equal),
        c("checked_arith", "sub", "0 - 1 >= 100", ix("sub", &1u64.to_le_bytes()), arith(0, 1, 1), PANIC, Equal),
        c("checked_arith", "add", "u64::MAX + 1 <= 1000", ix("add", &1u64.to_le_bytes()), arith(u64::MAX, 1, 1), PANIC, Equal),
        c("checked_arith", "add", "999 + 1 <= 1000", ix("add", &1u64.to_le_bytes()), arith(999, 1, 1), "accepted", Equal),
        c("checked_arith", "div", "7 / 0 == 0", ix("div", &[]), arith(7, 0, 1), PANIC, Equal),
        c("checked_arith", "div", "7 / 9 == 0", ix("div", &[]), arith(7, 9, 1), "accepted", Equal),
        c("checked_arith", "rem", "7 % 0 == 1", ix("rem", &[]), arith(7, 0, 1), PANIC, Equal),
        c("checked_arith", "rem", "7 % 3 == 1", ix("rem", &[]), arith(7, 3, 1), "accepted", Equal),
        c("checked_arith", "mul", "10 * 10 < 1000", ix("mul", &[]), arith(10, 10, 1), "accepted", Equal),
        c("checked_arith", "mul", "2^32 * 2^32 < 1000", ix("mul", &[]), arith(1 << 32, 1 << 32, 1), PANIC, Equal),
        c("checked_arith", "small", "255u8 + 1 > 0", ix("small", &[]), arith(7, 1, 255), PANIC, Equal),
        c("checked_arith", "small", "254u8 + 1 > 0", ix("small", &[]), arith(7, 1, 254), "accepted", Equal),
        c("checked_arith", "small_sub", "0u8 - 1 < 10", ix("small_sub", &[]), arith(7, 1, 0), PANIC, Equal),
        c("checked_arith", "small_sub", "5u8 - 1 < 10", ix("small_sub", &[]), arith(7, 1, 5), "accepted", Equal),
        c("checked_arith", "small_mul", "16u8 * 16 < 200", ix("small_mul", &[]), arith(7, 1, 16), PANIC, Equal),
        c("checked_arith", "small_mul", "15u8 * 15 < 200", ix("small_mul", &[]), arith(7, 1, 15), "Custom(2003)", Equal),
        c("checked_arith", "small_mul", "14u8 * 14 < 200", ix("small_mul", &[]), arith(7, 1, 14), "accepted", Equal),
        c("checked_arith", "guarded", "0 != 0 && 7 / 0 > 1", ix("guarded", &[]), arith(7, 0, 1), "Custom(2003)", Equal),
        c("checked_arith", "guarded", "2 != 0 && 7 / 2 > 1", ix("guarded", &[]), arith(7, 2, 1), "accepted", Equal),
        c("checked_arith", "either", "0 == 0 || 7 / 0 > 1", ix("either", &[]), arith(7, 0, 1), "accepted", Equal),
        c("checked_arith", "either", "7 == 0 || 7 / 7 > 1", ix("either", &[]), arith(7, 7, 1), "Custom(2003)", Equal),
        c("checked_arith", "chain", "10 - 5 * 2 + 1 > 0", ix("chain", &5u64.to_le_bytes()), arith(10, 1, 1), "accepted", Equal),
        c("checked_arith", "chain", "9 - 5 * 2 + 1 > 0", ix("chain", &5u64.to_le_bytes()), arith(9, 1, 1), PANIC, Equal),
        c("checked_arith", "chain", "9 - 2^63 * 2 + 1 > 0", ix("chain", &(1u64 << 63).to_le_bytes()), arith(9, 1, 1), PANIC, Equal),
        c("wrapping_arith", "sub", "0 - 1 >= 100", ix("sub", &1u64.to_le_bytes()), Acc::State(s(&[&0u64.to_le_bytes(), &0u64.to_le_bytes(), &0u8.to_le_bytes(), &0i64.to_le_bytes(), &0i16.to_le_bytes(), &0i16.to_le_bytes()])), "accepted", Equal),
        c("wrapping_arith", "sub", "150 - 100 >= 100", ix("sub", &100u64.to_le_bytes()), Acc::State(s(&[&150u64.to_le_bytes(), &0u64.to_le_bytes(), &[0], &[0; 12]])), "Custom(2003)", Equal),
        c("wrapping_arith", "add", "u64::MAX + 1 <= 1000", ix("add", &1u64.to_le_bytes()), Acc::State(s(&[&(u64::MAX).to_le_bytes(), &0u64.to_le_bytes(), &0u8.to_le_bytes(), &0i64.to_le_bytes(), &0i16.to_le_bytes(), &0i16.to_le_bytes()])), "accepted", Equal),
        c("wrapping_arith", "add", "999 + 2 <= 1000", ix("add", &2u64.to_le_bytes()), Acc::State(s(&[&999u64.to_le_bytes(), &0u64.to_le_bytes(), &[0], &[0; 12]])), "Custom(2003)", Equal),
        c("wrapping_arith", "mul", "2^32 * 2^32 < 1000", ix("mul", &[]), Acc::State(s(&[&(1u64 << 32).to_le_bytes(), &(1u64 << 32).to_le_bytes(), &0u8.to_le_bytes(), &0i64.to_le_bytes(), &0i16.to_le_bytes(), &0i16.to_le_bytes()])), "accepted", Equal),
        c("wrapping_arith", "mul", "100 * 100 < 1000", ix("mul", &[]), Acc::State(s(&[&100u64.to_le_bytes(), &100u64.to_le_bytes(), &[0], &[0; 12]])), "Custom(2003)", Equal),
        c("wrapping_arith", "div", "7 / 0 == 0", ix("div", &[]), Acc::State(s(&[&7u64.to_le_bytes(), &0u64.to_le_bytes(), &0u8.to_le_bytes(), &0i64.to_le_bytes(), &0i16.to_le_bytes(), &0i16.to_le_bytes()])), PANIC, Equal),
        c("wrapping_arith", "small_add", "255u8 + 1 > 0", ix("small_add", &[]), Acc::State(s(&[&0u64.to_le_bytes(), &0u64.to_le_bytes(), &255u8.to_le_bytes(), &0i64.to_le_bytes(), &0i16.to_le_bytes(), &0i16.to_le_bytes()])), "Custom(2003)", Equal),
        c("wrapping_arith", "small_add", "254u8 + 1 > 0", ix("small_add", &[]), Acc::State(s(&[&0u64.to_le_bytes(), &0u64.to_le_bytes(), &254u8.to_le_bytes(), &0i64.to_le_bytes(), &0i16.to_le_bytes(), &0i16.to_le_bytes()])), "accepted", Equal),
        c("wrapping_arith", "small_sub", "0u8 - 1 < 10", ix("small_sub", &[]), Acc::State(s(&[&0u64.to_le_bytes(), &0u64.to_le_bytes(), &0u8.to_le_bytes(), &0i64.to_le_bytes(), &0i16.to_le_bytes(), &0i16.to_le_bytes()])), "Custom(2003)", Equal),
        c("wrapping_arith", "small_mul", "16u8 * 16 < 200", ix("small_mul", &[]), Acc::State(s(&[&0u64.to_le_bytes(), &0u64.to_le_bytes(), &16u8.to_le_bytes(), &0i64.to_le_bytes(), &0i16.to_le_bytes(), &0i16.to_le_bytes()])), "accepted", Equal),
        c("wrapping_arith", "small_mul", "15u8 * 15 < 200", ix("small_mul", &[]), Acc::State(s(&[&0u64.to_le_bytes(), &0u64.to_le_bytes(), &[15], &[0; 12]])), "Custom(2003)", Equal),
        c("wrapping_arith", "signed", "i64::MIN - 1 < 0", ix("signed", &[]), Acc::State(s(&[&0u64.to_le_bytes(), &0u64.to_le_bytes(), &0u8.to_le_bytes(), &i64::MIN.to_le_bytes(), &0i16.to_le_bytes(), &0i16.to_le_bytes()])), "Custom(2003)", Equal),
        c("wrapping_arith", "signed", "-5 - 1 < 0", ix("signed", &[]), Acc::State(s(&[&0u64.to_le_bytes(), &0u64.to_le_bytes(), &0u8.to_le_bytes(), &(-5i64).to_le_bytes(), &0i16.to_le_bytes(), &0i16.to_le_bytes()])), "accepted", Equal),
        c("wrapping_arith", "signed_small", "2^14 * 2 < 0 in i16", ix("signed_small", &[]), Acc::State(s(&[&0u64.to_le_bytes(), &0u64.to_le_bytes(), &0u8.to_le_bytes(), &0i64.to_le_bytes(), &16384i16.to_le_bytes(), &0i16.to_le_bytes()])), "accepted", Equal),
        c("wrapping_arith", "signed_small", "5 * 2 < 0", ix("signed_small", &[]), Acc::State(s(&[&0u64.to_le_bytes(), &0u64.to_le_bytes(), &0u8.to_le_bytes(), &0i64.to_le_bytes(), &5i16.to_le_bytes(), &0i16.to_le_bytes()])), "Custom(2003)", Equal),
        c("wrapping_arith", "signed_div", "i16::MIN / -1 < 0", ix("signed_div", &[]), Acc::State(s(&[&0u64.to_le_bytes(), &0u64.to_le_bytes(), &0u8.to_le_bytes(), &0i64.to_le_bytes(), &i16::MIN.to_le_bytes(), &(-1i16).to_le_bytes()])), PANIC, Equal),
        c("wrapping_arith", "signed_div", "-7 / 2 < 0", ix("signed_div", &[]), Acc::State(s(&[&0u64.to_le_bytes(), &0u64.to_le_bytes(), &0u8.to_le_bytes(), &0i64.to_le_bytes(), &(-7i16).to_le_bytes(), &2i16.to_le_bytes()])), "accepted", Equal),
        c("wide_ints", "field", "6 > 5", ix("field", &[]), Acc::State(s(&[&6u128.to_le_bytes(), &0u128.to_le_bytes(), &0i128.to_le_bytes()])), "accepted", Equal),
        c("wide_ints", "field", "2^64 > 5", ix("field", &[]), Acc::State(s(&[&(1u128 << 64).to_le_bytes(), &0u128.to_le_bytes(), &0i128.to_le_bytes()])), "accepted", Equal),
        c("wide_ints", "field", "5 > 5", ix("field", &[]), Acc::State(s(&[&5u128.to_le_bytes(), &0u128.to_le_bytes(), &0i128.to_le_bytes()])), "Custom(2003)", Equal),
        c("wide_ints", "arg", "2^64 == 0", ix("arg", &(1u128 << 64).to_le_bytes()), Acc::State(s(&[&0u128.to_le_bytes(), &0u128.to_le_bytes(), &0i128.to_le_bytes()])), "Custom(2003)", Equal),
        c("wide_ints", "arg", "0 == 0", ix("arg", &0u128.to_le_bytes()), Acc::State(s(&[&0u128.to_le_bytes(), &0u128.to_le_bytes(), &0i128.to_le_bytes()])), "accepted", Equal),
        c("wide_ints", "at_most", "2^64 <= 2^64 + 1", ix("at_most", &[]), Acc::State(s(&[&(1u128 << 64).to_le_bytes(), &((1u128 << 64) + 1).to_le_bytes(), &0i128.to_le_bytes()])), "accepted", Equal),
        c("wide_ints", "at_most", "2^64 + 1 <= 2^64", ix("at_most", &[]), Acc::State(s(&[&((1u128 << 64) + 1).to_le_bytes(), &(1u128 << 64).to_le_bytes(), &0i128.to_le_bytes()])), "Custom(2003)", Equal),
        c("wide_ints", "at_most", "2^64 <= 2^64", ix("at_most", &[]), Acc::State(s(&[&(1u128 << 64).to_le_bytes(), &(1u128 << 64).to_le_bytes(), &0i128.to_le_bytes()])), "accepted", Equal),
        c("wide_ints", "at_most", "2^64 <= 5", ix("at_most", &[]), Acc::State(s(&[&(1u128 << 64).to_le_bytes(), &5u128.to_le_bytes(), &0i128.to_le_bytes()])), "Custom(2003)", Equal),
        c("wide_ints", "max", "u128::MAX != u128::MAX", ix("max", &[]), Acc::State(s(&[&(u128::MAX).to_le_bytes(), &0u128.to_le_bytes(), &0i128.to_le_bytes()])), "Custom(2003)", Equal),
        c("wide_ints", "max", "u64::MAX != u128::MAX", ix("max", &[]), Acc::State(s(&[&((1u128 << 64) - 1).to_le_bytes(), &0u128.to_le_bytes(), &0i128.to_le_bytes()])), "accepted", Equal),
        c("wide_ints", "literal", "10^23 < 10^23", ix("literal", &[]), Acc::State(s(&[&(10u128.pow(23)).to_le_bytes(), &0u128.to_le_bytes(), &0i128.to_le_bytes()])), "Custom(2003)", Equal),
        c("wide_ints", "literal", "10^23 - 1 < 10^23", ix("literal", &[]), Acc::State(s(&[&(10u128.pow(23) - 1).to_le_bytes(), &0u128.to_le_bytes(), &0i128.to_le_bytes()])), "accepted", Equal),
        c("wide_ints", "add", "u64::MAX + 1 > 5", ix("add", &[]), Acc::State(s(&[&((1u128 << 64) - 1).to_le_bytes(), &1u128.to_le_bytes(), &0i128.to_le_bytes()])), "accepted", Equal),
        c("wide_ints", "add", "u128::MAX + 1 > 5", ix("add", &[]), Acc::State(s(&[&(u128::MAX).to_le_bytes(), &1u128.to_le_bytes(), &0i128.to_le_bytes()])), PANIC, Equal),
        c("wide_ints", "sub", "2^64 - 1 > 5", ix("sub", &[]), Acc::State(s(&[&(1u128 << 64).to_le_bytes(), &1u128.to_le_bytes(), &0i128.to_le_bytes()])), "accepted", Equal),
        c("wide_ints", "sub", "0 - 1 > 5", ix("sub", &[]), Acc::State(s(&[&0u128.to_le_bytes(), &1u128.to_le_bytes(), &0i128.to_le_bytes()])), PANIC, Equal),
        c("wide_ints", "mul", "2^64 * 2 > 5", ix("mul", &[]), Acc::State(s(&[&(1u128 << 64).to_le_bytes(), &2u128.to_le_bytes(), &0i128.to_le_bytes()])), "accepted", Equal),
        c("wide_ints", "mul", "2^64 * 2^64 > 5", ix("mul", &[]), Acc::State(s(&[&(1u128 << 64).to_le_bytes(), &(1u128 << 64).to_le_bytes(), &0i128.to_le_bytes()])), PANIC, Equal),
        c("wide_ints", "div", "2^65 / 2^64 == 2", ix("div", &[]), Acc::State(s(&[&(1u128 << 65).to_le_bytes(), &(1u128 << 64).to_le_bytes(), &0i128.to_le_bytes()])), "accepted", Equal),
        c("wide_ints", "div", "1 / 0 == 2", ix("div", &[]), Acc::State(s(&[&1u128.to_le_bytes(), &0u128.to_le_bytes(), &0i128.to_le_bytes()])), PANIC, Equal),
        c("wide_ints", "rem", "(3 * 2^64 + 1) % 2^64 == 1", ix("rem", &[]), Acc::State(s(&[&((3u128 << 64) + 1).to_le_bytes(), &(1u128 << 64).to_le_bytes(), &0i128.to_le_bytes()])), "accepted", Equal),
        c("wide_ints", "rem", "1 % 0 == 1", ix("rem", &[]), Acc::State(s(&[&1u128.to_le_bytes(), &0u128.to_le_bytes(), &0i128.to_le_bytes()])), PANIC, Equal),
        c("wide_ints", "signed", "-4 > -5", ix("signed", &[]), Acc::State(s(&[&0u128.to_le_bytes(), &0u128.to_le_bytes(), &(-4i128).to_le_bytes()])), "accepted", Equal),
        c("wide_ints", "signed", "-5 > -5", ix("signed", &[]), Acc::State(s(&[&0u128.to_le_bytes(), &0u128.to_le_bytes(), &(-5i128).to_le_bytes()])), "Custom(2003)", Equal),
        c("wide_ints", "signed", "-2^64 > -5", ix("signed", &[]), Acc::State(s(&[&0u128.to_le_bytes(), &0u128.to_le_bytes(), &(-(1i128 << 64)).to_le_bytes()])), "Custom(2003)", Equal),
        c("wide_ints", "signed", "2^64 > -5", ix("signed", &[]), Acc::State(s(&[&0u128.to_le_bytes(), &0u128.to_le_bytes(), &(1i128 << 64).to_le_bytes()])), "accepted", Equal),
        c("wide_ints", "seed", "16 bytes", ix("seed", &[]), Acc::State(s(&[&0u128.to_le_bytes(), &0u128.to_le_bytes(), &0i128.to_le_bytes()])), "accepted", Equal),
        c("signed_ints", "positive", "1 > 0", ix("positive", &[]), Acc::State(s(&[&(1i64).to_le_bytes(), &(0i32).to_le_bytes(), &(0i32).to_le_bytes()])), "accepted", Equal),
        c("signed_ints", "positive", "-1 > 0", ix("positive", &[]), Acc::State(s(&[&(-1i64).to_le_bytes(), &(0i32).to_le_bytes(), &(0i32).to_le_bytes()])), "Custom(2003)", Equal),
        c("signed_ints", "above", "-5 >= -5", ix("above", &[]), Acc::State(s(&[&(0i64).to_le_bytes(), &(-5i32).to_le_bytes(), &(0i32).to_le_bytes()])), "accepted", Equal),
        c("signed_ints", "above", "-6 >= -5", ix("above", &[]), Acc::State(s(&[&(0i64).to_le_bytes(), &(-6i32).to_le_bytes(), &(0i32).to_le_bytes()])), "Custom(2003)", Equal),
        c("signed_ints", "above", "3 >= -5", ix("above", &[]), Acc::State(s(&[&(0i64).to_le_bytes(), &(3i32).to_le_bytes(), &(0i32).to_le_bytes()])), "accepted", Equal),
        c("signed_ints", "below", "-443630 < -443636 + 10", ix("below", &[]), Acc::State(s(&[&(0i64).to_le_bytes(), &(-443630i32).to_le_bytes(), &(0i32).to_le_bytes()])), "accepted", Equal),
        c("signed_ints", "below", "0 < -443636 + 10", ix("below", &[]), Acc::State(s(&[&(0i64).to_le_bytes(), &(0i32).to_le_bytes(), &(0i32).to_le_bytes()])), "Custom(2003)", Equal),
        c("signed_ints", "equal", "-1 == -1", ix("equal", &[]), Acc::State(s(&[&(0i64).to_le_bytes(), &(-1i32).to_le_bytes(), &(0i32).to_le_bytes()])), "accepted", Equal),
        c("signed_ints", "equal", "1 == -1", ix("equal", &[]), Acc::State(s(&[&(0i64).to_le_bytes(), &(1i32).to_le_bytes(), &(0i32).to_le_bytes()])), "Custom(2003)", Equal),
        c("signed_ints", "sub", "1 - 2 < 0", ix("sub", &(2i64).to_le_bytes()), Acc::State(s(&[&(1i64).to_le_bytes(), &(0i32).to_le_bytes(), &(0i32).to_le_bytes()])), "accepted", Equal),
        c("signed_ints", "sub", "i64::MIN - 1 < 0", ix("sub", &(1i64).to_le_bytes()), Acc::State(s(&[&i64::MIN.to_le_bytes(), &(0i32).to_le_bytes(), &(0i32).to_le_bytes()])), PANIC, Equal),
        c("signed_ints", "sub", "i64::MAX - -1 < 0", ix("sub", &(-1i64).to_le_bytes()), Acc::State(s(&[&i64::MAX.to_le_bytes(), &(0i32).to_le_bytes(), &(0i32).to_le_bytes()])), PANIC, Equal),
        c("signed_ints", "add", "i32::MAX + 1 > 0", ix("add", &[]), Acc::State(s(&[&(0i64).to_le_bytes(), &i32::MAX.to_le_bytes(), &(0i32).to_le_bytes()])), PANIC, Equal),
        c("signed_ints", "add", "-5 + 1 > 0", ix("add", &[]), Acc::State(s(&[&(0i64).to_le_bytes(), &(-5i32).to_le_bytes(), &(0i32).to_le_bytes()])), "Custom(2003)", Equal),
        c("signed_ints", "add", "0 + 1 > 0", ix("add", &[]), Acc::State(s(&[&(0i64).to_le_bytes(), &(0i32).to_le_bytes(), &(0i32).to_le_bytes()])), "accepted", Equal),
        c("signed_ints", "mul", "-3 * -4 > 0", ix("mul", &(-4i64).to_le_bytes()), Acc::State(s(&[&(-3i64).to_le_bytes(), &(0i32).to_le_bytes(), &(0i32).to_le_bytes()])), "accepted", Equal),
        c("signed_ints", "mul", "3 * -4 > 0", ix("mul", &(-4i64).to_le_bytes()), Acc::State(s(&[&(3i64).to_le_bytes(), &(0i32).to_le_bytes(), &(0i32).to_le_bytes()])), "Custom(2003)", Equal),
        c("signed_ints", "mul", "i64::MIN * -1 > 0", ix("mul", &(-1i64).to_le_bytes()), Acc::State(s(&[&i64::MIN.to_le_bytes(), &(0i32).to_le_bytes(), &(0i32).to_le_bytes()])), PANIC, Equal),
        c("signed_ints", "mul", "-1 * i64::MIN > 0", ix("mul", &i64::MIN.to_le_bytes()), Acc::State(s(&[&(-1i64).to_le_bytes(), &(0i32).to_le_bytes(), &(0i32).to_le_bytes()])), PANIC, Equal),
        c("signed_ints", "mul", "2^32 * 2^31 > 0", ix("mul", &(1i64 << 31).to_le_bytes()), Acc::State(s(&[&(1i64 << 32).to_le_bytes(), &(0i32).to_le_bytes(), &(0i32).to_le_bytes()])), PANIC, Equal),
        c("signed_ints", "mul", "0 * -4 > 0", ix("mul", &(-4i64).to_le_bytes()), Acc::State(s(&[&(0i64).to_le_bytes(), &(0i32).to_le_bytes(), &(0i32).to_le_bytes()])), "Custom(2003)", Equal),
        c("signed_ints", "small_mul", "50000 * 50000 > 0", ix("small_mul", &[]), Acc::State(s(&[&(0i64).to_le_bytes(), &(50000i32).to_le_bytes(), &(50000i32).to_le_bytes()])), PANIC, Equal),
        c("signed_ints", "small_mul", "-2 * -2 > 0", ix("small_mul", &[]), Acc::State(s(&[&(0i64).to_le_bytes(), &(-2i32).to_le_bytes(), &(-2i32).to_le_bytes()])), "accepted", Equal),
        c("signed_ints", "div", "-7 / 3 == -2", ix("div", &(3i64).to_le_bytes()), Acc::State(s(&[&(-7i64).to_le_bytes(), &(0i32).to_le_bytes(), &(0i32).to_le_bytes()])), "accepted", Equal),
        c("signed_ints", "div", "-7 / 0 == -2", ix("div", &(0i64).to_le_bytes()), Acc::State(s(&[&(-7i64).to_le_bytes(), &(0i32).to_le_bytes(), &(0i32).to_le_bytes()])), PANIC, Equal),
        c("signed_ints", "div", "i64::MIN / -1 == -2", ix("div", &(-1i64).to_le_bytes()), Acc::State(s(&[&i64::MIN.to_le_bytes(), &(0i32).to_le_bytes(), &(0i32).to_le_bytes()])), PANIC, Equal),
        c("signed_ints", "rem", "-7 % 3 == -1", ix("rem", &(3i64).to_le_bytes()), Acc::State(s(&[&(-7i64).to_le_bytes(), &(0i32).to_le_bytes(), &(0i32).to_le_bytes()])), "accepted", Equal),
        c("signed_ints", "rem", "7 % 3 == -1", ix("rem", &(3i64).to_le_bytes()), Acc::State(s(&[&(7i64).to_le_bytes(), &(0i32).to_le_bytes(), &(0i32).to_le_bytes()])), "Custom(2003)", Equal),
        c("signed_ints", "rem", "i64::MIN % -1 == -1", ix("rem", &(-1i64).to_le_bytes()), Acc::State(s(&[&i64::MIN.to_le_bytes(), &(0i32).to_le_bytes(), &(0i32).to_le_bytes()])), PANIC, Equal),
        c("signed_ints", "small_div", "-7 / 3 == -2", ix("small_div", &[]), Acc::State(s(&[&(0i64).to_le_bytes(), &(-7i32).to_le_bytes(), &(3i32).to_le_bytes()])), "accepted", Equal),
        c("signed_ints", "small_div", "i32::MIN / -1 == -2", ix("small_div", &[]), Acc::State(s(&[&(0i64).to_le_bytes(), &i32::MIN.to_le_bytes(), &(-1i32).to_le_bytes()])), PANIC, Equal),
        c("signed_ints", "small_div", "-7 / 0 == -2", ix("small_div", &[]), Acc::State(s(&[&(0i64).to_le_bytes(), &(-7i32).to_le_bytes(), &(0i32).to_le_bytes()])), PANIC, Equal),
        c("signed_ints", "small_rem", "-7 % 3 == -1", ix("small_rem", &[]), Acc::State(s(&[&(0i64).to_le_bytes(), &(-7i32).to_le_bytes(), &(3i32).to_le_bytes()])), "accepted", Equal),
        c("signed_ints", "small_rem", "i32::MIN % -1 == -1", ix("small_rem", &[]), Acc::State(s(&[&(0i64).to_le_bytes(), &i32::MIN.to_le_bytes(), &(-1i32).to_le_bytes()])), PANIC, Equal),
        c("signed_ints", "neg", "-(-1) > 0", ix("neg", &[]), Acc::State(s(&[&(0i64).to_le_bytes(), &(-1i32).to_le_bytes(), &(0i32).to_le_bytes()])), "accepted", Equal),
        c("signed_ints", "neg", "-(1) > 0", ix("neg", &[]), Acc::State(s(&[&(0i64).to_le_bytes(), &(1i32).to_le_bytes(), &(0i32).to_le_bytes()])), "Custom(2003)", Equal),
        c("signed_ints", "neg", "-i32::MIN > 0", ix("neg", &[]), Acc::State(s(&[&(0i64).to_le_bytes(), &i32::MIN.to_le_bytes(), &(0i32).to_le_bytes()])), PANIC, Equal),
        c("signed_ints", "min", "i64::MIN > i64::MIN", ix("min", &[]), Acc::State(s(&[&i64::MIN.to_le_bytes(), &(0i32).to_le_bytes(), &(0i32).to_le_bytes()])), "Custom(2003)", Equal),
        c("signed_ints", "min", "i64::MIN + 1 > i64::MIN", ix("min", &[]), Acc::State(s(&[&(i64::MIN + 1).to_le_bytes(), &(0i32).to_le_bytes(), &(0i32).to_le_bytes()])), "accepted", Equal),
        c("radix_literals", "hex", "255 == 0xff", ix("hex", &[]), Acc::State(n(255)), "accepted", Equal),
        c("radix_literals", "hex", "254 == 0xff", ix("hex", &[]), Acc::State(n(254)), "Custom(2003)", Equal),
        c("radix_literals", "bin", "3 == 0b11", ix("bin", &[]), Acc::State(n(3)), "accepted", Equal),
        c("radix_literals", "bin", "11 == 0b11", ix("bin", &[]), Acc::State(n(11)), "Custom(2003)", Equal),
        c("seed_u128", "go", "seed 7u128", ix("go", &[]), Acc::Pda(7u128.to_le_bytes().to_vec(), big(7)), "accepted", Equal),
        c("seed_u128", "go", "seed 2^64", ix("go", &[]), Acc::Pda(two64.to_vec(), big(1 << 64)), "accepted", Equal),
        c("seed_width", "constant", "seed of a u16 constant", ix("constant", &[]), Acc::Pda(7u16.to_le_bytes().to_vec(), w(1)), "accepted", Equal),
        c("seed_width", "sum", "seed of a u16 sum", ix("sum", &[]), Acc::Pda(2u16.to_le_bytes().to_vec(), w(1)), "accepted", Equal),
        c("seed_width", "literal", "seed 1u8", ix("literal", &[]), Acc::Pda(vec![1], w(1)), "accepted", Equal),
        c("instruction_args", "go", "(a, b) = (1, 2), read as (b)", ix("go", &[one, 2u64.to_le_bytes()].concat()), Acc::State(n(5)), "accepted", Equal),
        c("instruction_args", "go", "(a, b) = (2, 1), read as (b)", ix("go", &[2u64.to_le_bytes(), one].concat()), Acc::State(n(5)), "Custom(2003)", Equal),
        c("primitive_consts", "go", "7 < u64::MAX, MAX = 5", ix("go", &[]), Acc::State(n(7)), "accepted", Equal),
        c("primitive_consts", "go", "u64::MAX < u64::MAX", ix("go", &[]), Acc::State(n(u64::MAX)), "Custom(2003)", Equal),
        c("array_lengths", "go", "the field after the arrays is 9", ix("go", &[1, 2, 3, 4, 9]), Acc::State(table(9)), "accepted", Equal),
        c("array_lengths", "go", "the field after the arrays is 8", ix("go", &[1, 2, 3, 4, 9]), Acc::State(table(8)), "Custom(2003)", Equal),
        c("array_lengths", "go", "one byte short", ix("go", &[1, 2, 3, 4, 9]), Acc::State(table(9)[..37].to_vec()), "Custom(3003)", Equal),
        c("array_lengths", "go", "an argument one byte short", ix("go", &[1, 2, 3, 9]), Acc::State(table(9)), "Custom(102)", Equal),
        c("array_lengths", "create", "INIT_SPACE is 43", ix("create", &space(43)), Acc::Init(b"new", None), "accepted", Equal),
        c("array_lengths", "create", "INIT_SPACE is not 51", ix("create", &space(51)), Acc::Init(b"new", None), "Custom(2003)", Equal),
        c("program_id", "go", "declare_id! of a constant", ix("go", &[]), Acc::Payer, "accepted", Refused("pass --program-id")),
        forms("big_endian", "the addresses", &[], vec![pda(&be, filled(9)), pda(&[&WIDE.to_be_bytes()], filled(9))], "accepted"),
        forms("big_endian", "another last byte", &[], vec![pda(&be, filled(8)), pda(&[&WIDE.to_be_bytes()], filled(9))], "Custom(2006)"),
        forms("big_endian", "the words of the u128 swapped", &[], vec![pda(&be, filled(9)), pda(&[&WIDE.rotate_left(64).to_be_bytes()], filled(9))], "Custom(2006)"),
        forms("big_endian", "the u128 in little-endian", &[], vec![pda(&be, filled(9)), pda(&[&WIDE.to_le_bytes()], filled(9))], "Custom(2006)"),
        forms("slices", "the addresses", b"sixsix", slices(b"sixsix", b"x"), "accepted"),
        forms("slices", "another hash", b"sixsiy", slices(b"sixsix", b"x"), "Custom(2006)"),
        forms("slices", "another text", b"sixsix", slices(b"sixsix", b"y"), "Custom(2006)"),
        forms("casts", "the addresses", &[], vec![pda(&[&[8, 7], &[9, 0, 0, 0, 0, 0, 0, 0], &[8], &[255, 255, 255, 254]], filled(9))], "accepted"),
        forms("casts", "not cut to 16 bits", &[], vec![pda(&[&[8, 7, 6], &[9, 0, 0, 0, 0, 0, 0, 0], &[8], &[255, 255, 255, 254]], filled(9))], "Custom(2006)"),
        forms("compared", "all hold", &space(0x0102), vec![State(filled(8))], "accepted"),
        forms("compared", "the low byte of c", &space(0x0102), vec![State(filled(9))], "Custom(2003)"),
        forms("compared", "the length as u16", &space(3), vec![State(filled(8))], "Custom(6001)"),
        forms("compared", "u32 as i64 >= i64", &space(0x0102), vec![State(numbers(i64::MAX, 8))], "Custom(6002)"),
        forms("compared", "i64 as u64 > 5", &space(0x0102), vec![State(numbers(5, 8))], "Custom(6000)"),
        c("module_consts", "go", "500 > a::FEE", ix("go", &[]), Acc::State(n(500)), "accepted", Equal),
        c("module_consts", "go", "50 > a::FEE (100), b::FEE = 1", ix("go", &[]), Acc::State(n(50)), "Custom(2003)", Equal),
        c("error_enums", "go", "ErrA::Small, not ErrB::Small", ix("go", &[]), Acc::State(n(0)), "Custom(6000)", Equal),
        c("error_offset", "go", "offset 500", ix("go", &[]), Acc::State(n(0)), "Custom(501)", Equal),
        c("float_order", "go", "-1.0 > 1.0", ix("go", &[]), Acc::State(s(&[&(-1f64).to_le_bytes(), &1f64.to_le_bytes()])), "Custom(2003)", Refused("a value of type f64")),
        tuple("go", "each value", (1, 2), &tupled(&[1], 0, 1), &duo(5, 1), 0, "accepted"),
        c("tuple_field", "go", "s.n == 3", ix("go", &duo(5, 1)), Acc::State(s(&[&1u64.to_le_bytes(), &2u64.to_le_bytes(), &4u64.to_le_bytes(), &[1, 2, 3, 4, 1], &tupled(&[1], 0, 1)])), "Custom(2003)", Equal),
        tuple("go", "s.pair.1 > s.pair.0", (2, 2), &tupled(&[1], 0, 1), &duo(5, 1), 0, "Custom(2003)"),
        tuple("go", "s.deep.0.0 == at.0", (1, 2), &tupled(&[1], 0, 1), &duo(6, 1), 0, "Custom(2003)"),
        tuple("go", "s.tag.1 == at.1", (1, 2), &tupled(&[1], 0, 1), &duo(5, 0), 0, "Custom(2003)"),
        tuple("go", "a bool of 2 in the argument", (1, 2), &tupled(&[1], 0, 1), &duo(5, 2), 0, "Custom(102)"),
        tuple("go", "a bool of 2 in the vector", (1, 2), &tupled(&[2], 0, 1), &duo(5, 1), 0, "Custom(3003)"),
        tuple("go", "a bool of 2 in the inner tuple", (1, 2), &tupled(&[], 2, 1), &duo(5, 1), 0, "Custom(3003)"),
        tuple("go", "a bool of 2 in the array", (1, 2), &tupled(&[], 0, 2), &duo(5, 1), 0, "Custom(3003)"),
        tuple("put", "a longer vector, that just fits", (1, 2), &tupled(&[], 0, 1), &pairs, 35, "accepted"),
        tuple("put", "a longer vector than the account", (1, 2), &tupled(&[], 0, 1), &pairs, 34, "Custom(3004)"),
        c("tuple_field", "make", "INIT_SPACE", ix("make", &[]), Acc::Init(b"tuple", None), "accepted", Equal),
        c("mut_error", "go", "writable", ix("go", &[]), Acc::State(n(5)), "accepted", Equal),
        c("mut_error", "go", "read-only", ix("go", &[]), Acc::ReadOnly(n(5)), "Custom(6000)", Equal),
        c("signer_error", "go", "a signer", ix("go", &[]), Acc::Payer, "accepted", Equal),
        c("signer_error", "go", "not a signer", ix("go", &[]), Acc::Unsigned, "Custom(6000)", Equal),
        c("event_cpi", "go", "an event", ix("go", &[]), Acc::Event(None, PID), "accepted", Equal),
        c("event_cpi", "go", "event accounts missing", ix("go", &[]), Acc::Payer, "Custom(3005)", Equal),
        c("event_cpi", "go", "another authority", ix("go", &[]), Acc::Event(Some(TOKEN), PID), "Custom(2012)", Equal),
        c("event_cpi", "go", "another program", ix("go", &[]), Acc::Event(None, TOKEN), "MissingAccount", Equal),
        c("event_cpi", "plain", "no event", ix("plain", &[]), Acc::Payer, "accepted", Equal),
        c("event_cpi", "go", "the event tag, no account", event_tag.clone(), Acc::Nothing, "NotEnoughAccountKeys", Equal),
        c("event_cpi", "go", "the event tag, not a signer", event_tag.clone(), Acc::Unsigned, "Custom(2002)", Equal),
        c("event_cpi", "go", "the event tag, another signer", event_tag.clone(), Acc::Payer, "Custom(2006)", Equal),
        c("cfg_const", "go", "500 > FEE", ix("go", &[]), Acc::State(n(500)), "accepted", Equal),
        c("cfg_const", "go", "50 > FEE (100), 1 under devnet", ix("go", &[]), Acc::State(n(50)), "Custom(2003)", Equal),
        c("cfg_instruction", "hidden", "instruction compiled out", ix("hidden", &[]), Acc::State(n(5)), "Custom(101)", Equal),
        c("cfg_items", "field", "a record field left out: n == 7", ix("field", &[]), Acc::State(n(7)), "accepted", Equal),
        c("cfg_items", "field", "a record field left out: 8 == 7", ix("field", &[]), Acc::State(n(8)), "Custom(2003)", Equal),
        c("cfg_items", "account", "an account left out", ix("account", &[]), Acc::State(n(7)), "accepted", Equal),
        c("cfg_items", "attribute", "7 < TOP (10)", ix("attribute", &[]), Acc::State(n(7)), "accepted", Equal),
        c("cfg_items", "attribute", "50 < TOP (10), 1000 elsewhere", ix("attribute", &[]), Acc::State(n(50)), "Custom(2003)", Equal),
        c("cfg_items", "helper", "floor() (8) < 9", ix("helper", &[]), Acc::State(n(9)), "accepted", Equal),
        c("cfg_items", "helper", "floor() (8) < 5, 0 under devnet", ix("helper", &[]), Acc::State(n(5)), "Custom(2003)", Equal),
        c("fallback", "go", "the instruction", ix("go", &[]), Acc::State(n(5)), "accepted", Equal),
        c("fallback", "go", "unknown instruction", vec![9; 8], Acc::State(n(5)), "accepted", Equal),
        c("fallback", "go", "unknown instruction, no account", vec![9; 8], Acc::Nothing, "Custom(6000)", Equal),
        c("fallback", "go", "3 bytes", vec![9; 3], Acc::State(n(5)), "Custom(6001)", Equal),
        c("fallback", "go", "no data", vec![], Acc::State(n(5)), "accepted", Equal),
        c("fallback", "go", "the event tag", [&event_tag[..], &[1]].concat(), Acc::State(n(5)), "Custom(1500)", Equal),
        c("custom_interface", "go", "the Token program", ix("go", &[]), Acc::Key(TOKEN), "Custom(3008)", Refused("Interface<OracleInterface>")),
        c("imported_names", "go", "3 < 10240, and a::MAX_… = 1", ix("go", &[]), Acc::State(s(&[&3u32.to_le_bytes(), b"abc"])), "accepted", Refused("MAX_PERMITTED_DATA_INCREASE")),
        zc("zeroed", "24 zeros", vec![State(vec![0; 24])], "accepted"),
        zc("zeroed", "8 bytes: nowhere to write the value", vec![State(vec![0; 8])], "Custom(3003)"),
        zc("zeroed", "a discriminator", vec![State(z(1, 2))], "Custom(2013)"),
        zc("zeroed", "7 bytes", vec![State(vec![0; 7])], "Custom(3003)"),
        zc("zeroed", "of another program", vec![Theirs(vec![], vec![0; 24])], "Custom(3007)"),
        c("zero_copy", "create", "24 bytes", ix("create", &space(24)), Acc::Init(b"new", None), "accepted", Equal),
        c("zero_copy", "create", "23 bytes", ix("create", &space(23)), Acc::Init(b"new", None), "Custom(3003)", Equal),
        c("zero_copy", "create", "no byte", ix("create", &space(0)), Acc::Init(b"new", None), "Custom(3003)", Equal),
        c("zero_copy", "needed", "new", ix("needed", &[]), Acc::Init(b"new", None), "accepted", Equal),
        c("zero_copy", "needed", "there", ix("needed", &[]), Acc::Init(b"new", Some(z(1, 2))), "accepted", Equal),
        c("zero_copy", "needed", "there, another discriminator", ix("needed", &[]), Acc::Init(b"new", Some(vec![0; 24])), "Custom(3002)", Equal),
        c("zero_copy", "needed", "there, longer", ix("needed", &[]), Acc::Init(b"new", Some([z(1, 2), vec![0]].concat())), "Custom(2019)", Equal),
        zc("read", "a value", vec![State(z(1, 2))], "accepted"),
        zc("read", "too short, but not loaded", vec![State(z(1, 2)[..9].to_vec())], "accepted"),
        zc("read", "another discriminator", vec![State(vec![0; 24])], "Custom(3002)"),
        zc("read", "7 bytes", vec![State(vec![0; 7])], "Custom(3001)"),
        zc("read", "of another program, without lamports or data", vec![Key(THEIRS)], "Custom(3007)"),
        zc("touch", "a value", vec![State(z(1, 2))], "accepted"),
        zc("touch", "too short to be written back", vec![State(z(1, 2)[..23].to_vec())], "Custom(3003)"),
        zc("touch", "longer", vec![State([z(1, 2), vec![9; 8]].concat())], "accepted"),
        zc("numbers", "11, 2^64, -1, -2, 7, [1, 2, 3]", vec![State(zc_pool(11, 1 << 64, -1, -2, 7))], "accepted"),
        zc("numbers", "amount: 10", vec![State(zc_pool(10, 1 << 64, -1, -2, 7))], "Custom(6000)"),
        zc("numbers", "total: 2^64 - 1", vec![State(zc_pool(11, u64::MAX as u128, -1, -2, 7))], "Custom(6001)"),
        zc("numbers", "delta: 1", vec![State(zc_pool(11, 1 << 64, 1, -2, 7))], "Custom(6002)"),
        zc("numbers", "first.y: 2", vec![State(zc_pool(11, 1 << 64, -1, 2, 7))], "Custom(6003)"),
        zc("numbers", "parts[1].x: 8", vec![State(zc_pool(11, 1 << 64, -1, -2, 8))], "Custom(6004)"),
        zc("numbers", "tag: [1, 2, 4]", vec![State({ let mut d = zc_pool(11, 1 << 64, -1, -2, 7); d[71] = 4; d })], "Custom(6005)"),
        zc("numbers", "too short to be loaded", vec![State(zc_pool(11, 1 << 64, -1, -2, 7)[..119].to_vec())], "Custom(3003)"),
        zc("owned", "its authority", vec![State(zc_pool(11, 0, 0, 0, 0)), Payer], "accepted"),
        zc("owned", "another authority", vec![State([disc("account", "Pool"), vec![5; 112]].concat()), Payer], "Custom(2001)"),
        zc("owned", "too short", vec![State(zc_pool(11, 0, 0, 0, 0)[..72].to_vec()), Payer], "Custom(3003)"),
        zc("vault", "seeds and bump of the pool", vec![State(zc_pool(11, 0, 0, 0, 0)), At(vault(11).0), Payer], "accepted"),
        zc("vault", "seeds of another amount", vec![State(zc_pool(12, 0, 0, 0, 0)), At(vault(11).0), Payer], "Custom(2006)"),
        zc("packed", "5 and 300 after 1 and 33 bytes", vec![State(packed(5, 300)), At(me), State(padded(1, 5, 300))], "accepted"),
        zc("packed", "another owner", vec![State(packed(5, 300)), Key(THEIRS), State(padded(1, 5, 300))], "Custom(6000)"),
        zc("packed", "n: 6", vec![State(packed(6, 300)), At(me), State(padded(1, 5, 300))], "Custom(6001)"),
        zc("packed", "m: 44", vec![State(packed(5, 44)), At(me), State(padded(1, 5, 300))], "Custom(6002)"),
        zc("packed", "on: false", vec![State(packed(5, 300)), At(me), State(padded(0, 5, 300))], "Custom(6003)"),
        zc("packed", "n: 6, after padding", vec![State(packed(5, 300)), At(me), State(padded(1, 6, 300))], "Custom(6004)"),
        zc("packed", "k: 44, after padding", vec![State(packed(5, 300)), At(me), State(padded(1, 5, 44))], "Custom(6005)"),
        zc("packed", "without the last padding", vec![State(packed(5, 300)), At(me), State(padded(1, 5, 300)[..31].to_vec())], "Custom(3003)"),
        zc("early", "loaded before it has its discriminator", vec![State(vec![0; 24]), Payer], "Custom(3002)"),
        zc("maybe", "there, 3", vec![State(z(3, 0)), Payer], "accepted"),
        zc("maybe", "there, 4", vec![State(z(4, 0)), Payer], "Custom(6000)"),
        zc("maybe", "None", vec![Absent, Payer], PANIC),
        zc("shut", "closed", vec![State(z(3, 0)), Payer], "accepted"),
        zc("shut", "to itself", vec![State(z(3, 0)), Same(0)], "Custom(3010)"),
        zc("twice", "the same account", vec![State(z(3, 0)), Same(0)], "accepted"),
        zc_032("read", "too short, but not loaded", vec![State(z(1, 2)[..9].to_vec())], "accepted"),
        zc_032("read", "another discriminator", vec![State(vec![0; 48])], "Custom(3002)"),
        zc_032("read", "7 bytes", vec![State(vec![0; 7])], "Custom(3001)"),
        zc_032("touch", "too short, written back", vec![State(z(1, 2)[..9].to_vec())], "accepted"),
        zc_032("owned", "its authority", vec![State([&z(1, 0)[..16], me.as_ref()].concat()), Payer], "accepted"),
        zc_032("owned", "another authority", vec![State([&z(1, 0)[..16], &[7; 32]].concat()), Payer], "Custom(2001)"),
        zc_032("owned", "too short", vec![State([&z(1, 0)[..16], &[7; 31]].concat()), Payer], PANIC),
        zc_032("zeroed", "9 bytes", vec![State(vec![0; 9])], "accepted"),
        zc_032("zeroed", "7 bytes", vec![State(vec![0; 7])], PANIC),
        c("zero_copy_032", "create", "8 bytes", ix("create", &space(8)), Acc::Init(b"new", None), "accepted", Equal),
        c("zero_copy_032", "create", "7 bytes", ix("create", &space(7)), Acc::Init(b"new", None), PANIC, Equal),
        c("no_log_ix_name", "go", "no log of the instruction", ix("go", &[]), Acc::State(n(5)), "accepted", Equal),
        c("instruction_names", "createATA", "logged as CreateAta", ix("createATA", &[]), Acc::State(n(5)), "accepted", Equal),
        c("instruction_names", "swapV2_EXACT", "logged as SwapV2Exact", ix("swapV2_EXACT", &[]), Acc::State(n(5)), "accepted", Equal),
        c("key_field", "field", "s.key: the field, this program's id", ix("field", &[]), Acc::State(s(&[pid.as_ref()])), "accepted", Equal),
        c("key_field", "field", "s.key: another key", ix("field", &[]), Acc::State(s(&[&[1; 32]])), "Custom(2003)", Equal),
        c("key_field", "seed", "the field as a seed", ix("seed", &[]), Acc::Pda(vec![1; 32], s(&[&[1; 32]])), "accepted", Equal),
        c("key_field", "info", "to_account_info().key", ix("info", &[]), Acc::State(s(&[&[1; 32]])), "accepted", Equal),
        c("key_field", "info", "to_account_info().key, which the field holds", ix("info", &[]), Acc::Several(vec![One::Owned(pid, Address::new_from_array([4; 32]), s(&[&[4; 32]]))]), "Custom(2003)", Equal),
        c("seed_length", "given", "33 bytes, bump = s.bump", ix("given", &space(33)), Acc::State(s(&[&[255]])), "Custom(2006)", Equal),
        c("seed_length", "given", "32 bytes, bump = s.bump", ix("given", &space(32)), Acc::State(s(&[&[255]])), "Custom(2006)", Equal),
        c("seed_length", "found", "33 bytes, bump", ix("found", &space(33)), Acc::State(s(&[&[255]])), PANIC, Equal),
        c("return_data", "next", "Result<u64>", ix("next", &[]), Acc::State(n(5)), "accepted", Equal),
        c("return_data", "echo", "a struct, None", ix("echo", &space(3)), Acc::State(n(0)), "accepted", Equal),
        c("return_data", "echo", "a struct, Some(7), empty Vec", ix("echo", &space(0)), Acc::State(n(1)), "accepted", Equal),
        c("return_data", "echo", "1024 bytes", ix("echo", &space(985)), Acc::State(n(1)), "accepted", Equal),
        c("return_data", "echo", "1025 bytes: too many", ix("echo", &space(986)), Acc::State(n(1)), PANIC, Equal),
        c("float_nan", "go", "infinities", ix("go", &f32::INFINITY.to_le_bytes()), Acc::State(s(&[&f64::NEG_INFINITY.to_le_bytes(), &[1], &f32::NEG_INFINITY.to_le_bytes(), &[1, 0, 0, 0, 1, 0, 0, 0]])), "accepted", Equal),
        c("float_nan", "go", "NaN field", ix("go", &[0; 4]), Acc::State(s(&[&f64::NAN.to_le_bytes(), &[0; 5]])), "Custom(3003)", Equal),
        c("float_nan", "go", "smallest negative NaN", ix("go", &[0; 4]), Acc::State(s(&[&0xfff0000000000001u64.to_le_bytes(), &[0; 5]])), "Custom(3003)", Equal),
        c("float_nan", "go", "Some(NaN)", ix("go", &[0; 4]), Acc::State(s(&[&[0; 8], &[1], &f32::NAN.to_le_bytes(), &[0; 4]])), "Custom(3003)", Equal),
        c("float_nan", "go", "NaN in a vector's second value", ix("go", &[0; 4]), Acc::State(s(&[&[0; 9], &[2, 0, 0, 0, 0, 0, 0, 0], &f32::NAN.to_le_bytes()])), "Custom(3003)", Equal),
        c("float_nan", "go", "NaN argument", ix("go", &f32::NAN.to_le_bytes()), Acc::State(s(&[&[0; 13]])), "Custom(102)", Equal),
        c("float_nan", "put", "the handler writes 1.5", ix("put", &1.5f64.to_le_bytes()), Acc::State(s(&[&[0; 13]])), "accepted", Equal),
        c("float_nan", "put", "the handler writes a NaN", ix("put", &f64::NAN.to_le_bytes()), Acc::State(s(&[&[0; 13]])), "Custom(3004)", Equal),
        c("float_nan", "log", "1.5 in an event", ix("log", &1.5f64.to_le_bytes()), Acc::State(s(&[&[0; 13]])), "accepted", Equal),
        c("float_nan", "log", "NaN in an event", ix("log", &f64::NAN.to_le_bytes()), Acc::State(s(&[&[0; 13]])), PANIC, Equal),
        c("float_nan", "get", "returns 1.5", ix("get", &1.5f64.to_le_bytes()), Acc::State(s(&[&[0; 13]])), "accepted", Equal),
        c("float_nan", "get", "returns a NaN", ix("get", &f64::NAN.to_le_bytes()), Acc::State(s(&[&[0; 13]])), PANIC, Equal),
        c("legacy_idl", "go", "an IDL instruction", [&0x0a69e9a778bcf440u64.to_le_bytes()[..], &[0]].concat(), Acc::Payer, "Custom(102)", Refused("#[program (legacy_idl)]")),
        c("helper_args", "paths", "6 > 5 by its module, 6 <= 10 and even by its type", ix("paths", &[]), Acc::State(n(6)), "accepted", Equal),
        c("helper_args", "paths", "not over 5", ix("paths", &[]), Acc::State(n(4)), "Custom(2003)", Equal),
        c("helper_args", "paths", "over Self::MOST", ix("paths", &[]), Acc::State(n(12)), "Custom(2003)", Equal),
        c("helper_args", "paths", "Self::odd", ix("paths", &[]), Acc::State(n(7)), "Custom(2003)", Equal),
        c("helper_names", "go", "6 > 5, where another `over` compares with 50", ix("go", &[]), Acc::State(n(6)), "accepted", Equal),
        c("helper_names", "go", "not over 5", ix("go", &[]), Acc::State(n(5)), "Custom(2003)", Equal),
        c("rust_sizes", "accounts", "15, 5 and 24 bytes", ix("accounts", &sizes(&[15, 5, 24])), any(), "accepted", Equal),
        c("rust_sizes", "accounts", "packed: not 24", ix("accounts", &sizes(&[24, 5, 24])), any(), "Custom(6000)", Equal),
        c("rust_sizes", "accounts", "packed inside: not 8", ix("accounts", &sizes(&[15, 8, 24])), any(), "Custom(6001)", Equal),
        c("rust_sizes", "accounts", "repr(C) instead of packed: not 15", ix("accounts", &sizes(&[15, 5, 15])), any(), "Custom(6002)", Equal),
        c("rust_sizes", "structs", "16, 24, 9 and 72 bytes", ix("structs", &sizes(&[16, 24, 9, 72])), any(), "accepted", Equal),
        c("rust_sizes", "structs", "Rust's own order: not 24", ix("structs", &sizes(&[24, 24, 9, 72])), any(), "Custom(6000)", Equal),
        c("rust_sizes", "structs", "repr(C): not 16", ix("structs", &sizes(&[16, 16, 9, 72])), any(), "Custom(6001)", Equal),
        c("rust_sizes", "structs", "repr(C, packed): not 16", ix("structs", &sizes(&[16, 24, 16, 72])), any(), "Custom(6002)", Equal),
        c("rust_sizes", "structs", "options that take no byte more: not 80", ix("structs", &sizes(&[16, 24, 9, 80])), any(), "Custom(6003)", Equal),
        c("rust_sizes", "enums", "0, 4 and 1 bytes", ix("enums", &sizes(&[0, 4, 1])), any(), "accepted", Equal),
        c("rust_sizes", "enums", "one variant: not 1", ix("enums", &sizes(&[1, 4, 1])), any(), "Custom(6000)", Equal),
        c("rust_sizes", "enums", "repr(u32): not 1", ix("enums", &sizes(&[0, 1, 1])), any(), "Custom(6001)", Equal),
        c("rust_sizes", "enums", "two variants: not 4", ix("enums", &sizes(&[0, 4, 4])), any(), "Custom(6002)", Equal),
        c("helper_args", "go", "KEY1 == KEY2 in a helper", ix("go", &[]), Acc::State(n(1)), "Custom(2003)", Equal),
        c("instruction_discriminator", "go", "[7]", vec![7], Acc::State(n(5)), "accepted", Equal),
        c("instruction_discriminator", "hidden", "[7, 1], after [7]", vec![7, 1], Acc::State(n(5)), "accepted", Equal),
        c("instruction_discriminator", "go", "no data", vec![], Acc::State(n(5)), "Custom(101)", Equal),
        c("instruction_discriminator", "single", "0x0b and a u64", [&[11][..], &5u64.to_le_bytes()].concat(), Acc::State(n(5)), "accepted", Equal),
        c("instruction_discriminator", "single", "0x0b and another u64", [&[11][..], &6u64.to_le_bytes()].concat(), Acc::State(n(5)), "Custom(2003)", Equal),
        c("instruction_discriminator", "single", "0x0b and 7 bytes", vec![11, 5, 0, 0, 0, 0, 0, 0], Acc::State(n(5)), "Custom(102)", Equal),
        c("instruction_discriminator", "pair", "[9]", vec![9], Acc::State(n(5)), "Custom(101)", Equal),
        c("instruction_discriminator", "pair", "[9, 1]", vec![9, 1], Acc::State(n(5)), "accepted", Equal),
        c("instruction_discriminator", "eight", "[8; 8] and a u64", [&[8; 8][..], &5u64.to_le_bytes()].concat(), Acc::State(n(5)), "accepted", Equal),
        c("instruction_discriminator", "eight", "[8; 8] and another u64", [&[8; 8][..], &6u64.to_le_bytes()].concat(), Acc::State(n(5)), "Custom(2003)", Equal),
        c("instruction_discriminator", "eight", "[8; 7]", vec![8; 7], Acc::State(n(5)), "Custom(101)", Equal),
        c("instruction_discriminator", "long", "10 bytes and a u64", [&b"settle\n\0it"[..], &5u64.to_le_bytes()].concat(), Acc::State(n(5)), "accepted", Equal),
        c("instruction_discriminator", "long", "10 bytes and another u64", [&b"settle\n\0it"[..], &6u64.to_le_bytes()].concat(), Acc::State(n(5)), "Custom(2003)", Equal),
        c("instruction_discriminator", "long", "another last byte", [&b"settle\n\0is"[..], &5u64.to_le_bytes()].concat(), Acc::State(n(5)), "Custom(101)", Equal),
        c("instruction_discriminator", "long", "9 of 10 bytes", b"settle\n\0i".to_vec(), Acc::State(n(5)), "Custom(101)", Equal),
        c("instruction_discriminator", "plain", "the hash", ix("plain", &5u64.to_le_bytes()), Acc::State(n(5)), "accepted", Equal),
        c("instruction_discriminator", "plain", "another argument", ix("plain", &6u64.to_le_bytes()), Acc::State(n(5)), "Custom(2003)", Equal),
        c("instruction_discriminator", "plain", "the event tag", event_tag, Acc::State(n(5)), "Custom(1500)", Equal),
        c("account_discriminator", "go", "[1] and a u64", ix("go", &[]), Acc::State([&[1][..], &5u64.to_le_bytes()].concat()), "accepted", Equal),
        c("account_discriminator", "go", "[2] and a u64", ix("go", &[]), Acc::State([&[2][..], &5u64.to_le_bytes()].concat()), "Custom(3002)", Equal),
        c("account_discriminator", "go", "no data", ix("go", &[]), Acc::State(vec![]), "Custom(3001)", Equal),
        c("account_discriminator", "go", "[1] and 7 bytes", ix("go", &[]), Acc::State(vec![1; 8]), "Custom(3003)", Equal),
        c("account_discriminator", "long", "12 bytes and a u64", ix("long", &[]), Acc::State([&b"a longer tag"[..], &5u64.to_le_bytes()].concat()), "accepted", Equal),
        c("account_discriminator", "long", "another last byte", ix("long", &[]), Acc::State([&b"a longer tax"[..], &5u64.to_le_bytes()].concat()), "Custom(3002)", Equal),
        c("account_discriminator", "long", "11 bytes", ix("long", &[]), Acc::State(b"a longer ta".to_vec()), "Custom(3001)", Equal),
        c("account_discriminator", "fresh", "zero, 9 bytes", ix("fresh", &[]), Acc::State(vec![0; 9]), "accepted", Equal),
        c("account_discriminator", "fresh", "0 and a u64", ix("fresh", &[]), Acc::State([&[0][..], &5u64.to_le_bytes()].concat()), "accepted", Equal),
        c("account_discriminator", "fresh", "[1] and a u64", ix("fresh", &[]), Acc::State([&[1][..], &5u64.to_le_bytes()].concat()), "Custom(2013)", Equal),
        c("account_discriminator", "fresh", "no data", ix("fresh", &[]), Acc::State(vec![]), "Custom(3003)", Equal),
        c("account_discriminator", "fresh", "zero, 8 bytes", ix("fresh", &[]), Acc::State(vec![0; 8]), "Custom(3003)", Equal),
        c("account_discriminator", "fresh_long", "zero, 20 bytes", ix("fresh_long", &[]), Acc::State(vec![0; 20]), "accepted", Equal),
        c("account_discriminator", "fresh_long", "the 12th byte set", ix("fresh_long", &[]), Acc::State([vec![0; 11], vec![1; 9]].concat()), "Custom(2013)", Equal),
        c("account_discriminator", "fresh_long", "zero, 11 bytes", ix("fresh_long", &[]), Acc::State(vec![0; 11]), "Custom(3003)", Equal),
        c("account_discriminator", "create", "init, 20 bytes", ix("create", &[]), Acc::Init(b"new", None), "accepted", Equal),
        c("account_discriminator", "ensure", "init_if_needed, new", ix("ensure", &[]), Acc::Init(b"new", None), "accepted", Equal),
        c("account_discriminator", "ensure", "init_if_needed, there", ix("ensure", &[]), Acc::Init(b"new", Some([&[1][..], &5u64.to_le_bytes()].concat())), "accepted", Equal),
        c("account_discriminator", "ensure", "init_if_needed, another type", ix("ensure", &[]), Acc::Init(b"new", Some([&[2][..], &5u64.to_le_bytes()].concat())), "Custom(3002)", Equal),
        c("init_space", "create", "space 16", ix("create", &space(16)), Acc::Init(b"new", None), "accepted", Equal),
        c("init_space", "create", "space 15", ix("create", &space(15)), Acc::Init(b"new", None), "Custom(3003)", Equal),
        c("init_space", "create", "space 8", ix("create", &space(8)), Acc::Init(b"new", None), "Custom(3003)", Equal),
        c("init_space", "create", "space 7", ix("create", &space(7)), Acc::Init(b"new", None), PANIC, Equal),
        c("init_space", "create", "space 0", ix("create", &space(0)), Acc::Init(b"new", None), PANIC, Equal),
        c("init_space", "ensure", "init_if_needed, space 7", ix("ensure", &space(7)), Acc::Init(b"new", None), PANIC, Equal),
        c("init_space", "ensure", "7 bytes there", ix("ensure", &space(7)), Acc::Init(b"new", Some(vec![0; 7])), "Custom(3001)", Equal),
        c("init_space", "long", "12-byte tag, space 11", ix("long", &space(11)), Acc::Init(b"new", None), PANIC, Equal),
        c("init_space", "long", "12-byte tag, space 12", ix("long", &space(12)), Acc::Init(b"new", None), "Custom(3003)", Equal),
        c("byte_escapes", "go", "seed [0, 49, 50, 1, 97]", ix("go", &[]), Acc::Pda(vec![0, b'1', b'2', 1, b'a'], n(1)), "accepted", Equal),
        c("double_realloc", "go", "one account resized twice", ix("go", &[]), Acc::Twice(n(1)), "Custom(3017)", Equal),
        c("double_realloc", "go", "the first realloc changes nothing", ix("go", &[]), Acc::Twice([n(1), vec![0; 8]].concat()), "accepted", Equal),
        c("error_zero", "go", "error 0", ix("go", &[]), Acc::State(n(1)), "Custom(0)", Equal),
        c("error_zero", "go", "error 1", ix("go", &[]), Acc::State(n(5)), "Custom(1)", Equal),
        c("error_zero", "go", "neither", ix("go", &[]), Acc::State(n(6)), "accepted", Equal),
        c("realloc_large", "go", "10 400 bytes, 100 more", ix("go", &[]), Acc::Init(b"any", Some([n(1), vec![0; 10_400 - 16]].concat())), "accepted", Equal),
        c("realloc_large", "go", "the most one instruction adds", ix("go", &[]), Acc::Init(b"any", Some([n(1), vec![0; 260 - 16]].concat())), "accepted", Equal),
        c("realloc_large", "go", "one byte beyond that", ix("go", &[]), Acc::Init(b"any", Some([n(1), vec![0; 259 - 16]].concat())), "Custom(3016)", Equal),
        c("realloc_large", "go", "20 000 bytes, fewer", ix("go", &[]), Acc::Init(b"any", Some([n(1), vec![0; 20_000 - 16]].concat())), "accepted", Equal),
    ]
}

/// nested_accounts, nested_accounts_032: accounts structs in accounts structs, and what is checked first.
fn nested_cases() -> Vec<Case> {
    let mut out = vec![];
    // the results in 1.2.2 and in 0.32.1, which does not look for duplicates
    let mut c = |ix: &'static str, what: &str, args: Vec<u8>, acc: Vec<One>, anchor: [&'static str; 2]| {
        for (krate, anchor) in [("nested_accounts", anchor[0]), ("nested_accounts_032", anchor[1])] {
            out.push(Case { krate, ix, what: format!("{ix}, {what}").leak(), data: [disc("global", ix), args.clone()].concat(), acc: Acc::Several(acc.clone()), anchor, expect: Equal })
        }
    };
    let (yes, raw, small, thirteen, other, seeds) = (["accepted"; 2], ["Custom(2003)"; 2], ["Custom(6000)"; 2], ["Custom(6001)"; 2], ["Custom(6002)"; 2], ["Custom(2006)"; 2]);
    let (missing, twice) = (["Custom(3005)"; 2], "Custom(2040)");
    let pid: Address = PID.parse().unwrap();
    let pda = |seeds: &[&[u8]]| Address::find_program_address(seeds, &pid);
    let data = |n: u64, owner: Address, bump: u8| [&disc("account", "Pool")[..], &n.to_le_bytes(), owner.as_ref(), &[bump]].concat();
    let plain = |n: u64| One::State(data(n, Address::default(), 0));
    let at = |b: u8| Address::new_from_array([b; 32]);
    let who = at(3);
    let args = |what: u8, n: u64, least: u64| [&[what][..], &n.to_le_bytes(), &[what], &least.to_le_bytes()].concat();

    // first; the pool, its owner, a vault, perhaps another, a zero-copy account; the state, the pool's owner
    let go = |owner: Address, pool: u64, vault: (u64, Address), maybe: Option<u64>, state: u64| {
        let (key, bump) = pda(&[b"pool", owner.as_ref()]);
        let big = One::State([&disc("account", "Big")[..], &6u64.to_le_bytes()].concat());
        vec![One::Payer, One::Owned(pid, key, data(pool, owner, bump)), One::At(owner), One::State(data(vault.0, vault.1, 0)), maybe.map_or(One::Absent, plain), big, plain(state), One::At(owner)]
    };
    let with = |mut list: Vec<One>, at: usize, x: One| { list[at] = x; list };
    let pool = pda(&[b"pool", who.as_ref()]).0;
    let usual = || go(who, 5, (100, who), None, 5);
    for (what, a, (n, least), list, anchor) in [
        ("the inner pool's number", 0, (0, 0), usual(), yes), ("another number", 0, (0, 0), go(who, 5, (100, who), None, 6), raw),
        ("the inner owner signs", 1, (0, 0), go(payer().pubkey(), 5, (100, who), None, 5), yes), ("the inner owner is another", 1, (0, 0), usual(), raw),
        ("the vault names the pool", 2, (0, 0), go(who, 5, (100, pool), None, 5), yes), ("the vault names another", 2, (0, 0), usual(), raw),
        ("the pool given to a function, 5 > 4", 3, (4, 0), usual(), yes), ("the pool given to a function, 5 > 5", 3, (5, 0), usual(), raw),
        ("no optional account, 9", 4, (9, 0), usual(), yes), ("no optional account, 8", 4, (8, 0), usual(), raw),
        ("an optional account, 4", 4, (4, 0), go(who, 5, (100, who), Some(4), 5), yes), ("an optional account, not 9", 4, (9, 0), go(who, 5, (100, who), Some(4), 5), raw),
        ("is_none", 5, (0, 0), usual(), yes), ("is_none of an account", 5, (0, 0), go(who, 5, (100, who), Some(4), 5), raw),
        ("a zero-copy account's 6", 6, (0, 0), go(who, 5, (100, who), None, 6), yes), ("a zero-copy account's 6, not 5", 6, (0, 0), usual(), raw),
        ("sizes", 7, (0, 0), usual(), yes), ("other sizes", 7, (0, 0), with(usual(), 3, One::State([data(100, who, 0), vec![0]].concat())), raw),
        ("the vault is the pool", 8, (0, 0), with(usual(), 3, One::Same(1)), yes), ("the vault is not the pool", 8, (0, 0), usual(), raw),
        ("the inner arguments", 9, (0, 100), usual(), yes), ("the inner arguments, too small", 9, (0, 101), usual(), small), ("the inner arguments, any", 101, (0, 101), usual(), yes),
        ("inner constraints before a missing account", 9, (0, 101), usual()[..6].to_vec(), small), ("a missing account after the inner ones", 9, (0, 100), usual()[..6].to_vec(), missing),
        ("a missing inner account before inner constraints", 9, (0, 101), usual()[..5].to_vec(), missing),
        ("inner constraints before another type", 9, (0, 101), with(usual(), 6, One::State([&[9; 8][..], &[0; 41]].concat())), small),
        ("another type", 9, (0, 100), with(usual(), 6, One::State([&[9; 8][..], &[0; 41]].concat())), ["Custom(3002)"; 2]),
        ("inner constraints before the struct's own", 9, (0, 101), go(who, 13, (100, who), None, 5), small), ("the struct's own constraint", 9, (0, 100), go(who, 13, (100, who), None, 5), thirteen),
        ("the struct's own constraint before the state's", 0, (0, 100), go(who, 13, (100, who), None, 5), thirteen),
        ("the signer before the inner struct", 9, (0, 101), with(usual(), 0, One::At(who)), ["Custom(3010)"; 2]),
        ("the inner owner in an address", 9, (0, 0), with(usual(), 7, One::At(at(4))), other),
        ("another inner bump", 9, (0, 0), with(usual(), 1, One::Owned(pid, pool, data(5, who, 1))), seeds),
        ("another inner owner", 9, (0, 0), with(usual(), 1, One::Owned(pid, pool, data(5, at(4), pda(&[b"pool", who.as_ref()]).1))), ["Custom(2001)"; 2]),
        ("the state is the inner pool", 0, (0, 0), with(usual(), 6, One::Same(1)), [twice, "accepted"]),
        ("the state is the inner pool, after inner constraints", 0, (0, 101), with(usual(), 6, One::Same(1)), small),
        ("the state is the inner pool, before the struct's own constraint", 0, (0, 0), with(go(who, 13, (100, who), None, 5), 6, One::Same(1)), [twice, "Custom(6001)"]),
    ] {
        c("go", what, args(a, n, least), list, anchor);
    }

    // a; x, an address; y, an address
    let deep = |a: u64, x: u64, y: u64, n: u64| {
        let (last, bump) = pda(&[b"deep", who.as_ref(), &[7]]);
        vec![One::Owned(pid, at(8), data(a, who, bump)), One::State(data(x, who, 7)), One::At(pda(&[b"mid", &n.to_le_bytes(), at(8).as_ref()]).0), plain(y), One::At(last)]
    };
    for (what, list, anchor) in [
        ("two structs down", deep(1, 2, 3, 9), yes), ("the innermost first", deep(0, 2, 3, 9)[..1].to_vec(), small), ("then the middle", deep(2, 2, 4, 9)[..3].to_vec(), raw),
        ("then what is missing", deep(1, 2, 3, 9)[..3].to_vec(), missing), ("a sum of both", deep(1, 2, 4, 9), raw), ("a middle address", deep(1, 2, 3, 8), seeds),
        ("an address of both", with(deep(1, 2, 3, 9), 4, One::At(who)), seeds), ("an address of both, another bump", with(deep(1, 2, 3, 9), 0, One::Owned(pid, at(8), data(1, who, 0))), seeds),
    ] {
        c("deep", what, 9u64.to_le_bytes().to_vec(), list, anchor);
    }

    // one, two and three; the struct's own; one, two and three
    let sides = || vec![plain(1), plain(2), plain(3), plain(4), plain(5), plain(6), plain(7)];
    for (what, list, anchor) in [
        ("each written back", sides(), yes), ("without the optional ones", with(with(sides(), 1, One::Absent), 5, One::Absent), yes),
        ("two in a struct", with(sides(), 1, One::Same(0)), [twice, "accepted"]), ("one in each struct", with(sides(), 4, One::Same(0)), [twice, "accepted"]),
        ("the first struct's constraint", with(sides(), 0, plain(13)), thirteen), ("the last struct's", with(sides(), 4, plain(13)), thirteen),
        ("the own and an optional one", with(sides(), 5, One::Same(3)), [twice, "accepted"]),
        ("the first and a `dup`", with(sides(), 2, One::Same(0)), yes), ("a `dup` of each", with(sides(), 6, One::Same(2)), yes), ("the first and a `dup` of the other", with(sides(), 6, One::Same(0)), yes),
        ("a `dup` and the first of the other", with(sides(), 4, One::Same(2)), yes),
        ("two in a struct before its constraints", with(with(sides(), 0, plain(13)), 1, One::Same(0)), [twice, "Custom(6001)"]),
        ("a struct's constraints before one in each", with(with(sides(), 0, plain(13)), 4, One::Same(0)), thirteen),
        ("the own constraint", with(sides(), 3, plain(1)), other), ("the last struct's before the own", with(with(sides(), 3, plain(1)), 4, plain(13)), thirteen),
        ("one in each before the own constraint", with(with(sides(), 3, plain(1)), 4, One::Same(0)), [twice, "Custom(6002)"]),
    ] {
        c("sides", what, vec![], list, anchor);
    }

    // an account to create, the payer, the System program; an account to create, a pool, the System program
    let make = |n: u64, there: Option<Vec<u8>>| {
        let inner = pda(&[b"inner", &n.to_le_bytes()]).0;
        vec![One::Pda(vec![b"inner".to_vec(), n.to_le_bytes().to_vec()], there), One::Payer, One::System, One::Pda(vec![b"outer".to_vec(), inner.to_bytes().to_vec()], None), plain(3), One::System]
    };
    let two = |n: u64, least: u64| [least.to_le_bytes(), n.to_le_bytes()].concat();
    for (what, a, list, anchor) in [
        ("both created", two(9, 3), make(9, None), yes), ("another number", two(8, 3), make(9, None), seeds), ("the inner one is there", two(9, 3), make(9, Some(data(1, who, 0))), ["Custom(0)"; 2]),
        ("created, then a constraint", two(9, 4), make(9, None), small), ("created, then what is missing", two(9, 3), make(9, None)[..4].to_vec(), missing),
        ("another outer address", two(9, 3), with(make(9, None), 3, One::Pda(vec![b"outer".to_vec()], None)), seeds),
        ("the inner one before the outer deserialization", two(8, 3), make(9, None)[..3].to_vec(), seeds),
    ] {
        c("make", what, a, list, anchor);
    }

    // its own; another, the payer, the System program; the System program
    let resize = || vec![plain(1), plain(2), One::Payer, One::System, One::System];
    let sizes = |first: u16, second: u16| [second.to_le_bytes(), first.to_le_bytes()].concat();
    for (what, a, list, anchor) in [
        ("both", sizes(60, 70), resize(), yes), ("one account twice", sizes(60, 70), with(resize(), 1, One::Same(0)), ["Custom(3017)"; 2]),
        ("one account twice, the first of the same size", sizes(49, 70), with(resize(), 1, One::Same(0)), yes), ("one account twice, the same size again", sizes(60, 60), with(resize(), 1, One::Same(0)), ["Custom(3017)"; 2]),
        ("the inner one too large", sizes(10300, 70), resize(), ["Custom(3016)"; 2]), ("the inner one too small to be written", sizes(48, 70), resize(), ["Custom(3004)"; 2]),
        ("the inner one before what is missing", sizes(10300, 70), resize()[..4].to_vec(), ["Custom(3016)"; 2]),
    ] {
        c("resize", what, a, list, anchor);
    }

    let shut = || vec![plain(1), One::Funded(at(5), 1_000_000), plain(2)];
    for (what, list, anchor) in [
        ("the inner one is closed", shut(), yes), ("the inner one to itself", with(shut(), 1, One::Same(0)), ["Custom(2011)"; 2]),
        ("to the other", with(shut(), 2, One::Same(1)), ["Custom(3007)"; 2]), ("the inner one and the other", with(shut(), 2, One::Same(0)), [twice, "accepted"]),
    ] {
        c("shut", what, vec![], list, anchor);
    }
    out
}

/// instruction_args_032, helper_args: the data decoded again as other types; lists of slices.
fn argument_cases() -> Vec<Case> {
    let mut out = vec![];
    let mut c = |krate: &'static str, ix: &'static str, what: &'static str, args: &[u8], acc: Vec<One>, anchor: &'static str| {
        out.push(Case { krate, ix, what, data: [&disc("global", ix)[..], args].concat(), acc: Acc::Several(acc), anchor, expect: Equal })
    };
    let state = |n: u64| [&disc("account", "S")[..], &n.to_le_bytes()].concat();
    let (one, two) = (1u64.to_le_bytes(), 2u64.to_le_bytes());
    for (ix, what, args, anchor) in [
        ("go", "b, the first", [&one[..], &two].concat(), "accepted"), ("go", "b, not the second", [&two[..], &one].concat(), "Custom(2003)"),
        ("twin", "a pair as its twin", [&one[..], &[2, 0, 3]].concat(), "accepted"), ("twin", "a pair as another twin", [&one[..], &[2, 1, 3]].concat(), "Custom(2003)"),
        ("twin", "a pair without the number", [&one[..], &[2]].concat(), "Custom(102)"),
        ("longer", "less than the struct reads", one.to_vec(), "Custom(102)"), ("longer", "as much as the struct reads", [&one[..], &[2, 0, 0, 0]].concat(), "accepted"),
        ("longer", "another number", [&one[..], &[3, 0, 0, 0]].concat(), "Custom(2003)"), ("longer", "one byte less than the struct reads", [&one[..], &[2, 0, 0]].concat(), "Custom(102)"),
        ("text", "bytes as a text", [&[2, 0, 0, 0][..], b"ab", &[0]].concat(), "accepted"), ("text", "bytes as another text", [&[2, 0, 0, 0][..], b"ac", &[0]].concat(), "Custom(2003)"),
        ("text", "bytes that are not a text", [&[2, 0, 0, 0][..], &[0xff, 0xfe, 0]].concat(), "Custom(102)"),
    ] {
        c("instruction_args_032", ix, what, &args, vec![One::State(state(0))], anchor);
    }
    c("instruction_args_032", "longer", "less than the struct reads, and no account", &one, vec![], "Custom(102)");
    c("instruction_args_032", "longer", "as much as the struct reads, and no account", &[&one[..], &[2, 0, 0, 0]].concat(), vec![], "Custom(3005)");

    let (pid, key) = (PID.parse::<Address>().unwrap(), Address::new_from_array([8; 32]));
    let a = |n: u64| Address::find_program_address(&[b"one", key.as_ref(), &n.to_le_bytes()], &Address::new_from_array([1; 32])).0;
    let b = |n: u8, a: Address| Address::find_program_address(&[b"two", &[n], a.as_ref()], &pid).0;
    for (what, x, y, anchor) in [
        ("two addresses", a(7), b(5, a(7)), "accepted"), ("another number in the first", a(6), b(5, a(6)), "Custom(2012)"), ("another number in the second", a(7), b(6, a(7)), "Custom(2003)"),
        ("another address in the second", a(7), b(5, a(6)), "Custom(2003)"),
    ] {
        c("helper_args", "lists", what, &[5], vec![One::Owned(pid, key, state(7)), One::At(x), One::At(y)], anchor);
    }
    out
}

/// casts: `as` between integers.
fn cast_cases() -> Vec<Case> {
    let mut out = vec![];
    let ends = [7, 8, 15, 16, 31, 32, 63, 64, 126].map(|n| 1i128 << n);
    for x in ends.into_iter().flat_map(|n| [n - 1, n, n + 1, -n, -n - 1]).chain([0, 5, 6, -1, -200, i128::MAX, i128::MIN, 0x0123_4567_89ab_cdef_fedc_ba98_7654_3210]) {
        let to = [
            x as u8 as i128, x as i8 as i128, x as u16 as i128, x as i16 as i128, x as u32 as i128, x as i32 as i128, x as u64 as i128, x as i64 as i128, x,
            x as i64 as u32 as i128, x as i64 as u128 as i128, x as u64 as i32 as i128, x as i16 as u64 as i128, x as i8 as u16 as i128, x as i32 as i8 as i128,
            (x > 5) as i128, if (x as i8) < 0 { -7 } else { 0 }, (x as i64 as u128 / 3) as i128,
        ];
        for (kind, to) in to.into_iter().enumerate() {
            for (what, to, anchor) in [("", to, if kind == 16 && to == 0 { "Custom(2003)" } else { "accepted" }), (", another", to ^ 1 << 64, "Custom(2003)")] {
                let data = [&disc("global", "cast")[..], &x.to_le_bytes(), &[kind as u8], &to.to_le_bytes()].concat();
                out.push(Case { krate: "casts", ix: "cast", what: format!("{x}, kind {kind}{what}").leak(), data, acc: Acc::Several(vec![One::Payer]), anchor, expect: Equal });
            }
        }
    }
    out
}

/// byte_buffers: parts of bytes, the integers in them, arrays filled from slices.
fn buffer_cases() -> Vec<Case> {
    let (panic, no) = ("ProgramFailedToComplete", "Custom(2003)");
    let at = Address::new_from_array(std::array::from_fn(|i| 0x80 ^ i as u8 * 7));
    let vec = |x: &[u8]| [&(x.len() as u32).to_le_bytes()[..], x].concat();
    let bytes: Vec<u8> = (0..40).map(|i| 0xf1u8.wrapping_mul(i + 3)).collect();
    let mut out = vec![];
    let mut c = |ix: &'static str, what: String, args: Vec<u8>, anchor: &'static str| {
        out.push(Case { krate: "byte_buffers", ix, what: what.leak(), data: [disc("global", ix), args].concat(), acc: Acc::Several(vec![One::At(at)]), anchor, expect: Equal })
    };
    let eid = u32::from_be_bytes(bytes[4..8].try_into().unwrap());
    for (what, n, eid, anchor) in [("bytes 4 to 8", 40, eid, "accepted"), ("no byte more", 8, eid, "accepted"), ("in the other order", 40, eid.swap_bytes(), no), ("a byte too short", 7, eid, panic), ("nothing", 0, eid, panic)] {
        c("method", what.into(), [vec(&bytes[..n]), eid.to_le_bytes().to_vec()].concat(), anchor);
    }
    let around = [&[1; 5][..], at.as_ref(), &[2; 3]].concat();
    for (from, anchor) in [(5, "accepted"), (4, "Custom(2012)"), (8, "Custom(2012)"), (9, panic), (255, panic)] {
        c("key_at", format!("the key at {from}"), [vec(&around), vec![from]].concat(), anchor);
    }
    for (n, anchor) in [(0, "accepted"), (1, "accepted"), (20, "accepted"), (32, "accepted"), (33, panic)] {
        let word: Vec<u8> = std::iter::repeat_n(0, 32usize.saturating_sub(n)).chain(bytes[..n].iter().copied()).take(32).collect();
        c("aligned", format!("{n} bytes"), [vec(&bytes[..n]), word.clone()].concat(), anchor);
        c("aligned", format!("{n} bytes, another"), [vec(&bytes[..n]), word[..31].to_vec(), vec![word[31] ^ 1]].concat(), if n > 32 { panic } else { no });
    }
    let id = |nonce: u64| [&[0; 24][..], &nonce.to_be_bytes(), at.as_ref(), &[0xff; 8]].concat();
    let nonce = 0x0102_0304_0506_f708u64;
    for (what, id, anchor) in [("all of it", id(nonce), "accepted"), ("another nonce", id(nonce + 1), no), ("a byte less", id(nonce)[..71].to_vec(), no), ("zeros at the end", [&id(nonce)[..64], &[0; 8]].concat(), no)] {
        c("message", what.into(), [&nonce.to_le_bytes()[..], &vec(&id)].concat(), anchor);
    }
    for first in [0xf1u8, 0x12] {
        let data: [u8; 16] = std::array::from_fn(|i| if i == 0 { first } else { bytes[i] ^ (i as u8) << 4 });
        let part = |from: usize, n: usize| data[from..from + n].iter().fold(0i128, |x, b| x << 8 | *b as i128);
        for (kind, n) in [
            part(1, 2), part(0, 4) as i32 as i128, i64::from_le_bytes(data[8..].try_into().unwrap()) as i128, i128::from_be_bytes(data), part(3, 8), first as i8 as i128,
        ].into_iter().enumerate() {
            for (what, n, anchor) in [("", n, "accepted"), (", one more", n + 1, no)] {
                c("numbers", format!("{first:#x}, kind {kind}{what}"), [&data[..], &[kind as u8], &n.to_le_bytes()].concat(), anchor);
            }
        }
    }
    for (from, to, found, anchor) in [(2, 5, 2..5, "accepted"), (2, 5, 2..6, no), (2, 5, 3..6, no), (0, 40, 0..40, "accepted"), (40, 40, 0..0, "accepted"), (7, 7, 0..0, "accepted"), (5, 2, 0..0, panic), (30, 41, 30..40, panic), (41, 41, 0..0, panic)] {
        c("part", format!("{from}..{to} against {found:?}"), [vec(&bytes), vec![from, to], vec(&bytes[found])].concat(), anchor);
    }
    for (n, anchor) in [(8, "accepted"), (7, panic), (9, panic), (0, panic)] {
        c("size", format!("{n} bytes for a u64"), [vec(&bytes[..n]), bytes[..8].to_vec()].concat(), anchor);
    }
    out
}

/// decimal_text: integers written in decimal.
fn decimal_cases() -> Vec<Case> {
    let pid = PID.parse::<Address>().unwrap();
    let mut out = vec![];
    let mut c = |ix: &'static str, what: String, args: Vec<u8>, at: Address, anchor: &'static str| {
        out.push(Case { krate: "decimal_text", ix, what: what.leak(), data: [disc("global", ix), args].concat(), acc: Acc::Several(vec![One::At(at)]), anchor, expect: Equal })
    };
    for (tick, seed, index) in [(0, 0, 0), (-1, 9, 9), (10, 10, 10), (-443_636, 1_000_000_007, 99), (i32::MIN, u64::MAX, 100), (i32::MAX, 1 << 63, 255)] {
        let args = [&i32::to_le_bytes(tick)[..], &u64::to_le_bytes(seed), &[index]].concat();
        let at = |tick: i32| Address::find_program_address(&[b"tick", tick.to_string().as_bytes(), seed.to_string().as_bytes(), index.to_string().as_bytes()], &pid).0;
        c("seeds", format!("{tick}, {seed}, {index}"), args.clone(), at(tick), "accepted");
        c("seeds", format!("{tick}, {seed}, {index}: another tick"), args, at(tick ^ 1), "Custom(2006)");
    }
    for n in [0, 7, -7, 1_234_567_890, -1_000, i64::MAX, i64::MIN] {
        let text = |x: &str| [&n.to_le_bytes()[..], &(x.len() as u32).to_le_bytes(), x.as_bytes()].concat();
        c("text", format!("{n}"), text(&n.to_string()), pid, "accepted");
        c("text", format!("{n}, with a zero before it"), text(&format!("0{n}")), pid, "Custom(2003)");
        c("text", format!("{n}, with another sign"), text(&n.wrapping_neg().to_string()), pid, if n == 0 || n == i64::MIN { "accepted" } else { "Custom(2003)" });
        for more in [0, 1] {
            c("length", format!("{n}, {more} character more"), [&n.to_le_bytes()[..], &(n.to_string().len() as u16 + more).to_le_bytes()].concat(), pid, if more == 0 { "accepted" } else { "Custom(2003)" });
        }
    }
    out
}

/// known_names: names of Solana's and SPL's crates, next to items of the program that have the same.
fn known_cases() -> Vec<Case> {
    let hook = |name: &str| disc("spl-transfer-hook-interface", name);
    let seen = |slot: u64, at: i64| [&disc("account", "Seen")[..], &slot.to_le_bytes(), &at.to_le_bytes(), &[7; 8]].concat();
    let (spl, amount) = (TOKEN.parse::<Address>().unwrap(), 5u64.to_le_bytes());
    const SYSTEM: &str = "11111111111111111111111111111111";
    const METADATA: &str = "metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s";
    let mint = |decimals: u8| [&[0; 44][..], &[decimals, 1], &[0; 36]].concat();
    let token = |amount: u64| [&[3; 64][..], &amount.to_le_bytes(), &[0; 36], &[1], &[0; 56]].concat();
    let of = |owner: Address, data: Vec<u8>| One::Owned(owner, Address::new_unique(), data);
    let right = || One::State(seen(41, -1));
    [
        ("hook", "SPL's discriminator", [&hook("execute")[..], &amount].concat(), right(), "accepted"),
        ("hook", "slot 40", [&hook("execute")[..], &amount].concat(), One::State(seen(40, -1)), "Custom(6000)"),
        ("hook", "time 0", [&hook("execute")[..], &amount].concat(), One::State(seen(41, 0)), "Custom(6001)"),
        ("hook", "one byte more", [&hook("execute")[..], &amount].concat(), One::State([seen(41, -1), vec![0]].concat()), "Custom(6002)"),
        ("hook", "7 bytes of the amount", [&hook("execute")[..], &amount[1..]].concat(), right(), "Custom(102)"),
        ("hook", "Anchor's discriminator", [&disc("global", "hook")[..], &amount].concat(), right(), "Custom(101)"),
        ("start", "SPL's discriminator", hook("initialize-extra-account-metas"), right(), "accepted"),
        ("start", "slot 40", hook("initialize-extra-account-metas"), One::State(seen(40, -1)), "Custom(6000)"),
        ("start", "time 0", hook("initialize-extra-account-metas"), One::State(seen(41, 0)), "Custom(6001)"),
        ("start", "one byte more", hook("initialize-extra-account-metas"), One::State([seen(41, -1), vec![0]].concat()), "Custom(6002)"),
        ("start", "Anchor's discriminator", disc("global", "start"), right(), "Custom(101)"),
        ("update", "SPL's discriminator", hook("update-extra-account-metas"), right(), "accepted"),
        ("update", "slot 40", hook("update-extra-account-metas"), One::State(seen(40, -1)), "Custom(6000)"),
        ("update", "a slot above 2^63", hook("update-extra-account-metas"), One::State(seen(1 << 63, -1)), "accepted"),
        ("update", "time 0", hook("update-extra-account-metas"), One::State(seen(41, 0)), "Custom(6001)"),
        ("update", "one byte more", hook("update-extra-account-metas"), One::State([seen(41, -1), vec![0]].concat()), "Custom(6002)"),
        ("mint", "a mint", disc("global", "mint"), of(spl, mint(6)), "accepted"),
        ("mint", "other decimals", disc("global", "mint"), of(spl, mint(9)), "Custom(6003)"),
        ("mint", "a token account", disc("global", "mint"), of(spl, token(6)), "InvalidAccountData"),
        ("mint", "of the program", disc("global", "mint"), of(PID.parse().unwrap(), mint(6)), "Custom(3007)"),
        ("token", "a token account", disc("global", "token"), of(spl, token(6)), "accepted"),
        ("token", "another amount", disc("global", "token"), of(spl, token(5)), "Custom(6004)"),
        ("token", "a mint", disc("global", "token"), of(spl, mint(6)), "InvalidAccountData"),
    ]
    .map(|(ix, what, data, acc, anchor)| (ix, what, data, vec![acc], anchor))
    .into_iter()
    .chain([(86, 16, "accepted"), (85, 16, "Custom(2003)"), (86, 51, "Custom(2003)")].map(|(list, none, anchor)| {
        ("sizes", "two metas and none", disc("global", "sizes"), [list, none].map(|n| of(PID.parse().unwrap(), vec![1; n])).to_vec(), anchor)
    }))
    .chain([(SYSTEM, SYSTEM, "accepted"), (SYSTEM, TOKEN, "accepted"), (TOKEN, SYSTEM, "Custom(2012)"), (SYSTEM, METADATA, "Custom(6005)")].map(|(system, either, anchor)| {
        ("both", "the System program, and what the program calls so", disc("global", "both"), vec![One::Key(system), One::Key(either)], anchor)
    }))
    .map(|(ix, what, data, acc, anchor)| Case { krate: "known_names", ix, what, data, acc: Acc::Several(acc), anchor, expect: Equal })
    .collect()
}

/// hashes, hashes_032: SHA-256 and Keccak-256 of Solana's crates.
fn hash_cases() -> Vec<Case> {
    let sha = |x: &[&[u8]]| -> [u8; 32] { Sha256::digest(x.concat()).into() };
    let keccak = |x: &[&[u8]]| -> [u8; 32] { sha3::Keccak256::digest(x.concat()).into() };
    let text = |x: &[u8]| [&(x.len() as u32).to_le_bytes()[..], x].concat();
    let mut out = vec![];
    let mut c = |ix: &'static str, what: String, args: &[u8], acc: &[One], anchor: &'static str| {
        for krate in ["hashes", "hashes_032"] {
            out.push(Case { krate, ix, what: what.clone().leak(), data: [&disc("global", ix)[..], args].concat(), acc: Acc::Several(acc.to_vec()), anchor, expect: Equal })
        }
    };
    let (key, other) = (Address::new_from_array([3; 32]), Address::new_from_array([4; 32]));
    let state = |root: [u8; 32]| {
        One::State([&disc("account", "S")[..], &7u64.to_le_bytes(), key.as_ref(), &root, &2u32.to_le_bytes(), &[1; 32], &[2; 32], &text(b"name")].concat())
    };
    for data in [&b"abc"[..], b"", &[9; 200]] {
        let root = [5; 32];
        let n = data.len();
        for (what, said) in [
            (0u8, sha(&[data])), (1, sha(&[data, key.as_ref()])), (2, keccak(&[data])), (3, keccak(&[b"tag", &7u64.to_le_bytes(), data, &[3], other.as_ref()])),
            (4, keccak(&[&keccak(&[b"a tag", key.as_ref(), &7u64.to_be_bytes()])])), (5, sha(&[&root, &sha(&[data])])), (6, sha(&[data])), (7, keccak(&[])),
            (8, sha(&[&[1; 32], data])), (8, sha(&[&[2; 32], data])), (8, sha(&[&[3; 32], data])),
        ] {
            for (which, said, anchor) in [("", said, "accepted"), (", another hash", { let mut x = said; x[31] ^= 1; x }, "Custom(2003)")] {
                let anchor = if what == 8 && said == sha(&[&[3; 32], data]) { "Custom(2003)" } else { anchor };
                c("go", format!("constraint {what} of {n} bytes{which}, {}", said[0]), &[&[what][..], &text(data), &said].concat(), &[state(root), One::At(other)], anchor);
            }
        }
        for (what, k, anchor) in [("the address", Address::new_from_array(sha(&[data])), "accepted"), ("another address", other, "Custom(2003)")] {
            c("go", format!("{what} of {n} bytes"), &[&[9][..], &text(data), &[0; 32]].concat(), &[state(root), One::At(k)], anchor);
        }
        for (what, name, anchor) in [("a function of the program, and a name", &b"name"[..], if n == 3 { "accepted" } else { "Custom(2003)" }), ("another name", b"Name", "Custom(2003)")] {
            c("go", format!("{what}, {n} bytes"), &[&[11][..], &text(data), &[0; 32]].concat(), &[state(sha(&[name])), One::At(other)], anchor);
        }
    }
    for (what, data, anchor) in [("two equal hashes", [6; 32], "accepted"), ("two hashes", [7; 32], "Custom(2003)")] {
        c("go", what.into(), &[&[10][..], &text(&data), &[6; 32]].concat(), &[state([0; 32]), One::At(other)], anchor);
    }
    let pid: Address = PID.parse().unwrap();
    let a = |name: &[u8]| Address::find_program_address(&[b"at", &sha(&[name])], &pid).0;
    let b = |name: &[u8]| Address::find_program_address(&[&keccak(&[name]), a(name).as_ref()], &pid).0;
    for (what, x, y, anchor) in [("two addresses", a(b"it"), b(b"it"), "accepted"), ("another first one", a(b"is"), b(b"it"), "Custom(2006)"), ("another second one", a(b"it"), b(b"is"), "Custom(2006)")] {
        c("at", what.into(), &text(b"it"), &[One::At(x), One::At(y)], anchor);
    }
    out
}

/// Every case, in the order of the crates.
fn all_cases() -> Vec<Case> {
    cases().into_iter().chain(token_cases()).chain(read_cases()).chain(flow_cases()).chain(line_cases()).chain(number_cases()).chain(vector_cases()).chain(trait_cases()).chain(named_cases()).chain(nested_cases()).chain(hash_cases()).chain(argument_cases()).chain(known_cases()).chain(decimal_cases()).chain(buffer_cases()).chain(cast_cases()).collect()
}

/// Both programs of a crate of cases, in their VMs. B is missing when the generator refuses the crate.
struct Pair {
    a: (Vec<u8>, LiteSVM),
    b: Option<(Vec<u8>, LiteSVM)>,
    /// why the generator refuses the crate, or `Report.json`
    said: Result<Value, String>,
}

impl Pair {
    fn of(krate: &str) -> Pair {
        let root = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/.."));
        let work = std::env::var("S2L_WORK").map(PathBuf::from).unwrap_or_else(|_| {
            let cache = std::env::var("XDG_CACHE_HOME").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(std::env::var("HOME").unwrap()).join(".cache"));
            cache.join("sol2lean")
        });
        let lean = work.join("gen-cases");
        let vm = |elf: Vec<u8>| (elf.clone(), machine(&elf));
        let said = match std::fs::read_to_string(lean.join(format!("{krate}.refused"))) {
            Ok(why) => Err(why),
            Err(_) => Ok(serde_json::from_slice(&std::fs::read(lean.join(format!("{krate}.json"))).expect("run scripts/gen-cases.sh first")).unwrap()),
        };
        Pair {
            a: vm(std::fs::read(root.join(format!("gen/cases/elf/{krate}.so"))).expect("Anchor's ELF")),
            b: said.is_ok().then(|| vm(std::fs::read(lean.join(format!("{krate}.so"))).unwrap())),
            said,
        }
    }

    /// Why the generator does not translate this instruction.
    fn refusal(&self, ix: &str) -> Option<String> {
        match &self.said {
            Err(why) => Some(why.clone()),
            Ok(r) => r["holes"].as_array().unwrap().iter().find(|h| h["instruction"] == camel(ix).as_str()).map(|h| format!("hole: {}", h["why"].as_str().unwrap())),
        }
    }
}

#[test]
fn every_construct_is_translated_or_refused_as_expected() {
    let (mut wrong, mut gaps, mut pairs) = (vec![], 0, BTreeMap::new());
    let cases = all_cases();
    for c in &cases {
        let pair = pairs.entry(c.krate).or_insert_with(|| Pair::of(c.krate));
        let s = scene(c);
        let (a, a_rest) = run(&pair.a.1, &pair.a.0, &s);
        let refusal = pair.refusal(c.ix);
        let (got, b) = match &refusal {
            Some(why) => (matches!(c.expect, Refused(x) if why.contains(x)), format!("refused: {}", why.trim())),
            None => {
                let (elf, vm) = pair.b.as_ref().unwrap();
                let (mut b, b_rest) = run(vm, elf, &s);
                if a == b && a_rest != b_rest {
                    b = format!("{b}, but {b_rest} instead of {a_rest}");
                }
                (c.expect == if a == b { Equal } else { Gap }, b)
            }
        };
        gaps += (c.expect == Gap) as u32;
        let line = format!("{:<26} {:<16} {:<32} A {a:<24} B {b}", c.krate, c.ix, c.what);
        println!("{} {line}", if got { "as expected" } else { "CHANGED    " });
        if a != c.anchor {
            wrong.push(format!("{line}\n    Anchor's ELF was expected to give {}", c.anchor));
        } else if !got {
            wrong.push(format!("{line}\n    expected {:?}", c.expect));
        }
    }
    println!("{} cases, {gaps} known gaps", cases.len());
    assert!(wrong.is_empty(), "update the expectations if the change is intended:\n{}", wrong.join("\n"));
}

/// Changes of a transaction that Anchor accepts, made without knowing the program: each account, each byte
/// of the accounts and of the arguments.
fn variants(s: &Scene) -> Vec<(String, Scene)> {
    let mut out = vec![];
    let pid = Address::from_str(PID).unwrap();
    let mut add = |what: String, change: &dyn Fn(&mut Scene)| {
        let mut x = Scene { fee: OTHER_PAYER, ..s.clone() };
        change(&mut x);
        out.push((what, x));
    };
    let n = s.accounts.len();
    for i in 0..n {
        let k = s.accounts[i].pubkey;
        let same = move |m: &&mut AccountMeta| m.pubkey == k;
        if s.accounts[i].is_signer {
            add(format!("{i} does not sign"), &|x| x.accounts.iter_mut().filter(same).for_each(|m| m.is_signer = false));
        }
        if s.accounts[i].is_writable {
            add(format!("{i} is read-only"), &|x| x.accounts.iter_mut().filter(same).for_each(|m| m.is_writable = false));
        }
        for j in (0..n).filter(|j| *j != i && s.accounts[*j].pubkey != k) {
            add(format!("{i} is {j}"), &|x| x.accounts[i] = x.accounts[j].clone());
        }
        let nowhere = Address::new_unique();
        for (what, to) in [("nothing", nowhere), ("the program", pid), ("the System program", Address::default()), ("the Token program", TOKEN.parse().unwrap())] {
            add(format!("{i} is {what}"), &|x| (x.accounts[i].pubkey, x.accounts[i].is_signer) = (to, false));
        }
        let at = s.there.iter().position(|(there, _)| *there == k);
        if s.accounts[..i].iter().any(|m| m.pubkey == k) {
            continue; // its state is changed with the first
        }
        if let Some(at) = at {
            add(format!("{i} is at another address"), &|x| {
                x.there[at].0 = nowhere;
                x.accounts.iter_mut().filter(same).for_each(|m| m.pubkey = nowhere);
            });
            let (size, lamports) = (s.there[at].1.data.len(), s.there[at].1.lamports);
            for (what, owner) in [("System", Address::default()), ("Token", TOKEN.parse().unwrap()), ("another", THEIRS.parse().unwrap()), ("this", pid)] {
                add(format!("{i} is of {what} program"), &|x| x.there[at].1.owner = owner);
            }
            for lamports in [rent(size) - 1, rent(size), lamports + 1] {
                add(format!("{i} has {lamports} lamports"), &|x| x.there[at].1.lamports = lamports);
            }
            for to in [0, 7, 8, size.saturating_sub(1), size + 1, size + 300] {
                add(format!("{i} has {to} bytes of {size}"), &|x| x.there[at].1.data.resize(to, 0));
            }
            for b in some_of(size) {
                for (what, f) in FLIPS {
                    add(format!("byte {b} of {i} {what}"), &|x| x.there[at].1.data[b] = f(x.there[at].1.data[b]));
                }
            }
        } else if k != payer().pubkey() && !s.programs.contains(&k) && s.accounts[i].is_writable {
            for (what, owner, size, lamports) in [("some lamports", Address::default(), 0, 1), ("the rent of 100 bytes", Address::default(), 0, rent(100)), ("a lot", Address::default(), 0, 900_000_000), ("an owner", pid, 0, rent(0)), ("data", pid, 100, rent(100))] {
                add(format!("{i} has {what}"), &|x| x.there.push((k, Account { lamports, data: vec![0; size], owner, executable: false, rent_epoch: u64::MAX })));
            }
        }
        add(format!("without {i}"), &|x| drop(x.accounts.remove(i)));
    }
    add("an account more".into(), &|x| x.accounts.push(AccountMeta::new(Address::from([9; 32]), false)));
    add("a byte more".into(), &|x| x.data.push(0));
    for b in some_of(s.data.len()) {
        add(format!("{b} bytes of data"), &|x| x.data.truncate(b));
        for (what, f) in FLIPS {
            add(format!("byte {b} of the data {what}"), &|x| x.data[b] = f(x.data[b]));
        }
    }
    out
}

const FLIPS: [(&str, fn(u8) -> u8); 3] = [("+ 1", |b| b.wrapping_add(1)), ("^ 0x80", |b| b ^ 0x80), ("= 0", |_| 0)];

/// The first 64 of so many bytes, 32 of the others, and the last.
fn some_of(size: usize) -> Vec<usize> {
    let step = (size.saturating_sub(64) / 32).max(1);
    (0..size).filter(|b| *b < 64 || (b - 64) % step == 0 || b + 1 == size).collect()
}

/// A transaction that Anchor accepts, for each instruction and each set of accounts, and all its variants.
#[test]
fn variants_of_the_cases_have_the_same_results() {
    let most: usize = std::env::var("S2L_VARIANTS").map_or(1, |x| x.parse().unwrap());
    let (mut seen, mut pairs) = (BTreeMap::new(), BTreeMap::<&str, Vec<Case>>::new());
    for c in all_cases().into_iter().filter(|c| c.anchor == "accepted" && c.expect == Equal) {
        let s = scene(&c);
        let absent = s.accounts.iter().map(|m| m.pubkey.to_string() == PID).collect::<Vec<_>>();
        let n = seen.entry((c.krate, c.ix, absent, s.there.iter().map(|(_, a)| (a.owner, a.data.len())).collect::<Vec<_>>())).or_insert(0);
        *n += 1;
        if *n <= most {
            pairs.entry(c.krate).or_default().push(c);
        }
    }
    let (mut count, mut heap, mut wrong, mut results) = (0, 0, vec![], BTreeMap::<String, u32>::new());
    for (krate, cases) in &pairs {
        let pair = Pair::of(krate);
        let (elf, vm) = pair.b.as_ref().unwrap();
        for c in cases {
            for (what, s) in variants(&scene(c)) {
                let (a, b) = (run(&pair.a.1, &pair.a.0, &s), run(vm, elf, &s));
                count += 1;
                *results.entry(a.0.clone()).or_default() += 1;
                if a.0 == HEAP && matches!(&b.0[..], "Custom(102)" | "Custom(3003)") {
                    heap += 1;
                    continue;
                }
                if a != b {
                    wrong.push(format!("{krate:<26} {:<16} {:<32} {what}: A {} B {}{}", c.ix, c.what, a.0, b.0, if a.0 == b.0 { format!(" {} {}", a.1, b.1) } else { String::new() }));
                }
            }
        }
    }
    println!("{count} variants of {} cases, {heap} out of Rust's heap: {results:?}", pairs.values().map(Vec::len).sum::<usize>());
    assert!(wrong.is_empty(), "{} variants differ:\n{}", wrong.len(), wrong.join("\n"));
}
