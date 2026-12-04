#!/usr/bin/env python3
"""The explorer's detection test (docs/explore/REPORT.md): bugs, each in an instruction that the
program's mainnet history never runs, put into an agent's port. orrery's M1 to M4 (run 1),
bootstrap-bond's B1 to B3 in `claim_rewards` (run 1), and holderscan-dca's H1 to H4 in its admin
instructions (run 1).

Usage: explore_mutants.py <mutant> <Handlers.lean> <out.lean>
       explore_mutants.py --list     (target, mutant, seen / unseen, what it does)
"""
import sys

# mutant → target program
TARGET = {"M1": "orrery", "M2": "orrery", "M3": "orrery", "M4": "orrery",
          "B1": "bootstrap-bond", "B2": "bootstrap-bond", "B3": "bootstrap-bond",
          "H1": "holderscan-dca", "H2": "holderscan-dca", "H3": "holderscan-dca", "H4": "holderscan-dca"}

# The ones the explorer does not find (v3): its search changes one argument at a time and ends a
# round at its third success. H2 needs two changes; H1, a failure one change from a success
# (docs/blind/REPORT-5.md).
UNSEEN = {"H1", "H2"}

MUTANTS = {
    "M1": ("unbond refuses to unbond the whole bond (<= becomes <)",
           "  requireA (amount <= bonded) errInsufficientBond",
           "  requireA (amount < bonded) errInsufficientBond"),
    "M2": ("withdraw_bond refuses a withdrawal at the deadline itself",
           "  requireA (sGe now ready) errTooEarly",
           "  requireA (sGe now ready && now != ready) errTooEarly"),
    "M3": ("accept_admin leaves the pending admin in place",
           "  storeU64 c Config.f_admin (← loadU64 c Config.f_pending_admin)\n  storeU64 c Config.f_pending_admin z\n",
           "  storeU64 c Config.f_admin (← loadU64 c Config.f_pending_admin)\n  let _ := z\n"),
    "M4": ("withdraw_bond leaves the unbonding deadline in place",
           "  storeU64 p Provider.f_unbonding 0\n  storeU64 p Provider.f_unbond_at 0\n  let ev ← stackAlloc BondWithdrawn.cells",
           "  storeU64 p Provider.f_unbonding 0\n  let ev ← stackAlloc BondWithdrawn.cells"),
    "B1": ("claim_rewards pays a matured bond at the live accumulator, not the one at its maturity",
           "  if sGe now matE then\n    let cae ← loadU64 c Config.f_current_accounting_epoch",
           "  if false then\n    let cae ← loadU64 c Config.f_current_accounting_epoch"),
    "B2": ("claim_rewards accepts a bond withdrawn at maturity",
           "  requireA (st == 0) errInvalidBondStatus\n  let actE ← loadU64 bd Bond.f_activation_epoch\n  requireA (sGe now actE) errBondNotRewardEligible\n  let ab ← loadU64 ctx CtxClaimRewards.activation_bucket",
           "  requireA (st == 0 || st == 2) errInvalidBondStatus\n  let actE ← loadU64 bd Bond.f_activation_epoch\n  requireA (sGe now actE) errBondNotRewardEligible\n  let ab ← loadU64 ctx CtxClaimRewards.activation_bucket"),
    "B3": ("claim_rewards skips the activation-epoch check",
           "  let actE ← loadU64 bd Bond.f_activation_epoch\n  requireA (sGe now actE) errBondNotRewardEligible\n  let ab ← loadU64 ctx CtxClaimRewards.activation_bucket",
           "  let actE ← loadU64 bd Bond.f_activation_epoch\n  let _ := actE\n  let ab ← loadU64 ctx CtxClaimRewards.activation_bucket"),
    "H1": ("update_config drops its last check, min_total_in_amount >= default_num_cycles",
           "  let nCycles ← loadU64 cfg DcaConfig.f_default_num_cycles\n  requireA (minTotal >= nCycles) errMinTotalBelowNumCycles",
           "  let nCycles ← loadU64 cfg DcaConfig.f_default_num_cycles\n  requireA (true || minTotal >= nCycles) errMinTotalBelowNumCycles"),
    "H2": ("update_config ignores a new min_fee_lamports given without a new fee_bps",
           "  if tBps == 1 || tMin == 1 then",
           "  if tBps == 1 then"),
    "H3": ("accept_admin leaves the pending admin in place",
           "  storeU64 cfg DcaConfig.f_admin (AccountView.keyPtr na)\n  storeU64 cfg DcaConfig.f_pending_admin 0",
           "  storeU64 cfg DcaConfig.f_admin (AccountView.keyPtr na)\n  storeU64 cfg DcaConfig.f_pending_admin 1"),
    "H4": ("update_config ignores paused",
           "  if tPaused == 1 then",
           "  if tPaused == 2 then"),
}


def main():
    if sys.argv[1:] == ["--list"]:
        for k, (what, _, _) in MUTANTS.items():
            print(f"{TARGET[k]}\t{k}\t{'unseen' if k in UNSEEN else 'seen'}\t{what}")
        return
    if len(sys.argv) != 4 or sys.argv[1] not in MUTANTS:
        raise SystemExit(__doc__)
    _, a, b = MUTANTS[sys.argv[1]]
    src = open(sys.argv[2]).read()
    if src.count(a) != 1:
        raise SystemExit(f"{sys.argv[1]}: the line to change is not in {sys.argv[2]} exactly once")
    open(sys.argv[3], "w").write(src.replace(a, b))


if __name__ == "__main__":
    main()
