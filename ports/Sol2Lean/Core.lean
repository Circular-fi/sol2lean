/-
  Sol2Lean.Core
  Basics shared by every port: Anchor error codes as program results, constant-key comparisons,
  and the account walker that reproduces Anchor's sequential `try_accounts` consumption,
  duplicates included.
-/
import LeanSVM
import Sol2Lean.Ids
import Sol2Lean.Anchor.ErrorCode

open LeanSVM

namespace Sol2Lean

/-- The sBPF heap region (32 KiB at `0x300000000`), used as a raw arena where Rust would
    allocate (e.g. a `format!` buffer larger than the 4 KiB stack frame). lean-svm itself never
    allocates; the region exists for every program. -/
abbrev heapBase : Ptr := 0x300000000
abbrev heapSize : UInt64 := 32768

/-- Anchor `ErrorCode` / user `#[error_code]` number as the program's `u64` result
    (`ProgramError::Custom(code)`). `Custom(0)` has its own value, 0 being a success. -/
@[inline] def aerr (code : UInt32) : UInt64 := if code == 0 then Err.customBase else Err.custom code

/-- Fail with Anchor error `code` unless `cond`. -/
@[inline] def requireA (cond : Bool) (code : UInt32) : SolanaM Unit :=
  SolanaM.require cond (aerr code)

/-- The 32-byte key at `p` equals the constant `w0..w3` (little-endian words). -/
@[inline] def keyIs (p : Ptr) (w0 w1 w2 w3 : UInt64) : SolanaM Bool := do
  let a ← loadU64 p 0
  let b ← loadU64 p 8
  let c ← loadU64 p 16
  let d ← loadU64 p 24
  return a == w0 && b == w1 && c == w2 && d == w3

@[inline] def isSystemKey (p : Ptr) : SolanaM Bool := keyIs p Ids.systemW0 Ids.systemW1 Ids.systemW2 Ids.systemW3
@[inline] def isTokenKey (p : Ptr) : SolanaM Bool := keyIs p Ids.tokenW0 Ids.tokenW1 Ids.tokenW2 Ids.tokenW3
@[inline] def isToken2022Key (p : Ptr) : SolanaM Bool :=
  keyIs p Ids.token2022W0 Ids.token2022W1 Ids.token2022W2 Ids.token2022W3
@[inline] def isAtaKey (p : Ptr) : SolanaM Bool := keyIs p Ids.ataW0 Ids.ataW1 Ids.ataW2 Ids.ataW3
@[inline] def isEd25519Key (p : Ptr) : SolanaM Bool := keyIs p Ids.ed25519W0 Ids.ed25519W1 Ids.ed25519W2 Ids.ed25519W3
@[inline] def isInstructionsSysvarKey (p : Ptr) : SolanaM Bool :=
  keyIs p Ids.instructionsSysvarW0 Ids.instructionsSysvarW1 Ids.instructionsSysvarW2 Ids.instructionsSysvarW3

/-- `a[..len] == b[..len]` (Rust slice equality on bytes), through the `sol_memcmp_` syscall. -/
@[noinline] def bytesEq (a b len : Ptr) : SolanaM Bool := do
  let r ← stackAlloc 8
  storeU64 r 0 0
  sysMemcmp a b len r
  return (← loadU32 r 0) == 0
/-- `a < b` on `Pubkey`s: their bytes, in order (the sign of what `sol_memcmp_` gives). -/
@[noinline] def pubkeyLt (a b : Ptr) : SolanaM Bool := do
  let r ← stackAlloc 8
  storeU64 r 0 0
  sysMemcmp a b 32 r
  return (← loadU32 r 0) >= 0x80000000
/-- `a[..n] == b[..m]`: slices of different lengths are different. -/
@[noinline] def sliceEq (a n b m : Ptr) : SolanaM Bool := do
  if n != m then return false
  bytesEq a b n
@[inline] def isUpgradeableLoaderKey (p : Ptr) : SolanaM Bool :=
  keyIs p Ids.upgradeableLoaderW0 Ids.upgradeableLoaderW1 Ids.upgradeableLoaderW2 Ids.upgradeableLoaderW3

/-- Write the constant key `w0..w3` at `dst`. -/
@[inline] def storeKey (dst : Ptr) (w0 w1 w2 w3 : UInt64) : SolanaM Unit := do
  storeU64 dst 0 w0
  storeU64 dst 8 w1
  storeU64 dst 16 w2
  storeU64 dst 24 w3

/-! ### Account walker

Anchor consumes `accounts[0]`, `accounts[1]`, … in field order and fails with
`AccountNotEnoughKeys` when the slice runs out. A serialized duplicate entry (`dup != 0xFF`)
designates the account at an earlier index, so the walker keeps a table of resolved views.

Walker buffer layout (`walkBytes` bytes, on the caller's stack, or `walkBytesFor n` anywhere):
`[0] capacity · [8] cursor · [16] index · [24] remaining · [32 + 8*i] view of account i`. -/

/-- Accounts a walker can resolve (Anchor structs of up to 24 accounts). -/
abbrev walkMax : UInt64 := 24
abbrev walkBytes : UInt64 := 32 + 8 * 24

/-- Bytes of a walker that can resolve `n` accounts. -/
@[inline] def walkBytesFor (n : UInt64) : UInt64 := 32 + 8 * n

/-- Start walking the accounts of the serialized `input`, resolving up to `cap` of them
    (duplicates refer to earlier indices, so `cap` only bounds how far the walk goes). -/
@[inline] def walkInitCap (w input cap : Ptr) : SolanaM Unit := do
  let n ← loadU64 input 0
  storeU64 w 0 cap
  storeU64 w 8 (input + 8)
  storeU64 w 16 0
  storeU64 w 24 n

/-- Start walking the accounts of the serialized `input` (capacity `walkMax`). -/
@[inline] def walkInit (w input : Ptr) : SolanaM Unit := do
  let n ← loadU64 input 0
  storeU64 w 0 walkMax
  storeU64 w 8 (input + 8)
  storeU64 w 16 0
  storeU64 w 24 n

/-- Next account, resolving duplicates; fails with `err` when none is left. -/
@[noinline] def nextAccE (w : Ptr) (err : UInt64) : SolanaM AccountView := do
  let rem ← loadU64 w 24
  SolanaM.require (rem != 0) err
  let cur ← loadU64 w 8
  let idx ← loadU64 w 16
  SolanaM.require (idx < (← loadU64 w 0)) Err.notEnoughAccountKeys
  let d ← loadU8 cur 0
  let acc ← if d == ABI.nonDupMarker then do
      -- the length `resize` measures growth from: Rust's entrypoint notes it in the header's padding
      storeU32 cur ABI.accOrigDataLenOffset (← loadU32 cur ABI.accDataLenOffset)
      pure cur
    else loadU64 (w + 32) (d.toUInt64 * 8)
  storeU64 (w + 32) (idx * 8) acc
  let nxt ← AccountView.nextCursor cur
  storeU64 w 8 nxt
  storeU64 w 16 (idx + 1)
  storeU64 w 24 (rem - 1)
  return acc

/-! ### Rust panics -/

/-- Where the Rust program would panic (`unwrap` on `None`, failed `checked_*().unwrap()`, …):
    the `abort` syscall (patched into lean-svm) ends the instruction with
    `ProgramFailedToComplete`, as a Rust panic does. In the `SvmState` model it is a failure. -/
@[noinline] def rustPanic : SolanaM Unit := do
  LeanSVM.abort
  SolanaM.fail 1

/-- Accounts left after the declared ones (`ctx.remaining_accounts.len()`). -/
@[inline] def walkRemaining (w : Ptr) : SolanaM UInt64 := loadU64 w 24

/-- Next account; `AccountNotEnoughKeys` (Anchor ≥ 0.29 numbering, 3005) when none is left. -/
@[inline] def nextAcc (w : Ptr) : SolanaM AccountView := nextAccE w (aerr AErr.accountNotEnoughKeys)

/-- `&accounts[0]` without a length check (old Anchor codegen for `init`/`zero` fields): a Rust
    index panic when no account is left. -/
@[noinline] def nextAccPanic (w : Ptr) : SolanaM AccountView := do
  if (← loadU64 w 24) == 0 then rustPanic
  nextAccE w 1

/-- `Option<…>`: the next account, or 0 for `None`, which the program's own id stands for. -/
@[noinline] def nextAccOpt (w progId : Ptr) : SolanaM AccountView := do
  let a ← nextAcc w
  if ← pubkeyEq (AccountView.keyPtr a) progId then return 0
  return a

/-- `nextAccOpt` with anchor-lang's `allow-missing-optionals`: also `None` when no account is left. -/
@[noinline] def nextAccOptMissing (w progId : Ptr) : SolanaM AccountView := do
  if (← loadU64 w 24) == 0 then return 0
  nextAccOpt w progId

/-- Add the account `a` to the `n` views at `arr`, unless it is `None`; returns their number. -/
@[noinline] def pushSome (arr n a : UInt64) : SolanaM UInt64 := do
  if a == 0 then return n
  storeU64 arr (8 * n) a
  return n + 1

/-! ### Instruction data -/

/-- Little-endian `u64` of the first 8 bytes of instruction data (callers check `len ≥ 8`). -/
@[inline] def ixDisc (ix : LeanSVM.ByteSlice) : SolanaM UInt64 := loadU64 ix.ptr 0

/-- `data.starts_with(tag)`, for a tag of 8 bytes. -/
@[noinline] def ixStartsWith (ix : LeanSVM.ByteSlice) (tag : UInt64) : SolanaM Bool := do
  if ix.len < 8 then return false
  return (← ixDisc ix) == tag

/-- Anchor's IDL instruction tag (`anchor_lang::idl::IDL_IX_TAG`, LE). -/
abbrev idlIxTag : UInt64 := 0x0a69e9a778bcf440
/-- Anchor's event-CPI instruction tag (`anchor_lang::event::EVENT_IX_TAG`, LE). -/
abbrev eventIxTag : UInt64 := 0x1d9acb512ea545e4

end Sol2Lean
