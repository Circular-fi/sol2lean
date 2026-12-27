/-
  Sol2Lean.ErrorLog
  What Anchor writes in the log when an instruction fails (anchor-lang `error.rs`, `Error::log`, the
  same from 0.23 to 1.2), from which clients read an error's name, number and message:

    AnchorError caused by account: vault. Error Code: ConstraintMut. Error Number: 2000. Error Message: …
    Left:
    …

  A program gives its account names, its source files and its error texts as functions that copy one
  string (`error_text%`, `used_text%`).
-/
import Lean
import Sol2Lean.Errors
import Sol2Lean.Borsh
import Sol2Lean.U128
import Sol2Lean.Anchor.ErrorCode014

open LeanSVM

namespace Sol2Lean

/-- `{:?}` and message of the builtin `ProgramError`s (the same in solana-program 1.18 to 3). -/
def programErrorTexts : List (UInt64 × String × String) := [
  (Err.invalidArgument, "InvalidArgument", "The arguments provided to a program instruction were invalid"),
  (Err.invalidInstructionData, "InvalidInstructionData", "An instruction's data contents was invalid"),
  (Err.invalidAccountData, "InvalidAccountData", "An account's data contents was invalid"),
  (Err.accountDataTooSmall, "AccountDataTooSmall", "An account's data was too small"),
  (Err.insufficientFunds, "InsufficientFunds", "An account's balance was too small to complete the instruction"),
  (Err.incorrectProgramId, "IncorrectProgramId", "The account did not have the expected program id"),
  (Err.missingRequiredSignature, "MissingRequiredSignature", "A signature was required but not found"),
  (Err.accountAlreadyInitialized, "AccountAlreadyInitialized",
    "An initialize instruction was sent to an account that has already been initialized"),
  (Err.uninitializedAccount, "UninitializedAccount",
    "An attempt to operate on an account that hasn't been initialized"),
  (Err.notEnoughAccountKeys, "NotEnoughAccountKeys", "The instruction expected additional account keys"),
  (Err.accountBorrowFailed, "AccountBorrowFailed",
    "Failed to borrow a reference to account data, already borrowed"),
  (Err.maxSeedLengthExceeded, "MaxSeedLengthExceeded", "Length of the seed is too long for address generation"),
  (Err.invalidSeeds, "InvalidSeeds", "Provided seeds do not result in a valid address"),
  (Err.accountNotRentExempt, "AccountNotRentExempt",
    "An account does not have enough lamports to be rent-exempt"),
  (Err.unsupportedSysvar, "UnsupportedSysvar", "Unsupported sysvar"),
  (Err.illegalOwner, "IllegalOwner", "Provided owner is not allowed"),
  (Err.maxAccountsDataAlloc, "MaxAccountsDataAllocationsExceeded",
    "Accounts data allocations exceeded the maximum allowed per transaction"),
  (Err.invalidRealloc, "InvalidRealloc", "Account data reallocation was invalid"),
  (Err.arithmeticOverflow, "ArithmeticOverflow", "Program arithmetic overflowed")]

/-! ### Tables of strings -/

open Lean Elab Term Meta

/-- `if x < k then … else …` down to one entry, which must be `x`. -/
private partial def strTree (p x : Term) (table : Array (UInt64 × String)) : TermElabM Term := do
  let num (n : UInt64) : Term := Syntax.mkNumLit (toString n.toNat)
  if h : table.size = 0 then `(pure 0)
  else if table.size = 1 then
    let (k, text) := table[0]
    `(if $x == $(num k) then copyStr $p $(Syntax.mkStrLit text) else pure 0)
  else
    let mid := table.size / 2
    let lo ← strTree p x (table.extract 0 mid)
    let hi ← strTree p x (table.extract mid table.size)
    `(if $x < $(num table[mid]!.1) then $lo else $hi)

/-- The number a term of type `UInt32` or `UInt64` stands for, when it is written as one. -/
private def litOf? (e : Expr) : Option Nat :=
  match e.getAppFnArgs with
  | (``OfNat.ofNat, #[.const t _, .lit (.natVal n), _]) =>
    if t == ``UInt32 || t == ``UInt64 then some n else none
  | _ => none

/-- The definitions `root` uses, in this library and in the ported program, and every `UInt32` /
    `UInt64` number written in them: among these, the errors it can fail with. -/
private partial def reachable (root : Name) : TermElabM (NameSet × Std.HashSet Nat) := do
  let env ← getEnv
  let ours (n : Name) : Bool := (`LeanSVM.Err).isPrefixOf n ||
    match env.getModuleIdxFor? n with
    | none => true
    | some i => !([`Init, `Std, `Lean, `LeanSVM].contains (env.header.moduleNames[i.toNat]!).getRoot)
  let numbers ← IO.mkRef ({} : Std.HashSet Nat)
  let rec visit (n : Name) (seen : NameSet) : TermElabM NameSet := do
    if seen.contains n || !ours n then return seen
    let some info := env.find? n | return seen
    let some value := (match info with
      | .defnInfo d => some d.value
      | .opaqueInfo o => some o.value
      | _ => none) | return seen.insert n
    value.forEach fun e => do
      if let some k := litOf? e then numbers.modify (·.insert k)
    value.getUsedConstants.foldlM (fun seen c => visit c seen) (seen.insert n)
  let seen ← visit root {}
  return (seen, ← numbers.get)

private unsafe def evalErrorsUnsafe (n : Name) : TermElabM (List (UInt32 × String × String)) :=
  evalConst _ n
@[implemented_by evalErrorsUnsafe]
private opaque evalErrors (n : Name) : TermElabM (List (UInt32 × String × String))

/-- The errors `root` can fail with, of the program's own table `own` (first: Anchor's messages before
    0.31 are there too), of Anchor's and of the builtin ones: result, name, message. -/
private def reachableErrors (root own : Ident) : TermElabM (Array (UInt64 × String × String)) := do
  let root ← realizeGlobalConstNoOverloadWithInfo root
  let own ← evalErrors (← realizeGlobalConstNoOverloadWithInfo own)
  let (_, numbers) ← reachable root
  let mut out : Array (UInt64 × String × String) := #[]
  for (code, name, msg) in own ++ AErr.texts do
    if numbers.contains code.toNat && !out.any (·.1 == aerr code) then
      out := out.push (aerr code, name, msg)
  for (e, name, msg) in programErrorTexts do
    if numbers.contains e.toNat then out := out.push (e, name, msg)
  return out.qsort (·.1 < ·.1)

/-- `error_text% root own p e`: copy to `p` the text of the error `e`, among those `root` can fail with,
    and return the address after it; 0 when it has none. `own`: the program's errors. -/
elab "error_text% " root:ident own:ident p:term:max e:term:max : term <= ty => do
  let number (r : UInt64) : UInt64 := if r == Err.customBase then 0 else r
  let table := (← reachableErrors root own).map fun (r, name, msg) =>
    (r, s!"Code: {name}. Error Number: {number r}. Error Message: {msg}.")
  elabTerm (← strTree p e table) ty

/-- `builtin_text% root p e`: the message alone of the builtin error `e`, as solana-program 1.7 has it
    (Anchor 0.14's), among those `root` can fail with. -/
elab "builtin_text% " root:ident p:term:max e:term:max : term <= ty => do
  let (_, numbers) ← reachable (← realizeGlobalConstNoOverloadWithInfo root)
  let table := programErrorTexts.filterMap fun (r, _, msg) =>
    if numbers.contains r.toNat then
      some (r, if r == Err.invalidArgument then msg.replace "were invalid" "where invalid" else msg)
    else none
  elabTerm (← strTree p e (table.toArray.qsort (·.1 < ·.1))) ty

private unsafe def evalStringsUnsafe (n : Name) : TermElabM (List String) := evalConst _ n
@[implemented_by evalStringsUnsafe]
private opaque evalStrings (n : Name) : TermElabM (List String)

/-- `used_text% root Ns table p i`: copy the `i`-th string of `table` to `p` and return the address after
    it; 0 when there is none, or when `root` uses no constant `Ns.…` that is `i`. -/
elab "used_text% " root:ident ns:ident table:ident p:term:max i:term:max : term <= ty => do
  let (seen, _) ← reachable (← realizeGlobalConstNoOverloadWithInfo root)
  let table ← realizeGlobalConstNoOverloadWithInfo table
  let env ← getEnv
  let ns := table.getPrefix ++ ns.getId
  let used := seen.toList.filterMap fun c =>
    if c.getPrefix == ns then (env.find? c).bind (·.value?) |>.bind litOf? else none
  let entries := (← evalStrings table).zipIdx.filter fun (_, k) => used.contains k
  elabTerm (← strTree p i (entries.map fun (s, k) => (k.toUInt64, s)).toArray) ty

/-! ### The line -/

/-- Write `v` in hexadecimal, from its `shift`-th bit, `v >>> shift` being its first digit. -/
private def fmtHex (p v shift : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return p
  else
    let d := (v >>> shift) &&& 15
    storeU8 p 0 (if d < 10 then d + 48 else d + 87).toUInt8
    if shift == 0 then return p + 1
    else fmtHex (p + 1) v (shift - 4) (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- `Custom program error: {v:#x}`, the message of `ProgramError::Custom(v)`. -/
@[noinline] def customErrorMessage (p v : UInt64) : SolanaM UInt64 := do
  let p ← copyStr p "Custom program error: 0x"
  fmtHex p v (if v < 0x10 then 0 else if v < 0x100 then 4 else if v < 0x1000 then 8 else if v < 0x10000 then 12
    else if v < 0x100000 then 16 else if v < 0x1000000 then 20 else if v < 0x10000000 then 24 else 28) 8

/-- The text of an error without entry in the tables: a `ProgramError::Custom`, whose number is its
    result (`Err.customBase` for 0). -/
@[noinline] def customErrorText (p e : UInt64) : SolanaM UInt64 := do
  let v := e &&& 0xFFFFFFFF
  let p ← copyStr p "Code: Custom("
  let n ← fmtU64 p 0 v
  let p ← copyStr (p + n) "). Error Number: "
  let n ← fmtU64 p 0 e
  let p ← copyStr (p + n) ". Error Message: "
  copyStr (← customErrorMessage p v) "."

/-- `msg!("Left: {}", v)`; `signed` for an `i64`. -/
@[noinline] def logErrorValue (p v : UInt64) (signed : Bool) : SolanaM Unit := do
  let n ← if signed then fmtI64 p 0 v else fmtU64 p 0 v
  logBuf errLine (p + n - errLine)

/-- `Error::log` of the failure `e` (see `Sol2Lean.Errors`): its line, then the values it compared.
    `names`, `files`, `texts`: the program's strings, by index and by error. -/
@[inline] def logFailure (names files texts : UInt64 → UInt64 → SolanaM UInt64) (e : UInt64) : SolanaM Unit := do
  let r := e &&& resultMask
  let origin := e >>> 62
  let n := (e >>> 38) &&& 0x3FFFFF
  let known ← texts errLine r
  let p ← if known == 0 || r >= Err.invalidArgument then copyStr errLine "ProgramError "
    else copyStr errLine "AnchorError "
  let p ← if origin == 1 then do
      names (← copyStr p "caused by account: ") n
    else if origin == 2 then do
      let p ← files (← copyStr p "thrown in ") (n >>> 15)
      storeU8 p 0 58
      let k ← fmtU64 p 1 (n &&& 0x7FFF)
      pure (p + k)
    else copyStr p "occurred"
  let p ← copyStr p ". Error "
  let stop ← if known == 0 then customErrorText p r else texts p r
  logBuf errLine (stop - errLine)
  let values := (e >>> 60) &&& 3
  if values == 1 then
    LeanSVM.log "Left:"
    logPubkey errValues
    LeanSVM.log "Right:"
    logPubkey (errValues + 32)
  else if values != 0 then
    logErrorValue (← copyStr errLine "Left: ") (← loadU64 errValues 0) (values == 3)
    logErrorValue (← copyStr errLine "Right: ") (← loadU64 errValues 32) (values == 3)

/-- What Anchor 0.14 logs of a failure of `dispatch`: `msg!(&e.to_string())`, `e` a `ProgramError`.
    `entry` returns `InstructionMissing` before it. -/
@[inline] def logFailure014 (texts : UInt64 → UInt64 → SolanaM UInt64) (e : UInt64) : SolanaM Unit := do
  let r := e &&& resultMask
  if r != aerr AErr014.instructionMissing then
    let stop ← if r < Err.invalidArgument then customErrorMessage errLine (r &&& 0xFFFFFFFF) else texts errLine r
    if stop != 0 then logBuf errLine (stop - errLine)

/-- The program: `m`, and when it fails, `log` of the failure, then its result alone. -/
@[inline] def reported (log : UInt64 → SolanaM Unit) (m : SolanaM Unit) : SolanaM Unit := fun s =>
  match m s with
  | .ok v s' => .ok v s'
  | .err e s' =>
    match log e s' with
    | .ok _ s'' => .err (e &&& resultMask) s''
    | .err _ s'' => .err (e &&& resultMask) s''

/-- The program `m`, which logs nothing of its failures. -/
@[inline] def unreported (m : SolanaM Unit) : SolanaM Unit := reported (fun _ => pure ()) m

end Sol2Lean
