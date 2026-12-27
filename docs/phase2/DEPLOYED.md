# Generated validation against deployed programs

[COVERAGE](../COVERAGE.md) counts the published programs the generator accepts. Accepting proves
little: the Lean compiles, and nothing says that it does what the program on mainnet does. This report
compares the two, on programs of that sample that nobody had compared before.

**One program showed a mistake of the generator**, [now corrected](#what-it-found). Since then, the 40 programs
give no divergence: on their 3,930 mainnet transactions, 350,607 variants of these and 130,687
invented calls, the validation written by the generator gives the answer of the deployed ELF, but for two known
gaps (`cu-budget`, `rust-heap`).

What was compared is the validation: the accounts, their constraints, the arguments, the dispatch, the IDL and event
instructions. The handlers are not translated by the generator and are not part of this.

## The sample

COVERAGE's sample holds the source of 261 programs, 195 of them accepted. For 65 of these, OtterSec's
registry names a program on mainnet whose source, at the verified commit, is the one at hand. They were taken
from the shortest history up, as the public RPC allows about one transaction a second: 40 programs,
from 1 to 489 transactions sent to the program.

Taking the shortest histories first has a cost: these are young or little used programs. Their
own transactions run few of their instructions, hence the invented calls below.

Four programs needed an answer that their source does not hold:

| Program | What was missing | Given |
| --- | --- | --- |
| `svex_sale` | the deployed build has the feature `mainnet`, which changes an address. Without it, 1 account check diverges | `--features mainnet` |
| `aaped_launch`, `lending_protocol` | whether a dependency turns on anchor-lang's `event-cpi`; the generator asks | `--event-cpi off` |
| `lockedin` | a `constraint = names_upgrade_authority(…)`, a function the generator does not translate: a hole | written by hand |

## What it found

`duster` (`5bNbw7Rc`) diverged on its first conversion. One of its accounts is declared
`address = anchor_lang::solana_program::sysvar::instructions::ID`, and the program has a module of its own
named `instructions`. The generator took the path for one of the program's, and compared the account with a
constant `ID` that belongs to another module: every `begin_convert` was refused.

The Lean compiled, and the model was right: neither the coverage count nor a reading of the refusals could show it.
A path that starts at another crate now never names an item of the program. The same mistake
was possible for a constant and for an enum's variant; those are refused when the generator does not know the value.
Of the 382 models at hand (published programs, ports, cases), `duster`'s is the only one whose code changed.
`gen/cases/known_names` holds the case.

## The comparison

For each program, as `./sol2lean port <program id>` does:

1. The whole history is captured and replayed on the deployed ELF alone. 2,387 of the 3,930
   transactions end as they did on chain. The others mostly come from the programs that were upgraded
   (23 of the 40): today's ELF runs their whole history, and answers the calls of its
   earlier versions in its own way. Both sides still run from the same state, so the comparison holds, but it can
   say less: when today's ELF refuses the first `initialize`, nothing that follows has its accounts. That is the
   whole history of `lending_protocol`: its 461 transactions stop early, and only the invented calls go further.
2. The generated validation, with a sentinel in place of the handlers, replays the same transactions
   ([the rule](REPORT.md#the-skeleton-differential)). 2,602 transactions get past it. The others stop
   at a check, the same on both sides: they compare the checks up to that one.
3. Every [variant family](REPORT.md#variants-harnesssrcvariantsrs) runs on every one of these transactions.
4. The [explorer](../explore/REPORT.md#against-a-generated-skeleton) builds calls to every instruction.

The generated programs have since learned to [log their errors as Anchor does](REPORT.md#what-a-failure-logs). The 40 were
generated and compared again with these lines (`--errors exact`), on the same transactions, variants and invented calls:
the same lines everywhere, 0 divergence. The table is that of the first comparison. One transaction of `shorthusk_vesting`
went from `cu-budget` to equal: writing its line, the port runs out of units too.

| Program | Anchor | Transactions | Equal | Past the validation | `cu-budget` | Variants | Invented calls | Instructions past the validation | Divergences |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `6qCMTDJW` devsale | 1.2.2 | 1 | 1 | 0 |  | 1 | 1,098 | 8 / 8 | 0 |
| `Gt1duB4b` tidex6_verifier_v2 | 1.0.0 | 1 | 1 | 0 |  | 1 | 1,103 | 5 / 5 | 0 |
| `2pj5jTme` cbob_vault_gov | 0.31.1 | 2 | 2 | 1 |  | 32 | 649 | 4 / 4 | 0 |
| `C9NtyYCu` passback | 0.32.1 | 5 | 5 | 4 |  | 95 | 2,136 | 11 / 11 | 0 |
| `HYfg5mj6` svex_sale | 1.1.2 | 10 | 10 | 10 |  | 693 | 1,212 | 6 / 6 | 0 |
| `Eco4xFjX` aggregator_prover | 1.2.2 | 12 | 12 | 9 |  | 447 | 297 | 3 / 3 | 0 |
| `EMs5GHLJ` lockedin | 0.30.1 | 13 | 13 | 12 |  | 1,160 | 1,318 | 6 / 6 | 0 |
| `9fjiagKZ` transfer_gate | 0.31.1 | 13 | 13 | 8 |  | 397 | 166 | 1 / 1 | 0 |
| `FUjkkUVK` dividends | 0.32.1 | 14 | 14 | 0 |  | 90 | 3,326 | 2 / 7 | 0 |
| `BenqJ8z7` holdnow | 1.2.2 | 14 | 14 | 11 |  | 810 | 7,201 | 14 / 15 | 0 |
| `SauRx3x2` sbt_project | 0.31.1 | 15 | 15 | 11 |  | 160 | 259 | 2 / 2 | 0 |
| `FUAYEMXu` collection_coin_curve_v2 | 0.32.1 | 18 | 12 | 10 | 6 | 587 | 1,885 | 7 / 7 | 0 |
| `7YNA5pg5` pangea_fastbridge | 0.30.1 | 20 | 20 | 13 |  | 718 | 5,430 | 17 / 18 | 0 |
| `LongtNv8` uplong_vault | 0.31.2 | 23 | 23 | 22 |  | 760 | 2,081 | 10 / 10 | 0 |
| `GrA1LdMT` grail_grove | 0.32.2 | 24 | 24 | 1 |  | 549 | 2,951 | 6 / 8 | 0 |
| `B2RFzpck` burn | 1.0.2 | 26 | 26 | 23 |  | 1,361 | 1,059 | 8 / 8 | 0 |
| `Aa9CbHs9` etop_escrow | 0.32.1 | 33 | 28 | 1 | 5 | 441 | 4,803 | 21 / 22 | 0 |
| `6hKr9jCZ` loot_king | 0.32.1 | 36 | 28 | 18 | 8 | 511 | 1,787 | 7 / 7 | 0 |
| `VestF59g` shorthusk_vesting | 0.31.1 | 37 | 26 | 2 | 11 | 336 | 2,203 | 17 / 17 | 0 |
| `14ndgn3y` sovereign_registry | 0.32.1 | 39 | 28 | 3 | 11 | 440 | 4,248 | 17 / 19 | 0 |
| `6X57YpXA` f_nft | 0.31.1 | 41 | 34 | 24 | 7 | 2,319 | 7,500 | 16 / 18 | 0 |
| `2s7V6oGM` a2m_campaign_vault | 0.32.1 | 47 | 34 | 21 | 13 | 1,859 | 2,768 | 8 / 8 | 0 |
| `J6oeUYbG` sol_shop_escrow | 0.32.1 | 55 | 47 | 41 | 8 | 2,014 | 2,462 | 7 / 7 | 0 |
| `9Gv5FLbN` alphabros_router | 1.2.0 | 62 | 62 | 7 |  | 4,725 | 2,485 | 10 / 11 | 0 |
| `6KsN58MT` access_controller | 0.29.0 | 76 | 63 | 55 | 13 | 1,382 | 500 | 5 / 5 | 0 |
| `BUzLPyNS` contest | 0.32.1 | 77 | 65 | 49 | 12 | 5,052 | 1,915 | 6 / 6 | 0 |
| `FirstEdi` marketing_vault | 0.30.1 | 81 | 73 | 64 | 8 | 1,425 | 3,875 | 8 / 9 | 0 |
| `DBc9SEQg` aaped_launch | 0.32.1 | 92 | 92 | 80 |  | 7,246 | 10,887 | 13 / 18 | 0 |
| `MAC1H4Fi` access_control | 0.30.1 | 109 | 98 | 93 | 11 | 8,845 | 1,020 | 6 / 6 | 0 |
| `2CYqD1rA` s_executor | 1.2.2 | 116 | 116 | 113 |  | 18,350 | 1,956 | 5 / 5 | 0 |
| `CJk8npPj` agx_ecosystem | 0.29.0 | 130 | 130 | 126 |  | 5,980 | 6,192 | 14 / 14 | 0 |
| `EconFom4` layerzero_prover | 1.2.2 | 130 | 130 | 125 |  | 10,618 | 1,726 | 12 / 12 | 0 |
| `8XJfG4mH` a2a_swap | 0.32.1 | 136 | 126 | 118 | 10 | 9,910 | 3,693 | 5 / 6 | 0 |
| `Lom9TMiP` asset_router | 0.31.1 | 161 | 151 | 99 | 10 | 9,865 | 5,765 | 20 / 22 | 0 |
| `5bNbw7Rc` duster | 0.31.1 | 278 | 278 | 277 |  | 41,359 | 3,700 | 8 / 8 | 0 |
| `DXxCKeae` setto_payment | 0.32.1 | 337 | 324 | 0 | 13 | 19,150 | 2,376 | 13 / 13 | 0 |
| `CaWcaw5Y` thugz_swap | 1.1.2 | 341 | 341 | 333 |  | 88,196 | 2,760 | 7 / 7 | 0 |
| `AnseMvrD` ansem_buyback | 0.31.1 | 355 | 355 | 349 |  | 34,884 | 562 | 5 / 5 | 0 |
| `LendVMyb` lending_protocol | 1.1.2 | 461 | 452 | 0 | 9 | 42,333 | 12,483 | 22 / 27 | 0 |
| `zauthsTe` zauth_staking | 0.30.1 | 489 | 471 | 469 | 18 | 25,506 | 10,850 | 29 / 30 | 0 |
| **40 programs** | | **3,930** | **3,757** | **2,602** | **173** | **350,607** | **130,687** | **391 / 421** | **0** |

- `cu-budget`: the original ran out of compute units, and the generated validation, which needs fewer, went on to
  its own error. 173 transactions, all from one scanner that sends programs truncated data with a budget of about
  1,000 units. Both sides fail.
- `rust-heap`: an argument too long for Rust's 32 KiB heap makes the original abort where the port says
  that the data is invalid. Both fail. 836 variants and 115 invented calls, counted as neither
  equal nor divergent.

## How far the calls go

A comparison that never gets past the first account proves nothing about the last. Of the 421 instructions:

| Instructions | |
| --- | --- |
| 199 | a call succeeds on the original, handler included |
| 90 | a call gets past the validation; the handler refuses it |
| 102 | a call gets past the validation, with accounts made up |
| 30 | no call gets past the validation; its first checks only are compared |

## Would a mistake show?

A comparison that finds nothing may also see nothing. So a generated check is removed, the comparison runs again, and it should
now find a difference. The checks were drawn at random among those of 34 of the programs:

| Draw | Checks | Noticed |
| --- | --- | --- |
| first, used to improve the explorer | 90 | 40 before, 71 after |
| second, used too, before the last changes | 90 | 63 |
| third, drawn once the explorer was final | 100 | **80**: 49 by the explorer, 27 by the variants, 4 by the history alone |

Of the 20 that the third draw missed:

- 10 are in instructions that no call gets past, in eight programs: there, what comes after the first failing account is not compared.
- 6 cannot fail: a `mut` or a rent exemption that the `init` of the same instruction has already required.
- 4 could have been noticed, and were not: `Withdraw.payer`, a signer (`Gt1duB4b`); `Pay.treasury`, whose
  wrong mint another account's check refuses first (`C9NtyYCu`); the seeds of `Contribute.platform` (`2s7V6oGM`);
  the `constraint` of `Initialize.program_data` (`GrA1LdMT`).

## What this does not say

- Nothing about handlers, which are written by an agent or by hand and tested on their own
  ([blind trials](../blind/REPORT.md)).
- A state made up by the explorer is one that both validations agree on, not one that mainnet can hold.
- Accounts of other programs hold today's bytes, not those of the time (rule 30 of the
  [phase-1 report](../phase1/REPORT.md)).
- The 40 programs are accepted ones. The 66 that the generator refuses are in COVERAGE.

## Reproduce

[`deployed.json`](deployed.json) holds each program's id, repository, commit, options and results.

```sh
./sol2lean port <program id>            # with the options of the table; the comparison is its last step
python3 -I tools/check_mutants.py gen/models/<name>.json <Module> replay:<args.json>:<profile> out.json --sample 100:3
```

`lockedin`'s hole, `names_upgrade_authority`: the account is the program's data, and its upgrade authority is the admin.

```lean
@[noinline] def holeInitConfigProgramData0 (ctx progId : Ptr) : SolanaM Bool := do
  let acc ← loadU64 ctx CtxInitConfig.program_data
  if !(← isUpgradeableLoaderKey (AccountView.ownerPtr acc)) then return false
  let dp := AccountView.dataPtr acc
  if (← AccountView.dataLen acc) < 45 then return false
  if (← loadU32 dp 0) != 3 then return false
  if (← loadU8 dp 12) != 1 then return false
  pubkeyEq (dp + 13) (AccountView.keyPtr (← loadU64 ctx CtxInitConfig.admin))
```
