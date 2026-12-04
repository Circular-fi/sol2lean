# Phase 0 report — hand-porting three Anchor programs to lean-svm

Date: 2026-11-30. lean-svm pinned at `143c1ad` plus `vendor/patches/0001` (5 syscalls).
Reproduce everything: `scripts/phase0.sh` (add `originals` to rebuild the Anchor ELFs).

## Verdict

**Go for phases 1 and 2, with one gate before phase 3.** The three programs were ported by
hand with their ABI byte for byte and **no redesign**:

- on 128 scenario steps × 2 rent configurations, no hard divergence;
- the single documented gap is Anchor 0.32's IDL instructions.

The plan's no-go condition ("most programs need heap or a deep redesign") is not met. But the
sample is biased: all three programs have fixed-size accounts. The gate is a fourth port using
dynamic Borsh data (`Vec`, `String`, `Option` of structs). lean-svm has no heap, so that is the
main remaining risk.

What phase 0 showed beyond "it can be done":

1. **85–90 % of each port is Anchor plumbing**: dispatch, account types, constraint order,
   error codes, init/close, exit. All of it is fully specified by the macro expansion, so phase 2
   can generate it. Handlers are a small part (about 20 lines of 208 for anchor-vault, 25 of 229
   for escrow, about 90 of 585 for token-swap including the u128 math).
2. **The differential found a real semantic error that reading the code missed.** The Rust ATA
   builder derives the address itself, which gives `MissingAccount` instead of `InvalidSeeds`.
3. **Mutation testing found where the scenarios were blind**, two of the gaps security-relevant:
   - a taker paying with another mint;
   - a refund sent to someone else's account.

   It also separated checks that tests can reach from checks that only a proof can justify.
4. **Rust `u128` code needs exact emulation.** lean-svm's `mulDiv64` is not equivalent, as
   mutant S11 shows on `withdraw u64::MAX`.

## Results

| | anchor-vault | escrow | token-swap |
|---|---|---|---|
| Source | Lean Client tests, Anchor 0.32.1 | program-examples, Anchor 1.2.1, Token-2022 | program-examples, Anchor 1.2.1, SPL Token |
| Rust lines (non-test) | 139 | 398 | 888 |
| Lean port lines | 208 | 229 | 585 |
| Scenario steps (match / total) | 39 / 40 (1 known gap: IDL) | 40 / 40 | 48 / 48 |
| Same under mainnet rent (5080 lamports/byte at threshold 2.0) | yes | yes | yes |
| Mutants killed | 10 / 12 | 7 / 8 applicable (+2 on library code, not applied) | 11 / 12 |
| Surviving mutants | overflow bounded by supply; rent check after `CreateAccount` | 0.32-style `init` (same final state, other CUs) | invariant check (holds for correct math: a theorem, not a test) |
| ELF size, Anchor v0 → Lean v3 | 222 488 → 13 104 B (17.0× smaller) | 225 640 → 19 512 B (11.6×) | 308 744 → 31 904 B (9.7×) |
| CU Lean / Anchor, successful steps, median [min..max] | 0.54 [0.54..0.82] | 0.80 [0.72..0.85] | 0.90 [0.55..1.09] |
| CU Lean / Anchor, error paths, median | 0.14 | 0.54 | 0.64 |

CUs come from LiteSVM 0.18.2 (Agave 4.3.2) and include the token and ATA programs called by
CPI, which dominate successful steps. Lean is more expensive than Anchor (up to +9 %) on deposits
into an existing pool. The cause is `Sol2Lean.div128`, a 128-step bitwise division; a faster
division is an easy win.

Update (2026-12-04): `div128` is now Knuth's division on 64-bit words (`Sol2Lean.U256`). On the
same scenarios, token-swap's successful steps cost a median of 0.75 [0.55..1.00] of the
original's CUs, and the deposits 0.80 to 0.86.

Logs compare as follows:

- On successful paths they are identical, including `Instruction: …`, `Program data:` events and
  the formatted `Traded … for …` line.
- On error paths the original prints `AnchorError …` lines, which the ports omit. These count as
  soft differences.

## Effort

Wall-clock time of an AI agent (Claude), from file timestamps on 2026-11-30 (CET), builds
included. This says nothing about how long a human would take:

| Span | What |
|---|---|
| 12:43 → 13:05 | lean-svm clone, build, patch, Sol2Lean layer, harness, first anchor-vault differential |
| 13:05 → 13:08 | anchor-vault mutants |
| 13:08 → 13:15 | escrow port, differential, mutants |
| 13:15 → 13:27 | token-swap port (u128 module included), differential, mutants, fixes to scenario coverage |

Code size: the Sol2Lean layer is 1 073 lines (generated tables included), the harness
1 059 lines, the tools 135 lines.

The costly part is not the business logic. It is establishing the exact semantics of Anchor
and SPL:

- check order and error codes;
- which checks are live and which are dead code;
- what the Rust instruction builders actually emit;
- version differences.

That is exactly what a generator should own.

## What was built

| Path | What |
|---|---|
| `vendor/patches/0001-sol2lean-extra-syscalls.patch` | `sol_log_data`, `sol_log_` over a buffer, `sol_create_program_address`, `sol_try_find_program_address`, `sol_get_rent_sysvar`, with `SvmState` models; all lean-svm proofs still build |
| `ports/Sol2Lean/` | Anchor-compatibility layer: account walker with duplicates, account types, constraints, init/close (0.32 and 1.x), CPIs, PDAs, rent, events, exact u128, decimal formatting |
| `ports/Ports/{AnchorVault,Escrow,TokenSwap}.lean` | the three ports |
| `harness/` (`s2l-diff`) | differential runner. Hard comparisons: result, all accounts, events, return data. Soft: logs and CUs. Two rent configurations; scenarios mirror the programs' own tests plus validation paths and synthetic states |
| `tools/anchor_consts.py`, `tools/anchor_errors.py` | generators for program ids, discriminators and Anchor error tables, the seed of phase 2 |
| `tools/mutants.py`, `docs/phase0/mutants-*.json` | mutation check of a port against its scenario |
| `docs/phase0/expanded/` | macro expansions used as the specification |
| `docs/phase0/CATALOG.md` | construct-by-construct mapping, traps, gaps |

## Limits of this phase

- **Selection bias.** No heap data, `realloc`, `zero_copy`, `remaining_accounts` or return data.
- **Single runtime.** One runtime (LiteSVM / Agave 4.3.2). No cross-check yet on the Lean
  Client VM or qedsvm.
- **Hand-written scenarios.** Phase 1 replaces them with captured mainnet traffic.
- **Mixed ISA versions.** The originals run as sBPF v0 and the ports as v3, so CU comparisons
  mix ISA versions.
- **No proofs written.** The ports are in `SolanaM` over `SvmState`, so account-validation and
  invariant theorems can be stated on them; that is phase 2/4 work. Surviving mutant S2
  (the swap invariant) is the natural first theorem.
- **Mutants limited to port files.** Mutating the shared `Sol2Lean` layer is not supported yet.

## Gate on dynamic data — passed (2026-11-30)

Two more ports cover `String`, `Vec<String>`, variable account sizes and `realloc`, with no
redesign:

- favorites: 39/39 steps, 10/10 mutants;
- realloc: 29/29 steps, 7/9 mutants (both survivors are equivalent).

See [GATE-DYNAMIC.md](GATE-DYNAMIC.md). The open risk narrows to programs that mutate stored
collections in place, and to parity with Rust's heap exhaustion.

## Gate on in-place mutation — passed (2026-11-30)

The Serum multisig, from the Anchor repository tests, was ported with no redesign:

- 63/76 steps match; the other 13 are heap-exhaustion probes (known gap);
- 12/12 mutants killed.

It covers a vector replaced by one of another length (fields after it move), an element set
inside a struct, a self-CPI through a stored instruction, and Anchor's cached-copy write-back.
Rust heap exhaustion is bisected and explained: 31 937 bytes of `Vec<u8>`; 480 34-byte elements,
because Borsh doubles capacity and the bump allocator never frees. It cannot be reached by this
program. See [GATE-MUTATION.md](GATE-MUTATION.md).

## Next steps

1. **Phase 3 is unblocked.** Phase 2 must include cached-copy snapshots and, for programs that
   grow stored collections, a calibrated Rust heap model.
2. **Phase 1:** move the capture/replay core of `sol-decoder/dist/amm-quote` behind `s2l-diff`.
   Run real transactions of a deployed program against "original ELF vs candidate ELF", using
   dated snapshots.
3. **Phase 2:** generate steps 1–4 and 6 of each instruction (CATALOG §1) from the expansion,
   with the Sol2Lean layer as target. Measure it against the three hand ports: the generated code
   must pass the same scenarios and mutants.
4. **Upstream-independent hygiene:**
   - faster `div128` (done: `Sol2Lean.U256`);
   - `AnchorError` log lines (base58 encoder);
   - mutants over the shared layer;
   - a second executor (Lean Client `leansol run` or qedsvm) in the differential.
