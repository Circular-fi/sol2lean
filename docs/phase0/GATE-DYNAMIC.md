# Gate — dynamic Borsh data without a heap

Question left open by phase 0: the three first ports only had fixed-size accounts. Does the
absence of a heap in lean-svm force a redesign once accounts and arguments hold `String`,
`Vec<String>`, or a size that follows the data?

Two Anchor 1.2.1 programs from solana-developers/program-examples (@f766367) were ported:

| Program | Dynamic data |
|---|---|
| `basics/favorites` | `color: String` and `hobbies: Vec<String>` in a PDA **and** in the instruction arguments. `init_if_needed` on a program account. `msg!` with a `Pubkey` (base58), a `String` (`Display`) and a `Vec<String>` (`{:?}`) |
| `basics/realloc` | `message: String` in a keypair account. `init` with `space = 8 + 4 + len`, then `realloc` (`realloc::payer`, `realloc::zero`) on every update |

## Verdict

**Gate passed for these shapes: no redesign of the program or of its ABI.** Zero-copy is
enough:

- **Arguments.** Borsh and UTF-8 are validated in place; the arguments stay as slices of the
  instruction data.
- **Stored accounts.** The same Borsh/UTF-8 rules are validated in place. At exit the data is
  rewritten with `memcpy`, following Anchor's `BpfWriter`:
  - `AccountDidNotSerialize` (3004) when the data no longer fits;
  - the bytes after the new encoding are left as they were (a shorter update keeps the old tail);
  - `#[max_len]` sizes the account but is never enforced.
- **`realloc`.** The port follows Anchor 1.x codegen plus `AccountInfo::resize`:
  - `InvalidArgument` when the payer is the account;
  - `AccountReallocExceedsLimit` against the current size, `InvalidRealloc` against the original;
  - a System transfer up to the new rent minimum;
  - a direct refund when shrinking;
  - zero-filled growth.
- **`msg!` text.** Lines are rebuilt byte for byte (base58, `Display`, `<str as Debug>`). They
  are built in the sBPF heap region, used as a raw arena, because a 7 KB line does not fit in the
  4 KiB stack frame. lean-svm never allocates, but the region is there for every program.

The remaining risk is narrower than "dynamic data": see "Where it would break" below.

## Results

| | favorites | realloc |
|---|---|---|
| Rust lines | 62 | 62 |
| Lean port lines | 160 | 107 |
| Scenario steps (match / total), both rent configurations | 39 / 39 | 29 / 29 |
| Mutants killed (port and shared library) | 10 / 10 (one only with `--strict-logs`) | 7 / 9 (2 equivalent: zero-fill always overwritten at exit; `ConstraintSigner` preceded by the create CPI) |
| ELF size, Anchor v0 → Lean v3 | 157 904 → 14 176 B (11.1×) | 152 528 → 10 072 B (15.1×) |
| CU Lean / Anchor, successful steps, median [min..max] | 0.61 [0.39..0.80] | 0.46 [0.25..0.82] |
| CU Lean / Anchor, error paths, median | 0.17 | 0.16 |
| Successful steps with a log difference | 1 (combining mark, below) | 0 |

The mutation pass found two scenario gaps, both now covered:

- 3- and 4-byte overlong UTF-8 forms (only the 2-byte form was tested);
- `update` on a read-only account without growth (the only read-only test grew the account, so the CPI failed first).

Scenario highlights:

- UTF-8: invalid byte, overlong, surrogate, truncated, above U+10FFFF, lone continuation, plus
  valid 2-, 3- and 4-byte characters and U+10FFFF.
- Borsh framing: a `Vec` count of `u32::MAX`, a length past the data, trailing bytes, missing
  fields.
- Sizes: exactly the space, one byte over, over `max_len` but fitting, 250 empty strings, a
  1 000-byte argument.
- `init_if_needed` on a pre-funded PDA.
- Synthetic stored accounts: wrong size, invalid UTF-8, under-funded, foreign discriminator,
  length past the end.
- realloc: grow, shrink, same size, empty, 1 000 bytes and back, payer equal to the account,
  payer without funds, read-only account, missing or System-owned account, pre-funded init.
- A shrink of an under-funded account, where Rust panics in `checked_sub().unwrap()`.

## What it took

- **`Sol2Lean/Borsh.lean` (286 lines):**
  - the `core::str::from_utf8` validator, with an 8-byte ASCII fast path;
  - Borsh readers over a byte range and writers with Anchor's bound;
  - base58 on 32-bit limbs;
  - `<str as Debug>` escaping.
- **`Sol2Lean/Constraints.lean`:** `acctResize`, `anchorRealloc`, `heapBase`.
- **`Sol2Lean/Core.lean`:** `rustPanic`.
- **lean-svm patch:** a sixth syscall, `abort`. All lean-svm proofs still build.
- **Harness:** a `--strict-logs` mode compares logs as hard differences when both sides succeed.

Traps met on the way:

1. **lean-svm rejects some `UInt8` operations** (`UInt8.shiftRight`). Work in `UInt64`.
2. **Rust panics have to be reproduced.** In sBPF v3, address 0 is mapped (it holds the
   constants), so "load address 0" does not trap. A load from an unmapped address does end in
   `ProgramFailedToComplete`, but it burns the whole CU budget (200 000 where Rust used 3 050).
   The `abort` syscall reproduces a panic exactly.
3. **Naive byte loops are expensive.**
   - UTF-8 validation of 1 000 bytes cost 20 124 CU before the ASCII fast path and 4 497 after
     (Rust: 5 993).
   - Base58 one byte at a time put favorites at 1.18× Anchor's CUs; 32-bit limbs bring it to 0.61×.
4. **`<str as Debug>` escapes some non-ASCII characters** (grapheme extenders, non-printables,
   decided by Unicode tables). The port copies non-ASCII bytes as is, so a hobby starting with
   U+0301 logs `"́a"` where Rust logs `"\u{301}a"`. This is the only success-path log difference;
   ASCII escaping, quotes, controls and printable non-ASCII all match.

## Where it would break (not exercised; extrapolation)

- **Mutating dynamic collections in place.** Inserting into or removing from the middle of a
  stored `Vec`, sorting, map-like structures: without an allocator these become `memmove`
  arithmetic over the account buffer. That is feasible, but it is the first place where a port
  stops being a transliteration.
- **Nested dynamic types** (`Vec<Struct { String, Vec<…> }>`). The readers compose, but handler
  logic turns into offset bookkeeping. A generator should emit typed accessors.
- **Heap exhaustion parity.** Rust deserializes into a 32 KiB bump heap that never frees. A large
  enough account (accounts can hold up to 10 MiB) makes the Rust program abort where the
  zero-copy port succeeds. Inputs here are capped by the transaction size (~1.2 KB), so this was
  not reached. A migration of programs with large dynamic accounts must model the Rust allocator
  or accept this as a documented divergence.
- **Logs with non-ASCII `{:?}`.** Exact parity needs Unicode tables.

## Consequence for the plan

Phase 1 (differential on real traffic) and phase 2 (generator) can go ahead with dynamic Borsh in
scope. Before phase 3, the next gate is narrower: **a program that mutates a stored dynamic
collection** (push / remove / reorder), plus a check of heap-exhaustion parity on a large
account.
