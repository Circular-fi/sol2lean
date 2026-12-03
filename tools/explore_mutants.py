#!/usr/bin/env python3
"""The explorer's detection test (docs/explore/REPORT.md): four bugs, each in an instruction of
orrery that its mainnet history never runs, put into an agent's port.

Usage: explore_mutants.py <M1|M2|M3|M4> <Handlers.lean> <out.lean>
       explore_mutants.py --list
"""
import sys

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
}


def main():
    if sys.argv[1:] == ["--list"]:
        for k, (what, _, _) in MUTANTS.items():
            print(f"{k}\t{what}")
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
