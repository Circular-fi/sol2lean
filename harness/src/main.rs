//! `s2l-diff <scenario> <original.so> <lean.so> [--json out.json] [--rent mainnet]`
//!
//! Runs a scenario on both ELFs and prints the comparison. Exit code 1 on any hard divergence.
//!
//! `--upgrade-at <step>|each`: side B starts on the original ELF too, and the upgradeable loader
//! upgrades it to the Lean one before that step (`each`: one run per step of the scenario).

use {
    sol2lean_harness::{errors::ErrorLines, print_report, scenarios, Pair, Report},
    std::process::ExitCode,
};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        eprintln!("usage: s2l-diff <scenario> <original.so> <lean.so> [--json out.json] [--rent mainnet] [--strict-logs] [--errors exact|text] [--program id] [--upgrade-at step|each]");
        eprintln!("scenarios: anchor-idl (any Anchor 0.27–0.32 program: --program), anchor-vault, escrow, token-swap, favorites, realloc, multisig, orrery, ncn-snapshot");
        return ExitCode::from(2);
    }
    let (scenario, pa, pb) = (&args[1], &args[2], &args[3]);
    let ea = std::fs::read(pa).expect("read ELF A");
    let eb = std::fs::read(pb).expect("read ELF B");
    let json = args.iter().position(|a| a == "--json").map(|i| args[i + 1].clone());
    let mainnet_rent = args.windows(2).any(|w| w[0] == "--rent" && w[1] == "mainnet");
    let strict_logs = args.iter().any(|a| a == "--strict-logs");

    let program = args.windows(2).find(|w| w[0] == "--program").map(|w| w[1].parse().expect("--program: an address"));
    let program_id = match scenario.as_str() {
        "anchor-idl" => program.unwrap_or(scenarios::anchor_vault::PROGRAM_ID),
        "anchor-vault" => scenarios::anchor_vault::PROGRAM_ID,
        "escrow" => scenarios::escrow::PROGRAM_ID,
        "token-swap" => scenarios::token_swap::PROGRAM_ID,
        "favorites" => scenarios::dynamic::FAVORITES_ID,
        "realloc" => scenarios::dynamic::REALLOC_ID,
        "multisig" => scenarios::multisig::PROGRAM_ID,
        "orrery" => scenarios::orrery::PROGRAM_ID,
        "ncn-snapshot" => scenarios::ncn_snapshot::PROGRAM_ID,
        other => {
            eprintln!("unknown scenario {other}");
            return ExitCode::from(2);
        }
    };
    let run = |upgrade_at: Option<usize>| -> Report {
        let mut p = match upgrade_at {
            None => Pair::new(scenario, program_id, (pa, &ea), (pb, &eb)),
            Some(at) => {
                let mut p = Pair::new(scenario, program_id, (pa, &ea), (pb, &ea));
                p.upgrade = Some((at, eb.clone()));
                p
            }
        };
        p.strict_logs = strict_logs;
        p.errors = ErrorLines::from_args(&args);
        p.variants = if args.iter().any(|a| a == "--variants-all") { 2 } else if args.iter().any(|a| a == "--variants") { 1 } else { 0 };
        if p.variants > 0 {
            // variants carry made-up signatures
            p.a = p.a.clone().with_sigverify(false);
            p.b = p.b.clone().with_sigverify(false);
        }
        if let Some(i) = args.iter().position(|a| a == "--skeleton") {
            let extra = codes(&args);
            p.skeleton = Some(sol2lean_harness::replay::Skeleton::for_profile(&args[i + 1], 999999, &extra));
        }
        if mainnet_rent {
            // Mainnet's Rent sysvar: 2540 lamports/byte-year at threshold 2.0 (5080 per byte).
            p.both(|svm| {
                #[allow(deprecated)]
                svm.set_sysvar(&solana_rent::Rent { lamports_per_byte: 2540, exemption_threshold: 2.0f64.to_le_bytes(), burn_percent: 50 })
            });
            p.report.scenario.push_str(" (mainnet rent)");
        }
        if let Some(at) = upgrade_at {
            p.report.scenario.push_str(&format!(" (B upgraded before step {at})"));
        }
        match scenario.as_str() {
            "anchor-idl" => scenarios::anchor_idl::run(&mut p),
            "anchor-vault" => scenarios::anchor_vault::run(&mut p),
            "escrow" => scenarios::escrow::run(&mut p),
            "token-swap" => scenarios::token_swap::run(&mut p),
            "favorites" => scenarios::dynamic::run_favorites(&mut p),
            "realloc" => scenarios::dynamic::run_realloc(&mut p),
            "multisig" => scenarios::multisig::run(&mut p),
            "orrery" => scenarios::orrery::run(&mut p),
            "ncn-snapshot" => scenarios::ncn_snapshot::run(&mut p),
            _ => unreachable!(),
        }
        assert!(p.upgrade.is_none(), "--upgrade-at: the scenario has {} steps", p.report.steps.len());
        p.report
    };
    let at = args.windows(2).find(|w| w[0] == "--upgrade-at").map(|w| w[1].as_str());
    if at == Some("each") {
        return upgrade_before_each(&run, scenario);
    }
    let report = run(at.map(|n| n.parse().expect("--upgrade-at: a step number, or each")));
    print_report(&report);
    if let Some(path) = json {
        std::fs::write(&path, serde_json::to_string_pretty(&report).unwrap()).unwrap();
    }
    if report.hard_divergences() == 0 { ExitCode::SUCCESS } else { ExitCode::from(1) }
}

/// One run per step of the scenario, upgraded before it: the state that the original wrote until then
/// is the port's from then on.
fn upgrade_before_each(run: &dyn Fn(Option<usize>) -> Report, scenario: &str) -> ExitCode {
    let steps = run(None).steps.len();
    let mut bad = 0;
    for at in 0..steps {
        let report = run(Some(at));
        if report.hard_divergences() > 0 || report.steps.len() != steps {
            bad += 1;
            print_report(&report);
        }
    }
    println!("{scenario}: upgraded in place before each of its {steps} steps, {} run(s) equal to the original's, {bad} with a divergence", steps - bad);
    if bad == 0 { ExitCode::SUCCESS } else { ExitCode::from(1) }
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
