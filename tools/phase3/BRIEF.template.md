# Task: write the handlers of `{{NAME}}` in Lean (lean-svm)

`{{NAME}}` is an Anchor program (anchor-lang {{ANCHOR}}, codegen profile {{PROFILE}}). Its Rust
source is in `rust/`. Everything Anchor generates has already been generated in Lean, in
`ports/Gen/{{MODULE}}/`:

- the instruction dispatch;
- argument decoding;
- account validation (every `#[account(...)]` constraint, `init`, PDAs, …);
- Borsh layouts;
- re-serialization of mutable accounts at exit, `close`;
- events.

That code is tested equal to the original. **You write the instruction bodies — the Rust
`pub fn` handlers — in `ports/Gen/{{MODULE}}/Handlers.lean`, and nothing else.**

Instructions:
{{INSTRUCTIONS}}

The oracle is {{ORACLE}}. `./check.sh` does three things:

1. compiles `Gen.{{MODULE}}.Program` with Lean;
2. compiles it to sBPF with lean-svm;
3. runs it against the original ELF on the oracle.

It prints what disagrees, and the task is done when it exits 0. A step marked *known gap* is a
documented difference of the generated code (e.g. instructions the original was compiled with and
the port deliberately does not support) or of the environment (`cu-budget`: the original runs out
of compute units where the cheaper port fails with its own error). It does not count. Logs are compared loosely: a
missing `msg!` line does not fail. The line that Anchor logs of an error is compared exactly (see *Where an error
comes from*). Results, account bytes, lamports, events (`emit!`) and return
data are compared exactly. When a known gap explains a transaction, the report lists it
(signature, kind, gap, both results).

{{COVERAGE}}


## Rules

- Edit only `ports/Gen/{{MODULE}}/Handlers.lean`. Do not edit the generated files, the library
  (`ports/Sol2Lean/`), `check.sh` or anything else.
- Work only inside this directory. In particular, do not read `{{ROOT}}` (it contains reference
  solutions) or any other directory outside this workspace.
- **Keep every scratch file in `tmp/` inside this workspace**, never in a shared temporary or
  scratchpad directory: other runs work in parallel and would read or overwrite your files.
- Use `./check.sh` as your only test. Stop after 40 runs if it still fails, and report where you
  are.
- No `sorry`, no `axiom`.

## How a handler sees its instruction

`@[noinline] def handle<Ix> (ctx progId : Ptr) : SolanaM Unit`, where `ctx` points at cells
(8 bytes each) laid out in `Types.lean` as `Ctx<Ix>.*`:

- **accounts:** `← loadU64 ctx Ctx<Ix>.<field>` is the field's `AccountView`, a pointer into the
  input. Use the `AccountView.*` accessors (`keyPtr`, `ownerPtr`, `dataPtr`, `lamports`,
  `dataLen`, `isSigner`, …) and the SPL accessors (`tokAmount`, `mintDecimals`, `mintSupply`, …).
- **decoded accounts of this program** (`Account<T>`, `ProgramAccount<T>`): the record of type
  `T` at `ctx + Ctx<Ix>.<field>Rec`. Field `f` sits at offset `T.f_f`:
  - integers, bools and unit enums: one cell holding the value (`u128`: two cells, low first);
  - `Pubkey`, `[u8; N]`: one cell holding a **pointer** to the bytes;
  - `Vec<T>`, `String`: three cells, `[ptr to the first element, count, byte length]`. The
    pointer is past the 4-byte length prefix; `exit` writes the prefix from the count. The
    elements stay **serialized** (Borsh) at their encoded stride (32 bytes for a `Pubkey`, a
    struct's encoded size, e.g. 41 for `{ Pubkey, u64, u8 }`): read them at their byte offsets;
  - `Option<T>`: a tag cell (0/1), then `T`'s cells;
  - nested structs: their fields inline.
- **arguments:** at `ctx + Ctx<Ix>.arg_<name>`, same cell rules.
- **bumps** found by the validation: `Ctx<Ix>.bump_<field>`. A handler that derives the same PDA
  again (`find_program_address` with the same seeds) can read it there.
- **`ctx.remaining_accounts`:** the account walker `heapWalker` is positioned after the declared
  accounts. Use `walkRemaining heapWalker` and `nextAcc heapWalker`.

**Writing an account of this program: write its record cells, not the account's bytes.**

- `exit` serializes every `mut` / `init` record after your handler, as Anchor's `exit` does.
  `T.exit acc rec` is Anchor's `try_serialize` (the discriminator, then the record's Borsh body;
  `AccountDidNotSerialize` when it does not fit). Call it yourself for an account of type `T` that
  the handler loads itself.
  From Anchor 0.27 it skips an account the handler closed, as Anchor does: one owned by the System
  program with no data (`anchorIsClosed`). A Rust `account.close(dest)?` in the handler body is
  `{{CLOSE}} acc dest` (this Anchor version's `common::close`); nothing else is needed.
- To set a `Pubkey` or `Vec` field, point its cell(s) at the new bytes (an argument's cells, a key
  pointer, a buffer you filled).
  - The bytes must still exist when `exit` runs, after your handler returns. A `stackAlloc`
    buffer does not survive; use `heapUser`, an argument's cells or account data.
  - A `String` / `Vec` field takes all three cells: pointer, count, byte length. For a
    `String` or `Vec<u8>`, count = byte length.
  - Changing an element's bytes where the cell points (in the account data) is safe: `exit` copies
    from the cell's pointer. A `Vec` that grows or shrinks cannot change in place (the fields after
    it would move): build the new elements in `heapUser` and point the three cells at them.
- **An account of this program the validation does not decode** (an `UncheckedAccount` /
  `AccountInfo` the handler deserializes): `T.tryDeserialize acc rec` is `T::try_deserialize`.
  - Data shorter than 8 bytes is `AccountDiscriminatorNotFound` (3001; 161 in 0.14), another
    discriminator `AccountDiscriminatorMismatch`, a body that does not decode
    `AccountDidNotDeserialize`.
  - It fills the record `rec` (`T.cells` bytes: `heapUser`, or `stackAlloc T.cells` in the
    function that uses it) as validation fills an `Account<T>`'s.
  - It does not check the owner; `Account::try_from` checks it first
    (`AccountOwnedByWrongProgram`): compare `AccountView.ownerPtr acc` with `progId`.
  - `T.loadAcc acc rec` decodes the body without the discriminator checks
    (`try_deserialize_unchecked`).
- `T.detach rec` copies a record's borrowed fields aside. It reproduces Anchor's deserialized
  copy: call it before a CPI that may rewrite that same account if Rust writes the struct back
  after the CPI.

Errors and panics:

- Program errors: `SolanaM.fail (aerr err<Name>)` / `SolanaM.require cond (aerr err<Name>)`, with
  the constants in `Types.lean`. `requireA cond code` is the same as
  `SolanaM.require cond (aerr code)`.
- Anchor framework errors: `aerr AErr.<name>` (1.x, 0.27–0.32) or `aerr AErr014.<name>` (0.14).
  `require_eq!` … `require_gte!` are `AErr.requireEqViolated` (2501), `requireKeysEqViolated`,
  `requireNeqViolated`, `requireKeysNeqViolated`, `requireGtViolated`, `requireGteViolated` (2506).
- **Where an error comes from.** Clients read an error from the line Anchor logs of it, and the generated entrypoint
  writes that line. What you give is the error and its origin:
  - `require!(cond, E)`, `err!(E)`, `error!(E)` log the file and the line of the macro: `errAt errE Src.<file> <line>`
    in the place of `aerr errE`. `Src.…`, in `Types.lean`, names the source files;
  - `E.into()`, `.ok_or(E)?`, and whatever else makes an error without these macros: `aerr errE`;
  - `require_keys_eq!(a, b, E)` also logs both keys: `requireSameKey aPtr bPtr (errAt errE Src.<file> <line>)`;
    `require_eq!`, `require_neq!`, `require_gt!`, `require_gte!` both values: `requireValues cond a b (errAt …)`,
    `requireValuesI64` for two `i64`. `failKeys` and `failValues` do it without the test.

  Anchor 0.14 logs the `ProgramError` alone (`Custom program error: 0x12c`): `aerr errE` everywhere.
- Solana `ProgramError`s (`ProgramError::InvalidAccountData`, `InvalidArgument`, …): LeanSVM's
  `Err.<name>` (`Err.invalidAccountData`, `Err.invalidArgument`, `Err.arithmeticOverflow`, …),
  e.g. `SolanaM.require ok Err.invalidAccountData`.
- A Rust panic (index out of bounds, `unwrap` on `None`, arithmetic overflow when the build checks
  it, see `rust/Cargo.toml` and `rust/workspace-Cargo.toml` `overflow-checks`) is `rustPanic`.
- **Error code 0 is success once compiled.** lean-svm returns an error's code as the program's
  result, so `SolanaM.fail 0` (or a computed code that can be 0) fails in Lean but is `pure ()` in
  the compiled program: the caller goes on, and so does `exit`. Never fail with 0. To end early,
  return a flag from the helper and branch on it.

Return values: a handler whose Rust returns `Result<T>` with `T` other than `()` sets the return
data to `T`'s Borsh bytes (Anchor does it after the handler, before `exit`). The generated code
does not: call `setReturnData ptr len` at the end of the handler.

Arithmetic and time (`Sol2Lean.Num`):

- **Overflow checks.** With `overflow-checks = true`, Rust's `a + b`, `a - b`, `a * b` on integers
  panic on overflow. Use `addChk` / `subChk` / `mulChk` (u64), `addChkMax a b max` /
  `mulChkMax` (narrower unsigned types: `max = 0xFFFFFFFF` for `u32`), `addChkI64` / `subChkI64`
  (i64). `/` and `%` panic on zero in every build: `divChk` / `remChk`.
- **`checked_*().ok_or(err)?`** is a program error, not a panic: `addOr a b (aerr code)`, `subOr`,
  `mulOr`, `divOr`, `addOrI64`, `subOrI64`.
- **`u128` in memory** (16 bytes, low word first: a record's `u128` field, `out` may be an
  operand): `add128Or a b out (aerr code)`, `sub128Or`, `mul128Or`, `div128Or` for
  `checked_*().ok_or(err)?`; `add128Chk a b out`, `sub128Chk`, `mul128Chk`, `div128Chk` for the
  operators (a panic). `add128` / `sub128` / `mul128` return `false` instead of failing
  (`checked_*` and a `match`).
- **`i64` division:** `/` and `%` round toward zero and panic on a zero divisor and on
  `i64::MIN / -1`, in every build: `divChkI64`, `remChkI64`. `checked_div` / `checked_rem` with
  an error: `divOrI64 a b (aerr code)`, `remOrI64`. `div_euclid` / `rem_euclid` (rounding down
  when the divisor is positive): `divEuclidI64`, `remEuclidI64`.
- **`i64` absolute value:** `absI64` is `unsigned_abs`, which never fails. `.abs()` panics on
  `i64::MIN` with overflow checks: `absChkI64`. `checked_abs().ok_or(err)?`: `absOrI64 a err`.
- `satSub`, `satAdd`, `minU`, `maxU` are pure.
- **`i64`** values are their two's-complement bits in a `UInt64` cell. Compare them with `sLt`,
  `sLe`, `sGt`, `sGe` (pure `Bool`), never with `<` on the bits. `sNeg a` is `a < 0`.
- **`Clock::get()?`:** `clockUnixTimestamp` (an `i64`), `clockSlot`, `clockEpoch`, one syscall
  each. To read it once: `let _ ← getClock buf` (LeanSVM) fills 40 bytes: `slot` (0),
  `epoch_start_timestamp` (8), `epoch` (16), `leader_schedule_epoch` (24), `unix_timestamp` (32).

Other building blocks:

- **Logs (`msg!`):**
  - `LeanSVM.log "literal"` logs a constant line;
  - `logBuf ptr len` (`sol_log_`) logs bytes you built at runtime. Build them in a buffer with
    writers of the form `(buf off : UInt64) : SolanaM UInt64`. Each writes at `buf + off` and
    returns the new offset, so they chain:
    - the generated `lit…` writers in `Types.lean`, one per text piece of each `msg!` format
      string of the Rust source (listed in the interface below);
    - `fmtU64`, `fmtBase58` (a `Pubkey`'s `Display`, also its `{:?}`; a `Hash`'s `Display` and
      `{:?}` too), `fmtDebugStr` (`{:?}` of a `&str`);
    - `fmtF64Fixed buf off x prec` (`{:.prec$}` of an `f64`).

    For example, `msg!("Vote committed by {}", key)` is
    `let b ← stackAlloc 96; let o ← litVoteCommittedBy b 0; let o ← fmtBase58 b o key; logBuf b o`.

  Logs are compared loosely, but a strict comparison exists, so write them when you can.
- **Events:** fill a record of the event type on the stack and call `<Event>.emit`.
- **CPIs:** the helpers of `Sol2Lean.Svm` / `Sol2Lean.Constraints` (`tokTransfer`,
  `tokTransferChecked`, `tokMintTo`, `tokBurn`, `tokCloseAccount`, `sysTransfer`, …), or
  `LeanSVM.CPI.writeInstruction` + `sysInvokeSignedC` for a generic one.
- **PDA signatures:** seeds with `seedAt arr i ptr len`, one signer with `signerAt out arr n`; pass
  `(signer, 1)` to the helper.
- **Scratch memory:** `stackAlloc n` (4 KiB frame per function), or the heap. The heap map, from
  `Types.lean`:
  - `heapWalker` (the account walker);
  - `heapScratch` (12 KiB; `exit` uses it only when a record's fields moved);
  - `heapDetach` (8 KiB, `T.detach`'s copies);
  - `heapUser` (8 KiB, yours).
- **Accounts of other programs** (SPL mints and token accounts, …) have no record and are never
  written back: read them live (`tokAmount`, `mintDecimals`, …).
  - Anchor's handler reads the copy it deserialized during validation, so read such a value
    **before** a CPI that may change it, unless the Rust code calls `reload()`.
  - `reload()` reads the account again: read the value live after the CPI. Anchor's `reload`
    first checks the owner (`AccountOwnedByWrongProgram`, 3007), then deserializes the account
    again; for a token account or a mint, that is SPL's `unpack` (its exact length, initialized).
    After a CPI that leaves the account a valid one of its type (a transfer), neither can fail.
    After one that may not (a close), reproduce them.
  - **Generic CPIs:** `invokeId progIdPtr …` when the program id comes from data.
  - The CPI builders live in `LeanSVM.CPI`. A meta is 16 bytes: `[0] pubkey pointer ·
    [8] is_writable · [9] is_signer`. An account info is 56 bytes (`CPI.writeAccountInfo`).

## lean-svm core API (what the generated code uses)

- `Ptr`, `AccountView` = `UInt64`.
- Memory:
  - `loadU8/16/32/64 p off` (they return `UInt8` / `UInt16` / `UInt32` / `UInt64`: widen with
    `.toUInt64`), `storeU8/16/32/64 p off v`;
  - `memcpy dst src n`, `memset dst b n` (no overlapping ranges);
  - `stackAlloc n` (a buffer in the current function's frame: it dies when the function returns,
    so a helper that fills a buffer for its caller takes the buffer as an argument).
- `AccountView.keyPtr / ownerPtr / dataPtr acc` (pointers), `AccountView.lamports / dataLen /
  isSigner / isWritable acc` (reads), `AccountView.setLamports acc v`,
  `AccountView.readDataU8/U64 acc off`, `AccountView.writeDataU8/U64 acc off v`.
- `pubkeyEq p q : SolanaM Bool` (32 bytes); `pubkeyCopy dst src`; `isSystemKey p` is
  `== Pubkey::default()` (all zeros).
- Syscalls: `getClock out`, `sha256 slices nSlices out` / `keccak256` (`slices`: `{ptr, len}`, 16
  bytes each; they return a status to discard), `sysMemcmp a b len r` (writes an `i32` at `r`:
  negative when `a` is smaller at the first byte that differs, 0 when equal; `bytesEq` wraps it).
- The full LeanSVM source is `vendor/lean-svm/LeanSVM/` (a link, part of the workspace).
- `LeanSVM.log "…"`, `logBuf ptr len`, `logData slices n`.
- `SolanaM.fail code`, `SolanaM.require cond code`, `return`.
- CPI: `LeanSVM.CPI.writeInstruction ix programIdPtr metas nMetas data dataLen`,
  `LeanSVM.CPI.writeAccountInfo info acc`, `LeanSVM.CPI.writeMeta meta acc writable signer`,
  `sysInvokeSignedC ix infos nInfos signers nSigners`.

## Lean pitfalls

- `rec` (`let rec`) and `calc` are keywords: do not name a variable `rec` or `calc`.
- Arithmetic that mixes a `Ptr`, numerals and `UInt64` values (`t + 32 - 8 * (s >>> 6)`) may not
  elaborate: annotate it (`(t + 32 - 8 * (s >>> 6) : UInt64)`).
- A nested `(← e)` runs **before the whole `do` statement** that contains it:
  - in a term-level `if`: `let x ← if p == 0 then pure 0 else pure (← loadU64 p 0)` loads from
    `p` when `p == 0` too;
  - in an `else if` condition: it runs before the first `if` is tested.

  Read in a statement of its own, inside the branch (`else do let v ← loadU64 p 0 …`).
- A `let mut` variable reassigned inside an `if` branch becomes a join point (a closure), which
  lean-svm refuses. Return the value from a helper instead (two small values can share one
  `UInt64`).

## lean-svm, the Lean → sBPF compiler

It accepts first-order code over `UInt64` / `UInt8` / `Ptr` in the `SolanaM` monad:

- `let`, `←`, `if`, `match` on scalars, calls;
- **no closures, no lambdas, no heap allocation, no `String` / `List` / arrays at runtime**;
- `UInt8.shiftRight` is refused (compute in `UInt64`), and so is `~~~` (`complement`): write
  `x ^^^ 0xFFFFFFFFFFFFFFFF`;
- recursion only in the fuel style of the library:
  ```lean
  def loop (p : Ptr) (n : UInt64) : SolanaM Unit := do
    if h : n = 0 then return ()
    else
      ...
      loop p (n - 1)
  termination_by n.toNat
  decreasing_by exact fuel_dec h
  ```
  `fuel_dec` is in `Sol2Lean.Borsh`.
- `UInt64` arithmetic wraps: check overflows yourself where Rust does;
- 128-bit helpers are in `Sol2Lean.U128`, 256-bit ones in `Sol2Lean.U256`. A `u256` is 32 bytes,
  four 64-bit words, lowest first. `mul128x128` gives the 256-bit product of two `u128`, `div256`
  the quotient and remainder (a zero divisor panics, as in Rust); also `u256Add` / `u256Sub` (they
  return the carry / borrow), `u256Shl` / `u256Shr`, `u256Lt`, `u256Words`, and the 128-bit
  `divRem128`, `div128`, `mulDiv128`. These are exact. When the Rust has its own 256-bit algorithm,
  check whether it can panic or round where exact arithmetic does not. `F64.mulHi` gives the high
  64 bits of a 64 × 64-bit product;
- **no `Float`**: Rust's `f64` runs as soft-float in sBPF (IEEE 754, round to nearest, ties to
  even), and a float stored in an account must be reproduced bit for bit. `Sol2Lean.Float` does it
  on `f64` bit patterns held in `UInt64`: `f64OfU64` / `f64OfI64` (`as f64`), `f64Add`, `f64Sub`,
  `f64Mul`, `f64Div`, `f64ToU64` / `f64ToI64` (`as u64`, saturating), `f64Lt` / `f64Le` /
  `f64Eq`, `fmtF64Fixed`. A literal like `100.0` is its bits (`0x4059000000000000`);
- byte slices: `bytesEq a b len` (Rust `a[..len] == b[..len]`, the `sol_memcmp_` syscall),
  `pubkeyEq` for 32 bytes; known keys: `Sol2Lean.Ids` and `isSystemKey`, `isEd25519Key`,
  `isInstructionsSysvarKey`, …;
- hashes are syscalls: `keccakHash` / `sha256Hash` (`Sol2Lean.Svm`) for one slice, LeanSVM's
  `keccak256` / `sha256 slices nSlices out` for several;
- string literals only in `LeanSVM.log "..."`.

## Report when done

Give:

- the result of the last `./check.sh`;
- how many runs you needed;
- what was hard;
- anything in the generated interface or the library that was missing or misleading.

## The generated interface (`ports/Gen/{{MODULE}}/Types.lean`, excerpt)

```lean
{{INTERFACE}}
```

## The library (`ports/Sol2Lean/`, signatures)
{{API}}
