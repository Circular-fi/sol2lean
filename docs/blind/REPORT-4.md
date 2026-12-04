# Blind trial 4 — bootstrap-bond

Trials 1 to 3 ([REPORT.md](REPORT.md), [REPORT-2.md](REPORT-2.md), [REPORT-3.md](REPORT-3.md))
ported four deployed programs blind. All twelve runs passed. In trial 3, all three agents had to
write their own 256-bit arithmetic, and one found `div128` slow. This trial closes that gap first
([The library](#the-library-sol2leanu256)). It then takes a program that was upgraded during its
history, so its first transactions ran another version than the one deployed today.

The protocol is unchanged:

- the only oracle is the program's own mainnet history, replayed with adversarial variants;
- three agents, each in an isolated workspace, write `Handlers.lean` and nothing else;
- one gate, `./check.sh`, which the agents run themselves;
- an independent re-check in a fresh workspace, then the final state of every account the program
  owns, compared with mainnet today.

The explorer ([docs/explore/REPORT.md](../explore/REPORT.md)) was frozen at commit `8b2ac3f`, its
v2 from trial 3, before this project looked at the program. `harness/src/explore.rs` did not change
during the trial.

## Verdict

**3 / 3 agent runs produced a program equal to the deployed one on the whole history, each on
its first gate run.** Each run:

- matches the original on 117 / 129 transactions and 4 762 / 4 762 variants. The other 12
  transactions are the documented `cu-budget` gap;
- passed the independent re-check in a fresh workspace;
- leaves the 113 accounts the program owns identical to mainnet today.

All three used the new 256-bit library: `mul128x128` for the checked 128 × 128 products, and
`div128` for the quotients.

- **The history checks 7 of the 10 instructions.** `claim_rewards` and `set_pause` never run.
  `initialize_config` runs only on the first version, which the replay does not compare.
- **The frozen explorer reaches 1 of those 3 (`set_pause`).** Each port matches the original on its
  2 169 calls. `claim_rewards`, the instruction that pays out, is never made to succeed: its
  success path is checked by nothing but the agents' reading of the Rust.
- **The upgrade needed a new replay rule (29).** Without it, the history replays on today's ELF,
  and the final state matches on 12 of 113 accounts. The gate would have been unusable.

## The program

| | bootstrap-bond |
|---|---|
| Program | `4dgQ3H3XPWFh56h1AdZCzYt1WNfnD5R94d2pgTFx1jA6` |
| Source | [BootstrapToken/bootstrap-bond-program](https://github.com/BootstrapToken/bootstrap-bond-program) @ `2a52dc5`, MIT, `programs/bootstrap_bond_program` |
| Anchor | 0.31.1 (profile 0.32) |
| Instructions | 10 |
| Deployed ELF | 556 808 B (the version before the upgrade: 550 848 B) |
| History | 153 transactions, 2026-05-16 → 2026-08-08; none since |

The deployed ELF's hash equals OtterSec's verified build of the commit above. The program has no
third-party code.

It lets holders of the Bootstrap token lock it for 1 to 365 whole days:

- **`create_bond`** moves the principal into a vault and records the bond: its amount, its duration
  and its weight, the amount times the integer square root of the duration.
- **`activate_bond`** makes a bond reward-eligible once its activation epoch has come (an epoch is
  a day, `unix_timestamp / 86 400`) and the reward accounting has reached it.
- **`bootstrap_treasury`**: anyone adds tokens to the treasury.
- **`flush_epoch`** brings the reward accounting up to date, one day at a time: each day, 0.19 % of
  the treasury vault drips into the rewards, shared by weight (`u128` products and quotients).
- **`claim_rewards`** pays a bond's accrued rewards.
- **`withdraw_bond`** returns the principal. Before maturity, a penalty that decays from 40 % to
  10 % goes to the treasury. **`settle_mature_bond`** settles a matured bond.
- **Admin:** `initialize_config`, `set_pause`, and `migrate_treasury_drip_rate`, which moves the
  drip rate from its first value to the current one. It ran once, after the upgrade.

The history runs `flush_epoch` 84 times, `create_bond` 16, `bootstrap_treasury` 11,
`activate_bond` 9, `withdraw_bond` 8, and `initialize_config`, `settle_mature_bond` and
`migrate_treasury_drip_rate` once each. `claim_rewards` and `set_pause` never run.

The program was deployed at slot 420 180 449 (2026-05-16) and upgraded at slot 420 471 288
(2026-05-18). 21 transactions ran on the first version, among them `initialize_config` and 8
`create_bond`.

## What the toolchain needed first

### The replay: earlier versions (rule 29)

The replay ran today's ELF on the whole history. Here that is wrong for the 21 transactions before
the upgrade. On today's ELF:

- 3 `withdraw_bond` failed (`3012`) where they had succeeded;
- the state they left drifted from the chain's: token balances 49 / 150, final state 12 / 113.

The first version is no longer on chain, but the transactions that wrote it are.
`capture.py earlier-elf` rebuilds it from its loader buffer:

- the buffer's `CreateAccount` gives its size;
- its 602 `Write` instructions, applied in order up to the deployment that consumed the buffer,
  give its bytes (550 848, sha256 `8eb73302…`).

The replay (`--earlier`) runs the transactions before the upgrade on that version, on both sides,
without variants or skeleton. They rebuild the state, are counted apart, and are not compared. The
current version takes over at the upgrade
([docs/phase1/REPORT.md](../phase1/REPORT.md), rule 29). With the rule, A = A gives:

- the 21 earlier transactions: fidelity, lamports and token balances 21 / 21;
- then 129 / 129 transactions compared; 4 762 / 4 762 variants;
- fidelity 129 / 129; token balances 129 / 129;
- final state 113 / 113.

The other 3 transactions are the deployments themselves.

The public endpoint serves `getTransaction` at 10 calls per 10 seconds, and a refused call still
counts. The capture now waits for the `Retry-After` it is given, and rebuilds a buffer with 3 calls
in flight, one starting every 1.05 seconds: about 40 transactions a minute.

ncn-snapshot's history (trial 2) also deploys it three times. Its two earlier versions, rebuilt
the same way (353 and 363 writes), change nothing that matters: 19 transactions run on them
(fidelity and token balances 19 / 19; 2 lamport misses, both from stubbed programs), then
4 454 / 4 454, and the final state stays 540 / 540. Today's ELF already reproduces those 19, so
its versioned corpus keeps comparing them, without the rule. `scripts/blind.sh capture` now
records the earlier versions of any program it captures.

### The generator

The generator refused one construct of this program, in 45 checks: the fields of an SPL token
account or mint in a constraint. Examples are `vault.mint == config.bootstrap_token_mint`,
`vault.to_account_info().owner == &config.bootstrap_token_program` and `mint.decimals`. They now
read spl's layout:

- a token account's `mint` (byte 0), `owner` (32), `amount` (64) and `delegated_amount` (121);
- a mint's `supply` (36) and `decimals` (44);
- `to_account_info().owner`: the program that owns the account.

The generator gives the same Lean as before for every other program.

### The library: `Sol2Lean.U256`

All three agents of trial 3 wrote 256-bit products and divisions themselves, and run 3 found that
`div128` always ran 128 steps. `Sol2Lean.U256` now provides them:

- `mul128x128`: the 256-bit product of two `u128`;
- `div256`: quotient and remainder of two 256-bit values. A zero divisor panics, as in Rust;
- `u256Add`, `u256Sub` (with carry and borrow), `u256Shl`, `u256Shr`, `u256Lt`, `u256Words`;
- `divRem128`, `div128`, `mulDiv128`, moved from `Sol2Lean.U128`.

The divisions are Knuth's algorithm D on 64-bit words. sBPF divides only 64-bit values, so each
128 / 64 step works on 32-bit halves (Hacker's Delight's `divlu`).

A probe program (`Ports.U256Probe`) runs every function against `num-bigint`, in CI
(`harness/tests/u256_probe.rs`):

- 25 054 transactions, random and edge values;
- 3 000 divisions built to take the rare add-back step, which Python confirms they all do, 1 494
  in the top step;
- the four-word case of Orca's old division ([REPORT-3](REPORT-3.md#limits)), and zero divisors.

Median compute units, including about 250 for the probe itself:

| | CU |
|---|---|
| `mul128x128` | 478 |
| `div256` | 1 138 (at most 1 867) |
| `divRem128` | 361 |
| `mulDiv128` | 770 |

On token-swap, the hand port that uses `div128`, successful steps went from a median of 0.90 to
0.75 of the original's compute units ([docs/phase0/REPORT.md](../phase0/REPORT.md)).

The brief describes the module, and warns that a Rust 256-bit algorithm can panic or round where
exact arithmetic does not.

### The skeleton

The generated skeleton (268 checks, 0 holes, 64 176 B) passes the whole history:

- 117 / 129 transactions, plus 12 `cu-budget` ones;
- 4 762 / 4 762 variants.

The 12 are spam transactions that call the program with short data under a small compute budget,
the gap documented in trial 2. In 110 transactions the skeleton reaches its handler sentinel. In 19
it stops in validation, as the original does.

## The agents

| Run | Gate runs | Agent time / tokens | Handler lines | CU / original, median | ELF |
|---|---|---|---|---|---|
| 1 | **1** | 11.0 min / 229 k | 686 | 0.53 | 97 168 B |
| 2 | **1** | 10.2 min / 220 k | 695 | 0.54 | 98 904 B |
| 3 | **1** | 10.6 min / 242 k | 679 | 0.54 | 97 840 B |

Each run:

- matches the original on 117 / 129 transactions (plus 12 `cu-budget`) and 4 762 / 4 762
  variants;
- passed the independent re-check in a fresh workspace, with only `Handlers.lean` changed;
- leaves the 113 accounts the program owns identical to mainnet today.

The ports use about half the original's compute units: from 0.49 (`idl:Write`) to 0.85
(`activate_bond`), by instruction, with `flush_epoch` at 0.53 to 0.54.

From their reports, the hard parts were:

- **Epoch buckets.** The program keeps one account per day (`EpochBucket`), passed as an
  `UncheckedAccount`. The Rust derives it, creates it through the System program, checks it and
  writes it itself. The generated code has no record for such an account. Each agent rebuilt
  `load_or_create_epoch_bucket` and `load_epoch_bucket` in the Rust's order of checks:
  1. the address, then `EpochBucketMismatch`;
  2. creation when the account has no data, signed by its address;
  3. the owner;
  4. Anchor's `try_deserialize`: data under 8 bytes (3001), a wrong discriminator (3002), then the
     body;
  5. the stored epoch.

  All three found that the generated `EpochBucket.exit` writes a record back exactly as Anchor's
  `try_serialize` does, and saved the buckets with it.
- **Checked `u128` arithmetic.** Weights, the reward accumulator and the reward debt are `u128`,
  with `checked_add`, `checked_sub`, `checked_mul` and `checked_div` that fail with the program's
  own errors (`MathOverflow`, `InvalidWeightState`, `PendingRewardsOverflow`). Each agent wrote
  checked add and subtract on 16-byte values. For `weight × accumulator / precision`, each used
  `mul128x128`, failed when the high 128 bits are not zero, then divided with `div128`.
- **Signed day numbers.** An epoch is `unix_timestamp / 86 400`, rounded down for negative times
  (`(t − 86 399) / 86 400`, which can overflow). The early-exit penalty works on `i64`, with
  saturating subtraction and `i64 as u128`. The agents reproduced both bit for bit with the
  library's signed comparisons.
- **The compiler.** Twelve parameters at most: runs 1 and 3 packed the vault-transfer context into
  a stack buffer. Every value read in its own statement, branches in small helpers: lean-svm
  accepted each port the first time.

Run 1 ported `integer_sqrt` as the Rust's Newton loop. Run 2 used the library's `isqrt128`. The
two agree on every `u16`, the type of the duration it takes.

## Beyond the history: the explorer

On the original against itself, the frozen explorer compares 2 169 calls, with 0 divergences: its
probes, and the variants and state perturbations of each one that succeeds.

| Instruction | History | Probes | Succeeded | Deepest failure |
|---|---|---|---|---|
| `initialize_config` | 1 (first version) | 70 | no | the config exists (`Custom(0)`) |
| `set_pause` | 0 | 28 | **yes** | |
| `migrate_treasury_drip_rate` | 1 | 26 | no | `TreasuryDripRateMigrationNotNeeded` |
| `create_bond` | 16 | 172 | yes | |
| `activate_bond` | 9 | 211 | no | `BondAlreadyRewardEligible` |
| `bootstrap_treasury` | 11 | 6 | yes | |
| `flush_epoch` | 84 | 190 | no | `AccountingAlreadyCurrent` |
| `claim_rewards` | 0 | 300 | no | `InvalidBondStatus` |
| `settle_mature_bond` | 1 | 300 | no | `InvalidBondStatus` |
| `withdraw_bond` | 8 | 300 | yes | |

It makes 4 of the 10 succeed, and 1 of the 2 the history never runs. `claim_rewards` fails on
every call with `InvalidBondStatus`: no call gives it an active bond. `flush_epoch` and
`activate_bond` need a later day than the ones the state holds, and the explorer only tries those
and the second after each.

On each final port, it makes the same 2 169 calls, with 0 divergences.

This is the trial's measure of the explorer. Blind, it covers 1 of the 2 instructions the history
never runs, and not the one that pays out. Trial 3's improvements were generic, and they still
leave the explorer without a way to move the clock to a later day, which this program needs.

### After the trial: v3, not blind

The explorer's third version was then made on this program's original against itself, without
looking at the ports ([its report](../explore/REPORT.md#v3-on-bootstrap-bond-not-blind)). It
adds later days, a later instant first after a handler's error, and swaps of a whole account of
the same type with the accounts that follow it. It makes 7 of the 10 instructions succeed:
`flush_epoch`, `settle_mature_bond` and `claim_rewards` too. Each final port matches the original
on its 2 992 calls.

Three bugs put into run 1's `claim_rewards` pass the whole history (117 / 129 + 12 `cu-budget`).
v3 finds each one:

| Mutant | Explorer |
|---|---|
| B1: a matured bond is paid at the live accumulator, not at the one of its maturity | 4 divergences |
| B2: a bond withdrawn at maturity is accepted | 11 divergences |
| B3: the activation-epoch check is skipped | 6 divergences |

On the other programs, v3 keeps every instruction and every mutant v2 had. `activate_bond` still
fails ([why](../explore/REPORT.md#what-it-does-not-reach)).

## Regression

Every check of the project was re-run on the new replay, generator and library, with the same
results:

| Check | Results |
|---|---|
| Phases 0 and 2, the Anchor 0.29 profile | 0 divergences, as before; the generated Lean unchanged |
| Phase 1 (the Serum multisig) | 7 838 / 7 838 |
| The skeletons of the seven other blind targets | identical. lending-protocol, on its 76 cached Circular snapshots: 76 / 76, 8 380 / 8 380 variants |
| The versioned agent ports (truth-net round 2's run 1, orrery's and ncn-snapshot's three runs), and walien-pool's three | the same history, variants and final state. walien-pool's run 1 uses `div128`, now algorithm D. With the explorer, walien-pool's three: 2 859 calls each, 0 divergences |
| The explorer's mutants | still found: orrery's M1 to M4, the multisig's SM2, SM8, SM11, SM13 and SM16 |
| `scripts/verify.sh` | every deployed ELF and the rebuilt first version against their hashes; every stored signature |
| `cargo clippy` (harness, generator) | no new warning |

## What the agents reported missing

| Gap | Runs | Status |
|---|---|---|
| No `tryDeserialize` for an `UncheckedAccount` of the program's own type: Anchor's checks (3001, 3002, 3003) before the body | 1, 2, 3 | fixed after the trial: the generator writes `T.tryDeserialize` for every account type. In run 1 in place of its own checks, the history and every variant still match |
| The brief does not say that `T.exit acc rec` is Anchor's `try_serialize`, usable on any account | 2, 3 (run 1 found it too) | fixed after the trial: the brief says it |
| No checked `u128` add, subtract, multiply or divide that fails with a chosen error | 1, 2, 3 | fixed after the trial: `add128Or` … `div128Or`, and `add128Chk` … `div128Chk` that panic. With the `i64` division below, the probe compares them with Rust's own on 75 838 calls, errors and panics included |
| No signed `i64` division (rounding toward zero, or down) | 2 | fixed after the trial: `divChkI64`, `remChkI64`, `divOrI64`, `remOrI64`, `divEuclidI64`, `remEuclidI64` |
| The brief does not say which instructions the history never runs, so which handlers only a careful reading covers | 1 | fixed after the trial: `prepare.py` counts each instruction in the compared history and names those it never runs |
| The gate's report gives no detail of the transactions a known gap explains | 3 | fixed after the trial: the replay keeps each one (`known_gap_runs`), and the gate lists them with both results |

None reported anything wrong in the brief or the library. None lacked 256-bit arithmetic.

## Limits

- **The gate covers 7 of the 10 instructions.** `claim_rewards`, `set_pause` and
  `initialize_config` are covered by nothing but the agents' reading of the Rust, and the frozen
  explorer adds `set_pause`. All three agents said so in their reports.
- **During the trial, `claim_rewards` was never run successfully, by anyone.** It shares its
  helpers (reward settlement, epoch buckets, vault transfers) with `withdraw_bond` and
  `settle_mature_bond`, which the history runs 5 times and once. That is an argument, not a test.
  After the trial, the explorer's v3 runs it, and the three ports match the original there. That
  is A = B, not chain truth: nobody has claimed on mainnet.
- **The transactions before the upgrade are not compared.** They rebuild the state on both sides,
  on the first version. The port implements the current one.
- **The first version is rebuilt, not read.** No account holds it any more. Its bytes come from the
  602 `Write` instructions to its buffer, as the public endpoint served them. Those transactions
  are not kept with the corpus, and their signatures are not checked. The 21 transactions it ran
  all reproduce the chain (fidelity, lamports, token balances).
- **There is no chain truth for the explorer's calls, only A = B.**
- **Blindness.** Nothing in this project had touched this program. Its repository is public, so
  the model may have seen it.
- **Compute cost is not equivalence.** The ports use 53 % to 54 % of the original's compute units
  (medians).
- **One operator.** One session ran the whole trial, and wrote the library it tests.

## Reproduce

```sh
source scripts/env.sh
scripts/blind.sh setup bootstrap-bond 4dgQ3H3XPWFh56h1AdZCzYt1WNfnD5R94d2pgTFx1jA6 \
  https://github.com/BootstrapToken/bootstrap-bond-program 2a52dc5f42c42db809fe0df6e539303df7b133f1 \
  programs/bootstrap_bond_program BootstrapBond
scripts/blind.sh capture bootstrap-bond   # or: scripts/setup.sh expands the versioned capture
scripts/blind.sh replay bootstrap-bond
scripts/blind.sh skeleton bootstrap-bond
scripts/blind.sh prepare bootstrap-bond 3 # then one agent per workspace
scripts/blind.sh evaluate bootstrap-bond 3
EXPLORE_SELF=1 scripts/blind.sh explore bootstrap-bond   # the original against itself
```

The explorer on a port: copy its `Handlers.lean` into `ports/Gen/BootstrapBond/`, then
`scripts/blind.sh explore bootstrap-bond`. The frozen explorer is `harness/` at `8b2ac3f`.
