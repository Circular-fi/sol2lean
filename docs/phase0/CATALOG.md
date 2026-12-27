# Phase 0 — Anchor → lean-svm catalogue

What porting three Anchor programs by hand to lean-svm (@143c1ad + `vendor/patches/0001`) took,
construct by construct. "Helper" names refer to `ports/Sol2Lean/`. The reference for every
order and error code is the macro expansion of the original program
(`cargo rustc --lib --profile=check -- -Zunpretty=expanded`, kept in `docs/phase0/expanded/`).

## 1. How a port is organised

An Anchor instruction is, in this order (expansion `__global::<ix>` then `try_accounts` then `exit`):

1. `sol_log("Instruction: <Name>")`
2. Borsh-deserialize the arguments (`InstructionDidNotDeserialize` 102 on short data; trailing bytes
   ignored; `bool` must be 0 or 1). `#[instruction(...)]` arguments are deserialized a second time
   inside `try_accounts` (same failure, same code).
3. `try_accounts`: walk the accounts in struct order, checking each field's *type*.
4. Constraints: every `init` / `init_if_needed` field first (field order), then the other fields'
   constraints (field order), with a fixed order inside a field.
5. The handler.
6. `exit`: serialize every `Account<T>` owned by the program (unless closed), run `close`.

The ports reproduce this literally. Ports are 200–600 lines; most of it is steps 1–4 and 6,
which a generator can emit from the expansion (phase 2). Handlers are short.

## 2. Construct mapping

| Anchor | lean-svm port | Errors, in order | Notes |
|---|---|---|---|
| `declare_id!` / dispatch | `entrypoint`: `keyIs progId`, `ixDisc` | `DeclaredProgramIdMismatch` 4100, `InstructionFallbackNotFound` 101 (len < 8 or unknown), `EventInstructionStub` 1500 | discriminator = `sha256("global:<snake>")[..8]` (`tools/anchor_consts.py`) |
| IDL instructions (`IDL_IX_TAG`, Anchor 0.32 only) | **not ported** → `IdlInstructionStub` 1000 | original: IDL account management | Anchor 1.2 programs have no IDL branch |
| account list | `walkInit` / `nextAcc` (dup table) | `AccountNotEnoughKeys` 3005 | duplicate entries resolve to the earlier view, as Anchor's `AccountInfo`s alias |
| `Signer` | `chkSigner` | `AccountNotSigner` 3010 | |
| `SystemAccount` | `chkSystemAccount` | `AccountNotSystemOwned` 3011 | |
| `Program<T>` | `chkProgram` | `InvalidProgramId` 3008, `InvalidProgramExecutable` 3009 | |
| `Interface<TokenInterface>` | `chkTokenInterface` | 3008, 3009 | Token or Token-2022 |
| `AccountInfo` / `UncheckedAccount` | `nextAcc` only | 3005 | |
| `Account<T>` (`#[account]`) | `chkProgramAccount … true` | `AccountNotInitialized` 3012 (System-owned with 0 lamports), `AccountOwnedByWrongProgram` 3007, `AccountDiscriminatorNotFound` 3001, `…Mismatch` 3002, `AccountDidNotDeserialize` 3003 | `try_from_unchecked` after `init`: same minus the discriminator (`… false`) |
| `Account<Mint>` / `Account<TokenAccount>` (anchor_spl::token) | `chkSplMint` / `chkSplTokenAccount` | 3012, 3007, then **builtin** `InvalidAccountData` (length ≠ 82/165, bad `COption` tag, bad bool/state), `UninitializedAccount` | errors come from `Pack::unpack`, not from Anchor's table |
| `InterfaceAccount<Mint/TokenAccount>` | `chkIfaceMint` / `chkIfaceTokenAccount` | 3012, 3007, builtin errors | token-2022 `StateWithExtensions::unpack`: length (166 bytes: from 9.0 only), base, account type, a mint's padding. Like `unpack`, it does not walk the TLV entries |
| `mut` | `chkMut` | `ConstraintMut` 2000 | |
| `has_one = x` | `chkHasOne` | `ConstraintHasOne` 2001 | |
| `seeds = […], bump` | `findPda` + compare | `ConstraintSeeds` 2006 | `sol_try_find_program_address` (patched syscall) |
| `seeds = […], bump = acc.bump` | `createPda` + compare | 2006 (both on derivation failure and mismatch) | `sol_create_program_address` |
| `token::mint`, `token::authority` | `chkTokenMintAuthority` | `ConstraintTokenOwner` 2015 **then** `ConstraintTokenMint` 2014 | owner before mint |
| `associated_token::…` + `token_program` (existing account) | `chkAssociated` | 2023 (owner program), 2015, `ConstraintAssociated` 2009 | address derived with the given token program |
| `associated_token::…` without `token_program` (existing) | `chkAssociatedClassic` | 2015, 2009 | no owner-program check; address derived with the **classic** Token program |
| `associated_token::…` after `init_if_needed` | `chkAssociatedInit` | 2014, 2015, 2023, `AccountNotAssociatedTokenAccount` 3014 | four checks, different codes and order |
| `mint::token_program` | `chkMintTokenProgram` | `ConstraintMintTokenProgram` 2022 | |
| `constraint = expr @ E` | inline `requireA` at its place | the custom code | placed after `mut`, before the rent check |
| `close = dest` | `ConstraintClose` 2011 check in constraints; at exit `anchorClose` (1.1–1.2.2) or `anchorClosePanic` (0.27–1.0, a panic on overflow) | 2011; `ArithmeticOverflow` | lamports to `dest`, owner := System, length := 0 |
| duplicate mutable accounts (Anchor ≥ 1.0) | `chkNoDupMut3/5`, `chkNoDupMutArr` | `ConstraintDuplicateMutableAccount` 2040 | only non-`init` mutable `Account`/`InterfaceAccount` fields; `Signer`s and `init` fields are not in the set |
| `init` (0.32) | `anchorInitAccount` | `TryingToInitPayerAsProgramAccount` 4101 | 0 lamports: `CreateAccount`; else `Transfer` (top-up to `max(min,1)`), `Allocate`, `Assign`, all PDA-signed |
| `init` (1.2.2) | `anchorInitAccountV1` | 4101 | else-branch is one `CreateAccountAllowPrefund` (System 13); 1.0–1.2.1 and 0.27–0.32: `anchorInitAccount` (transfer, allocate, assign) |
| `init` of a mint (`mint::decimals`, `mint::authority`) | `initMintPda` | | create owned by the token program, then `InitializeMint2` (35 bytes: no freeze authority) |
| `init` associated token account | `ataCreate … 0` | | `Create` (`[0]`); **metas carry the address the builder derives**, not the account given |
| `init_if_needed` associated token account | `initIfNeededAta` / `…Spl` | see above | create only if System-owned; then the live checks |
| rent exemption after `init` | `chkRentExempt` | `ConstraintRentExempt` 2005 | `Rent` from `sol_get_rent_sysvar` (patched at first; lean-svm's own `getRent` since `a49cc65`), exact integer formula for thresholds 1.0 and 2.0 |
| `Account<T>` exit | in-place writes of discriminator + fields | | equivalent while nothing else rewrote the account (see trap 3) |
| `emit!(E { … })` | `emitEvent` | | `sol_log_data([disc("event:E") ++ borsh])` — byte-identical `Program data:` lines |
| `msg!("… {} …", x)` | `fmtU64` + `logBuf` (patched `sol_log_` over a buffer) | | byte-identical log lines |
| `u128` arithmetic | `Sol2Lean.U128` (`mul64x64`, `mul64x128Checked`, `isqrt128`, `add128Or` / `sub128Or`, `add128Chk` / `sub128Chk`), `Sol2Lean.U256` (`div128`, `divRem128`, `mulDiv128`, `mul128Or` / `div128Or`, `mul128Chk` / `div128Chk`; 256-bit `mul128x128`, `div256`) | custom codes as in Rust; `*Or`: the error chosen (`checked_*().ok_or`), `*Chk`: a panic | lean-svm's `mulDiv64` is **not** equivalent: it fails when Rust compares or truncates (`as u64`) a wide quotient |
| `i64` division | `Sol2Lean.Num`: `divChkI64` / `remChkI64` (`/`, `%`), `divOrI64` / `remOrI64` (`checked_div` / `checked_rem`), `divEuclidI64` / `remEuclidI64` | a panic on 0 and `i64::MIN / -1`, in every build | `/` rounds toward zero, `div_euclid` down for a positive divisor |
| `T::try_deserialize` of an `UncheckedAccount` | `T.tryDeserialize acc rec` (generated) | 3001, 3002, then `AccountDidNotDeserialize` 3003 | no owner check, as `try_deserialize`; `T.exit acc rec` is `try_serialize` |
| Borsh `String` / `Vec<String>` arguments | `rdInit`, `rdU64`, `rdString`, `rdVecString` (zero-copy slices) | `InstructionDidNotDeserialize` 102 | `String` = `u32` length + bytes + `core::str::from_utf8` (`utf8Valid`, 8-byte ASCII fast path) |
| `Account<T>` with dynamic fields | `chkProgramAccount … 0`, then a Borsh validation of the stored data | 3012, 3007, 3001/3002, `AccountDidNotDeserialize` 3003 | the stored data is fully validated (UTF-8 included) on every load |
| exit of a dynamic `Account<T>` | `wrU64`, `wrU32`, `wrBytes` over `[data, data + len)` | `AccountDidNotSerialize` 3004 | Anchor's `BpfWriter`: fails past the end; bytes after the new encoding are **kept**; `#[max_len]` is never enforced |
| `init_if_needed` on a program account | as `init`, or `try_from` when not System-owned; then live checks | `ConstraintSpace` 2019, `ConstraintOwner` 2004, `ConstraintRentExempt` 2005 | the `if true` block of the codegen |
| `init` of a keypair account | `anchorInitAccountV1 … 0` | … `ConstraintSigner` 2002 after `mut` | |
| `realloc = n, realloc::payer, realloc::zero` | `anchorRealloc` (1.2.2), `anchorReallocV12` (1.2.0–1.2.1), `anchorReallocPanic` (0.27–1.1) + `acctResize` | `InvalidArgument` (payer = account, 1.2.2 only), `AccountReallocExceedsLimit` 3016 (vs current size), `InvalidRealloc` (vs original size); the payer's credit overflows into `ArithmeticOverflow` from 1.2.0, a panic before | growth: System transfer up to the new minimum; shrink: excess lamports moved to the payer directly; growth zero-filled |
| `msg!` with `{}` of a `Pubkey` / `String` / integer, `{:?}` of strings | `fmtBase58`, `memcpy`, `fmtU64`, `fmtDebugStr`, built at `heapBase` | | lines longer than the 4 KiB frame are built in the sBPF heap region; `{:?}` exact for ASCII only |
| Rust panic (`unwrap`, …) | `rustPanic` (`abort` syscall) | `ProgramFailedToComplete` | an unmapped-address load also ends the program but burns the whole CU budget |
| `#[account(zero)]` | `chkZeroDisc`, then `chkProgramAccount … false`, Borsh validation, `chkMut`, `chkRentExempt` | dup check first; `len < 8` → 3003; discriminator ≠ 0 → `ConstraintZero` 2013 | zero accounts are in the duplicate-mutable set (they are `mut`, not `init`) |
| Borsh `bool` | `rdBool`, `rdBools` | 102 (args) / 3003 (stored) | borsh 1.x rejects bytes other than 0 and 1 |
| `Vec<T>` replaced by one of another length (`self.v = new`) | read the fields after the vector first, then re-serialize the tail at its new offset | 3004 if it no longer fits | the fields after a vector move |
| `v[i] = x` on a stored vector | in-place write of the element; `rustPanic` when `i ≥ len` | `ProgramFailedToComplete` | equivalent to the re-serialization, which differs in those bytes only |
| `invoke_signed(&ix, ctx.remaining_accounts, …)` with a stored instruction | metas pointing into the account data, infos of all remaining accounts, buffers in the heap arena | callee errors pass through | a capacity-aware walker (`walkInitCap`) resolves duplicates beyond the declared accounts |
| `Account<T>` held across a CPI that modifies it | snapshot the serialized account before the CPI, write it back at exit | | Anchor overwrites the callee's changes with its cached copy (reachable in the multisig: a self-approval) |
| CPIs | `tokTransfer`, `tokTransferChecked`, `tokMintTo`, `tokBurn`, `tokCloseAccount`, `tokInitializeMint2`, `sysCreateAccount`, `sysTransfer`, `sysAllocate`, `sysAssign`, `sysCreateAccountAllowPrefund`, `ataCreate` | callee errors pass through | instruction bytes and metas of the Rust builders |

## 3. Traps found

1. **Instruction builders compute addresses themselves.** `create_associated_token_account` puts
   the *derived* ATA address in the metas; when the account passed is not that address the runtime
   fails with `MissingAccount` before the ATA program runs. A port passing the given account gets
   `InvalidSeeds` from the ATA program instead. Found by the differential on escrow
   (`make_offer, classic token program`); anchor-vault had the same defect, untested until then.
2. **Anchor works on cached copies** (reachable: the multisig gate shows a self-approval through
   `execute_transaction` erased by the write-back). `Account<T>` and SPL accounts are deserialized in
   `try_accounts`; the handler reads the copy and `exit` writes the copy back. In-place reads and
   writes are equivalent only while no CPI rewrote that account in between. Anchor 1.x's
   duplicate-mutable check rules out most aliasing; **Anchor 0.32 has no such check**, so a 0.32
   program given the same account twice can diverge from an in-place port. A generator must either
   snapshot what the Rust handler reads before each CPI or prove the account untouched.
3. **Codegen depends on the Anchor version.** 0.32 vs 1.2: `init` on a pre-funded account
   (transfer/allocate/assign vs `CreateAccountAllowPrefund`), the duplicate-mutable check,
   the IDL dispatch branch. The expansion of the exact version is the specification.
4. **Three `associated_token` variants** with different checks, codes and order (table above).
5. **Events and return data must be compared strictly**; comparing logs loosely let a mutant
   that emitted a wrong event total pass.
6. **Some checks are unreachable from reachable states** (e.g. `has_one = mint` when the seeds
   already contain the mint; rent exemption right after `CreateAccount`; an overflow bounded by the
   token supply). Tests cannot separate a port that drops them from one that keeps them; synthetic
   states (forged accounts) or proofs can.
7. **The fee payer is always writable**: a "read-only payer" test must not pay the fee.
8. **A CPI's program id is the constant the Rust code names, not the account in that slot.**
   Anchor 0.14's `idl:Create` invokes `system_program::ID`; a port that takes the id from the
   passed account calls any program the caller chooses, with the program's PDA signature. Found
   in phase 2 by the `other-program` variant; real traffic never exercised it.

## 4. lean-svm changes needed

`vendor/patches/0001-sol2lean-extra-syscalls.patch` (every lean-svm proof still builds):
`sol_log_data`, `sol_log_` over a runtime buffer, `sol_create_program_address`,
`sol_try_find_program_address`, `abort`, and `sol_keccak256` (added for the blind trial;
`Sol2Lean.keccakHash`, checked against Rust by `harness/tests/keccak_probe.rs`). For the errors' log lines,
`sol_log_pubkey` and `copyStr`, a text constant copied to a buffer. It had
`sol_get_rent_sysvar` too, until lean-svm added it upstream (`a49cc65`).
lean-svm has no `Float`. Rust's `f64` (soft-float in sBPF, IEEE 754 round-to-nearest-even) is
`Sol2Lean.Float` on bit patterns: casts, `+ - * /`, comparisons and `{:.prec$}`. It is checked
against compiler-builtins (platform-tools v1.54/1.57) on more than 900 000 cases, in Lean's
interpreter and as compiled sBPF. `Sol2Lean.Num` holds Rust's overflow-checked integers,
`checked_*().ok_or`, `i64` comparisons on bits, and `Clock::get()`. lean-svm also refuses some
`UInt8` operations (`UInt8.shiftRight`): compute in `UInt64`. Their `SvmState` models are transparent;
PDA derivation and Keccak are pluggable fields (`pdaHandler`, `findPdaHandler`, `keccakHandler`)
that a proof fixes as hypotheses.

## 5. Not covered, approximated, or impossible as is

| Item | Status |
|---|---|
| `AnchorError …` / `ProgramError …` log lines, `Left:`/`Right:` pubkeys | not in the hand ports. The generated ones write them ([phase 2](../phase2/REPORT.md#what-a-failure-logs)) |
| IDL management instructions (0.32) | not ported (`IdlInstructionStub`) |
| IDL management instructions (0.14) | ported (`Sol2Lean.Anchor014.idlDispatch`), exercised by mainnet traffic (phase 1) |
| Token-2022 TLV entries | walked for the size of a new token account only (`tokAccountSpace`), as Anchor does |
| Rent exemption thresholds other than 1.0 / 2.0 | fail with `UnsupportedSysvar` |
| Rust panics | reproduced with `abort` (`rustPanic`), used for `realloc` on an under-funded account |
| Dynamic Borsh (`String`, `Vec<String>`), variable account sizes, `realloc` | covered by the gate (`GATE-DYNAMIC.md`): zero-copy, no redesign |
| In-place mutation of stored collections, nested dynamic types, dynamic CPI | covered by the multisig gate (`GATE-MUTATION.md`) |
| Rust heap exhaustion (32 KiB bump allocator) | **known gap**, measured and explained (`GATE-MUTATION.md`); modelable from the Borsh growth policy, not implemented |
| `<str as Debug>` of non-ASCII grapheme extenders / non-printables | copied as is (Rust escapes them); log lines only |
| `zero_copy`, `remaining_accounts`, return data, event-CPI | not exercised |
| Proofs | none written in phase 0; the ports are proof-ready (`SolanaM` over `SvmState`) but the account-validation theorems are phase-2 work |

## 6. Phase 1 — what real traffic adds

From replaying the mainnet history of the Serum multisig ([phase1/REPORT.md](../phase1/REPORT.md)):

1. **Deployed programs run old Anchor.** The multisig on chain is Anchor 0.14, which differs from
   1.x in several ways:
   - error numbers;
   - panics instead of errors on missing `zero` accounts;
   - no `Instruction:` log;
   - `execute` keeps the signer's `is_writable`.

   Porting today's source would fail on real traffic. The specification is the expansion of the
   *deployed* version (`Sol2Lean.Anchor014`, `expanded/serum-multisig-0.14.rs`).
2. **The IDL instructions are real traffic** (`idl:Create`, `idl:Write` right after deployment):
   generate them.
3. **Hand-computed CPI buffer layouts are where the bugs were.** Both bugs real traffic found were
   offsets, in `idl:Create` and `idl:Write`. A generator should compute layouts, not a person.
4. **Real traffic is almost only success paths.** One failed transaction in the first 1 084. It
   kills the mutants that change state, and none of those that drop a defensive check. The
   program-agnostic variants (`swap`, `underfund`, `replay`) recover the account constraints.
   Out-of-range arguments need the IDL.
5. **Replaying old history on today's runtime needs context rules** for:
   - the clock;
   - the rent of the slot;
   - the loader's upgrade semantics;
   - rent-state transitions;
   - rent collection.

   Each was found as a miss on A = A, the deployed ELF against itself. Always run A = A first: it
   separates replay artefacts from port defects.

## 7. Phase 2 — what generating the skeleton taught

From generating the validation of the seven programs ([phase2/REPORT.md](../phase2/REPORT.md)):

1. **Read the source with Anchor's own parser of its version** (`anchor-syn` 0.14 / 1.2). It
   applies the version's implied constraints (0.14: `rent_exempt` on `zero` / `init`) and its
   `linearize` order. Every construct of the seven programs then maps to a library call: 325
   checks, no hand-written constraint.
2. **`try_accounts` has a fixed shape in every version:**
   1. deserialize every field in order;
   2. `init` fields' constraints;
   3. duplicate-mutable check (1.x);
   4. the other fields' constraints.

   `seeds` on an `init` field is checked by `init` itself and emits nothing on its own.
3. **Decoded records + `exit`** replace hand-computed layouts. Two semantics to keep:
   - Anchor's deserialized copy (`T.detach` before a CPI that may rewrite the account);
   - re-serialization in place when no field moved. A scratch-only exit failed on 16–32 KB
     accounts that Rust serializes.
4. **Some checks can never fail** after the ones before them:
   - `mut` / `signer` / `rent_exempt` right after `init`, since the System program requires
     writable + signer and `init` funds the account;
   - `init_if_needed`'s owner and rent checks after a checked deserialization.

   Check-removal mutants find them; only proofs can cover them.
5. **Validation is testable without handlers.** Replace each handler by a sentinel failure. A
   transaction where A fails validation and B reaches its sentinel is a missing check. The rule
   must leave runtime errors raised by a handler's CPI to the handler (`MissingAccount`,
   `PrivilegeEscalation` come before any callee log), and treat panics as ambiguous.
6. **Program-agnostic variants reach almost every validation path**, provided they cover:
   - accounts created in the same transaction (`split-*`: vary the program's instruction alone
     after the rest ran);
   - instructions only the program calls on itself (`cpi-*`: promote its CPIs to top level);
   - checks on the fee payer (another account pays).

