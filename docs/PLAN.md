# Plan

Context and state of the art: see the research summary that started the project (2026-11-30).
In short: no public tool migrates a Rust/Anchor program to deployable Lean; Rust→Lean tools
(Aeneas, Lusterna, Aristotle) produce verification models that lean-svm cannot compile; the only
migrations so far are manual (percolator-lean, lean-amm).

## Principles

1. The differential (original ELF vs Lean ELF on the same transactions) is the acceptance test.
   It does not depend on which Lean→sBPF compiler wins.
2. Keep the original program's ABI byte for byte (instruction/account discriminators, account
   layouts, error codes, events), so clients keep working and the program can be upgraded in place.
3. Proofs state exactly what they cover. Unproven parts (account checks, CPI, compilation) are
   listed and tested.
4. Pin lean-svm; carry local patches as files, never edit the pinned tree silently.

## Phases

| Phase | Content | Deliverable | Go / no-go |
|---|---|---|---|
| 0. Measure | Hand-port 3 programs (anchor-vault, escrow, token-swap AMM) to lean-svm @143c1ad; note every friction | `docs/phase0/CATALOG.md` (Anchor → lean-svm mapping, impossibles), `docs/phase0/REPORT.md` (effort, diffs, CU, size) | If most target programs need heap or a deep redesign, shrink scope to the differential alone |
| 1. Differential | Generalise the capture/replay core of `sol-decoder/dist/amm-quote` into a generic "ELF A vs ELF B" tool | CLI + equivalence report | Phase-0 ports pass on real traffic, or every gap is explained |
| 2. Skeleton | IDL + source → Lean generator (discriminators, account validation, Borsh fixed layouts, errors, events) with validation theorems | generator + examples | Generated skeletons pass the differential on all validation error paths |
| 3. Handlers | Agent loop gated by lean-svm compile + differential | pipeline | Acceptance rate and human effort measured on 5 programs |
| 4. Specs | solanalib ↔ `SvmState` bridge | research prototype | Depends on phase 3 |

## Phase 0 programs

| Program | Source | Anchor | Why |
|---|---|---|---|
| anchor-vault | `MidTermDev/lean-Solana-client` tests/programs/anchor-vault | 0.32.1 | PDA init, ATA init via CPI, PDA-signed transfer, has_one, events, custom errors |
| escrow | `solana-developers/program-examples` tokens/escrow/anchor @f766367 | 1.2.1 | Token-2022 interface, init_if_needed, close, transfer_checked |
| token-swap | `solana-developers/program-examples` tokens/token-swap/anchor @f766367 | 1.2.1 | AMM math, LP mint, several PDAs |
