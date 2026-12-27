/-
  Sol2Lean.Errors
  Where a failure comes from. Anchor's errors carry an origin (`with_account_name`, `require!`'s file
  and line) and two compared values (`with_pubkeys`, `with_values`), which the entrypoint writes in the
  log. Here they travel in the bits a program's result leaves free, so that success costs nothing:

    bits 0–37   the program's result: `aerr code`, or a builtin `ProgramError`
    bits 38–59  the account's index (or `byKey`); or the line (15 bits), then the file's index (7 bits)
    bits 60–61  the compared values, kept at `errValues`: none, two keys, two `u64`, two `i64`
    bits 62–63  the origin: none yet, an account, a source line, none for good

  `Sol2Lean.ErrorLog` writes the line and takes these bits off.
-/
import Sol2Lean.Core

open LeanSVM

namespace Sol2Lean

/-- Where the two compared values of the error are kept (2 × 32 bytes), then the buffer its line is
    built in: the last 2 KiB of the heap, written only once the instruction has failed. -/
abbrev errValues : Ptr := heapBase + 0x7800
abbrev errLine : Ptr := heapBase + 0x7840

/-- The program's result in a failure. -/
abbrev resultMask : UInt64 := 0x3FFFFFFFFF
abbrev originAccount : UInt64 := 0x4000000000000000
abbrev originSource : UInt64 := 0x8000000000000000
abbrev originNone : UInt64 := 0xC000000000000000
abbrev valuesKeys : UInt64 := 0x1000000000000000
abbrev valuesU64 : UInt64 := 0x2000000000000000
abbrev valuesI64 : UInt64 := 0x3000000000000000

/-! ### Origins given where the error is made -/

/-- `require!`, `err!`, `error!` with error `code` at line `line` of the program's `file`-th source file. -/
@[inline] def errAt (code : UInt32) (file line : UInt64) : UInt64 :=
  aerr code ||| originSource ||| (file <<< 53) ||| (line <<< 38)

/-- `ErrorCode::X.into()`, where an error is not given the account's name. -/
@[inline] def bareErr (code : UInt32) : UInt64 := aerr code ||| originNone

/-- Fail with Anchor error `code` unless `cond`, naming no account. -/
@[inline] def requireBare (cond : Bool) (code : UInt32) : SolanaM Unit :=
  SolanaM.require cond (bareErr code)

/-! ### Origins given around what may fail -/

/-- In place of an account's index: the account is named by its key, kept at `errValues`. -/
abbrev byKey : UInt64 := 0x3FFFFF

/-- Keep the key of the `j`-th account of the list `arr`. -/
@[noinline] def keepKey (arr : Ptr) (j : UInt64) : SolanaM Unit := do
  memcpy errValues (AccountView.keyPtr (← loadU64 arr (8 * j))) 32

/-- `e` with the origin `o`, unless it has one. -/
@[noinline] def originOr (e o : UInt64) : UInt64 := if e >>> 62 == 0 then e ||| o else e

/-- `.map_err(|e| e.with_account_name(…))`: an error of `m` without origin is caused by account `i`. -/
@[inline] def onAccount {α : Type} (i : UInt64) (m : SolanaM α) : SolanaM α := fun s =>
  match m s with
  | .ok v s' => .ok v s'
  | .err e s' => .err (originOr e (originAccount ||| (i <<< 38))) s'

/-- An error of `m` without origin is thrown at line `line` of the `file`-th source file. -/
@[inline] def onSource {α : Type} (file line : UInt64) (m : SolanaM α) : SolanaM α := fun s =>
  match m s with
  | .ok v s' => .ok v s'
  | .err e s' => .err (originOr e (originSource ||| (file <<< 53) ||| (line <<< 38))) s'

/-- `ErrorCode::X.into()` where `m` fails: neither an account's name nor the compared values. -/
@[inline] def unnamed {α : Type} (m : SolanaM α) : SolanaM α := fun s =>
  match m s with
  | .ok v s' => .ok v s'
  | .err e s' => .err ((e &&& resultMask) ||| originNone) s'

/-! ### Compared values -/

/-- `Err(e.with_pubkeys((*a, *b)))`. -/
@[noinline] def failKeys (a b : Ptr) (e : UInt64) : SolanaM Unit := do
  let a0 ← loadU64 a 0
  let a1 ← loadU64 a 8
  let a2 ← loadU64 a 16
  let a3 ← loadU64 a 24
  let b0 ← loadU64 b 0
  let b1 ← loadU64 b 8
  let b2 ← loadU64 b 16
  let b3 ← loadU64 b 24
  storeKey errValues a0 a1 a2 a3
  storeKey (errValues + 32) b0 b1 b2 b3
  SolanaM.fail (e ||| valuesKeys)

/-- `Err(e.with_pubkeys((*a, W)))`, `W` the constant key `w0..w3`. -/
@[inline] def failKeyConst (a : Ptr) (w0 w1 w2 w3 e : UInt64) : SolanaM Unit := do
  memcpy errValues a 32
  storeKey (errValues + 32) w0 w1 w2 w3
  SolanaM.fail (e ||| valuesKeys)

/-- `Err(e.with_values((a, b)))`, for two `u64`. -/
@[noinline] def failValues (a b e : UInt64) : SolanaM Unit := do
  storeU64 errValues 0 a
  storeU64 errValues 32 b
  SolanaM.fail (e ||| valuesU64)

/-- `Err(e.with_values((a, b)))`, for two `i64`. -/
@[noinline] def failValuesI64 (a b e : UInt64) : SolanaM Unit := do
  storeU64 errValues 0 a
  storeU64 errValues 32 b
  SolanaM.fail (e ||| valuesI64)

/-- Fail with `e` unless the keys at `a` and `b` are the same, keeping both (`e.with_pubkeys((*a, *b))`,
    `require_keys_eq!`). -/
@[inline] def requireSameKey (a b : Ptr) (e : UInt64) : SolanaM Unit := do
  if !(← pubkeyEq a b) then failKeys a b e

/-- `requireSameKey` with the constant key `w0..w3`. -/
@[inline] def requireKeyConst (a : Ptr) (w0 w1 w2 w3 e : UInt64) : SolanaM Unit := do
  if !(← keyIs a w0 w1 w2 w3) then failKeyConst a w0 w1 w2 w3 e

/-- Fail with `e` unless `cond`, keeping the two `u64` it compares (`e.with_values((a, b))`,
    `require_eq!`, `require_gt!`…). -/
@[inline] def requireValues (cond : Bool) (a b e : UInt64) : SolanaM Unit := do
  if !cond then failValues a b e

/-- `requireValues` on two `i64`. -/
@[inline] def requireValuesI64 (cond : Bool) (a b e : UInt64) : SolanaM Unit := do
  if !cond then failValuesI64 a b e

end Sol2Lean
