# Blind trial 2 — orrery and ncn-snapshot

The first blind trial ([REPORT.md](REPORT.md)) ported one deployed program, truth-net, that this
project had never seen. Its limit was the sample: one program. This trial runs the same protocol
on two more programs, chosen this time for their licence. Both are permissive, so their sources,
models and generated code can be published with the results.

The protocol is unchanged:

- the only oracle is the program's own mainnet history, replayed with adversarial variants;
- three agents per program, each in an isolated workspace, write `Handlers.lean` and nothing else;
- one gate, `./check.sh`, which the agents run themselves;
- an independent re-check in a fresh workspace, then the final state of every account the program
  owns, compared with mainnet today.

## Verdict

**6 / 6 agent runs, three per program, produced a program equal to the deployed one, each on its
first gate run.** Each run:

- matches the original on the whole mainnet history:
  - orrery: 214 / 214 transactions, 12 960 / 12 962 variants;
  - ncn-snapshot: 4 462 / 4 473 transactions and 142 831 / 142 831 variants;
  - the rest (2 variants, 11 transactions) is explained by two documented gaps, `rust-heap` and
    `cu-budget`;
- passed the independent re-check in a fresh workspace;
- leaves every account the program owns identical to mainnet today (30 / 30 and 540 / 540).

The histories run only part of each program: 8 of orrery's 16 instructions, 9 of ncn-snapshot's 13.
A scenario per program runs all of them, and every port passes it (98 / 98 and 152 / 152 steps).
The same model wrote both scenarios, so they are not blind. Calls built with no code specific to a
program later reached 11 of the 12 instructions that neither history runs. Every port matched the
original on all of them ([explorer](../explore/REPORT.md)).

Most of the work was in the toolchain:

- four replay rules before the trial, and a fifth after it, which runs 882 more ncn-snapshot
  transactions;
- five silent generator errors, the last found by an agent reading the generated code.

After each fix, the 11 programs generated before regenerate byte for byte, and the earlier
replays are unchanged.

## The programs

They were picked from the OtterSec registry of verified builds
(`https://verify.osec.io/verified-programs`):

- 726 verified programs, 622 with a GitHub source;
- 166 under a permissive licence (MIT, Apache-2.0, BSD), and 47 with mixed licences;
- 123 Anchor programs in a supported version;
- 31 with 140 to 5 000 transactions.

orrery and ncn-snapshot are two of the 31. In both cases the deployed ELF's hash equals the
registry's verified build of the commit below.

| | orrery | ncn-snapshot |
|---|---|---|
| Program | `7UHevY47LgbJv9hz4iymecR8FURy27jX55KYb1sxytZS` | `ncnwF8AgynRcdEnGLcprSQNaKvgSMTgk3yPRc8cf9Zf` |
| Source | [orrery-node/orrery](https://github.com/orrery-node/orrery) @ `6c04e0f`, MIT | [solana-foundation/solana-governance](https://github.com/solana-foundation/solana-governance) @ `2cc40ba`, Apache-2.0 |
| Anchor | 1.2.0 (profile 1.2) | 0.31.1 (profile 0.32) |
| Instructions | 16 | 13 |
| Deployed ELF | 420 384 B | 356 872 B |
| History | 215 transactions | 4 477 transactions, 2026-06-22 → 2026-08-28 |

- **orrery** is the on-chain half of a peer-to-peer AI inference network:
  - providers register an endpoint, a node key and a price manifest;
  - users open token payment channels to them;
  - a provider redeems the highest running total the user's session key has signed. The program
    checks that signature through an Ed25519 instruction, which it reads in the Instructions
    sysvar.
  - It also has admin parameters, bonds in a Token-2022 mint, and hardware attestations.
- **ncn-snapshot** coordinates the votes of Solana's validator operators on governance
  proposals:
  - ballot boxes;
  - a consensus over a stake snapshot's Merkle root;
  - Merkle proofs of each vote account's stake.
  - The governance program (`svmgov`) calls it through CPI, from votes that a Squads vault or a
    durable nonce may sign.

## What the toolchain needed first

### The replay

Four new rules before the trial, each found by an A = A miss: the deployed ELF replayed against
itself failed to reproduce the chain. A fifth came after it. The phase-1 report ("Replay rules")
has the details.

| Rule | What | Found on |
|---|---|---|
| 24 | The target's `ProgramData`: today's upgrade authority and slot, then each deployment or upgrade the history shows (also through a Squads vault). LiteSVM deploys with no authority | orrery `initialize` (`NotUpgradeAuthority`): fidelity 1 / 214 before |
| 25 | A mint that no token balance of the history shows is created with today's data | orrery `set_bond_mint` |
| 26 | Durable nonces: the nonce account, created outside the history, is initialized with the instruction's authority | ncn-snapshot: 3 transactions failed at the System program before the program ran |
| 27 | The `Clock`'s `epoch` follows the replayed slot (`slot / 432 000`); LiteSVM's warp moved only `slot` | ncn-snapshot: final state 539 / 540, a `BallotBox` stored today's epoch |
| 28 | A stubbed program's calls to the target run at any depth, not only one level down (rule 17) | ncn-snapshot, after the trial ([below](#after-the-trial-deeper-calls)) |

Two more changes:

- **Precompiles.** LiteSVM now runs with its precompiles. Without them, the 142 orrery `redeem`
  transactions, each carrying an Ed25519 instruction, failed before reaching the program.
- **A documented gap, `cu-budget`.** Eleven spam transactions in ncn-snapshot's history call
  31 programs with empty data under a budget of a few hundred compute units.
  - On chain they fail before reaching ncn-snapshot. In the replay the other programs are
    stubbed, so ncn-snapshot runs with whatever budget is left.
  - The original runs out of compute units there. The port is cheaper, so it reaches its own
    error (`InstructionFallbackNotFound`) at the same instruction.
  - Both fail and change nothing. Compute cost is not part of the equivalence; it is reported
    separately, as CU B / A.
  - The opposite case, where the port runs out of budget and the original does not, still counts
    as a divergence.

### The capture

The public RPC limits `getTransaction` per method. The capture now:

- waits briefly after an HTTP 429, instead of backing off exponentially;
- writes a "missing" record for a transaction it cannot fetch, instead of aborting (a rerun
  fetches it again);
- records the target's ProgramData header (`capture.py programdata`, rule 24).

### The generator

| Change | Found by | Effect on the 11 programs generated before |
|---|---|---|
| `Option` fields in constraints (`is_some`, `unwrap`, `== Some(x)`), short-circuit `&&` / `\|\|` | ncn-snapshot (a hole) | identical |
| `Program<Self>`, `Account<ProgramData>` (`programdata_address()`) | orrery (unsupported) | identical |
| `token::token_program` (`ConstraintTokenTokenProgram`), `token::mint` / `token::authority` alone | orrery (unsupported) | identical |
| `#[max_len(CONST)]`, `Option<dynamic>` sizes | orrery (unsupported) | identical |
| **Sysvar and native-program addresses** (`sysvar::instructions::ID`, …): replaced, without any warning, by the program's own id. An unknown address is now refused | orrery skeleton, on its history | identical |
| **`has_one = x @ CustomError`**: emitted `ConstraintHasOne` (2001) instead of the custom code | orrery scenario, after the trial | identical |
| **`seeds::program = expr`**: derived under the program's own id. `init` with `seeds::program` is now refused | ncn-snapshot skeleton, on its history | identical |
| **`Vec<T>::len()` of an argument** (`T` not `u8`): read the length in bytes, not the element count | ncn-snapshot skeleton, on its history | identical |
| **`exit` in place**: checked only the top-level pointer cells, not those inside a nested struct or an `Option`'s value. A handler pointing one of them elsewhere in the same account could have its source overwritten before the copy | ncn-snapshot, run 3, reading the generated code (no handler triggers it) | identical |
| `Holes.lean`, written once, kept a hole that the generator has since translated (`finalize_proposed_authority`'s `Option` constraint). Nothing called it. It is now rewritten while no body is written | ncn-snapshot, all three agents | identical |

The five rows in bold were silent errors: the generated code compiled and did the wrong thing.

- The history caught three of them.
- orrery's scenario, written after the trial, caught the fourth.
- An agent reading the generated code found the fifth. No handler written so far triggers it. Each of the 11 programs generated before (seven from phase 2, four blind targets)
regenerates byte for byte after every change.

## orrery

### The skeleton

The generated skeleton (204 checks, 0 holes, 54 KB) passes the whole history: 214 / 214
transactions and 12 961 of 12 963 variants. The other 2 are `rust-heap`, the documented gap. In
213 transactions the skeleton reaches its handler sentinel; in 1 it stops in validation, as the
original does.

### The agents

| Run | Gate runs | Agent time / tokens | Handler lines | CU / original, median | ELF |
|---|---|---|---|---|---|
| 1 | **1** | 8.0 min / 217 k | 549 | 0.48 | 81 592 B |
| 2 | **1** | 7.1 min / 208 k | 521 | 0.48 | 81 200 B |
| 3 | **1** | 9.1 min / 234 k | 557 | 0.48 | 80 872 B |

Each run:

- matches the original on all 214 transactions and on 12 960 of 12 962 variants (2 `rust-heap`);
- passed the independent re-check in a fresh workspace, with only `Handlers.lean` changed;
- leaves, after the whole history, the 30 accounts the program owns identical to mainnet today.

All three passed on their first gate run. The hard part was `redeem`'s voucher check, which
parses the Instructions sysvar by hand and compares an 88-byte message. All three ported it
from the Rust alone.

### Beyond the history: the scenario

The history exercises only 8 of the 16 instructions. `set_params`, `propose_admin`,
`accept_admin`, `update_provider`, `attest`, `bond`, `unbond` and `withdraw_bond` never appear on
mainnet, so the gate never ran the agents' code for them.

After the trial, a scenario was written (`harness/src/scenarios/orrery.rs`, `s2l-diff orrery`):

- 98 steps from a fresh deployment, covering all 16 instructions;
- vouchers signed with the right key, with the wrong key, and over other bytes;
- a `String` endpoint whose new length shifts the fields after it;
- a Token-2022 bond mint, and the unbonding delay;
- every adversarial variant family.

The scenario found a generator error that the history could not show. `has_one = admin @
NotAdmin` returned `ConstraintHasOne` instead of `NotAdmin`, and no admin call ever failed on
mainnet. With the generator fixed, the three agents' ports were rebuilt on the corrected layer,
handlers untouched:

| | Scenario: steps | Scenario: variants | History | Final state |
|---|---|---|---|---|
| Run 1 | 98 / 98 | 2 345 / 2 354 (9 `rust-heap`) | 214 / 214 | 30 / 30 |
| Run 2 | 98 / 98 | 2 345 / 2 354 (9 `rust-heap`) | 214 / 214 | 30 / 30 |
| Run 3 | 98 / 98 | 2 345 / 2 354 (9 `rust-heap`) | 214 / 214 | 30 / 30 |

The handlers the agents wrote for the 8 instructions mainnet never ran, with no oracle to check
them, are correct on everything the scenario tests.

The scenario is not blind. The same model that ran the trial wrote it, after the trial, from the
source.

## ncn-snapshot

### The history

ncn-snapshot's history is mostly reached through CPI. Of the 4 473 transactions replayed (the
other 4 deploy or upgrade the program):

- 2 785 are `svmgov` instructions that verify a stake proof through `verify_merkle_proof`;
- 537 store a proof (`init_meta_merkle_proof`), 36 of them in the same transaction as its
  verification;
- 1 121 did not run it in the trial's replay:
  - 239 only pass its accounts to another program (mostly `svmgov`), which reads them;
  - 882 call `verify_merkle_proof` two levels down (`jtogvBNH…` → `svmgov` → ncn-snapshot).
    The trial's replay ran the target's calls only one level down. Rule 28 runs them now
    ([After the trial](#after-the-trial-deeper-calls));
- the rest are the operators' own instructions: configuration, the whitelist, 11 votes, a
  finalization;
- 11 are spam, described above (`cu-budget`).

The deployed ELF against itself reproduces all 4 473 (A = A). It reproduces the chain's
success or failure on 4 470. The other 3 never call it: they failed on chain inside a program the
replay stubs. After the whole history, the 540 accounts the program owns are identical
to mainnet today.

The history runs 9 of the 13 instructions. `remove_vote`, `set_tie_breaker`,
`reset_ballot_box` and `close_meta_merkle_proof` never appear.

### The skeleton

The generated skeleton (113 checks, 0 holes, 41 504 B) found two silent generator errors on
this history, both in the table above:

- `init_ballot_box` derives its PDA under another program (`seeds::program`). The skeleton
  derived it under its own and failed with `ConstraintSeeds` (2006).
- `init_meta_merkle_proof` sizes its account from a `Vec` argument's element count. The skeleton
  read the length in bytes, and the account's reallocation failed (`InvalidRealloc`).

Both compiled and checked the wrong thing. With them fixed, the skeleton matches the original on
4 462 transactions and on all 142 831 variants. The other 11 are the `cu-budget` spam. It
reaches its handler sentinel in 3 341 transactions and stops in validation in 1 132, as the
original does (before rule 28).

### The scenario

This time the scenario was written before the agents started, from what the history lacked
(`harness/src/scenarios/ncn_snapshot.rs`, `s2l-diff ncn-snapshot`). The agents never saw it, and
their gate does not run it. It has 152 steps from a fresh deployment, covering all 13
instructions:

- a ballot box that reaches consensus by vote;
- a second one that fills to 64 voters and 64 tallies, then refuses a 65th (`VecFull`), is
  reset, expires and is settled by the tie-breaker;
- Merkle proofs, valid and invalid, over trees built by the scenario;
- the closing of every proof.

The skeleton passes it: 152 / 152 steps, 1 179 / 1 179 variants.

### The agents

| Run | Gate runs | Agent time / tokens | Handler lines | CU / original, median | ELF |
|---|---|---|---|---|---|
| 1 | **1** | 8.6 min / 208 k | 436 | 0.73 | 59 160 B |
| 2 | **1** | 7.7 min / 198 k | 434 | 0.79 | 59 592 B |
| 3 | **1** | 8.0 min / 202 k | 390 | 0.76 | 59 296 B |

Each run:

- matches the original on 4 462 of the 4 473 transactions (the other 11 are the `cu-budget`
  spam) and on all 142 831 variants;
- passed the independent re-check in a fresh workspace, with only `Handlers.lean` changed;
- leaves the 540 accounts the program owns identical to mainnet today.

All three passed on their first gate run. From their reports, the hard parts were:

- **`Vec`s that grow inside an account.** `cast_vote` pushes a vote, and sometimes a tally,
  onto vectors whose elements stay serialized in the account. The fields after them would
  move, so the vectors cannot grow in place. All three rebuild them in `heapUser`, after every
  check that can fail, and point the record's cells at the copy.
- **`update_operator_whitelist`'s `HashSet`s.** Linear scans, with the errors in Rust's order.
- **Merkle proofs.** SHA-256 through the syscall, the smaller node first, and the `Root … !=
  Node …` log in base58.

The scenario runs the four instructions that mainnet never ran. Each port passes it in full:
152 / 152 steps, 1 179 / 1 179 variants. The scenario was written before the agents started,
and they never saw it.

### After the trial: deeper calls

The trial led to two more changes, one to the replay and one to the generator.

- **Rule 28.** 882 transactions call `verify_merkle_proof` two levels down
  (`jtogvBNH…` → `svmgov` → ncn-snapshot). Rule 17 replaces a stubbed program's instruction
  only with its direct calls (stack height 2), so these never ran, and the gate counted them as
  calls that do not reach the program.
  - The replay now runs the calls that stubbed programs make at any depth, to the target and to
    builtins. Calls the target makes itself are left alone.
  - On ncn-snapshot, the replay now runs all 3 667 proof verifications, and A = A has 167 529
    variants instead of 142 833. A = A stays at 4 473 / 4 473, final state 540 / 540.
  - The skeleton reaches its handler in 4 223 transactions instead of 3 341.
  - The four earlier targets and phase 1 are unchanged: same counters, same transaction kinds.
- **`exit` in place** now checks every pointer cell (the generator table above). Only
  ncn-snapshot's `Types.lean` changes. Its ports grow by about 1.5 KB.

The three ports, rebuilt on the corrected layer with their handlers untouched, against the
history with rule 28:

| | History | Variants | Final state | Scenario: steps | Scenario: variants |
|---|---|---|---|---|---|
| Run 1 | 4 462 / 4 473 (+ 11 `cu-budget`) | 167 527 / 167 527 | 540 / 540 | 152 / 152 | 1 179 / 1 179 |
| Run 2 | 4 462 / 4 473 (+ 11 `cu-budget`) | 167 527 / 167 527 | 540 / 540 | 152 / 152 | 1 179 / 1 179 |
| Run 3 | 4 462 / 4 473 (+ 11 `cu-budget`) | 167 527 / 167 527 | 540 / 540 | 152 / 152 | 1 179 / 1 179 |

## What the agents reported missing

orrery's agents reported:

| Gap | Status |
|---|---|
| `rust/workspace-Cargo.toml` (for `overflow-checks`) was missing from orrery's workspaces: the config named the repository root, not the Cargo workspace. All three agents assumed `true`, which is right | fixed: `blind/orrery.json` after the evaluation, and `blind.sh setup` now finds the crate's Cargo workspace |
| No byte-range comparison (`sol_memcmp_` had no wrapper) | done: `bytesEq`, tested against Rust in CI (`bytes_eq_probe`) |
| No constant for the Ed25519 program or the Instructions sysvar | done: `Sol2Lean.Ids`, `isEd25519Key`, `isInstructionsSysvarKey` |
| The brief did not say how to raise a `ProgramError` (`InvalidAccountData`) | done: the brief names LeanSVM's `Err.*` |

These additions came between orrery's runs and ncn-snapshot's: ncn-snapshot's agents had them.
They reported:

| Gap | Runs | Status |
|---|---|---|
| `Holes.lean` held a hole for `finalize_proposed_authority` that returns `false`. It looked as if the instruction could never pass, but nothing called it | 1, 2, 3 | fixed in the generator (above) |
| `exit`'s in-place check ignores pointer cells inside nested structs and `Option`s | 3 | fixed in the generator (above) |
| The brief did not say that `Vec` elements stay serialized at their Borsh stride, nor that changing their bytes where the cell points survives `exit` | 1, 3 | done: brief |
| Two Lean pitfalls: a nested `(← e)` runs before the whole statement, even ahead of the `if` it sits in; a `let mut` reassigned in an `if` branch becomes a join point, which lean-svm refuses | 2 | done: brief ("Lean pitfalls") |
| The codes of `require_gt!` / `require_gte!`, `Hash`'s `{:?}` (base58), `pubkeyCopy`, the signatures of `getClock`, `sha256` and `sysMemcmp` | 1, 2, 3 | done: brief. It now says that the LeanSVM source (`vendor/lean-svm`, a link) is part of the workspace: run 1 had not read it |
| No ordered byte comparison (`Hash`'s `<=`), no `Clock` read in one syscall | 3 | open: the brief gives `sysMemcmp`'s sign and `getClock`'s layout |
| The generated code writes none of Anchor's error log lines | 1 | by design: logs are compared loosely |

## Limits

- **Coverage is what the history reaches.** orrery's history runs half of its instructions. The
  scenario covers the rest, but it is not an oracle the agents had.
- **ncn-snapshot's untested instructions.** Its history runs 9 of its 13 instructions, and
  `cast_vote` (11 transactions) and `finalize_ballot` (1) only thinly. Only the scenario checks
  the agents' code for the other 4, and the model that wrote the scenario also ran the trial.
- **The replay changed after the trial.** Rule 28 and the in-place check came out of the trial.
  The agents' gate ran without them. The results above give both.
- **Compute cost is not equivalence.** The `cu-budget` gap accepts a cheaper port where the
  original ran out of budget. orrery's ports use about half the original's compute units,
  ncn-snapshot's about three quarters (median 0.73 to 0.79).
- **Blindness.** Nothing in this project had touched either program. Both repositories are
  public, so the model may have seen their source; neither has a port anywhere.
- **One operator.** One session ran the whole trial. For about ten minutes, two copies of that
  session (a context split) edited the harness at the same time and ran the same capture twice.
  This was caught before any agent started, and the duplicates were reconciled: both versions of
  rule 24 were merged into one, and the extra capture process was stopped (records are
  deduplicated on read).

## Re-run on lean-svm `a49cc65`

The lean-svm pin moved from `67fed83` to `a49cc65` after this trial.

- lean-svm now has `sol_get_rent_sysvar` upstream, so `vendor/patches/0001` no longer carries it.
- The other six syscalls are unchanged. They are ready to propose upstream, in `vendor/upstream-pr/`.

Every check above was re-run with the new compiler, with the same results:

| | orrery | ncn-snapshot |
|---|---|---|
| Skeleton: history, variants | 214 / 214, 12 961 / 12 963 | 4 462 / 4 473 (+ 11 `cu-budget`), 167 527 / 167 527 |
| Each run: history, variants, final state | 214 / 214, 12 960 / 12 962, 30 / 30 | 4 462 / 4 473 (+ 11 `cu-budget`), 167 527 / 167 527, 540 / 540 |
| Each run's scenario: steps, variants | 98 / 98, 2 345 / 2 354 (9 `rust-heap`) | 152 / 152, 1 179 / 1 179 |
| The skeleton's scenario | 98 / 98 | 152 / 152 |
| ELFs | byte-identical to those built on `67fed83` | 112 B smaller each; CU medians 0.73 / 0.78 / 0.75 |

For truth-net (first trial), only round 2's run 1 can be re-run: it is the versioned port.

- It gives the same results: 254 / 254 transactions, 10 189 variants, 152 / 152 accounts, 82 752 B.
- Round 1's three runs no longer compile against today's generated layer: they define the `lit…`
  writers that the generator added after round 1.
- Round 2's runs 2 and 3 were not kept.

Phases 0 to 2, the Anchor 0.29 profile and the probes give the same results too. The
skeletons of protected-reserve and aquadoge do as well. The hand ports and every skeleton compile
to byte-identical ELFs. That includes the lending protocol's skeleton, so its Circular result
holds without a re-run.

## Reproduce

```sh
source scripts/env.sh
scripts/blind.sh setup orrery 7UHevY47LgbJv9hz4iymecR8FURy27jX55KYb1sxytZS \
  https://github.com/orrery-node/orrery 6c04e0f7fbd0424b8b5ac10c5fa8494c54e0da90 \
  program/programs/orrery Orrery      # Cargo workspace: program/ (found)
scripts/blind.sh capture orrery        # public RPC: WORKERS=2 CAPTURE_PACE=0.5
scripts/blind.sh replay orrery         # A = A, fidelity, final state vs mainnet now
scripts/blind.sh skeleton orrery       # generated skeleton vs the history
scripts/blind.sh prepare orrery 3      # then one agent per workspace
scripts/blind.sh evaluate orrery 3     # integrity, fresh re-check, final state
(cd harness && cargo build -q --release --bin s2l-diff)
"$CARGO_TARGET_DIR/release/s2l-diff" orrery programs/elf/v0/orrery.so programs/elf/gen/orrery.run1.so
```

```sh
scripts/blind.sh setup ncn-snapshot ncnwF8AgynRcdEnGLcprSQNaKvgSMTgk3yPRc8cf9Zf \
  https://github.com/solana-foundation/solana-governance 2cc40baa9917000dd1845883108bcdd6642fe823 \
  ncn/programs/ncn-snapshot NcnSnapshot .   # Cargo workspace: the repository root, named
scripts/blind.sh capture ncn-snapshot
scripts/blind.sh replay ncn-snapshot
scripts/blind.sh skeleton ncn-snapshot
scripts/blind.sh prepare ncn-snapshot 3
scripts/blind.sh evaluate ncn-snapshot 3
"$CARGO_TARGET_DIR/release/s2l-diff" ncn-snapshot programs/elf/v0/ncn-snapshot.so programs/elf/gen/ncn-snapshot.run1.so
```

Versioned in `docs/blind/<program>/`: `results.json`, and each run's handlers and gate attempts
(`Handlers-run<i>.lean`, `attempts-run<i>.jsonl`). The commands above write the rest there: each
run's final-state replay (`<program>-run<i>.final.json`) and scenario report
(`scenario-run<i>.json`).
