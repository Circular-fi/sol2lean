# Blind trial — agents port a deployed program nobody had ported

Phase 3 measured agents on five programs that phases 0–2 had already ported. Its limit was that
the oracles and the reference handlers existed, and the model may have known the programs. This
trial takes a deployed Anchor program that this project had never seen. Its only oracle is the
program's own mainnet history, replayed with adversarial variants. No hand-written handler and
no hand-written scenario exist.

## Verdict

**6 / 6 agent runs, in two rounds of three, produced a program equal to the deployed one.**
Each run:

- matches the original on all 254 mainnet transactions and on 10 189 variants (the other 185
  are the documented `rust-heap` gap: `args-ff` strings that Rust's heap cannot allocate);
- leaves, after the whole history, the 152 accounts the program owns identical to mainnet
  today;
- passed the independent re-check in a fresh workspace, with only `Handlers.lean` changed.

**Round 2 is the clean measure:** each run kept its scratch files in its own workspace (the
shared directory was checked untouched afterwards). The library now holds the helpers that
round 1's agents had to write.

| Round | Run | Gate runs | Agent time / tokens | Handler lines | CU / original, median | ELF |
|---|---|---|---|---|---|---|
| 2 (clean) | 1 | **1** | 6.2 min / 205 k | 393 | 0.67 | 82 752 B |
| 2 (clean) | 2 | **1** | 7.1 min / 218 k | 399 | 0.67 | 82 984 B |
| 2 (clean) | 3 | **1** | 6.9 min / 216 k | 398 | 0.67 | 83 264 B |
| 1 | 1 | 3 (2 Lean ✗) | 10.4 min / 240 k | 634 | 0.67 | 74 456 B |
| 1 | 2 | 3 (2 Lean ✗) | 10.9 min / 252 k | 700 | 0.67 | 75 248 B |
| 1 | 3 | 2 (1 Lean ✗) | 9.5 min / 237 k | 653 | 0.67 | 76 808 B |

The original ELF is 474 008 B.

- **Round 2:** every run passed on its first gate run, with 40 % fewer handler lines and a third
  less time than round 1. The ELFs grow by the soft-float and formatting code they now link.
- **Round 1:** the failures were all at the Lean stage and came from the protocol incident
  below.

## The program

**truth-net** (`4sC1fceX7osnaP8JkY4AfgK5tSFSfS44rXMhX361WEPF`):

- Vermont-Secure-Computing/truth-net @ `29a0b1c`, verified by OtterSec against the deployed ELF;
- Anchor 0.30.1, non-upgradeable since its deployment on 2025-05-21;
- 255 transactions to 2026-11-18;
- a commit–reveal voting network: 12 instructions, 1 097 lines of Rust.

A subagent chose it from the OtterSec verified-build registry (710 programs). The criteria:
source verified at the deployed commit, a constant ELF over the history, 150–3 000 transactions,
real logic, and **self-contained state**: only the program's own accounts, wallets and sysvars,
since the replay cannot know other programs' historical state.

What its handlers need:

- Clock-driven phases with signed `i64` times.
- A Keccak-256 commitment over `format!("{}{}", vote, password)`.
- Rust's `overflow-checks = true` on every `+=` / `*`, and on direct lamport moves.
- Reputation arithmetic and a pro-rata reward split.
- Strings stored in accounts.
- **An `f64` stored in an account**: `winning_percent = (votes as f64 / total as f64) * 100.0`.
  lean-svm has no floats, so this is IEEE 754 soft-float, bit for bit, in integers.

**Authenticity.**

- **Source ↔ ELF:** the deployed ELF the trial compared against has the sha256 OtterSec published
  for its verified build of the source at `29a0b1c` (`eec7f198…`, recorded in
  `programs/elf/deployed.json` and `blind/truth-net.json`). Every later fetch is checked against it.
- **Transactions:** the corpus was re-captured with every signature. All 255 transactions verify
  (Ed25519 over the rebuilt message) and equal the first capture field by field.

## What the toolchain needed first

A program nobody had prepared for exercised the tools before any agent ran. Every addition is
generic; none mentions truth-net.

**Replay context (phase 1 report, rules 16–18).** On the deployed ELF against itself, the first
replay reproduced the chain's result on only 232 / 254 transactions, and 67 of 152 accounts ended
different from mainnet.

| Rule | What | Effect |
|---|---|---|
| 16 | The Clock's `unix_timestamp` is the block time | the 22 time-dependent misses disappear |
| 17 | A stubbed caller (a betting app calls truth-net through CPI in 85 transactions) is replaced by its direct calls to the target and to builtins; its PDA keeps its signature | fidelity 254 / 254 |
| 18 | Lamports credited to the program's accounts from outside (direct credits by the stubbed caller, transfers that do not mention the program) are applied on both sides. Credits only: only the program debits its accounts | final state 152 / 152 |

Phase 1 replays unchanged with these rules: 7 838 / 7 838, final state 2 913 / 2 913.

**Generator (phase 2 report, "After phase 2").**

- **Anchor 0.30–0.32's seven IDL instructions are now generated.** Their accounts structs, copied
  from anchor-syn 0.30.1, go through the generator (42 checks). Their bodies are in
  `Sol2Lean.AnchorIdl`. They are not the agents' work. This also closed the phase-0 anchor-vault
  gap (40 / 40).
- The generator now supports:
  - the `address` and `executable` constraints;
  - constant `Pubkey`s in constraints;
  - the 0.30 `zero` panic under 8 bytes, and `close`'s panic on overflow;
  - `#[account("internal")]`.
- **`sol_keccak256`** joined the lean-svm patch (`Sol2Lean.keccakHash`), checked against Rust's
  Keccak by `harness/tests/keccak_probe.rs`.

The generated skeleton then passed the whole history: 254 / 254, every variant, no hole.

## The trial

`scripts/blind.sh prepare truth-net 3` built three isolated workspaces from the same brief. Each
held the generated skeleton, an empty `Handlers.lean`, the Rust source, the brief and `check.sh`.
Three agents ran in parallel, each told to:

- edit only `Handlers.lean`;
- test only with `./check.sh`;
- read nothing outside the workspace;
- search nothing on the web.

`scripts/blind.sh evaluate truth-net 3` then checked integrity against the manifest, re-ran the
gate in a fresh workspace, and replayed each agent's ELF over the whole history with the
final-state check.

### Protocol incident: a shared scratch directory

The three agents ran in one session and shared its scratchpad. All three put generated pieces of
`Handlers.lean` there (`head.lean`, `lits.lean`, `genlit.py`), under the same names, and
overwrote each other's. Every Lean failure in the table above is this: a run concatenated another
run's helper section, with different names, and the build failed. Each agent noticed, rebuilt the
pieces itself, and passed on its next compiling build.

What it affects:

- **The effort metric.** The gate-run counts include these failures. Without them, each run
  passed on its first compiling build. That is inferred from the agents' logs, not measured.
- **Independence.** Runs 1 and 2 share 73 lines of their `msg!` text helpers. The logs are not
  graded, so this does not change any result. Excluding those helpers, every pair of runs shares
  45–49 % of its non-trivial lines, run 3 included, though it rebuilt everything after the clash.
  The shared lines are canonical translations over the generated interface, such as
  `storeU64 q Question.f_x (← addChk (← loadU64 q Question.f_x) 1)`. This reads as one model
  converging on one brief, not as copying.

**Fix:** the brief now requires every scratch file in the workspace's own `tmp/`. A clean
re-measure of the effort needs a new set of runs.

### Round 2: the helpers, and a clean run

What changed between the rounds; none of it is specific to truth-net:

- **`Sol2Lean.Num`:**
  - overflow-checked `u64` / narrower / `i64` arithmetic, which panics like
    `overflow-checks = true`;
  - `checked_*().ok_or(err)` as a program error;
  - `i64` comparisons on bits;
  - `Clock::get()`.
- **`Sol2Lean.Float`:** IEEE 754 binary64 on bit patterns (casts, `+ − × ÷`, comparisons,
  `{:.prec$}`). A subagent wrote it in an isolated copy of the project. It is checked against the
  soft-float of Solana's platform-tools (compiler-builtins `__adddf3` … `__divdf3`, built natively)
  on more than 900 000 cases, in Lean's interpreter and as compiled sBPF in LiteSVM, with no
  deviation found. Probe ELF: 14 KB. Division costs about 174 CU.
- **Generated `msg!` writers:**
  - `s2l-model` reads the format string of every `msg!` in the crate (commented-out ones
    skipped);
  - the generator emits one writer per text piece in `Types.lean` (`litVoteCommittedBy buf off`),
    chainable with `fmtU64` / `fmtBase58` / `fmtF64Fixed` into `logBuf`.
- **The brief:** clock, arithmetic, floats, logs, and a private `tmp/`. It also says that bytes a
  record field points to must outlive the handler, and that a bump re-derived by the handler is
  in `Ctx.bump_*`.

All three agents used the library's soft-float (`f64OfU64`, `f64Div`, `f64Mul` by `100.0`) and
reproduced every `msg!` line. Run 2 noted that the logs the replay printed matched line for line,
including the `{:.0}%`. Isolated runs share **56–68 %** of their non-trivial lines, more than
round 1's 45–49 %. Round 1's overlap was therefore one model converging on one interface, not
copying.

### The float, beyond the oracle

The history finalizes 18 votes, all at 0 % or 100 %: exact values that do not test rounding. The
agents' soft-float functions were therefore also run directly in Lean's interpreter. They were
checked against IEEE 754 (`a as f64 / b as f64 * 100.0`) on 872 pairs: every `a ≤ b ≤ 40`, plus
large values up to 2⁶⁴ − 1.

- **Round 1, runs 1 and 2:** 872 / 872 bit-exact.
- **Round 1, run 3:** 832 / 872. The 40 others are `a = 0`, where its function returns `-inf`. Its
  handler never calls it there (`if total == 0 || wv == 0 then pure 0`), and with `total > 0` the
  winning option has at least one vote. On the reachable domain it is exact.
- **Round 2:** the three runs compose the library's operations, which give 872 / 872 on the same
  test.

The `{:.0}%` in the same log line is reproduced as round-half-to-even by all three, but nothing
checks it: logs are compared loosely and the replay keeps no log of matching transactions.

## What the agents reported missing

| Gap (round 1) | Status |
|---|---|
| `Clock::get()` has no helper and is absent from the brief | done: `clockUnixTimestamp` / `clockSlot` / `clockEpoch` |
| No soft-float helpers, while the brief requires bit-exact floats | done: `Sol2Lean.Float` |
| No way to put literal text in a runtime log buffer | done: generated `lit…` writers |
| Checked add / sub / mul that panic, signed `i64` comparisons, `saturating_sub` / `min` | done: `Sol2Lean.Num` |
| `check.py` showed only 60 filtered lines at the Lean stage | fixed |
| `anchorClose` returned `ArithmeticOverflow` where anchor-lang 0.30 panics | fixed (`anchorClosePanic` in the 0.32 profile) |
| The shared scratchpad | fixed: private `tmp/`, in the brief and in the agents' instructions |

Round 2's agents found nothing blocking. Their notes went into the brief: field bytes must outlive
the handler, a `String` takes three cells, `bump_*` cells, and `isSystemKey` for
`Pubkey::default()`.

## Limits

- **One program, six runs.** They all pass and the clean three passed first time: a first
  sample, not a rate. The next measure needs other programs.
- **The oracle is the history plus its variants.** It reaches what 254 transactions and their
  variants reach. Values the history never produced, like a non-trivial vote split, are not
  tested by the oracle. The float was checked separately; anything similar elsewhere was not.
  The variants perturb accounts, flags and arguments, not stored numeric state.
- **Blindness.** Nothing in this project had touched truth-net, and the agents had no reference.
  The model may still have seen its public source, a small repository with no port anywhere.
- **Self-contained state.** Programs that read token accounts or oracles need their historical
  state, which the replay did not have. The selection excluded them. Token accounts and mints
  are now rebuilt from the chain's token balances (phase-1 report, "Token state"); oracles and
  other programs' state still are not.

## Next steps

1. **Other programs.** More blind targets from the registry's candidates, including larger
   ones, to turn one sample into a rate. Started: [blind trial 2](REPORT-2.md) runs the same
   protocol on orrery and ncn-snapshot.
2. **State-perturbation variants.** Using the generated layouts, change stored numeric fields
   before an instruction (e.g. vote counts before `finalize_voting`), so the oracle reaches values
   the history never produced.
3. **Programs with token state.** Done for the replay: the token programs run, and token
   accounts and mints are rebuilt from `preTokenBalances` (phase-1 report, rules 19 to 22,
   validated on protected-reserve, a Token-2022 reserve: 268/268, final state 265/265). A blind
   trial on such a program is next.

## Reproduce

```sh
scripts/blind.sh setup truth-net 4sC1fceX7osnaP8JkY4AfgK5tSFSfS44rXMhX361WEPF \
  https://github.com/Vermont-Secure-Computing/truth-net 29a0b1c5a256af08f8ac7d76585b30fb05a7e72f \
  programs/truth-project TruthNet
scripts/blind.sh capture truth-net     # public RPC, ~10 min
scripts/blind.sh replay truth-net      # A = A, fidelity, final state vs mainnet now
scripts/blind.sh skeleton truth-net    # generated skeleton vs the history
scripts/blind.sh prepare truth-net 3   # then one agent per workspace
scripts/blind.sh evaluate truth-net 3  # integrity, fresh re-check, final state
```

Results: `docs/blind/truth-net/results.json` (round 2); each run's final-state replay:
`truth-net-run<i>.final.json`. Round 1's handlers, attempts and results are in
`docs/blind/truth-net/round1/`.

truth-net had no license during the trial, so nothing derived from it was published. Its authors
have since licensed it under Apache-2.0, including the deployed commit `29a0b1c`
([issue #73](https://github.com/Vermont-Secure-Computing/truth-net/issues/73#issuecomment-7361895742)).
The port is now versioned: the generated layer and round 2's run 1 in `ports/Gen/TruthNet/`
(also `docs/blind/truth-net/Handlers-run1.lean`), round 1's three runs in
`docs/blind/truth-net/round1/`, the model and the deployed ELF. Round 2's runs 2 and 3 were not
kept. The re-run on lean-svm `a49cc65` is in [REPORT-2.md](REPORT-2.md#re-run-on-lean-svm-a49cc65).
