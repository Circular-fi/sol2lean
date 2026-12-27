//! sol2lean differential engine.
//!
//! Two LiteSVM instances, identical except for the program under test: side A runs the original
//! ELF, side B the Lean ELF, both at the same program id. Every step sends the same instructions
//! to both and compares what a client can observe:
//!
//! * hard: success / error (the exact `TransactionError`), every account of the transaction and of
//!   the watch list after the step (lamports, owner, executable, data), return data,
//!   the lines of the error a failure logs (`--errors`, `errors.rs`);
//! * soft (reported, not failing): program logs (compute-unit numbers normalised away) and CUs.

pub mod anchor;
pub mod errors;
pub mod explore;
pub mod replay;
pub mod scenarios;
pub mod spl;
pub mod upgrade;
pub mod variants;

use {
    crate::errors::{ErrorLines, Judge},
    std::collections::BTreeMap,
    litesvm::LiteSVM,
    serde::Serialize,
    solana_account::Account,
    solana_address::Address,
    solana_instruction::Instruction,
    solana_keypair::Keypair,
    solana_message::Message,
    solana_signer::Signer,
    solana_transaction::Transaction,
    std::collections::BTreeSet,
};

/// What one side observed for one step.
#[derive(Debug, Clone, Serialize)]
pub struct Observation {
    pub result: String,
    pub cu: u64,
    pub logs: Vec<String>,
    pub return_data: String,
    /// the instructions the transaction made through CPI (flags: the transaction's)
    #[serde(skip)]
    pub inner: Vec<Instruction>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AccountDiff {
    pub key: String,
    pub field: String,
    pub a: String,
    pub b: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct StepReport {
    pub name: String,
    /// `match`, `diverge`, or `known-gap` (a divergence the port documents).
    pub verdict: String,
    pub a: Observation,
    pub b: Observation,
    pub account_diffs: Vec<AccountDiff>,
    pub logs_only_a: Vec<String>,
    pub logs_only_b: Vec<String>,
    pub note: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub variants: Vec<crate::variants::VariantRun>,
    /// the step documents a known gap: its variants' divergences are that gap too
    pub known_gap: bool,
}

#[derive(Debug, Default, Serialize)]
pub struct Report {
    pub scenario: String,
    pub elf_a: String,
    pub elf_b: String,
    pub size_a: usize,
    pub size_b: usize,
    pub steps: Vec<StepReport>,
}

impl Report {
    pub fn hard_divergences(&self) -> usize {
        self.steps.iter().filter(|s| s.verdict == "diverge" || (!s.known_gap && s.variants.iter().any(|v| !v.ab_match && v.known_gap.is_none()))).count()
    }
}

pub struct Pair {
    pub a: LiteSVM,
    pub b: LiteSVM,
    pub program_id: Address,
    pub watch: BTreeSet<Address>,
    pub report: Report,
    /// Compare program logs strictly when both sides succeed (`--strict-logs`).
    pub strict_logs: bool,
    /// Skeleton mode (phase 2, `--skeleton <profile>`): B is a generated skeleton whose handlers
    /// fail with a sentinel; see `replay::Skeleton`.
    pub skeleton: Option<crate::replay::Skeleton>,
    /// `--errors`: what each side logs of the errors, compared as hard
    pub errors: ErrorLines,
    /// adversarial variants of every step (`--variants` 1, `--variants-all` 2; see `variants.rs`)
    pub variants: u8,
    pub registry: crate::variants::Registry,
    /// `--upgrade-at`: B starts on A's ELF, and the loader upgrades it to its own before this step
    pub upgrade: Option<(usize, Vec<u8>)>,
}

fn new_svm() -> LiteSVM {
    LiteSVM::new()
}

impl Pair {
    pub fn new(scenario: &str, program_id: Address, elf_a: (&str, &[u8]), elf_b: (&str, &[u8])) -> Self {
        let mut a = new_svm();
        let mut b = new_svm();
        a.add_program(program_id, elf_a.1).expect("load ELF A");
        b.add_program(program_id, elf_b.1).expect("load ELF B");
        Pair {
            a,
            b,
            program_id,
            watch: BTreeSet::new(),
            strict_logs: false,
            skeleton: None,
            errors: ErrorLines::Ignore,
            variants: 0,
            registry: Default::default(),
            upgrade: None,
            report: Report {
                scenario: scenario.into(),
                elf_a: elf_a.0.into(),
                elf_b: elf_b.0.into(),
                size_a: elf_a.1.len(),
                size_b: elf_b.1.len(),
                steps: vec![],
            },
        }
    }

    /// Apply the same setup to both sides.
    pub fn both(&mut self, f: impl Fn(&mut LiteSVM)) {
        f(&mut self.a);
        f(&mut self.b);
    }

    pub fn set_account(&mut self, key: Address, acc: Account) {
        self.a.set_account(key, acc.clone()).unwrap();
        self.b.set_account(key, acc).unwrap();
        self.watch.insert(key);
    }

    pub fn airdrop(&mut self, key: &Address, lamports: u64) {
        self.a.airdrop(key, lamports).unwrap();
        self.b.airdrop(key, lamports).unwrap();
        self.watch.insert(*key);
    }

    pub fn watch(&mut self, key: Address) {
        self.watch.insert(key);
    }

    /// The account as side A sees it (both sides agree while the run matches).
    pub fn get(&self, key: &Address) -> Option<Account> {
        self.a.get_account(key)
    }

    /// Run `ixs` on both sides; compare. `known_gap` marks a documented divergence.
    pub fn step_ext(
        &mut self,
        name: &str,
        ixs: &[Instruction],
        payer: &Keypair,
        signers: &[&Keypair],
        known_gap: Option<&str>,
    ) -> &StepReport {
        if let Some((_, elf)) = self.upgrade.take_if(|(at, _)| *at == self.report.steps.len()) {
            crate::upgrade::upgrade(&mut self.b, &self.program_id, &elf).expect("the loader refused the upgrade");
            (0..2).for_each(|_| crate::upgrade::next_slot(&mut self.a));
        }
        let mut keys: BTreeSet<Address> = self.watch.clone();
        for ix in ixs {
            keys.insert(ix.program_id);
            for m in &ix.accounts {
                keys.insert(m.pubkey);
            }
        }
        // State before the step: an account that already differed and that neither side touched
        // is a divergence carried over from an earlier step, not one of this step.
        let judge = Judge { skeleton: self.skeleton.as_ref(), errors: self.errors };
        let mut vruns = vec![];
        let mut seed = [7u8; 64];
        seed[..8].copy_from_slice(&(self.report.steps.len() as u64).to_le_bytes());
        if self.variants > 0 {
            let rent = self.a.get_sysvar::<solana_rent::Rent>();
            let program = self.program_id;
            let skip = |k: &Address| *k == program;
            for var in crate::variants::generate(&self.a, ixs, payer.pubkey(), program, &self.registry, &rent, self.variants > 1) {
                vruns.extend(crate::variants::run(&mut self.a, &mut self.b, &var, payer.pubkey(), seed, &skip, judge, None));
            }
        }
        let before: Vec<(Address, Option<Account>, Option<Account>)> =
            keys.iter().map(|k| (*k, self.a.get_account(k), self.b.get_account(k))).collect();
        let oa = run(&mut self.a, ixs, payer, signers);
        let ob = run(&mut self.b, ixs, payer, signers);
        let mut diffs = vec![];
        for (k, a0, b0) in &before {
            if *k == self.program_id {
                continue;
            }
            let (a1, b1) = (self.a.get_account(k), self.b.get_account(k));
            if a0 != b0 && a0 == &a1 && b0 == &b1 {
                continue;
            }
            diff_account(k, a1, b1, &mut diffs);
        }
        let la: Vec<String> = oa.logs.iter().map(|l| norm_log(l)).collect();
        let lb: Vec<String> = ob.logs.iter().map(|l| norm_log(l)).collect();
        let logs_only_a: Vec<String> = la.iter().filter(|l| !lb.contains(l)).cloned().collect();
        let logs_only_b: Vec<String> = lb.iter().filter(|l| !la.contains(l)).cloned().collect();
        // Events (`Program data:`) and return data are what indexers and clients read: hard.
        let events_a: Vec<&String> = oa.logs.iter().filter(|l| is_hard_log(l)).collect();
        let events_b: Vec<&String> = ob.logs.iter().filter(|l| is_hard_log(l)).collect();
        if events_a != events_b {
            diffs.push(AccountDiff {
                key: "<events>".into(),
                field: "Program data / Program return log lines".into(),
                a: format!("{events_a:?}"),
                b: format!("{events_b:?}"),
            });
        }
        diffs.extend(self.errors.diff(&oa.result, &ob.result, &oa.logs, &ob.logs));
        if self.strict_logs && oa.result == "ok" && ob.result == "ok" && la != lb {
            diffs.push(AccountDiff {
                key: "<logs>".into(),
                field: "program logs (--strict-logs)".into(),
                a: format!("{logs_only_a:?}"),
                b: format!("{logs_only_b:?}"),
            });
        }
        let mut hard = oa.result != ob.result || !diffs.is_empty() || oa.return_data != ob.return_data;
        let mut note = known_gap.unwrap_or("").to_string();
        if let Some(sk) = &self.skeleton {
            if let Some(ok) = sk.verdict(&oa.result, &ob.result, &oa.logs, &ob.logs) {
                // B passed validation: A must not have failed it; then B takes A's state.
                hard = !ok;
                diffs.clear();
                note = "skeleton: handler".into();
                let keys: Vec<Address> = before.iter().map(|x| x.0).collect();
                crate::replay::sync_to_a(&self.a, &mut self.b, &keys, &self.program_id);
            } else {
                note = "skeleton: validation".into();
            }
        }
        if self.variants > 0 && oa.result == "ok" {
            let program = self.program_id;
            let skip = |k: &Address| *k == program;
            let var = crate::variants::Variant { label: "replay".into(), setup: vec![], ixs: ixs.to_vec(), payer: None };
            vruns.extend(crate::variants::run(&mut self.a, &mut self.b, &var, payer.pubkey(), seed, &skip, judge, None));
            if self.variants > 1 {
                for var in crate::variants::promoted(&self.a, &oa.inner, payer.pubkey(), program, &self.registry) {
                    vruns.extend(crate::variants::run(&mut self.a, &mut self.b, &var, payer.pubkey(), seed, &skip, judge, None));
                }
            }
        }
        let touched: Vec<Address> = keys.iter().copied().collect();
        self.registry.note(&self.a, &self.program_id, &touched);
        let verdict = match (hard, known_gap) {
            (false, _) => "match",
            (true, Some(_)) => "known-gap",
            (true, None) => "diverge",
        };
        self.report.steps.push(StepReport {
            name: name.into(),
            verdict: verdict.into(),
            a: oa,
            b: ob,
            account_diffs: diffs,
            logs_only_a,
            logs_only_b,
            note,
            variants: vruns,
            known_gap: known_gap.is_some(),
        });
        self.report.steps.last().unwrap()
    }

    pub fn step(&mut self, name: &str, ixs: &[Instruction], payer: &Keypair, signers: &[&Keypair]) -> &StepReport {
        self.step_ext(name, ixs, payer, signers, None)
    }
}

fn run(svm: &mut LiteSVM, ixs: &[Instruction], payer: &Keypair, signers: &[&Keypair]) -> Observation {
    let bh = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(ixs, Some(&payer.pubkey()), &bh);
    let mut all: Vec<&Keypair> = vec![payer];
    for s in signers {
        if s.pubkey() != payer.pubkey() {
            all.push(s);
        }
    }
    let keys = msg.account_keys.clone();
    let h = msg.header;
    let n = keys.len();
    let is_signer = |i: usize| i < h.num_required_signatures as usize;
    let is_writable = |i: usize| {
        let nrs = h.num_required_signatures as usize;
        if i < nrs { i < nrs - h.num_readonly_signed_accounts as usize } else { i < n - h.num_readonly_unsigned_accounts as usize }
    };
    // A signer with no keypair among `signers` (a PDA, as a program's `invoke_signed` makes it)
    // keeps an empty signature: the scenario runs such steps with signature verification off.
    let nsig = h.num_required_signatures as usize;
    let tx = if keys[..nsig].iter().all(|k| all.iter().any(|s| s.pubkey() == *k)) {
        Transaction::new(&all, msg, bh)
    } else {
        let mut tx = Transaction::new_unsigned(msg);
        let data = tx.message_data();
        for s in &all {
            if let Some(i) = keys[..nsig].iter().position(|k| *k == s.pubkey()) {
                tx.signatures[i] = s.sign_message(&data);
            }
        }
        tx
    };
    let inner_of = |list: &Vec<Vec<solana_message::inner_instruction::InnerInstruction>>| {
        let compiled: Vec<(usize, Vec<usize>, Vec<u8>)> = list
            .iter()
            .flatten()
            .map(|x| (x.instruction.program_id_index as usize, x.instruction.accounts.iter().map(|&a| a as usize).collect(), x.instruction.data.clone()))
            .collect();
        crate::variants::decompile(&keys, &is_signer, &is_writable, &compiled)
    };
    let obs = match svm.send_transaction(tx) {
        Ok(m) => Observation {
            result: "ok".into(),
            cu: m.compute_units_consumed,
            logs: m.logs.clone(),
            return_data: hex(&m.return_data.data),
            inner: inner_of(&m.inner_instructions),
        },
        Err(f) => Observation {
            result: format!("{:?}", f.err),
            cu: f.meta.compute_units_consumed,
            logs: f.meta.logs.clone(),
            return_data: hex(&f.meta.return_data.data),
            inner: inner_of(&f.meta.inner_instructions),
        },
    };
    svm.expire_blockhash();
    obs
}

pub fn diff_account(k: &Address, a: Option<Account>, b: Option<Account>, out: &mut Vec<AccountDiff>) {
    let key = k.to_string();
    match (a, b) {
        (None, None) => {}
        (Some(x), None) => out.push(AccountDiff { key, field: "exists".into(), a: format!("{} lamports", x.lamports), b: "-".into() }),
        (None, Some(y)) => out.push(AccountDiff { key, field: "exists".into(), a: "-".into(), b: format!("{} lamports", y.lamports) }),
        (Some(x), Some(y)) => {
            if x.lamports != y.lamports {
                out.push(AccountDiff { key: key.clone(), field: "lamports".into(), a: x.lamports.to_string(), b: y.lamports.to_string() });
            }
            if x.owner != y.owner {
                out.push(AccountDiff { key: key.clone(), field: "owner".into(), a: x.owner.to_string(), b: y.owner.to_string() });
            }
            if x.executable != y.executable {
                out.push(AccountDiff { key: key.clone(), field: "executable".into(), a: x.executable.to_string(), b: y.executable.to_string() });
            }
            if x.data != y.data {
                let first = x.data.iter().zip(y.data.iter()).position(|(p, q)| p != q);
                out.push(AccountDiff {
                    key,
                    field: format!("data (len {} vs {}, first diff at {:?})", x.data.len(), y.data.len(), first),
                    a: hex(&x.data[..x.data.len().min(96)]),
                    b: hex(&y.data[..y.data.len().min(96)]),
                });
            }
        }
    }
}

/// Log lines that carry program output rather than diagnostics.
pub fn is_hard_log(l: &str) -> bool {
    l.starts_with("Program data: ") || l.starts_with("Program return: ")
}

/// Drop compute-unit numbers so the logs of two different programs can be compared.
pub fn norm_log(l: &str) -> String {
    if let Some(i) = l.find(" consumed ") {
        return format!("{} consumed <cu>", &l[..i]);
    }
    l.to_string()
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Human summary of a report.
pub fn print_report(r: &Report) {
    println!("scenario {}  A={} ({} B)  B={} ({} B)", r.scenario, r.elf_a, r.size_a, r.elf_b, r.size_b);
    println!("{:<44} {:<9} {:>8} {:>8}  result", "step", "verdict", "CU A", "CU B");
    for s in &r.steps {
        let res = if s.a.result == s.b.result { s.a.result.clone() } else { format!("A={} | B={}", s.a.result, s.b.result) };
        println!("{:<44} {:<9} {:>8} {:>8}  {}", s.name, s.verdict, s.a.cu, s.b.cu, res);
        for d in &s.account_diffs {
            println!("    account {} {}: A={} B={}", d.key, d.field, d.a, d.b);
        }
        if s.verdict != "match" && !s.note.is_empty() {
            println!("    note: {}", s.note);
        }
    }
    let n = r.steps.len();
    let m = r.steps.iter().filter(|s| s.verdict == "match").count();
    let g = r.steps.iter().filter(|s| s.verdict == "known-gap").count();
    let soft = r.steps.iter().filter(|s| !s.logs_only_a.is_empty() || !s.logs_only_b.is_empty()).count();
    println!("{m}/{n} steps match, {g} known gap(s), {} divergence(s); {soft} step(s) with log differences", r.hard_divergences());
    let mut fam: BTreeMap<String, (usize, usize, usize)> = BTreeMap::new();
    for s in &r.steps {
        for v in &s.variants {
            let e = fam.entry(v.label.split(':').next().unwrap().to_string()).or_default();
            e.0 += 1;
            if v.ab_match {
                e.1 += 1;
            } else if s.known_gap || v.known_gap.is_some() {
                e.2 += 1;
            } else {
                println!("  DIVERGE variant {} of step {:?}: A={} B={}", v.label, s.name, v.a, v.b);
            }
        }
    }
    for (f, (n, m, g)) in &fam {
        println!("variants {f:<12} {n:>6} run, {m:>6} A = B{}", if *g > 0 { format!(", {g} known gap (heap probes / rust-heap)") } else { String::new() });
    }
    let sv = r.steps.iter().filter(|s| s.note == "skeleton: validation").count();
    let sh = r.steps.iter().filter(|s| s.note == "skeleton: handler").count();
    if sv + sh > 0 {
        println!("skeleton: {sv} step(s) stopped in validation (compared in full), {sh} reached the handler");
    }
}
