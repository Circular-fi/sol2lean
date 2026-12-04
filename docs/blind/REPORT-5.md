# Blind trial 5 — holderscan-dca

Trials 1 to 4 ([REPORT.md](REPORT.md), [REPORT-2.md](REPORT-2.md), [REPORT-3.md](REPORT-3.md),
[REPORT-4.md](REPORT-4.md)) ported five deployed programs blind. All fifteen runs passed. This
trial takes three things none of them had:

- **Anchor 1.0.** The generator's `1.2` profile came from 1.2.2, the version this project compiles
  with. This program was compiled with 1.0.0.
- **A program in use.** A keeper calls it every few hours, during the trial too.
- **A long history:** 3 253 transactions, twenty times trial 4's.

The protocol is unchanged:

- the only oracle is the program's own mainnet history, replayed with adversarial variants;
- three agents, each in an isolated workspace, write `Handlers.lean` and nothing else;
- one gate, `./check.sh`, which the agents run themselves;
- an independent re-check in a fresh workspace, then the final state of every account the program
  owns, compared with mainnet.

The explorer ([docs/explore/REPORT.md](../explore/REPORT.md)) was frozen at commit `7a79d7b`, its
v3 from trial 4, before this project looked at the program. `harness/src/explore.rs` did not change
during the trial.

## Verdict

**3 / 3 agent runs produced a program equal to the deployed one on the whole history, each on
its first gate run.** Each run:

- matches the original on 3 101 / 3 114 transactions and 337 467 / 337 467 variants. The other 13
  transactions are the documented `cu-budget` gap;
- passed the independent re-check in a fresh workspace;
- leaves the 146 accounts the program owns identical to mainnet's, as of the snapshot.

- **The history checks 4 of the 8 instructions**, the four the program exists for. The admin
  instructions are not checked: `update_config`, `propose_admin` and `accept_admin` never run, and
  `initialize_config` runs only on the first version, which the replay does not compare.
- **The frozen explorer makes all 3 that never run succeed.** Each port matches the original on
  its 1 764 calls.
- **It finds 2 of 4 bugs put into them, blind.** Four bugs went into run 1's admin instructions;
  each still matches the whole history. The explorer finds the two that a successful call shows
  (`accept_admin` leaving the pending admin, `update_config` ignoring `paused`). It misses the two
  that need a call it does not make: one where the original fails on `update_config`'s last check,
  and one that changes two arguments at once.
- **Anchor 1.0 is not 1.2.2.** Comparing the sources of six 1.x releases found six differences in
  what the generator emits. The skeleton found a seventh, which the changelogs do not mention:
  1.0.0 and 1.0.1 do not check the key of a `Program<System>` account.

## The program

| | holderscan-dca |
|---|---|
| Program | `2k7JFjY617MMCsshPMpRkYxR4Cx1gALPeFgNpfvCg4G5` |
| Source | [HolderScan/holderscan-dca](https://github.com/HolderScan/holderscan-dca) @ `fc29044`, Apache-2.0, `programs/holderscan-dca` |
| Anchor | 1.0.0, from its `Cargo.lock` (profile 1.2, with the 1.0 flags) |
| Instructions | 8 |
| Deployed ELF | 334 176 B (the three versions before: 333 224, 332 744 and 333 240 B) |
| History | 3 253 transactions, 2026-04-22 → 2026-12-04, and still in use |

The deployed ELF's hash equals OtterSec's verified build of the tag `654ac0b`, which points to the
commit above. The program has no third-party code.

It is a dollar-cost-averaging service for wrapped SOL:

- **`create_order`**: the owner pays a total in wrapped SOL. A fee (basis points, with a minimum)
  goes to the fee vault, up front. The rest goes to an escrow token account, owned by an address of
  the program. The number of cycles and their frequency are protocol settings. The order's address
  is derived from a `created_at` argument, which must be within 60 seconds of the clock.
- **`execute_cycle`**: when a cycle is due, the keeper takes its share of the escrow to its own
  account. The swap and the payment of the output happen off chain. On the last cycle, what is
  left goes back to the owner, and the escrow and the order are closed.
- **`refund_cycle`**: the keeper gives a cycle back, after a failed swap.
- **`cancel_order`**: the owner takes the escrow back and closes the order.
- **Admin:** `initialize_config`, `update_config`, and a two-step change of admin,
  `propose_admin` then `accept_admin`.

The compared history runs `execute_cycle` 5 780 times, in 2 952 transactions of up to five
calls; `create_order` 139 times; `refund_cycle` 11 times, in 6 transactions; `cancel_order` 3
times. One transaction does not run any of its instructions (`cpi-only`), and 13 call it with short
data. The admin instructions never run on the current version.

The program was deployed at slot 414 995 043 (2026-04-22) and upgraded three times, the last at
slot 417 207 604 (2026-05-03). 134 transactions ran on the three earlier versions, among them
`initialize_config`.

## What the toolchain needed first

### Anchor 1.0

The generator refused the program. Its `1.2` profile had been derived from 1.2.2 and applied to
every 1.x. The library's `init` of a token account creates it as 0.32 does, not as 1.2.2 does, so
the `1.2` profile refused it. Rather than allow it for 1.0 on trust, the sources of 1.0.0,
1.0.3, 1.1.2, 1.2.0, 1.2.1 and 1.2.2 were compared, function by function, for what the generator
emits. The differences, and what changed, are in
[docs/phase2/REPORT.md](../phase2/REPORT.md#anchor-10121). In short:

- **The version is the one in the `Cargo.lock`.** `s2l-model` records it (`anchor_lock`) next to
  the `Cargo.toml`'s requirement. Without a lock, a 1.x requirement means 1.2.2.
- **Flags for 1.0 to 1.2.1**: account creation by transfer, allocate and assign (1.2.2 has one
  System instruction for it); a `zero` account under 8 bytes, a `realloc` and a `close` that panic
  on the versions where Rust panics; the token-account `init`, the same as 0.32.3's.
- **Two bugs in the profiles that existed**, which no program here reached: `realloc` used
  1.2.2's checks on 0.29 to 0.32, and `zero` in the `1.2` profile did not refuse the key of an
  earlier `zero` or `init` field.
- **Three constructs the generator refused or got wrong:**
  - `spl_token::native_mint::ID` (the `input_mint` must be wrapped SOL), and other `::ID` paths;
  - a `bool` field of a record in a constraint (`!config.paused`): the generated Lean compared a
    byte with a `Bool` and did not compile;
  - the `init` of a token account, above.

### `Program<System>` in Anchor 1.0.0 and 1.0.1

With those, the skeleton diverged on one variant family: `other-program` on `create_order`'s
System program account. The variant puts another executable program there. The skeleton refused
it in validation (`InvalidProgramId`). The original went on to its `init`, whose CPI then failed
(`MissingAccount`): the transaction no longer holds the System program.

In 1.0.0 and 1.0.1, `Program<T>` skips the key check when `T::id()` is `Pubkey::default()`. The
test was meant for `Program<()>`, "any program". The System program's id is `Pubkey::default()`,
so a `Program<System>` accepts any executable account. 1.0.2 split the two cases. Its changelog
does not say so, and the function-by-function comparison had passed over it, as a change to
`Program<()>` only.

For those two versions, the generator now checks only that the account is executable. The
skeleton then called the account passed for its `init`, and failed in that program. Rust's
`init` names the System program by its constant id, not by the account. The generated CPIs now do
the same, on a view whose key is the System id, and the skeleton fails as the original does.

On mainnet this changes nothing for the program's users: every CPI it makes names the System
program and the token program by their ids. It accepts a wrong account there, and does not call
it.

### A program in use

The final-state check compares the replay's last state with the accounts the program owns on
mainnet. Here a keeper runs `execute_cycle` in bursts, about every four hours. The first snapshot
was taken after a transaction the corpus did not have yet: 145 / 146 accounts.

The corpus and the snapshot are now taken in the same quiet window: the signatures are fetched
again, the capture completed, the snapshot taken, then the trial uses that snapshot
(`KEEP_SNAPSHOT=1`), not mainnet at the time of each check. A = A then gives:

- the 134 earlier transactions: fidelity 134 / 134, token balances 134 / 134, lamports 131 / 134;
- then 3 114 / 3 114 transactions compared;
- fidelity 3 114 / 3 114; token balances 3 114 / 3 114; lamports 3 113 / 3 114;
- final state 146 / 146.

The 4 lamport misses are explained by stubs. They are in transactions that do not run the
program's own instructions (`cpi-only`): a program the replay replaces with a no-op moves lamports
between two wallets.

### Earlier versions (rule 29)

The history starts eleven days before today's deployment. The three earlier versions are rebuilt
from their loader buffers ([REPORT-4](REPORT-4.md#the-replay-earlier-versions-rule-29)): 330,
329 and 330 `Write` instructions. The 134 transactions that ran on them rebuild the state on both
sides and are not compared.

### The skeleton

The generated skeleton (112 checks, 0 holes, 34 584 B) passes the whole history:

- 3 101 / 3 114 transactions, plus 13 `cu-budget` ones;
- 337 467 / 337 467 variants.

The 13 are spam transactions that call the program with short data under a small compute budget,
the gap documented in trial 2. In 3 100 transactions the skeleton reaches its handler sentinel. In
14 it stops in validation, as the original does.

## The agents

| Run | Gate runs | Agent time / tokens | Handler lines | CU / original, median | ELF |
|---|---|---|---|---|---|
| 1 | **1** | 7.5 min / 183 k | 293 | 0.60 | 55 008 B |
| 2 | **1** | 6.9 min / 169 k | 287 | 0.60 | 54 792 B |
| 3 | **1** | 6.8 min / 175 k | 278 | 0.60 | 55 000 B |

Each run:

- matches the original on 3 101 / 3 114 transactions (plus 13 `cu-budget`) and 337 467 / 337 467
  variants;
- passed the independent re-check in a fresh workspace, with only `Handlers.lean` changed;
- leaves the 146 accounts the program owns identical to mainnet's, as of the snapshot.

The compute units include the SPL Token program's, the same on both sides: by instruction, the
ports use 0.59 to 0.61 of the original's, and 0.79 on `create_order`, which also creates two
accounts.

From their reports, the parts that needed care:

- **`(created_at - now).abs() <= 60`.** The program is built with `overflow-checks = true`, so the
  subtraction panics on overflow, and so does `abs` of `i64::MIN`. The library's `absI64` is
  `unsigned_abs`, which does not. All three used `subChkI64`, then an explicit panic on
  `i64::MIN`.
- **The fee.** `compute_fee` multiplies in `u128`, divides by 10 000, then casts back with
  `as u64`, which keeps the low word. Runs 1 and 2 used `mul64x64` and `div128`, run 3
  `mulDiv128`; all three kept the low word.
- **Order of effects.** `refund_cycle` transfers before it checks `CycleOverRefund`.
  `execute_cycle` emits its event before the last cycle's steps: the escrow's balance read again
  after the transfer (the Rust's `reload()`), the rest to the owner, the escrow closed, then the
  order, with Anchor 1.0's `close`, which panics on an overflow.
- **`Option<Pubkey>` in the config.** `propose_admin` and `accept_admin` change `pending_admin`
  between `None` and `Some`, which moves every later field by 32 bytes. The generated
  `DcaConfig.exit` handles it; runs 2 and 3 checked that it does.
- **The four admin instructions**, which the gate does not check: each agent compared them with the
  Rust line by line, and said so.

## Beyond the history: the explorer

On the original against itself, the frozen explorer compares 1 764 calls, with 0 divergences: its
probes, and the variants and state perturbations of each one that succeeds.

| Instruction | History (all versions) | Probes | Succeeded | Deepest failure |
|---|---|---|---|---|
| `initialize_config` | 1 (first version) | 236 | no | the config exists (`Custom(0)`) |
| `update_config` | 0 | 127 | **yes** | |
| `propose_admin` | 0 | 15 | **yes** | |
| `accept_admin` | 0 | 66 | **yes** | |
| `create_order` | 145 | 300 | no | `InvalidCreatedAt` |
| `execute_cycle` | 5 942 | 192 | yes | |
| `refund_cycle` | 13 | 169 | yes | |
| `cancel_order` | 6 | 300 | yes | |

It makes 6 of the 8 succeed, and all 3 the history never runs. `initialize_config` fails as it
would on chain. `create_order` stops at its `created_at` check: the explorer sets the clock to the
state's times and later days, and takes its arguments from the history or the model. No call pairs
a `created_at` with a clock within 60 seconds of it. The history runs it 139 times.

On each final port, it makes the same 1 764 calls, with 0 divergences.

### Bugs the history cannot see

Four bugs went into run 1's admin instructions, one at a time, in the instructions the history
never runs. They were written after reading the explorer's report on the original, before any
run on a mutant, and were not changed after. Each one still matches the whole history (3 101 / 3 114 + 13
`cu-budget`).

| Mutant | Explorer |
|---|---|
| H1: `update_config` drops its last check, `min_total_in_amount >= default_num_cycles` | none |
| H2: `update_config` ignores a new `min_fee_lamports` given without a new `fee_bps` | none |
| H3: `accept_admin` leaves the pending admin in place | 18 divergences (the config account) |
| H4: `update_config` ignores `paused` | 2 divergences: a state perturbation pauses the program, the call unpauses it, B stays paused |

This is the first measure of the explorer on bugs put in blind: in trial 4, the bugs went in after
v3 had been made on that program.

- **H1** shows only when the original fails on the last check (`MinTotalBelowNumCycles`). None of
  the 127 calls to `update_config` does; 94 stop earlier, at `NumCyclesTooHigh`. A call one change
  away from a successful one would: a new `min_total_in_amount` of 1, one of the candidates. But
  the search ends a round at its third successful call, before it tries that one. The state
  perturbations of the successful call change the stored fields, which the call overwrites.
- **H2** shows only for a call that passes no new `fee_bps` and a new `min_fee_lamports` that
  differs from the stored one. That is two changes from the successful calls, and the search makes
  one at a time.

`scripts/explore-mutants.sh` reruns the four, with orrery's and bootstrap-bond's, and expects H1
and H2 to stay unseen.

## Regression

Every check of the project was re-run on the new profile, generator and library:

| Check | Results |
|---|---|
| Phases 0 and 2, the Anchor 0.29 profile | 0 divergences, as before; the generated Lean unchanged |
| Phase 1 (the Serum multisig) | 7 838 / 7 838 |
| The skeletons of the eight other blind targets | the same results. lending-protocol (on its 76 cached Circular snapshots: 76 / 76) and protected-reserve (268 / 268) pin Anchor 1.1.2: their `init` is now 1.1's, transfer, allocate and assign, and no transaction of theirs pre-funds an account |
| The versioned agent ports (truth-net round 2's run 1, the three runs of orrery, ncn-snapshot, walien-pool and bootstrap-bond) | the same history, variants and final state; with the explorer, the same calls, 0 divergences |
| The explorer's mutants | still found: orrery's M1 to M4, bootstrap-bond's B1 to B3, the multisig's SM2, SM8, SM11, SM13 and SM16 |
| The compiled programs | byte-identical, except those two skeletons |
| `Ports.U256Probe` | 81 872 transactions, `absChkI64` and `absOrI64` included, all as Rust |
| `scripts/verify.sh` | every deployed ELF and the rebuilt earlier versions against their hashes; every stored signature, 3 253 / 3 253 for this program |
| `cargo clippy` (harness, generator) | no new warning |

## What the agents reported missing

| Gap | Runs | Status |
|---|---|---|
| No panicking `i64::abs` (`overflow-checks`): `absI64` is `unsigned_abs`, easy to take for `.abs()` | 1, 3 (run 2 noted it as a difficulty) | fixed after the trial: `absChkI64` panics on `i64::MIN`, `absOrI64` is `checked_abs().ok_or(err)?`. The probe compares them with Rust's own on 6 034 calls, and the brief names them |
| `reload()`: a note that it reads the account live, and what it checks (the owner, the layout) | 2, 3 | fixed after the trial: the brief says what Anchor's `reload` checks, and when it can fail |
| The brief does not say that anchor-spl 1.0's token CPIs pass three account infos, without the token program's | 2 | no change: anchor-spl 0.32.3 and 1.0.0 pass the same three, as the `tok…` helpers do |

None reported anything wrong in the brief or the library, and none was blocked.

## Limits

- **The gate covers 4 of the 8 instructions.** The admin instructions are covered by the agents'
  reading of the Rust and by the explorer, which is A = B, not chain truth.
- **`create_order`'s `created_at` window is tested only by the history.** Every one of the 139
  calls passes it. Its two panics (`i64` overflow) are reached by no call.
- **The transactions before the last upgrade are not compared.** They rebuild the state on both
  sides, on the earlier versions. The port implements the current one.
- **The earlier versions are rebuilt, not read**, from 989 `Write` instructions as the public
  endpoint served them. Their transactions are not kept with the corpus.
- **The final state is that of one moment.** The program is in use: the snapshot is the one taken
  with the corpus, not mainnet at the time of each check.
- **Blindness.** Nothing in this project had touched this program. Its repository is public, so
  the model may have seen it.
- **Compute cost is not equivalence.**
- **One operator.** One session ran the whole trial, and wrote the generator changes it tests.

## Reproduce

```sh
source scripts/env.sh
scripts/blind.sh setup holderscan-dca 2k7JFjY617MMCsshPMpRkYxR4Cx1gALPeFgNpfvCg4G5 \
  https://github.com/HolderScan/holderscan-dca fc2904464c60540faf530cfa2842b1ddd3366630 \
  programs/holderscan-dca HolderScanDca
scripts/blind.sh capture holderscan-dca   # or: scripts/setup.sh expands the versioned capture
KEEP_SNAPSHOT=1 scripts/blind.sh replay holderscan-dca
KEEP_SNAPSHOT=1 scripts/blind.sh skeleton holderscan-dca
scripts/blind.sh prepare holderscan-dca 3 # then one agent per workspace
KEEP_SNAPSHOT=1 scripts/blind.sh evaluate holderscan-dca 3
EXPLORE_SELF=1 KEEP_SNAPSHOT=1 scripts/blind.sh explore holderscan-dca   # the original against itself
```

`KEEP_SNAPSHOT=1` compares the final state with the versioned snapshot, taken with the corpus.
Without it, the scripts fetch mainnet's state now, which has moved on. The explorer on a port: copy
its `Handlers.lean` into `ports/Gen/HolderScanDca/`, then `KEEP_SNAPSHOT=1 scripts/blind.sh
explore holderscan-dca`. The frozen explorer is `harness/` at `7a79d7b`.
