//! `s2l-circular` — the differential on Circular Replay snapshots: each recent transaction runs on
//! the exact state it ran against on mainnet (Circular's replayer, https://docs.circular.fi/v2/replay),
//! on the deployed ELF (A, the version of that slot) and on the port (B).
//!
//! s2l-circular --program <ID> --dir <snapshots> --b <port.so> [--variants | --variants-all] [--errors exact|text]
//!              [--skeleton <profile> --validation-codes <program:code,…>] [--names ix1,ix2,…]
//!              [--json out.json]
//!
//! `<dir>` holds what `tools/circular.py fetch` writes, per transaction: `<sig>.replay.json.gz`
//! (the state of every loaded account before and after, the slot's sysvars, the programs'
//! bytecode) and `<sig>.tx.json` (the signed transaction and its chain result, from the RPC).
//!
//! No replay-context rule is involved: there is no history to rebuild. Every program the
//! transaction calls runs as it was deployed then (the snapshot carries its bytecode); the
//! programs LiteSVM bundles are replaced by mainnet builds when `REPLAY_PROGRAMS_DIR` names a
//! directory of them (`tools/circular.py programs`). For each transaction:
//!
//! * **A = B**: the result, every account the transaction loaded, the events;
//! * **fidelity**: A must end as the chain did: its result, and the post state Circular recorded
//!   for every loaded account (lamports, owner, data);
//! * **variants** (optional): the program-agnostic families of `variants.rs`, from the exact
//!   pre-state, each compared and undone;
//! * **skeleton** (optional): B is a generated skeleton (handlers replaced by a sentinel).
use {
    circular_replay::{new_replay_svm, prepare_tx_for_svm, replay::tx::decode_versioned_transaction, setup_svm_from_snapshot,
                      ReplaySnapshot},
    flate2::read::GzDecoder,
    litesvm::LiteSVM,
    serde::Serialize,
    sol2lean_harness::{
        anchor::disc,
        diff_account,
        errors::{ErrorLines, Judge},
        is_hard_log, norm_log,
        replay::Skeleton,
        variants::{self, Registry, VariantRun},
        AccountDiff,
    },
    solana_account::Account,
    solana_address::Address,
    solana_message::VersionedMessage,
    solana_transaction::versioned::VersionedTransaction,
    std::{
        collections::{BTreeMap, BTreeSet},
        io::Read,
        process::ExitCode,
        str::FromStr,
    },
};

#[derive(Serialize, Default)]
struct TxReport {
    signature: String,
    slot: u64,
    kind: String,
    chain_ok: bool,
    a: String,
    b: String,
    ab_match: bool,
    fidelity: bool,
    /// accounts whose state after A differs from the chain's (Circular's post state)
    post_misses: Vec<AccountDiff>,
    account_diffs: Vec<AccountDiff>,
    cu_a: u64,
    cu_b: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    skeleton_path: Option<String>,
    variants: Vec<VariantRun>,
}

#[derive(Serialize, Default)]
struct Report {
    program: String,
    transactions: usize,
    ab_match: usize,
    fidelity: usize,
    post_state: usize,
    variants: BTreeMap<String, (usize, usize)>,
    known_gaps: BTreeMap<String, usize>,
    skeleton_paths: BTreeMap<String, usize>,
    divergences: Vec<TxReport>,
    fidelity_misses: Vec<TxReport>,
}

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

fn exec(svm: &mut LiteSVM, tx: VersionedTransaction) -> (String, Vec<String>, u64) {
    let r = match svm.send_transaction(tx) {
        Ok(m) => ("ok".to_string(), m.logs.iter().map(|l| norm_log(l)).collect(), m.compute_units_consumed),
        Err(f) => (format!("{:?}", f.err), f.meta.logs.iter().map(|l| norm_log(l)).collect(), f.meta.compute_units_consumed),
    };
    svm.expire_blockhash();
    r
}

struct Case {
    sig: String,
    snap: ReplaySnapshot,
    tx: VersionedTransaction,
    loaded_w: Vec<Address>,
    loaded_r: Vec<Address>,
    chain_err: serde_json::Value,
}

fn load_cases(dir: &str) -> Vec<Case> {
    let mut out = vec![];
    for e in std::fs::read_dir(dir).expect("snapshot directory") {
        let p = e.unwrap().path();
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        let Some(sig) = name.strip_suffix(".replay.json.gz") else { continue };
        let txp = p.with_file_name(format!("{sig}.tx.json"));
        let Ok(txj) = std::fs::read_to_string(&txp) else {
            eprintln!("{sig}: no {sig}.tx.json, skipped");
            continue;
        };
        let mut s = String::new();
        GzDecoder::new(std::fs::File::open(&p).unwrap()).read_to_string(&mut s).unwrap();
        let snap: ReplaySnapshot = serde_json::from_str(&s).unwrap_or_else(|e| panic!("{sig}: {e}"));
        let t: serde_json::Value = serde_json::from_str(&txj).unwrap();
        let bytes = base64_decode(t["transaction"].as_str().unwrap());
        let tx = decode_versioned_transaction(&bytes).unwrap();
        let keys = |k: &str| -> Vec<Address> {
            t["loaded"][k].as_array().map(|v| v.iter().map(|x| Address::from_str(x.as_str().unwrap()).unwrap()).collect()).unwrap_or_default()
        };
        out.push(Case { sig: sig.to_string(), loaded_w: keys("writable"), loaded_r: keys("readonly"), chain_err: t["err"].clone(), snap, tx });
    }
    // chain order within the window: slot, then the signature (order inside a slot is not needed:
    // each transaction runs on its own recorded state)
    out.sort_by(|x, y| (x.snap.slot, &x.sig).cmp(&(y.snap.slot, &y.sig)));
    out
}

fn base64_decode(s: &str) -> Vec<u8> {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.decode(s).unwrap()
}

/// The pair of SVMs on the transaction's recorded pre-state: A runs the program deployed at that
/// slot (from the snapshot), B the port.
fn pair(c: &Case, program: &Address, elf_b: &[u8]) -> (LiteSVM, LiteSVM) {
    let mut a = new_replay_svm();
    setup_svm_from_snapshot(&mut a, &c.snap).unwrap_or_else(|e| panic!("{}: {e}", c.sig));
    let mut b = new_replay_svm();
    setup_svm_from_snapshot(&mut b, &c.snap).unwrap_or_else(|e| panic!("{}: {e}", c.sig));
    b.add_program(*program, elf_b).expect("load ELF B");
    (a, b)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let need = |n: &str| arg(&args, n).unwrap_or_else(|| panic!("missing {n}"));
    let program = Address::from_str(&need("--program")).unwrap();
    let elf_b = std::fs::read(need("--b")).unwrap();
    let level = if args.iter().any(|a| a == "--variants-all") { 2 } else if args.iter().any(|a| a == "--variants") { 1 } else { 0 };
    let errors = ErrorLines::from_args(&args);
    let skeleton = arg(&args, "--skeleton").map(|p| {
        let codes: Vec<(u32, u32)> = arg(&args, "--validation-codes")
            .map(|c| c.split(',').filter_map(|x| x.parse::<u32>().ok()).map(|x| (x, x)).collect())
            .unwrap_or_default();
        Skeleton::for_profile(&p, 999999, &codes)
    });
    let mut names: BTreeMap<u64, String> = BTreeMap::new();
    if let Some(n) = arg(&args, "--names") {
        for name in n.split(',') {
            names.insert(u64::from_le_bytes(disc("global", name)), name.to_string());
        }
    }
    let cases = load_cases(&need("--dir"));
    let mut rep = Report { program: program.to_string(), ..Default::default() };
    let mut cus: BTreeMap<String, Vec<f64>> = BTreeMap::new();

    for c in &cases {
        let (mut a, mut b) = pair(c, &program, &elf_b);
        let mut tx = c.tx.clone();
        prepare_tx_for_svm(&mut tx, &a, &c.snap);
        // the transaction's accounts: static keys, then the loaded ones (writable, read-only)
        let msg = &tx.message;
        let statics: Vec<Address> = msg.static_account_keys().to_vec();
        let mut keys = statics.clone();
        keys.extend(c.loaded_w.iter().copied());
        keys.extend(c.loaded_r.iter().copied());
        let n_static = statics.len();
        let n_lw = c.loaded_w.len();
        let h = msg.header();
        let is_signer = |i: usize| i < h.num_required_signatures as usize;
        let is_writable = |i: usize| {
            if i < n_static {
                if i < h.num_required_signatures as usize {
                    i < (h.num_required_signatures - h.num_readonly_signed_accounts) as usize
                } else {
                    i < n_static - h.num_readonly_unsigned_accounts as usize
                }
            } else {
                i < n_static + n_lw
            }
        };
        let compiled: Vec<(usize, Vec<usize>, Vec<u8>)> = msg
            .instructions()
            .iter()
            .map(|ix| (ix.program_id_index as usize, ix.accounts.iter().map(|&x| x as usize).collect(), ix.data.clone()))
            .collect();
        let ixs = variants::decompile(&keys, &is_signer, &is_writable, &compiled);
        let target: Vec<_> = ixs.iter().filter(|ix| ix.program_id == program).collect();
        let kind = if target.is_empty() {
            "cpi-only".to_string()
        } else {
            target
                .iter()
                .map(|ix| {
                    let d = if ix.data.len() >= 8 { u64::from_le_bytes(ix.data[..8].try_into().unwrap()) } else { 0 };
                    names.get(&d).cloned().unwrap_or_else(|| format!("unknown:{d:016x}"))
                })
                .collect::<Vec<_>>()
                .join("+")
        };
        let payer = keys[0];
        let seed: [u8; 64] = bs58::decode(&c.sig).into_vec().unwrap().try_into().unwrap();
        // variants first, from the exact pre-state (each one undone)
        let mut runs = vec![];
        let budget = if let VersionedMessage::V1(m) = msg { Some(m.config) } else { None };
        if level > 0 && !target.is_empty() {
            let mut reg = Registry::default();
            reg.note(&a, &program, &keys);
            let rent = a.get_sysvar::<solana_rent::Rent>();
            let skip = |k: &Address| *k == program;
            for var in variants::generate(&a, &ixs, payer, program, &reg, &rent, level > 1) {
                runs.extend(variants::run(&mut a, &mut b, &var, payer, seed, &skip, Judge { skeleton: skeleton.as_ref(), errors }, budget));
            }
        }
        // the transaction itself
        let watch: BTreeSet<Address> = keys.iter().copied().chain(c.snap.post.keys().filter_map(|k| Address::from_str(k).ok())).collect();
        let (ra, la, cua) = exec(&mut a, tx.clone());
        let (rb, lb, cub) = exec(&mut b, tx);
        let mut diffs = vec![];
        for k in &watch {
            let x = a.get_account(k);
            if *k == program || x.as_ref().is_some_and(|x| x.executable) {
                continue;
            }
            diff_account(k, x, b.get_account(k), &mut diffs);
        }
        let ev_a: Vec<&String> = la.iter().filter(|l| is_hard_log(l)).collect();
        let ev_b: Vec<&String> = lb.iter().filter(|l| is_hard_log(l)).collect();
        if ev_a != ev_b {
            diffs.push(AccountDiff { key: "<events>".into(), field: "Program data".into(), a: format!("{ev_a:?}"), b: format!("{ev_b:?}") });
        }
        diffs.extend(errors.diff(&ra, &rb, &la, &lb));
        let (ab_match, path) = match skeleton.as_ref().and_then(|sk| sk.verdict(&ra, &rb, &la, &lb)) {
            Some(ok) => (ok, Some("handler".to_string())),
            None => (ra == rb && diffs.is_empty(), skeleton.as_ref().map(|_| "validation".to_string())),
        };
        // fidelity: A against the chain's result and Circular's post state
        let chain_ok = c.chain_err.is_null();
        let mut post_misses = vec![];
        for (k, post) in &c.snap.post {
            let Ok(key) = Address::from_str(k) else { continue };
            let want = Account {
                lamports: post.lamports,
                data: base64_decode(&post.data),
                owner: Address::from_str(&post.owner).unwrap(),
                executable: post.executable,
                rent_epoch: 0,
            };
            if want.executable {
                continue;
            }
            let got = a.get_account(&key).map(|mut x| {
                x.rent_epoch = 0;
                x
            });
            // an account left with 0 lamports is deleted at the end of the transaction: the
            // replayer records it as it stood (its data may remain), LiteSVM has dropped it
            let gone = |x: &Account| x.lamports == 0;
            if got.as_ref().map_or(gone(&want), |g| *g == want || (gone(g) && gone(&want))) {
                continue;
            }
            diff_account(&key, Some(want), got, &mut post_misses);
        }
        let fidelity = chain_ok == (ra == "ok") && post_misses.is_empty();
        if ra == "ok" && rb == "ok" && cua > 0 {
            cus.entry(kind.clone()).or_default().push(cub as f64 / cua as f64);
        }
        rep.transactions += 1;
        rep.ab_match += ab_match as usize;
        rep.fidelity += (chain_ok == (ra == "ok")) as usize;
        rep.post_state += post_misses.is_empty() as usize;
        if let Some(p) = &path {
            *rep.skeleton_paths.entry(p.clone()).or_default() += 1;
        }
        for v in &runs {
            let fam = v.label.split(':').next().unwrap_or(&v.label).to_string();
            let e = rep.variants.entry(fam).or_default();
            e.0 += 1;
            e.1 += (v.ab_match || v.known_gap.is_some()) as usize;
            if let Some(g) = &v.known_gap {
                *rep.known_gaps.entry(g.clone()).or_default() += 1;
            }
        }
        let t = TxReport {
            signature: c.sig.clone(), slot: c.snap.slot, kind, chain_ok, a: ra, b: rb, ab_match, fidelity, post_misses,
            account_diffs: diffs, cu_a: cua, cu_b: cub, skeleton_path: path, variants: runs,
        };
        let bad_variants = t.variants.iter().any(|v| !v.ab_match && v.known_gap.is_none());
        if !t.fidelity {
            rep.fidelity_misses.push(TxReport { variants: vec![], ..clone_report(&t) });
        }
        if !t.ab_match || bad_variants {
            rep.divergences.push(t);
        }
    }

    println!("circular replay of {} ({} transactions, the exact pre-state of each)", rep.program, rep.transactions);
    println!("A = B: {}/{}", rep.ab_match, rep.transactions);
    println!("fidelity (A ends as the chain did: result {}/{}, post state of every loaded account {}/{})",
             rep.fidelity, rep.transactions, rep.post_state, rep.transactions);
    if !rep.skeleton_paths.is_empty() {
        println!("skeleton: B stopped in validation (compared in full) / reached its handler: {:?}", rep.skeleton_paths);
    }
    for (f, (n, m)) in &rep.variants {
        println!("variants {f:<35} {n:>6} {m:>8}");
    }
    if !rep.known_gaps.is_empty() {
        println!("variants explained by a known gap: {:?}", rep.known_gaps);
    }
    for (k, mut v) in cus {
        v.sort_by(|x, y| x.partial_cmp(y).unwrap());
        println!("CU B / A {k:<40} {:>5} {:>6.2} [{:.2}..{:.2}]", v.len(), v[v.len() / 2], v[0], v[v.len() - 1]);
    }
    for t in &rep.fidelity_misses {
        println!("  FIDELITY {} slot {} {}: chain {} A={} ({} account(s) differ from the chain's post state)",
                 t.signature, t.slot, t.kind, if t.chain_ok { "ok" } else { "failed" }, t.a, t.post_misses.len());
        for d in t.post_misses.iter().take(3) {
            println!("      {} {}", d.key, d.field);
        }
    }
    for t in &rep.divergences {
        if !t.ab_match {
            println!("  DIVERGE {} slot {} {}: A={} B={}", t.signature, t.slot, t.kind, t.a, t.b);
            for d in t.account_diffs.iter().take(4) {
                println!("      {} {}", d.key, d.field);
            }
        }
        for v in t.variants.iter().filter(|v| !v.ab_match && v.known_gap.is_none()).take(4) {
            println!("  DIVERGE {} slot {} {}/{}: A={} B={}", t.signature, t.slot, t.kind, v.label, v.a, v.b);
        }
    }
    if let Some(out) = arg(&args, "--json") {
        std::fs::write(&out, serde_json::to_string_pretty(&rep).unwrap()).unwrap();
    }
    if rep.divergences.is_empty() { ExitCode::SUCCESS } else { ExitCode::from(1) }
}

fn clone_report(t: &TxReport) -> TxReport {
    TxReport {
        signature: t.signature.clone(), slot: t.slot, kind: t.kind.clone(), chain_ok: t.chain_ok, a: t.a.clone(), b: t.b.clone(),
        ab_match: t.ab_match, fidelity: t.fidelity, post_misses: t.post_misses.clone(), account_diffs: t.account_diffs.clone(),
        cu_a: t.cu_a, cu_b: t.cu_b, skeleton_path: t.skeleton_path.clone(), variants: vec![],
    }
}
