# Phase 3 report — handlers written by agents

Phase 2 generates every part of a port except the instruction bodies. Phase 3 hands those bodies
to agents, gated by the two checks the project trusts:

- lean-svm must compile the program to sBPF;
- the differential must find it equal to the original ELF.

Go / no-go (PLAN): **acceptance rate and human effort measured on 5 programs.**

## Verdict

**5 / 5 programs accepted, with no human edit.** The five agents needed 6 runs of the gate in all
(1, 2, 1, 1, 1) and 2 to 5½ minutes each. A sixth trial, favorites with every `msg!` line required
byte for byte, also passed on its first run. An independent re-check confirms every result:

- in a fresh workspace;
- with the oracle's newest variant families, which the agents never ran against;
- after checking that nothing but `Handlers.lean` changed.

| Program | Anchor | Handlers | Gate runs | Agent time / tokens | Oracle passed (independent re-check) | CU / original, median (reference handlers) |
|---|---|---|---|---|---|---|
| favorites | 1.2 | 1 | **1** | 2.0 min / 83 k | 39 / 39 steps, 539 variants, both rents | 0.24 (0.62) — see logs below |
| anchor-vault | 0.32 | 3 | **2** (first: a variable named `rec`, a keyword) | 2.0 min / 83 k | 39 / 40 + the phase-0 IDL gap, 694 variants | 0.61 (0.61) |
| escrow | 1.2 | 3 | **1** | 2.7 min / 101 k | 40 / 40, 925 variants | 0.83 (0.83) |
| token-swap | 1.2 | 5 | **1** | 4.7 min / 154 k | 48 / 48, 1 958 variants | 0.92 (0.92) |
| Serum multisig (mainnet) | 0.14 | 7 | **1** | 5.4 min / 135 k | **5 521 / 5 521 mainnet transactions, 153 669 variants** | 0.24 (0.24) |

The agents wrote 559 lines of handlers in all. The phase-2 reference handlers, written by hand,
have about the same size (the reference token-swap imports the hand port's arithmetic; the agent
wrote its own).

What the hardest handlers needed, and the agents got without a failing run:

- **token-swap:**
  - 128-bit arithmetic with Rust's `checked_mul` / `try_from` failure modes;
  - the AMM invariant check;
  - the formatted `msg!`;
  - values Anchor reads from its deserialized copies before CPIs, and fresh after `reload()`.
- **multisig:**
  - the dynamic CPI of `execute_transaction` built from stored data;
  - Anchor's cached copy (`Transaction.detach` before the CPI);
  - the wrapping `owner_set_seqno` of a build without overflow checks;
  - the index panic of `approve`.

**Re-run on lean-svm `1f8b057`, then `67fed83`.** The pin moved after this round. Every agent solution was
re-checked with the new compiler and still passes. The agents' handlers were not kept, so they
were not re-run on `a49cc65`; phase 2's handlers for the same programs were, with the same
results. The multisig's oracle grew meanwhile, with the capture and the phase-1 replay rules 12
to 14: 6 482 mainnet transactions and 184 366 variants, all agreeing. On the whole history, with
the `cpi-*` variants fixed so that they reach the handlers of `change_threshold` and
`set_owners*` (phase-2 report): 7 838 transactions and 230 434 variants, all agreeing.

## The pipeline (`tools/phase3/`, `scripts/phase3.sh`)

```
prepare.py ─▶ $S2L_WORK/agents/<program>/       agent ─▶ Handlers.lean ─▶ evaluate.py
               ports/ (Sol2Lean + Gen/<P>,             (edits only this file;         integrity, fresh re-check,
                       empty Handlers.lean)            ./check.sh is its only test)   metrics
               rust/  (the specification)
               BRIEF.md, check.sh
```

- **The workspace** holds the skeleton generated fresh, the library, the Rust sources and a
  brief. The brief is generated from the model: instructions, the context and record layouts of
  `Types.lean`, the semantics of cells and `exit`, lean-svm's constraints, and the library's
  signatures with their doc comments.
- **What is withheld:** the hand ports, the hand-written handlers and the harness sources. The
  agents were told not to read outside their workspace. The evaluator cannot see what they read;
  it checks what they changed.
- **`check.sh`** runs three stages:
  1. Lean;
  2. lean-svm;
  3. the differential: both rents and every variant family for the scenario programs; the
     captured mainnet history with every variant family for the multisig.

  It prints only what disagrees (results, account bytes, logs) and logs every run in
  `attempts.jsonl`.
- **`evaluate.py`:**
  - checks that the workspace differs from a fresh one only in `Handlers.lean`, the Lean files
    and the library byte for byte (the generator's report and the replay's corpus length moved
    on their own and are listed as such);
  - checks for no `sorry`, `axiom`, hand-port import or path out of the workspace;
  - copies the handlers into a fresh workspace and re-runs the gate there;
  - collects the metrics.

  Since then, any of the first three failing is a refusal and exit code 1 (they were only listed in
  the results), and the handlers are compiled in a sandbox (README, "Trust model").
- **`scripts/phase3.sh reference`** runs the gate on the phase-2 hand-written handlers. It
  validates the oracle and the brief before any agent runs.

## Logs

Logs are compared loosely in the gate. Events and return data are compared exactly.

Under a strict comparison (`--strict-logs`), anchor-vault, escrow and token-swap's handlers
match the reference: the same steps, the same log differences, which come from Anchor's own
error lines. favorites does not: its agent left out the two `msg!` lines (the user's key in
base58, the hobbies in `{:?}`). The brief documented no call for a log line built at runtime;
`logBuf` lives in lean-svm, outside the library the brief listed.

**A second favorites trial with strict logs passed on its first gate run** (2.7 min, 109 k
tokens). It used the brief revised after round one, which documents `logBuf` and the formatters.

- **The two lines:** both are reproduced byte for byte. One needed the user's key in base58; the
  other, the hobbies as Rust's `{:?}` of a `Vec<String>`, built by a loop over `fmtDebugStr`.
- **The result:** 38 / 39 steps plus the same known gap as the hand-written reference (Rust
  escapes Unicode grapheme extenders in `{:?}`, the library copies them).
- **The cost:** the logs take this agent's handler to 0.97 of Anchor's CU, against 0.62 for the
  reference. Its formatting is correct but not tuned.

## What the agents reported missing

Folded into the brief template and the library after this round:

- `rec` is a keyword. The brief's own examples used it.
- `logBuf` and the formatters (`fmtBase58`, `fmtU64`, `fmtDebugStr`) for `msg!` lines.
- The lean-svm core API (loads, stores, `stackAlloc`, `AccountView`, `LeanSVM.CPI.*`, the meta
  layout). The agents had to infer it from the generated code, since `vendor/` was off limits.
- A `stackAlloc` buffer dies with its function: helpers take the caller's buffer.
- Accounts of other programs have no record. Read them live, before a CPI that changes them
  (Anchor's copy), unless the Rust code calls `reload()`.
- The heap map: what `heapScratch` / `heapDetach` / `heapUser` are free for.
- `invokeId`, a CPI to a program id read from data. Added to `Sol2Lean.Svm`; the multisig agent
  wrote it by hand.
- Smaller items: where `fuel_dec` lives, that `requireA c code` = `SolanaM.require c (aerr code)`,
  what a "known gap" step is, and `rdU16`'s doc comment (it was `bool`'s).

## Limits

- **Five programs that phase 0–2 had already ported, oracles included.** They are public examples
  and the multisig is deployed, so the model may know their Rust. The Lean side (interface,
  library, lean-svm) is this project's own and appears nowhere else. A blind trial needs programs
  no one has ported, with an oracle written or captured independently: the next step.
- **The oracle is the scenarios plus the variants, or the mainnet history plus the variants.**
  Phases 0–2 measured what it catches:
  - the phase-0 hand-port mutants;
  - 271 / 325 check-removal mutants, with the 54 others shown unreachable.

  A handler bug that no step or variant exercises would pass. The handlers are tested, not proven.
- **Isolation is by instruction**, enforced only for what is written (the evaluator), not for
  what is read.
- **One agent run per program.** No variance measured; the results are a first sample, not a rate
  with an error bar.

## Consequences

1. **For the programs ported so far, handler translation is not the bottleneck.** Once the
   Anchor layer is generated and the interface is described, agents write correct handlers in
   one or two gate runs. What remains hard is the oracle: its scenarios, its traffic and its
   variants.
2. **The brief is part of the product.** Every friction the agents met was a gap in it, and the
   gaps are cheap to fix.
3. **Next steps:**
   - **A blind trial:** deployed Anchor programs never ported, with their mainnet history as the
     oracle (capture + replay + variants need no hand-written scenario), measured over several
     runs.
   - **Generate the CPI calls** of the Rust handlers (`CpiContext`, signer seeds), the main
     source of handler lines.
   - **Phase 4:** proofs about handlers, through the solanalib bridge.
