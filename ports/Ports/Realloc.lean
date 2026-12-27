/-
  Ports.Realloc — hand port of solana-developers/program-examples basics/realloc/anchor
  (Anchor 1.2.1) to lean-svm: a keypair account holding `message: String` whose size follows
  the message (`init` with `space = 8 + 4 + len`, then `realloc` on every update).
-/
import Sol2Lean

open LeanSVM
open Sol2Lean

namespace Ports.Realloc

/-- `Fod47xKXjdHVQDzkFPBvfdWLm8gEAV4iMSXkfUzCHiSD` -/
abbrev programW0 : UInt64 := 0x04075bc2af19f5db
abbrev programW1 : UInt64 := 0xc1504c2073eea1d5
abbrev programW2 : UInt64 := 0xbcaf72652bff5459
abbrev programW3 : UInt64 := 0x0ae6abd02d3557f3
abbrev discIxInitialize : UInt64 := 0xed9b980d1f6dafaf
abbrev discIxUpdate     : UInt64 := 0x7ffd3f9eb058c8db
abbrev discAcctMessage  : UInt64 := 0xb57d06c66e17976e

/-- `Message::required_space(len)` = 8 + 4 + len. -/
@[inline] def requiredSpace (len : UInt64) : UInt64 := 12 + len

/-- Borsh-validate a stored `Message` (`AccountDidNotDeserialize`). -/
@[noinline] def validateMessage (acc : AccountView) : SolanaM Unit := do
  let err := aerr AErr.accountDidNotDeserialize
  let r ← stackAlloc 24
  let dp := AccountView.dataPtr acc
  rdInit r (dp + 8) (dp + (← AccountView.dataLen acc))
  let s ← stackAlloc 16
  rdString r s err

/-- `input: String` from the instruction data (wrapper and `#[instruction(input)]` agree). -/
@[noinline] def readInput (ixPtr ixLen out : Ptr) : SolanaM Unit := do
  let r ← stackAlloc 24
  rdInit r (ixPtr + 8) (ixPtr + ixLen)
  rdString r out (aerr AErr.instructionDidNotDeserialize)

/-- exit: serialize `Message { message }` into the account data. -/
@[noinline] def writeMessage (acc : AccountView) (p n : UInt64) : SolanaM Unit := do
  let dp := AccountView.dataPtr acc
  let wr ← stackAlloc 16
  storeU64 wr 0 dp
  storeU64 wr 8 (dp + (← AccountView.dataLen acc))
  wrU64 wr discAcctMessage
  wrU32 wr n
  wrBytes wr p n

@[noinline] def handleInitialize (input progId ixPtr ixLen : Ptr) : SolanaM Unit := do
  LeanSVM.log "Instruction: Initialize"
  let s ← stackAlloc 16
  readInput ixPtr ixLen s
  let p ← loadU64 s 0
  let n ← loadU64 s 8
  let w ← stackAlloc walkBytes
  walkInit w input
  let payer ← nextAcc w
  chkSigner payer
  let msg ← nextAcc w
  let sys ← nextAcc w
  chkProgram sys Ids.systemW0 Ids.systemW1 Ids.systemW2 Ids.systemW3
  -- init (keypair account: it signs the transaction, no seeds)
  anchorInitAccountV1 sys payer msg (requiredSpace n) progId 0
  chkProgramAccount msg progId discAcctMessage 0 false
  validateMessage msg
  chkMut msg
  chkSignerConstraint msg
  chkRentExempt msg
  chkMut payer
  writeMessage msg p n

@[noinline] def handleUpdate (input progId ixPtr ixLen : Ptr) : SolanaM Unit := do
  LeanSVM.log "Instruction: Update"
  let s ← stackAlloc 16
  readInput ixPtr ixLen s
  let p ← loadU64 s 0
  let n ← loadU64 s 8
  let w ← stackAlloc walkBytes
  walkInit w input
  let payer ← nextAcc w
  chkSigner payer
  let msg ← nextAcc w
  chkProgramAccount msg progId discAcctMessage 0 true
  validateMessage msg
  let sys ← nextAcc w
  chkProgram sys Ids.systemW0 Ids.systemW1 Ids.systemW2 Ids.systemW3
  chkMut payer
  anchorRealloc sys payer msg (requiredSpace n)
  chkMut msg
  writeMessage msg p n

@[inline] def dispatch (input : Ptr) : SolanaM Unit := do
  let (ix, progId) ← Input.parse0 input
  requireA (← keyIs progId programW0 programW1 programW2 programW3) AErr.declaredProgramIdMismatch
  requireA (ix.len >= 8) AErr.instructionFallbackNotFound
  let d ← ixDisc ix
  if d == discIxInitialize then
    handleInitialize input progId ix.ptr ix.len
  else if d == discIxUpdate then
    handleUpdate input progId ix.ptr ix.len
  else if d == eventIxTag then
    SolanaM.fail (aerr AErr.eventInstructionStub)
  else
    SolanaM.fail (aerr AErr.instructionFallbackNotFound)

def entrypoint (input : Ptr) : SolanaM Unit := unreported (dispatch input)

end Ports.Realloc
