//! Adversarial variants of a transaction, derived without knowing the program (phases 1 and 2).
//!
//! Each variant is run on both sides from the same state, compared, then undone. There is no
//! chain truth for a variant, only A = B (or, against a generated skeleton, the skeleton rule).
//!
//! | family       | change                                                                 | exercises |
//! |--------------|------------------------------------------------------------------------|-----------|
//! | `swap:i`     | a program-owned account → another one with the same discriminator      | `has_one`, seeds, raw constraints |
//! | `foreign:i`  | a program-owned account → a program-owned account of another type      | discriminator checks |
//! | `absent:i`   | an account → an address that holds nothing                             | owner / initialized / program-id checks |
//! | `other-program:i` | a program account → the program under test                        | `Program<T>` / `Interface<T>` ids |
//! | `swap-ext:i` | another program's data account (SPL mint / token account) → another of the same owner and length | `token::`, `associated_token`, `has_one` to a mint |
//! | `swap-ext-owner:i` | the same, from another owner (Token vs Token-2022)             | `mint::token_program`, interface checks |
//! | `args-ff`, `args-00` | every argument byte → 0xff / 0x00                            | argument decoding, bounds |
//! | `args-tail-ff:k` | the last k ∈ {1, 2, 4, 8} argument bytes → 0xff (the rest unchanged)                | bounds on arguments a PDA does not use (`constraint = fee < 10000`) |
//! | `readonly:i` | a writable account → read-only (everywhere in the transaction)         | `mut` |
//! | `unsigned:i` | a signer (not the fee payer) → not a signer                            | `Signer`, `signer` |
//! | `unsigned-payer:i` | the fee payer stops signing; another (funded) account pays       | signer checks on the payer |
//! | `readonly-payer:i` | the fee payer becomes read-only; another (funded) account pays   | `mut` on the payer |
//! | `dup:i`      | another account of the instruction → this one again                    | duplicate-mutable checks |
//! | `drop-last`  | the instruction's last account removed                                 | not-enough-keys paths |
//! | `short-data` | the instruction data one byte shorter (when longer than 8)             | argument decoding |
//! | `bad-disc`   | the first discriminator byte flipped                                   | dispatch fallback |
//! | `underfund`  | a System `CreateAccount` for the program: one lamport under rent        | rent-exemption checks |
//! | `replay`     | the transaction again, right after itself                              | idempotence |
//! | `split-*`    | the program's instruction alone, after the instructions before it ran  | accounts created in the same transaction |
//! | `swap-any:i` | (split) an account created by the setup → an existing account of the program | `zero`, discriminators |
//! | `cpi-*`      | an instruction the program made to itself through CPI, called directly | instructions reached only through CPI |

use {
    crate::{diff_account, errors::Judge, is_hard_log, AccountDiff},
    litesvm::LiteSVM,
    serde::Serialize,
    solana_account::Account,
    solana_address::Address,
    solana_instruction::Instruction,
    solana_message::{v1, Message, VersionedMessage},
    solana_signature::Signature,
    solana_transaction::versioned::VersionedTransaction,
    std::collections::{BTreeMap, BTreeSet},
};

#[derive(Debug, Clone, Serialize)]
pub struct VariantRun {
    pub label: String,
    pub a: String,
    pub b: String,
    pub ab_match: bool,
    pub account_diffs: Vec<AccountDiff>,
    /// a documented gap explains the difference (`rust-heap`: see `known_gap`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub known_gap: Option<String>,
    /// side A's logs (the explorer reads the original's errors in them)
    #[serde(skip)]
    pub logs_a: Vec<String>,
}

/// The Rust heap gap (gate 0c), reached through arguments: Borsh allocates a decoded `String` /
/// `Vec<u8>` length (up to 1 MiB) on Rust's 32 KiB bump heap, so an oversized length prefix
/// aborts the original (`ProgramFailedToComplete`) where the zero-copy port reports
/// `InstructionDidNotDeserialize`. Both fail and change nothing.
pub fn known_gap(ra: &str, rb: &str) -> Option<String> {
    let at = |r: &str| r.strip_prefix("InstructionError(").and_then(|x| x.split_once(", ")).map(|(i, e)| (i.to_string(), e.to_string()));
    match (at(ra), at(rb)) {
        (Some((ia, ea)), Some((ib, eb))) if ia == ib && ea == "ProgramFailedToComplete)" && eb == "Custom(102))" => Some("rust-heap".into()),
        _ => None,
    }
}

/// The compute budget (`cu-budget`): the original ran out of compute units (`exceeded CUs meter`,
/// `ComputationalBudgetExceeded`) at an instruction where the port, cheaper, failed with its own
/// error at the same instruction, and no account differs. Both transactions fail and change
/// nothing; compute cost is not part of the equivalence (it is reported apart, `CU B / A`). Seen on
/// spam transactions that call dozens of programs with empty data under a budget of a few hundred
/// units: the replay stubs the others, so the target's instruction runs with what is left. The
/// other way round (the port out of budget where the original was not) stays a divergence.
pub fn cu_gap(ra: &str, rb: &str, la: &[String]) -> Option<String> {
    let at = |r: &str| r.strip_prefix("InstructionError(").and_then(|x| x.split_once(", ")).map(|(i, e)| (i.to_string(), e.to_string()));
    match (at(ra), at(rb)) {
        (Some((ia, ea)), Some((ib, _)))
            if ia == ib
                && (ea == "ComputationalBudgetExceeded)"
                    || (ea == "ProgramFailedToComplete)" && la.iter().any(|l| l.contains("exceeded CUs meter")))) =>
        {
            Some("cu-budget".into())
        }
        _ => None,
    }
}

/// Accounts seen: the program's, by 8-byte discriminator, and other programs' data accounts
/// (SPL mints, token accounts, …) by (owner, length); most recent last.
#[derive(Default)]
pub struct Registry(pub BTreeMap<[u8; 8], Vec<Address>>, pub BTreeMap<(Address, usize), Vec<Address>>);

impl Registry {
    pub fn note(&mut self, svm: &LiteSVM, program: &Address, keys: &[Address]) {
        for k in keys {
            let Some(acc) = svm.get_account(k) else { continue };
            if acc.owner == *program && acc.data.len() >= 8 {
                let v = self.0.entry(acc.data[..8].try_into().unwrap()).or_default();
                v.retain(|x| x != k);
                v.push(*k);
            } else if !acc.executable && !acc.data.is_empty() && acc.owner != Address::default() && !acc.owner.to_string().starts_with("Sysvar") {
                let v = self.1.entry((acc.owner, acc.data.len())).or_default();
                v.retain(|x| x != k);
                v.push(*k);
            }
        }
    }
}

fn replace_key(ixs: &[Instruction], from: Address, to: Address) -> Vec<Instruction> {
    ixs.iter()
        .map(|ix| {
            let mut ix = ix.clone();
            for m in ix.accounts.iter_mut().filter(|m| m.pubkey == from) {
                m.pubkey = to;
            }
            ix
        })
        .collect()
}

/// A variant: an optional setup transaction (run first, on both sides) and the transaction compared.
pub struct Variant {
    pub label: String,
    pub setup: Vec<Instruction>,
    pub ixs: Vec<Instruction>,
    /// another fee payer (funded for the variant), so that the usual payer can stop signing
    pub payer: Option<Address>,
}

#[allow(dead_code)]
fn v(label: String, ixs: Vec<Instruction>) -> Variant {
    Variant { label, setup: vec![], ixs, payer: None }
}

/// The fee payer of `unsigned-payer` variants (funded on both sides for the variant only).
pub const ALT_PAYER: [u8; 32] = [0xa1; 32];

fn set_flag(ixs: &[Instruction], key: Address, writable: Option<bool>, signer: Option<bool>) -> Vec<Instruction> {
    ixs.iter()
        .map(|x| {
            let mut x = x.clone();
            for mm in x.accounts.iter_mut().filter(|mm| mm.pubkey == key) {
                if let Some(w) = writable {
                    mm.is_writable = w;
                }
                if let Some(s) = signer {
                    mm.is_signer = s;
                }
            }
            x
        })
        .collect()
}

/// The account and data families for instruction `j` of `ixs`.
#[allow(clippy::too_many_arguments)]
fn account_variants(a: &LiteSVM, ixs: &[Instruction], j: usize, payer: Address, program: Address, reg: &Registry, all: bool,
                    exclude: &BTreeSet<Address>) -> Vec<(String, Vec<Instruction>)> {
    // `unsigned-payer:i` is returned with the marker label prefix "!" (another fee payer)
    let mut out = vec![];
    let ix = &ixs[j];
    let in_tx: BTreeSet<Address> = ixs.iter().flat_map(|ix| ix.accounts.iter().map(|m| m.pubkey)).chain(exclude.iter().copied()).collect();
    let mut done = BTreeSet::new();
    for (i, m) in ix.accounts.iter().enumerate() {
        if !done.insert(m.pubkey) {
            continue;
        }
        let acc = a.get_account(&m.pubkey);
        let owned = acc.as_ref().filter(|x| x.owner == program && x.data.len() >= 8);
        if let Some(acc) = owned {
            let disc: [u8; 8] = acc.data[..8].try_into().unwrap();
            if let Some(&other) = reg.0.get(&disc).and_then(|v| v.iter().rev().find(|x| !in_tx.contains(x))) {
                out.push((format!("swap:{i}"), replace_key(ixs, m.pubkey, other)));
            }
            if all {
                if let Some(&other) = reg.0.iter().filter(|(d, _)| **d != disc).flat_map(|(_, v)| v.last()).find(|x| !in_tx.contains(x)) {
                    out.push((format!("foreign:{i}"), replace_key(ixs, m.pubkey, other)));
                }
            }
        } else if all && acc.is_none() {
            // created by an earlier instruction (split variants): try each kind of existing account
            for other in reg.0.values().filter_map(|v| v.iter().rev().find(|x| !in_tx.contains(x))).take(4) {
                out.push((format!("swap-any:{i}"), replace_key(ixs, m.pubkey, *other)));
            }
        }
        if all && m.pubkey == payer && m.is_signer {
            out.push((format!("!unsigned-payer:{i}"), set_flag(ixs, m.pubkey, None, Some(false))));
        }
        if all && m.pubkey == payer && m.is_writable {
            out.push((format!("!readonly-payer:{i}"), set_flag(ixs, m.pubkey, Some(false), None)));
        }
        if let Some(x) = acc.as_ref().filter(|x| all && x.owner != program && !x.executable && !x.data.is_empty()) {
            // another account of another program's (an SPL mint or token account, …): same owner
            // and length, then same length and another owner (Token vs Token-2022)
            if let Some(&o) = reg.1.get(&(x.owner, x.data.len())).and_then(|v| v.iter().rev().find(|y| !in_tx.contains(y))) {
                out.push((format!("swap-ext:{i}"), replace_key(ixs, m.pubkey, o)));
            }
            if let Some(&o) = reg.1.iter().filter(|((ow, len), _)| *ow != x.owner && *len == x.data.len()).flat_map(|(_, v)| v.last()).find(|y| !in_tx.contains(y)) {
                out.push((format!("swap-ext-owner:{i}"), replace_key(ixs, m.pubkey, o)));
            }
        }
        if all && m.pubkey != program && acc.as_ref().is_some_and(|x| x.executable) {
            // a program account → another program (the one under test)
            out.push((format!("other-program:{i}"), replace_key(ixs, m.pubkey, program)));
        }
        if !all || m.pubkey == payer || m.pubkey == program || acc.as_ref().is_some_and(|x| x.executable) {
            continue;
        }
        // an address nothing lives at (deterministic)
        let mut nb = m.pubkey.to_bytes();
        nb[0] ^= 0xa5;
        nb[31] ^= 0x3c;
        out.push((format!("absent:{i}"), replace_key(ixs, m.pubkey, Address::from(nb))));
        if m.is_writable {
            out.push((format!("readonly:{i}"), set_flag(ixs, m.pubkey, Some(false), None)));
            // another account of the instruction becomes this one
            if let Some(other) = ix.accounts.iter().find(|o| o.pubkey != m.pubkey && o.pubkey != payer && o.is_writable) {
                let mut v = ixs.to_vec();
                for mm in v[j].accounts.iter_mut().filter(|mm| mm.pubkey == other.pubkey) {
                    mm.pubkey = m.pubkey;
                    mm.is_writable = true;
                }
                out.push((format!("dup:{i}"), v));
            }
        }
        if m.is_signer {
            out.push((format!("unsigned:{i}"), set_flag(ixs, m.pubkey, None, Some(false))));
        }
    }
    if all {
        if !ix.accounts.is_empty() {
            let mut v = ixs.to_vec();
            v[j].accounts.pop();
            out.push(("drop-last".into(), v));
        }
        if ix.data.len() > 8 {
            let mut v = ixs.to_vec();
            v[j].data.pop();
            out.push(("short-data".into(), v));
        }
        if !ix.data.is_empty() {
            let mut v = ixs.to_vec();
            v[j].data[0] ^= 0xff;
            out.push(("bad-disc".into(), v));
        }
        // arguments at their extremes (every byte after the discriminator)
        if ix.data.len() > 8 {
            for (lbl, b) in [("args-ff", 0xffu8), ("args-00", 0u8)] {
                let mut v = ixs.to_vec();
                for x in v[j].data[8..].iter_mut() {
                    *x = b;
                }
                if v[j].data != ix.data {
                    out.push((lbl.into(), v));
                }
            }
            // the last argument(s) alone: arguments a PDA does not depend on (e.g. a fee after an id)
            for k in [1usize, 2, 4, 8] {
                if k >= ix.data.len() - 8 {
                    break;
                }
                let mut v = ixs.to_vec();
                let n = v[j].data.len();
                for x in v[j].data[n - k..].iter_mut() {
                    *x = 0xff;
                }
                if v[j].data != ix.data {
                    out.push((format!("args-tail-ff:{k}"), v));
                }
            }
        }
    }
    out
}

fn mk(label: String, setup: Vec<Instruction>, ixs: Vec<Instruction>) -> Variant {
    match label.strip_prefix('!') {
        Some(l) => Variant { label: l.to_string(), setup, ixs, payer: Some(Address::from(ALT_PAYER)) },
        None => Variant { label, setup, ixs, payer: None },
    }
}

/// Variants run from the pre-state of a transaction (everything but `replay` and `cpi-*`).
/// With `all`, an instruction of the program that follows other instructions (typically the
/// System `CreateAccount` of the account it initializes) is also varied alone, after those
/// instructions ran as a setup transaction (`split-*`): its account flags are then its own.
pub fn generate(a: &LiteSVM, ixs: &[Instruction], payer: Address, program: Address, reg: &Registry, rent: &solana_rent::Rent,
                all: bool) -> Vec<Variant> {
    let mut out = vec![];
    let none = BTreeSet::new();
    for j in (0..ixs.len()).filter(|&j| ixs[j].program_id == program) {
        out.extend(account_variants(a, ixs, j, payer, program, reg, all, &none).into_iter().map(|(l, x)| mk(l, vec![], x)));
        if all && j > 0 {
            let setup = ixs[..j].to_vec();
            let before: BTreeSet<Address> = setup.iter().flat_map(|ix| ix.accounts.iter().map(|m| m.pubkey)).collect();
            for (l, x) in account_variants(a, &ixs[j..=j], 0, payer, program, reg, all, &before) {
                let mut var = mk(l, setup.clone(), x);
                var.label = format!("split-{}", var.label);
                out.push(var);
            }
        }
    }
    for (j, ix) in ixs.iter().enumerate() {
        let d = &ix.data;
        if ix.program_id == Address::default() && d.len() >= 52 && d[..4] == [0, 0, 0, 0] && d[20..52] == *program.as_ref() {
            let space = u64::from_le_bytes(d[12..20].try_into().unwrap()) as usize;
            let min = rent.minimum_balance(space);
            if u64::from_le_bytes(d[4..12].try_into().unwrap()) >= min && min > 1 {
                let mut x = ixs.to_vec();
                x[j].data[4..12].copy_from_slice(&(min - 1).to_le_bytes());
                out.push(v("underfund".into(), x));
            }
        }
    }
    out
}

/// Variants of the program's own instructions that the transaction made through CPI (e.g. a
/// multisig executing `change_threshold` on itself), each called directly as a top-level
/// instruction (`cpi-direct`), then with the account and data families (`cpi-*`). They reach the
/// validation paths of instructions no client calls directly. Off-curve accounts (PDAs) are
/// signers, as the CPI signed for them; `cpi-unsigned` then removes that signature.
pub fn promoted(a: &LiteSVM, inner: &[Instruction], payer: Address, program: Address, reg: &Registry) -> Vec<Variant> {
    let mut out = vec![];
    let mut seen = BTreeSet::new();
    for ix in inner.iter().filter(|ix| ix.program_id == program) {
        if !seen.insert((ix.data.clone(), ix.accounts.iter().map(|m| m.pubkey).collect::<Vec<_>>())) {
            continue;
        }
        // The chain's inner instructions carry no signer flags. A PDA in a CPI the program made
        // to itself is there to sign (`invoke_signed`, the only way an off-curve account signs):
        // keep it a signer, or every variant stops at the signer check before the handler.
        let mut ix = ix.clone();
        for m in ix.accounts.iter_mut() {
            m.is_signer |= !m.pubkey.is_on_curve();
        }
        let base = vec![ix];
        out.push(v("cpi-direct".into(), base.clone()));
        out.extend(account_variants(a, &base, 0, payer, program, reg, true, &BTreeSet::new()).into_iter().map(|(l, x)| {
            let mut var = mk(l, vec![], x);
            var.label = format!("cpi-{}", var.label);
            var
        }));
    }
    out
}

/// Instructions from compiled ones (`program_id_index`, account indices into `keys`), with the
/// transaction's signer / writable flags.
pub fn decompile(keys: &[Address], is_signer: &dyn Fn(usize) -> bool, is_writable: &dyn Fn(usize) -> bool,
                 compiled: &[(usize, Vec<usize>, Vec<u8>)]) -> Vec<Instruction> {
    compiled
        .iter()
        .filter(|(p, accs, _)| *p < keys.len() && accs.iter().all(|&i| i < keys.len()))
        .map(|(p, accs, data)| Instruction {
            program_id: keys[*p],
            accounts: accs.iter().map(|&i| solana_instruction::account_meta::AccountMeta { pubkey: keys[i], is_signer: is_signer(i), is_writable: is_writable(i) }).collect(),
            data: data.clone(),
        })
        .collect()
}

/// Run a variant on both sides from the current state (its setup first), compare, then restore
/// every account it referenced. `None` when the two sides already differ on those accounts.
#[allow(clippy::too_many_arguments)]
pub fn run(a: &mut LiteSVM, b: &mut LiteSVM, var: &Variant, payer: Address, seed_sig: [u8; 64],
           skip: &dyn Fn(&Address) -> bool, judge: Judge, budget: Option<v1::TransactionConfig>) -> Option<VariantRun> {
    run_with(a, b, var, payer, seed_sig, skip, judge, &|_| false, budget)
}

/// The message that runs `ixs`: legacy, or version 1 (SIMD-0385) for a transaction of that version,
/// whose `budget` is in the message and not in ComputeBudget instructions.
pub fn message(ixs: &[Instruction], payer: &Address, svm: &LiteSVM, budget: Option<v1::TransactionConfig>) -> VersionedMessage {
    match budget {
        None => VersionedMessage::Legacy(Message::new_with_blockhash(ixs, Some(payer), &svm.latest_blockhash())),
        Some(c) => VersionedMessage::V1(v1::Message::try_compile_with_config(payer, ixs, svm.latest_blockhash(), c).unwrap()),
    }
}

/// `run`, where the accounts `may_differ` names may already differ between the sides (the
/// explorer: the program's ProgramData, whose bytes are each side's ELF).
#[allow(clippy::too_many_arguments)]
pub fn run_with(a: &mut LiteSVM, b: &mut LiteSVM, var: &Variant, payer: Address, seed_sig: [u8; 64],
                skip: &dyn Fn(&Address) -> bool, judge: Judge, may_differ: &dyn Fn(&Address) -> bool,
                budget: Option<v1::TransactionConfig>) -> Option<VariantRun> {
    let label = var.label.clone();
    let payer = var.payer.unwrap_or(payer);
    let msg = message(&var.ixs, &payer, a, budget);
    let mut keys: Vec<Address> = msg.static_account_keys().to_vec();
    let setup_msg = (!var.setup.is_empty()).then(|| message(&var.setup, &payer, a, budget));
    if let Some(m) = &setup_msg {
        keys.extend(m.static_account_keys().iter().filter(|k| !keys.contains(k)).copied().collect::<Vec<_>>());
    }
    let snap: Vec<(Address, Option<Account>, Option<Account>)> = keys.iter().map(|k| (*k, a.get_account(k), b.get_account(k))).collect();
    if let Some((k, x, y)) = snap.iter().find(|(k, x, y)| !may_differ(k) && x != y) {
        if std::env::var("S2L_DEBUG_SKIP").is_ok() {
            let f = |o: &Option<Account>| o.as_ref().map(|a| format!("lam={} len={} owner={} re={}", a.lamports, a.data.len(), a.owner, a.rent_epoch));
            eprintln!("variant {label} skipped: {k} A {:?} B {:?} same-data={}", f(x), f(y), x.as_ref().map(|a| &a.data) == y.as_ref().map(|a| &a.data));
        }
        return None;
    }
    let sign = |m: VersionedMessage, salt: u8| {
        let sigs = (0..m.header().num_required_signatures as usize)
            .map(|j| {
                let mut s = seed_sig;
                s[62] ^= 0x5a ^ salt;
                s[63] ^= j as u8;
                s[61] ^= label.len() as u8;
                s[60] ^= label.bytes().fold(0u8, |h, c| h.wrapping_mul(31).wrapping_add(c));
                Signature::from(s)
            })
            .collect();
        VersionedTransaction { signatures: sigs, message: m }
    };
    if let Some(p) = var.payer {
        let fund = Account { lamports: 10_000_000_000, data: vec![], owner: Address::default(), executable: false, rent_epoch: 0 };
        a.set_account(p, fund.clone()).unwrap();
        b.set_account(p, fund).unwrap();
    }
    let mut setup_ok = true;
    if let Some(m) = setup_msg {
        let t = sign(m, 0x11);
        let (sa, la0) = exec(a, t.clone());
        let (sb, lb0) = exec(b, t);
        setup_ok = match judge.skeleton.and_then(|sk| sk.verdict(&sa, &sb, &la0, &lb0)) {
            // against a skeleton the setup stops at B's sentinel: B then takes A's state
            Some(ok) => {
                for (k, _, _) in &snap {
                    let x = a.get_account(k);
                    if x.as_ref().is_some_and(|x| x.executable) || x == b.get_account(k) {
                        continue;
                    }
                    let acc = x.unwrap_or(Account { lamports: 0, data: vec![], owner: Address::default(), executable: false, rent_epoch: 0 });
                    b.set_account(*k, acc).unwrap();
                }
                ok
            }
            None => sa == sb,
        };
    }
    // built again after the setup: the setup expired the blockhash it used
    let msg = if var.setup.is_empty() { msg } else { message(&var.ixs, &payer, a, budget) };
    let tx = sign(msg, 0);
    let (ra, la) = exec(a, tx.clone());
    let (rb, lb) = exec(b, tx);
    let mut diffs = vec![];
    for (k, _, _) in &snap {
        if !skip(k) {
            diff_account(k, a.get_account(k), b.get_account(k), &mut diffs);
        }
    }
    let ev_a: Vec<&String> = la.iter().filter(|l| is_hard_log(l)).collect();
    let ev_b: Vec<&String> = lb.iter().filter(|l| is_hard_log(l)).collect();
    if ev_a != ev_b {
        diffs.push(AccountDiff { key: "<events>".into(), field: "Program data".into(), a: format!("{ev_a:?}"), b: format!("{ev_b:?}") });
    }
    diffs.extend(judge.errors.diff(&ra, &rb, &la, &lb));
    for (k, a0, b0) in snap {
        if a0.as_ref().is_some_and(|x| x.executable) {
            continue;
        }
        for (s, acc) in [(&mut *a, a0), (&mut *b, b0)] {
            if s.get_account(&k) != acc {
                let acc = acc.unwrap_or(Account { lamports: 0, data: vec![], owner: Address::default(), executable: false, rent_epoch: 0 });
                s.set_account(k, acc).unwrap();
            }
        }
    }
    let ab_match = setup_ok
        && match judge.skeleton.and_then(|sk| sk.verdict(&ra, &rb, &la, &lb)) {
            Some(ok) => ok,
            None => ra == rb && diffs.is_empty(),
        };
    let known_gap = if ab_match {
        None
    } else {
        known_gap(&ra, &rb).or_else(|| if diffs.is_empty() { cu_gap(&ra, &rb, &la) } else { None })
    };
    Some(VariantRun { label, ab_match, a: ra, b: rb, account_diffs: diffs, known_gap, logs_a: la })
}

pub fn exec(svm: &mut LiteSVM, tx: VersionedTransaction) -> (String, Vec<String>) {
    let r = match svm.send_transaction(tx) {
        Ok(m) => ("ok".to_string(), m.logs),
        Err(f) => (format!("{:?}", f.err), f.meta.logs),
    };
    svm.expire_blockhash();
    r
}
