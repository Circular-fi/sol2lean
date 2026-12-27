//! `s2l-replay` — replay a program's captured mainnet history on two ELFs (phase 1).
//!
//! s2l-replay --program <ID> --corpus <txs.jsonl> --signatures <sigs.json> --a <orig.so> --b <cand.so>
//!            --stub <noop.so> [--names ix1,ix2,…] [--limit N] [--json out.json] [--final <current.json>] [--dump-final <out.json>]
//!            [--variants | --variants-all] [--skeleton 0.14|0.29|0.32|1.2] [--errors exact|text] [--external <external.json>] [--others <others.json>]
//!            [--token-programs auto|real|stub] [--token-elf[-b] <program id>=<elf> …] [--clock <clock.json>]
//!            [--explore <model.json> [--explore-budget N] [--explore-rounds N] [--explore-json <out.json>]]
//!
//! `--clock`: each slot's parent block time (`capture.py clock`). From Alpenglow's activation, a
//! block runs with its parent's time as `Clock::unix_timestamp`; without the file the replay uses
//! the block's own time (rule 16) and says how many transactions that concerns.
//!
//! `--variants` also runs, for each transaction, program-agnostic adversarial variants on both
//! sides (swap a program-owned account for another of the same discriminator, underfund a
//! CreateAccount, replay the transaction right after itself), compared A vs B and undone.
//!
//! `--external` lists the program's accounts created outside its history (`capture.py external`:
//! key → owner and size): they are created zeroed at their first appearance. `--others`, the
//! accounts of other programs it receives (`capture.py others`): they hold today's bytes (rule 30).
//!
//! `--token-programs`: `real` runs the Token, Token-2022 and associated-token programs and applies
//! the token rules (synthesized accounts and mints, amounts synced from `preTokenBalances`, the
//! token-balance check); `stub` stubs them like any other program; `auto` (the default) is `real`
//! when every replayed record carries token balances, else `stub` (corpora captured before
//! `capture.py` stored them). `--token-elf` runs another ELF for one of these programs on both
//! sides (e.g. the one deployed on mainnet); `--token-elf-b` on side B only, so that A = B
//! compares it with LiteSVM's on every transaction.
//!
//! `--upgrade-at <n>`: B runs A's ELF for the first n transactions compared, then the upgradeable
//! loader upgrades it in place to `--b` (`upgrade.rs`): the port goes on from the original's state.
//!
//! `--explore <model.json>` (`gen/models/<name>.json`), after everything else: calls to every
//! instruction of the program built from its model, the history's values and the state the
//! replay left, steered by the original's errors, compared A vs B (`explore.rs`).
//! `--explore-budget N` (probes per instruction and round, 150), `--explore-rounds N` (2),
//! `--explore-json <out.json>`. With `--skeleton`, B's validation alone is compared on these calls.
//!
//! `--names` maps Anchor instruction discriminators back to names for the report.
//! `--final` compares, at the end, the replayed state (side A) of every account owned by the
//! program with its current on-chain state (capture.py accounts …): the replay's fidelity proof.

use {
    base64::Engine,
    sol2lean_harness::{
        anchor::disc,
        errors::ErrorLines,
        explore::{Explorer, Model},
        replay::*,
    },
    solana_address::Address,
    std::{collections::BTreeMap, process::ExitCode, str::FromStr},
};

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).map(|i| args[i + 1].clone())
}

fn unhex(h: &str) -> Vec<u8> {
    (0..h.len()).step_by(2).map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap()).collect()
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let need = |n: &str| arg(&args, n).unwrap_or_else(|| panic!("missing {n}"));
    let program = Address::from_str(&need("--program")).unwrap();
    let (pa, pb) = (need("--a"), need("--b"));
    let mut recs = load_corpus(&need("--corpus"), &need("--signatures"));
    if let Some(l) = arg(&args, "--limit") {
        recs.truncate(l.parse().unwrap());
    }
    let start = recs.iter().find(|r| !r.missing).map(|r| r.slot).unwrap_or(0);
    let mut upgrade = arg(&args, "--upgrade-at").map(|n| (n.parse::<usize>().expect("--upgrade-at: a number"), std::fs::read(&pb).unwrap()));
    // B's ELF at the start: A's until the upgrade
    let first_b = if upgrade.is_some() { pa.clone() } else { pb.clone() };
    let mut r = Replay::new(program, &std::fs::read(&pa).unwrap(), &std::fs::read(&first_b).unwrap(), std::fs::read(need("--stub")).unwrap(), start);
    r.variants = if args.iter().any(|a| a == "--variants-all") { 2 } else if args.iter().any(|a| a == "--variants") { 1 } else { 0 };
    // `--earlier <earlier.json>` (`capture.py earlier-elf`): the target's earlier versions (rule 29)
    if let Some(p) = arg(&args, "--earlier") {
        let v: Vec<serde_json::Value> = serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap();
        let versions = v.iter().map(|x| (x["until_slot"].as_u64().unwrap(), std::fs::read(x["file"].as_str().unwrap()).unwrap())).collect();
        r.set_earlier(versions, std::fs::read(&pa).unwrap(), std::fs::read(&first_b).unwrap());
    }
    r.errors = ErrorLines::from_args(&args);
    if let Some(p) = arg(&args, "--skeleton") {
        r.skeleton = Some(Skeleton::for_profile(&p, 999999, &codes(&args)));
    }
    if let Some(p) = arg(&args, "--external") {
        let m: std::collections::BTreeMap<String, serde_json::Value> = serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap();
        for (k, v) in m {
            let owner = Address::from_str(v["owner"].as_str().unwrap()).unwrap();
            let data = v["data"].as_str().map(unhex);
            r.external.insert(Address::from_str(&k).unwrap(), (owner, v["space"].as_u64().unwrap() as usize, data));
        }
    }
    // `--others <others.json>` (`capture.py others`): accounts of other programs (rule 30)
    if let Some(p) = arg(&args, "--others") {
        let m: BTreeMap<String, serde_json::Value> = serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap();
        for (k, v) in m {
            let state = v["data"].as_str().map(|h| (Address::from_str(v["owner"].as_str().unwrap()).unwrap(), unhex(h)));
            r.others.insert(Address::from_str(&k).unwrap(), state);
        }
    }
    // `--program-data <programdata.json>` (`capture.py programdata`): the target's ProgramData
    // header as on chain (rule 24)
    if let Some(p) = arg(&args, "--program-data") {
        let v: serde_json::Value = serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap();
        r.set_program_data(v["slot"].as_u64().unwrap(), v["authority"].as_str().map(|a| Address::from_str(a).unwrap()));
    }
    // `--clock <clock.json>` (`capture.py clock`): each slot's parent block time (rule 23)
    if let Some(p) = arg(&args, "--clock") {
        let m: BTreeMap<String, serde_json::Value> = serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap();
        r.parent_time = Some(m.iter().filter_map(|(s, v)| Some((s.parse().ok()?, v["parentBlockTime"].as_i64()?))).collect());
    }
    let with_balances = recs.iter().filter(|r| !r.missing).all(|r| r.pre_token_balances.is_some() && r.post_token_balances.is_some());
    let token_mode = arg(&args, "--token-programs").unwrap_or_else(|| "auto".into());
    let real_tokens = match token_mode.as_str() {
        "real" => true,
        "stub" => false,
        "auto" => with_balances,
        m => panic!("--token-programs {m}: auto, real or stub"),
    };
    if real_tokens {
        // `--token-elf <program id>=<elf>` (repeatable): that ELF instead of LiteSVM's, on both
        // sides; `--token-elf-b`: on side B only
        let elfs = |flag: &str| -> Vec<(Address, Vec<u8>)> {
            args.windows(2)
                .filter(|w| w[0] == flag)
                .map(|w| {
                    let (id, path) = w[1].split_once('=').expect("--token-elf <program id>=<elf>");
                    (Address::from_str(id).unwrap(), std::fs::read(path).unwrap())
                })
                .collect()
        };
        r.enable_tokens(&recs, &elfs("--token-elf"), &elfs("--token-elf-b"));
    }
    if let Some(n) = arg(&args, "--names") {
        for name in n.split(',') {
            r.names.insert(u64::from_le_bytes(disc("global", name)), name.to_string());
        }
    }
    let mut rep = ReplayReport { program: program.to_string(), elf_a: pa, elf_b: pb, token_programs: if real_tokens { "real" } else { "stub" }.into(), ..Default::default() };
    for rec in &recs {
        if rec.missing || rec.header.is_none() {
            rep.skipped_missing += 1;
            continue;
        }
        if r.is_target_deployment(rec) {
            rep.skipped_deployment += 1;
            if r.apply_target_deployment(rec) {
                rep.programdata_from_history += 1;
            }
            continue;
        }
        if r.on_earlier() {
            // rule 29: the chain ran an earlier version; both sides run it, without variants
            let (variants, skeleton) = (r.variants, r.skeleton.take());
            r.variants = 0;
            let t = r.step(rec);
            (r.variants, r.skeleton) = (variants, skeleton);
            rep.earlier += 1;
            rep.earlier_fidelity += t.fidelity as usize;
            rep.earlier_lamports += t.lamport_misses.is_empty() as usize;
            if let Some(m) = &t.token_misses {
                rep.earlier_tokens.0 += 1;
                rep.earlier_tokens.1 += m.is_empty() as usize;
            }
            if !t.fidelity || !t.lamport_misses.is_empty() || t.token_misses.as_ref().is_some_and(|m| !m.is_empty()) {
                rep.earlier_misses.push(t);
            }
            continue;
        }
        if let Some((_, elf)) = upgrade.take_if(|(n, _)| *n == rep.transactions) {
            sol2lean_harness::upgrade::upgrade(&mut r.b, &program, &elf).expect("the loader refused the upgrade");
            (0..2).for_each(|_| sol2lean_harness::upgrade::next_slot(&mut r.a));
            println!("upgraded in place after {} transactions", rep.transactions);
        }
        let t = r.step(rec);
        rep.transactions += 1;
        let e = rep.by_kind.entry(t.kind.clone()).or_default();
        e.0 += 1;
        if t.ab_match {
            rep.ab_match += 1;
            e.1 += 1;
        }
        if t.fidelity {
            rep.fidelity += 1;
            e.2 += 1;
        }
        if t.a == "ok" && t.b == "ok" {
            rep.cu.entry(t.kind.clone()).or_default().push((t.cu_a, t.cu_b));
        }
        for v in &t.variants {
            let e = rep.variants.entry(v.label.split(':').next().unwrap().to_string()).or_default();
            e.0 += 1;
            if v.ab_match {
                e.1 += 1;
            } else if let Some(gap) = &v.known_gap {
                *rep.known_gaps.entry(gap.clone()).or_default() += 1;
                rep.known_gap_runs.push(GapRun { signature: t.signature.clone(), slot: t.slot, kind: t.kind.clone(), variant: Some(v.label.clone()), gap: gap.clone(), a: v.a.clone(), b: v.b.clone() });
            } else {
                rep.variant_divergences.push((t.signature.clone(), t.slot, t.kind.clone(), v.clone()));
            }
        }
        if let Some(p) = &t.skeleton_path {
            *rep.skeleton_paths.entry(p.clone()).or_default() += 1;
        }
        if t.lamport_misses.is_empty() {
            rep.lamports += 1;
        }
        if let Some(m) = &t.token_misses {
            rep.token_checked += 1;
            if m.is_empty() {
                rep.token_balances += 1;
            } else {
                let mut rs: Vec<&str> = m.iter().map(|x| x.3.as_str()).collect();
                rs.sort();
                rs.dedup();
                *rep.token_reasons.entry(rs.join("+")).or_default() += 1;
            }
        }
        if let Some(gap) = t.known_gap.as_ref().filter(|_| !t.ab_match) {
            rep.ab_known_gap += 1;
            *rep.known_gaps.entry(gap.clone()).or_default() += 1;
            rep.known_gap_runs.push(GapRun { signature: t.signature.clone(), slot: t.slot, kind: t.kind.clone(), variant: None, gap: gap.clone(), a: t.a.clone(), b: t.b.clone() });
        }
        if !t.ab_match && t.known_gap.is_none() {
            rep.divergences.push(t);
        } else if !t.fidelity {
            rep.fidelity_misses.push(t);
        } else if !t.lamport_misses.is_empty() {
            rep.lamport_misses.push(t);
        } else if t.token_misses.as_ref().is_some_and(|m| !m.is_empty()) {
            rep.token_misses.push(t);
        }
    }
    assert!(upgrade.is_none(), "--upgrade-at: only {} transactions are compared", rep.transactions);
    rep.stubs = r.stubs();
    println!("replay of {} ({} transactions; skipped: {} missing, {} deployments of the program) — A={} B={}", rep.program, rep.transactions, rep.skipped_missing, rep.skipped_deployment, rep.elf_a, rep.elf_b);
    if rep.earlier > 0 {
        println!(
            "earlier versions of the program (rule 29), on both sides, not compared: {} transactions; fidelity {}/{}, lamports {}/{}, token balances {}/{}",
            rep.earlier, rep.earlier_fidelity, rep.earlier, rep.earlier_lamports, rep.earlier, rep.earlier_tokens.1, rep.earlier_tokens.0
        );
    }
    if rep.programdata_from_history > 0 {
        println!("the program's ProgramData: upgrade authority and slot of its deployment in the history (rule 24), {} time(s)", rep.programdata_from_history);
    }
    println!("{:<44} {:>6} {:>8} {:>9}", "instruction(s)", "txs", "A = B", "fidelity");
    for (k, (n, m, f)) in &rep.by_kind {
        println!("{k:<44} {n:>6} {m:>8} {f:>9}");
    }
    let gap = if rep.ab_known_gap > 0 { format!(" (+ {} explained by a known gap)", rep.ab_known_gap) } else { String::new() };
    println!("A = B: {}/{}{gap}   fidelity (A reproduces the chain's success/failure): {}/{}", rep.ab_match, rep.transactions, rep.fidelity, rep.transactions);
    let unexplained = rep.fidelity_misses.iter().chain(rep.divergences.iter()).filter(|t| t.fidelity_reason.as_deref() == Some("unexplained")).count();
    let stub = rep.fidelity_misses.iter().chain(rep.divergences.iter()).filter(|t| t.fidelity_reason.as_deref() == Some("stub")).count();
    if stub + unexplained > 0 {
        println!("fidelity misses: {stub} where a stubbed program failed on chain, {unexplained} unexplained");
    }
    let mut reasons: BTreeMap<String, usize> = BTreeMap::new();
    for t in &rep.lamport_misses {
        let mut rs: Vec<&str> = t.lamport_misses.iter().map(|m| m.3.as_str()).collect();
        rs.sort();
        rs.dedup();
        *reasons.entry(rs.join("+")).or_default() += 1;
    }
    println!("lamports moved as on chain (A, every account, fee-corrected): {}/{}  misses by reason: {:?}", rep.lamports, rep.transactions, reasons);
    if real_tokens {
        println!("token balances as on chain (A, every token account of postTokenBalances): {}/{}  misses by reason: {:?}", rep.token_balances, rep.token_checked, rep.token_reasons);
        let t = &r.tokens;
        println!("token programs: real (Token, Token-2022, associated token); synthesized token accounts: {}, mints: {}; token accounts synced to preTokenBalances: {} ({} times); the target's token accounts credited from outside: {} (its token authorities: {}); closed outside the history: {}; inferred: {:?}",
                 t.synth_accounts.len(), t.synth_mints.len(), t.synced.len(), t.syncs, t.credited.len(), t.target_authorities.len(), t.closed, t.inferred);
    } else {
        println!("token programs: stubbed ({})", if with_balances { "--token-programs stub" } else { "the records carry no token balances" });
    }
    if r.clock_parent + r.clock_own_after_alpenglow > 0 {
        println!("clock after Alpenglow's activation: {} transactions with their parent block's time (rule 23), {} with their own (no --clock)", r.clock_parent, r.clock_own_after_alpenglow);
    }
    if r.others_created > 0 {
        println!("accounts of other programs with today's bytes (rule 30): {}", r.others_created);
    }
    println!("stubbed programs: {}; synthesized loader accounts: {}; accounts under today's rent minimum topped up: {}; accounts created outside the history: {}; mints no token balance shows, from today's chain: {}; durable-nonce accounts initialized: {}; accounts credited by stubbed programs: {}", rep.stubs.len(), r.synthesized, r.topped_up.len(), r.external_created, r.external_mints, r.nonces_synthesized, r.credited.len());
    println!("{:<44} {:>6} {:>22}", "CU B / A, successful", "txs", "median [min..max]");
    for (k, v) in &rep.cu {
        let mut q: Vec<f64> = v.iter().map(|&(a, b)| b as f64 / a.max(1) as f64).collect();
        q.sort_by(|x, y| x.partial_cmp(y).unwrap());
        println!("{k:<44} {:>6} {:>8.2} [{:.2}..{:.2}]", q.len(), q[q.len() / 2], q[0], q[q.len() - 1]);
    }
    if !rep.known_gaps.is_empty() {
        println!("explained by a known gap (transactions and variants): {:?}", rep.known_gaps);
        for g in rep.known_gap_runs.iter().take(5) {
            let what = g.variant.as_ref().map(|v| format!(", variant {v}")).unwrap_or_default();
            println!("  known gap {}: {}… slot {} ({}{what}): A {} | B {}", g.gap, &g.signature[..16.min(g.signature.len())], g.slot, g.kind, g.a, g.b);
        }
        if rep.known_gap_runs.len() > 5 {
            println!("  … {} more in the JSON report (known_gap_runs)", rep.known_gap_runs.len() - 5);
        }
    }
    if !rep.skeleton_paths.is_empty() {
        println!("skeleton: B stopped in validation (compared in full) / reached its handler: {:?}", rep.skeleton_paths);
    }
    if r.variants > 0 {
        for (f, (n, m)) in &rep.variants {
            println!("variants {f:<35} {n:>6} {m:>8}");
        }
    }
    for (sig, slot, kind, v) in rep.variant_divergences.iter().take(10) {
        println!("  DIVERGE {sig} slot {slot} {kind}/{}: A={} B={}", v.label, v.a, v.b);
        for ad in v.account_diffs.iter().take(3) {
            println!("      {} {}", ad.key, ad.field);
        }
    }
    for d in rep.divergences.iter().take(10) {
        println!("  DIVERGE {} slot {} {}: A={} B={}", d.signature, d.slot, d.kind, d.a, d.b);
        for ad in d.account_diffs.iter().take(3) {
            println!("      {} {}", ad.key, ad.field);
        }
    }
    // fidelity proof: replayed program-owned accounts vs their current on-chain state
    let mut final_ok = true;
    // `--dump-final <file>`: side A's final data of every account the program owns (base64), to
    // look into a final-state difference
    if let Some(f) = arg(&args, "--dump-final") {
        let m: BTreeMap<String, Option<String>> = r
            .owned
            .iter()
            .map(|k| (k.to_string(), r.a.get_account(k).map(|a| base64::engine::general_purpose::STANDARD.encode(&a.data))))
            .collect();
        std::fs::write(f, serde_json::to_string(&m).unwrap()).unwrap();
    }
    if let Some(f) = arg(&args, "--final") {
        let cur: BTreeMap<String, serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(f).unwrap()).unwrap();
        let (mut same, mut differ, mut absent) = (0, 0, 0);
        let mut examples = vec![];
        for k in &r.owned {
            // `null` in the snapshot: the account no longer exists on chain (closed)
            let chain = match cur.get(&k.to_string()) {
                None => {
                    absent += 1;
                    continue;
                }
                Some(v) if v.is_null() => None,
                Some(v) => Some(base64::engine::general_purpose::STANDARD.decode(v["data"].as_str().unwrap()).unwrap()),
            };
            let replayed = r.a.get_account(k).map(|a| a.data);
            if chain == replayed {
                same += 1
            } else {
                differ += 1;
                if examples.len() < 5 {
                    examples.push(k.to_string())
                }
            }
        }
        println!("final state of {} program-owned accounts vs mainnet now: {same} identical, {differ} different, {absent} not in the snapshot", r.owned.len());
        for e in examples {
            println!("  differs: {e}");
        }
        final_ok = differ == 0;
    }
    // calls the history never made (explore.rs): last, as they change the state
    let mut explore_ok = true;
    if let Some(m) = arg(&args, "--explore") {
        let budget = arg(&args, "--explore-budget").map(|x| x.parse().unwrap()).unwrap_or(150);
        let rounds = arg(&args, "--explore-rounds").map(|x| x.parse().unwrap()).unwrap_or(2);
        let mut owned = r.owned.clone();
        let mut x = Explorer::new(Model::load(&m), program, &recs, budget, rounds, &m);
        x.skeleton = r.skeleton.as_ref();
        x.errors = r.errors;
        x.run(&mut r.a, &mut r.b, &mut owned, &r.registry);
        x.print();
        explore_ok = x.report.hard_divergences() == 0;
        if let Some(out) = arg(&args, "--explore-json") {
            std::fs::write(&out, serde_json::to_string_pretty(&x.report).unwrap()).unwrap();
        }
    }
    if let Some(out) = arg(&args, "--json") {
        std::fs::write(&out, serde_json::to_string_pretty(&rep).unwrap()).unwrap();
        let keys: Vec<String> = r.owned.iter().map(|k| k.to_string()).collect();
        std::fs::write(format!("{out}.owned.txt"), keys.join("\n")).unwrap();
    }
    if rep.ab_match + rep.ab_known_gap == rep.transactions && rep.variant_divergences.is_empty() && final_ok && explore_ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

/// `--validation-codes 6000,6003`: program error codes raised by constraints (`@ MyError`), which
/// the skeleton rule must count as validation failures (the generator lists them in Report.json).
fn codes(args: &[String]) -> Vec<(u32, u32)> {
    args.iter()
        .position(|a| a == "--validation-codes")
        .and_then(|i| args.get(i + 1))
        .map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).map(|c| (c, c)).collect())
        .unwrap_or_default()
}
