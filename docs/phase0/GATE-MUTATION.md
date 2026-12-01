# Gate — stored collections mutated in place

Question left open by the dynamic-data gate: what happens when a program *modifies* a stored
dynamic collection? The cases are a vector replaced by one of another length (so the fields after
it move), an element set in the middle of a structure, and Rust's heap running out on large
accounts.

Program: **the Serum multisig** as maintained in `solana-foundation/anchor` `tests/multisig`
(@0856c92, 280 lines of Rust), built against anchor-lang 1.2.2. It is an existing, classic
program, not written for this gate.

| Instruction | What it does to stored collections |
|---|---|
| `set_owners(owners)` | replaces `owners: Vec<Pubkey>` with a vector of any length; `threshold` and `nonce`, stored after it, move; lowers the threshold below the new length |
| `approve` | `signers[i] = true` inside `Transaction`, followed by `did_execute` (index past the end: Rust panics) |
| `create_transaction` | stores `Vec<TransactionAccount>` (structs with Borsh bools), `Vec<u8>`, `Vec<bool>` in a `#[account(zero)]` account |
| `execute_transaction` | rebuilds an instruction from the stored data, forces the multisig signer to a read-only signer, invokes it with every remaining account, often **the multisig itself** (self-CPI into `set_owners` / `change_threshold`), then writes back Anchor's cached copy of the transaction |

## Verdict

**Gate passed.** The port needed no redesign:

- 66 functional steps match under both rent configurations;
- 12 / 12 mutants are killed;
- the only remaining divergence is Rust heap exhaustion. It sits on states this program cannot
  reach. It is now measured, explained, and modelable.

How each pattern maps:

- **Fields that move.** `set_owners` reads `threshold` and `nonce` before rewriting `owners`, then
  serializes the tail at its new place, exactly as `exit` re-serializes the struct. Mutant MS1,
  which writes them at their old offsets, is caught.
- **Element update.** For `signers[i]`, the re-serialization differs from the stored bytes in one
  byte, so an in-place write is equivalent. An out-of-range index triggers `rustPanic` (`abort`),
  exactly like Rust's index panic. This case is reachable: approve an old transaction after the
  owners grew.
- **Cached copy (catalogue trap 2, now reachable and reproduced).** A transaction can execute
  `approve` on *itself* through the multisig's signer PDA when that PDA is an owner. The inner
  `approve` sets a flag; the outer `exit` then writes back the copy it deserialized before the
  CPI, erasing the flag. The port snapshots the serialized transaction before the CPI and writes
  it back with `did_execute = true`. Without the snapshot (mutant MS3) the flag survives and the
  differential catches it.
- **Dynamic CPI.** The metas point into the stored account data; the infos are every remaining
  account (duplicates resolved); the signer is forced read-only; the instruction data is read in
  place. The walker, metas, infos and snapshot live in the sBPF heap region, because
  `remaining_accounts` is unbounded.
- **`#[account(zero)]`.** The order is the duplicate-mutable check, `len < 8` →
  `AccountDidNotDeserialize`, discriminator ≠ 0 → `ConstraintZero` (2013), then
  `try_from_unchecked`, `mut`, rent.

## Results

| | multisig |
|---|---|
| Rust lines / Lean port lines | 280 / 399 |
| Scenario steps, both rent configurations | 63 / 76 match. The other 13 are heap-exhaustion probes (known gap, below); 0 divergence |
| Mutants killed | 12 / 12. Three first survived and exposed scenario gaps: the signer stored writable, the needed account last among remaining accounts, a threshold equal to the owner count |
| ELF size, Anchor v0 → Lean v3 | 146 200 → 13 616 B (10.7×) |
| CU Lean / Anchor, successful steps, median [min..max] | 0.38 [0.33..0.62]; `execute_transaction` with a self-CPI 6 400 vs 10 554 |
| CU Lean / Anchor, error paths, median | 0.27 |
| Successful steps with a log difference | 0 |

Steps covered:

- the original JS test flow: create, propose `set_owners`, approve, execute, execute again;
- owners growing 3 → 5, an approve whose index is past `signers` (panic);
- owners overflowing the 200-byte account (the inner `AccountDidNotSerialize` aborts the whole
  `execute`);
- owners shrinking below the threshold (threshold lowered), then `InvalidThreshold`,
  `NotEnoughSigners`, `AlreadyExecuted`;
- shrink-then-grow, a non-owner approving or proposing, `ConstraintZero`, a 4-byte or too-small
  `zero` account, a System-owned account, `is_signer = 2`, a stored `did_execute = 2`;
- a wrong signer PDA, `set_owners` called without the PDA signature, the program missing from the
  remaining accounts, a cross-multisig approve (`has_one`), the self-approval write-back, a
  duplicated account list.

## Rust heap exhaustion — measured and explained

Rust deserializes accounts into a 32 KiB bump allocator that never frees. The zero-copy port
allocates nothing, so past a certain size the original aborts (`ProgramFailedToComplete`) where
the port succeeds. The harness bisects the frontier on synthetic stored transactions, for
`approve`:

| Stored field | Rust succeeds up to | Rust fails from | Why |
|---|---|---|---|
| `data: Vec<u8>` | 31 937 bytes | 31 938 bytes | Borsh reads a `Vec<u8>` in one allocation; the other allocations of the instruction take 831 bytes |
| `accounts: Vec<TransactionAccount>` (34 B) | 480 elements (16 320 B) | 481 elements | Borsh pre-allocates at most 4 096 B (120 elements), then grows by doubling: 120, 240, 480, 960. The bump allocator keeps every old block, so 480 elements cost (120+240+480)×34 = 28 560 B and the 481st needs 960×34 more |

Consequences:

- For this program the divergence is **unreachable**. Only the program writes its accounts, and it
  only stores what fits in one transaction's arguments (about 1.2 KB).
- For a program that accumulates data across transactions (push in a loop, `realloc` growth), it
  *is* reachable and must be handled.
- **It is modelable exactly.** The cost of a deserialized `Vec<T>` is the sum of its capacity
  sequence (Borsh's cautious hint, then doubling) times `size_of::<T>()`; a `Vec<u8>` costs its
  length. The rest of an instruction is a constant per instruction and per account count. A
  generator can emit this accounting and abort where Rust would, with the constants calibrated by
  the harness's bisection. That model is specific to the Borsh, Anchor and allocator versions:
  pin them, and re-calibrate on upgrade.

## Consequence for the plan

Phase 3 (agent-translated handlers) is unblocked for programs with fixed and dynamic Borsh data,
including in-place mutation and dynamic CPI. Two items move into phase 2, generator scope:

1. **Cached-copy semantics.** The generator must know, per instruction, which accounts can be
   touched by a CPI while Anchor holds a copy, and emit a snapshot/write-back (or prove the
   account untouched).
2. **Optional Rust heap model,** emitted from the deserialized types, with constants calibrated by
   bisection. It is needed only when the program can grow stored collections beyond about 16 KB.
