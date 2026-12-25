//! What the generator does with each construct of `gen/cases`: the same transaction on the ELF
//! Anchor builds (A, `gen/cases/elf`) and on the generated skeleton (B). Build side B first:
//!   scripts/gen-cases.sh
//! A construct is translated (`Equal`), or refused: by an `Unsupported` or as a hole (`Refused`).
//! `Gap` is a construct the generator still gets wrong without saying so. Any change of a case,
//! for better or worse, fails the test until its expectation here is updated.
use {
    litesvm::LiteSVM,
    serde_json::Value,
    sha2::{Digest, Sha256},
    solana_account::Account,
    solana_address::Address,
    solana_instruction::{AccountMeta, Instruction},
    solana_keypair::Keypair,
    solana_signer::Signer,
    solana_transaction::Transaction,
    std::{path::PathBuf, str::FromStr},
};

const PID: &str = "GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap";
const TOKEN: &str = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";

#[derive(Clone, Copy, PartialEq, Debug)]
#[allow(dead_code)]
enum Expect {
    Equal,
    Gap,
    /// the reason the generator gives contains this text
    Refused(&'static str),
}
use Expect::*;

/// The instruction's accounts: one, but for `Twice`.
enum Acc {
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

fn run(elf: &[u8], c: &Case) -> String {
    let pid = Address::from_str(PID).unwrap();
    let mut svm = LiteSVM::new();
    svm.add_program(pid, elf).unwrap();
    let payer = Keypair::new();
    svm.airdrop(&payer.pubkey(), 1_000_000_000).unwrap();
    let k = Address::new_unique();
    let mut state = |k: Address, data: &[u8]| {
        svm.set_account(k, Account { lamports: 10_000_000, data: data.to_vec(), owner: pid, executable: false, rent_epoch: u64::MAX }).unwrap();
        k
    };
    let accounts = match &c.acc {
        Acc::State(d) => vec![AccountMeta::new(state(k, d), false)],
        Acc::ReadOnly(d) => vec![AccountMeta::new_readonly(state(k, d), false)],
        Acc::Pda(seed, d) => vec![AccountMeta::new(state(Address::find_program_address(&[seed], &pid).0, d), false)],
        Acc::Unsigned => vec![AccountMeta::new_readonly(k, false)],
        Acc::Payer => vec![AccountMeta::new(payer.pubkey(), true)],
        Acc::Key(s) => vec![AccountMeta::new_readonly(Address::from_str(s).unwrap(), false)],
        Acc::Twice(d) => {
            let s = AccountMeta::new(state(k, d), false);
            vec![s.clone(), s, AccountMeta::new(payer.pubkey(), true), AccountMeta::new_readonly(Address::default(), false)]
        }
    };
    let ix = Instruction { program_id: pid, accounts, data: c.data.clone() };
    let tx = Transaction::new_signed_with_payer(&[ix], Some(&payer.pubkey()), &[&payer], svm.latest_blockhash());
    match svm.send_transaction(tx) {
        Ok(_) => "accepted".into(),
        Err(f) => {
            let e = format!("{:?}", f.err);
            let e = e.strip_prefix("InstructionError(0, ").and_then(|x| x.strip_suffix(')')).unwrap_or(&e).to_string();
            // the skeleton's sentinel: validation passed, the handler was reached
            if e == "Custom(999999)" { "accepted".into() } else { e }
        }
    }
}

fn camel(s: &str) -> String {
    s.split('_').map(|p| p[..1].to_uppercase() + &p[1..]).collect()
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
    let c = |krate, ix, what, data, acc, anchor, expect| Case { krate, ix, what, data, acc, anchor, expect };
    const PANIC: &str = "ProgramFailedToComplete";
    vec![
        c("checked_arith", "sub", "500 - 1 >= 100", ix("sub", &one), arith(500, 1, 1), "accepted", Refused("`-` on u64 can overflow")),
        c("checked_arith", "sub", "50 - 1 >= 100", ix("sub", &one), arith(50, 1, 1), "Custom(2003)", Refused("`-` on u64 can overflow")),
        c("checked_arith", "sub", "0 - 1 >= 100", ix("sub", &one), arith(0, 1, 1), PANIC, Refused("`-` on u64 can overflow")),
        c("checked_arith", "add", "u64::MAX + 1 <= 1000", ix("add", &one), arith(u64::MAX, 1, 1), PANIC, Refused("`+` on u64 can overflow")),
        c("checked_arith", "div", "7 / 0 == 0", ix("div", &[]), arith(7, 0, 1), PANIC, Refused("the divisor can be zero")),
        c("checked_arith", "small", "255u8 + 1 > 0", ix("small", &[]), arith(7, 1, 255), PANIC, Refused("`+` on u8 can overflow")),
        c("wide_ints", "field", "6 > 5", ix("field", &[]), Acc::State(big(6)), "accepted", Refused("a value of type u128")),
        c("wide_ints", "field", "2^64 > 5", ix("field", &[]), Acc::State(big(1 << 64)), "accepted", Refused("a value of type u128")),
        c("wide_ints", "arg", "2^64 == 0", ix("arg", &two64), Acc::State(big(6)), "Custom(2003)", Refused("a value of type u128")),
        c("signed_ints", "positive", "1 > 0", ix("positive", &[]), Acc::State(n(1)), "accepted", Refused("`>` on i64")),
        c("signed_ints", "positive", "-1 > 0", ix("positive", &[]), Acc::State(n(-1i64 as u64)), "Custom(2003)", Refused("`>` on i64")),
        c("radix_literals", "hex", "255 == 0xff", ix("hex", &[]), Acc::State(n(255)), "accepted", Equal),
        c("radix_literals", "hex", "254 == 0xff", ix("hex", &[]), Acc::State(n(254)), "Custom(2003)", Equal),
        c("radix_literals", "bin", "3 == 0b11", ix("bin", &[]), Acc::State(n(3)), "accepted", Equal),
        c("seed_u128", "go", "seed 7u128", ix("go", &[]), Acc::Pda(7u128.to_le_bytes().to_vec(), big(7)), "accepted", Refused("a value of type u128")),
        c("seed_u128", "go", "seed 2^64", ix("go", &[]), Acc::Pda(two64.to_vec(), big(1 << 64)), "accepted", Refused("a value of type u128")),
        c("seed_width", "constant", "seed of a u16 constant", ix("constant", &[]), Acc::Pda(7u16.to_le_bytes().to_vec(), w(1)), "accepted", Refused("to_le_bytes of anything but an argument or a field")),
        c("seed_width", "sum", "seed of a u16 sum", ix("sum", &[]), Acc::Pda(2u16.to_le_bytes().to_vec(), w(1)), "accepted", Refused("to_le_bytes of anything but an argument or a field")),
        c("seed_width", "literal", "seed 1u8", ix("literal", &[]), Acc::Pda(vec![1], w(1)), "accepted", Refused("to_le_bytes of anything but an argument or a field")),
        c("instruction_args", "go", "(a, b) = (1, 2), read as (b)", ix("go", &[one, 2u64.to_le_bytes()].concat()), Acc::State(n(5)), "accepted", Equal),
        c("instruction_args", "go", "(a, b) = (2, 1), read as (b)", ix("go", &[2u64.to_le_bytes(), one].concat()), Acc::State(n(5)), "Custom(2003)", Equal),
        c("primitive_consts", "go", "7 < u64::MAX, MAX = 5", ix("go", &[]), Acc::State(n(7)), "accepted", Equal),
        c("primitive_consts", "go", "u64::MAX < u64::MAX", ix("go", &[]), Acc::State(n(u64::MAX)), "Custom(2003)", Equal),
        c("module_consts", "go", "500 > a::FEE", ix("go", &[]), Acc::State(n(500)), "accepted", Equal),
        c("module_consts", "go", "50 > a::FEE (100), b::FEE = 1", ix("go", &[]), Acc::State(n(50)), "Custom(2003)", Equal),
        c("error_enums", "go", "ErrA::Small, not ErrB::Small", ix("go", &[]), Acc::State(n(0)), "Custom(6000)", Equal),
        c("error_offset", "go", "offset 500", ix("go", &[]), Acc::State(n(0)), "Custom(501)", Equal),
        c("float_order", "go", "-1.0 > 1.0", ix("go", &[]), Acc::State(s(&[&(-1f64).to_le_bytes(), &1f64.to_le_bytes()])), "Custom(2003)", Refused("a value of type f64")),
        c("tuple_field", "go", "((1, 2), 3): n == 3", ix("go", &[]), Acc::State(s(&[&one, &2u64.to_le_bytes(), &3u64.to_le_bytes()])), "accepted", Refused("type (u64 , u64)")),
        c("mut_error", "go", "writable", ix("go", &[]), Acc::State(n(5)), "accepted", Equal),
        c("mut_error", "go", "read-only", ix("go", &[]), Acc::ReadOnly(n(5)), "Custom(6000)", Equal),
        c("signer_error", "go", "a signer", ix("go", &[]), Acc::Payer, "accepted", Equal),
        c("signer_error", "go", "not a signer", ix("go", &[]), Acc::Unsigned, "Custom(6000)", Equal),
        c("instruction_discriminator", "go", "discriminator [7]", vec![7], Acc::State(n(5)), "accepted", Refused("#[instruction(discriminator = ..)]")),
        c("account_discriminator", "go", "discriminator [1]", ix("go", &[]), Acc::State([vec![1], one.to_vec()].concat()), "accepted", Refused("#[account (discriminator = [1])]")),
        c("event_cpi", "go", "event accounts missing", ix("go", &[]), Acc::Payer, "Custom(3005)", Refused("attribute #[event_cpi]")),
        c("cfg_const", "go", "500 > FEE", ix("go", &[]), Acc::State(n(500)), "accepted", Refused(r#"declared under #[cfg (feature = "devnet")]"#)),
        c("cfg_const", "go", "50 > FEE (100), 1 under devnet", ix("go", &[]), Acc::State(n(50)), "Custom(2003)", Refused(r#"declared under #[cfg (feature = "devnet")]"#)),
        c("cfg_instruction", "hidden", "instruction compiled out", ix("hidden", &[]), Acc::State(n(5)), "Custom(101)", Refused("instruction `hidden` is declared under #[cfg")),
        c("fallback", "go", "unknown instruction", vec![9; 8], Acc::State(n(5)), "Custom(6000)", Refused("a `fallback` function")),
        c("custom_interface", "go", "the Token program", ix("go", &[]), Acc::Key(TOKEN), "Custom(3008)", Refused("Interface<OracleInterface>")),
        c("imported_names", "go", "3 < 10240, and a::MAX_… = 1", ix("go", &[]), Acc::State(s(&[&3u32.to_le_bytes(), b"abc"])), "accepted", Refused("also imported from another crate")),
        c("legacy_idl", "go", "an IDL instruction", [&0x0a69e9a778bcf440u64.to_le_bytes()[..], &[0]].concat(), Acc::Payer, "Custom(102)", Refused("#[program (legacy_idl)]")),
        c("helper_args", "go", "KEY1 == KEY2 in a helper", ix("go", &[]), Acc::State(n(1)), "Custom(2003)", Equal),
    ]
}

#[test]
fn every_construct_is_translated_or_refused_as_expected() {
    let root = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/.."));
    let work = std::env::var("S2L_WORK").map(PathBuf::from).unwrap_or_else(|_| {
        let cache = std::env::var("XDG_CACHE_HOME").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(std::env::var("HOME").unwrap()).join(".cache"));
        cache.join("sol2lean")
    });
    let lean = work.join("gen-cases");
    let (mut wrong, mut gaps, cases) = (vec![], 0, cases());
    for c in &cases {
        let a = run(&std::fs::read(root.join(format!("gen/cases/elf/{}.so", c.krate))).expect("Anchor's ELF"), c);
        let refusal = std::fs::read_to_string(lean.join(format!("{}.refused", c.krate))).ok().or_else(|| {
            let r: Value = serde_json::from_slice(&std::fs::read(lean.join(format!("{}.json", c.krate))).expect("run scripts/gen-cases.sh first")).unwrap();
            let hole = r["holes"].as_array().unwrap().iter().find(|h| h["instruction"] == camel(c.ix).as_str())?;
            Some(format!("hole: {}", hole["why"].as_str().unwrap()))
        });
        let (got, b) = match &refusal {
            Some(why) => (matches!(c.expect, Refused(x) if why.contains(x)), format!("refused: {}", why.trim())),
            None => {
                let b = run(&std::fs::read(lean.join(format!("{}.so", c.krate))).unwrap(), c);
                (c.expect == if a == b { Equal } else { Gap }, b)
            }
        };
        gaps += (c.expect == Gap) as u32;
        let line = format!("{:<26} {:<32} A {a:<24} B {b}", c.krate, c.what);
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
