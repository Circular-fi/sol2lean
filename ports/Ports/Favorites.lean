/-
  Ports.Favorites — hand port of solana-developers/program-examples basics/favorites/anchor
  (Anchor 1.2.1) to lean-svm: a PDA holding `number: u64`, `color: String`,
  `hobbies: Vec<String>`, written by `set_favorites` with `init_if_needed`.

  Dynamic data without a heap: arguments are validated in place (Borsh + UTF-8) and kept as
  slices of the instruction data; `exit` copies them into the account with Anchor's
  serialization rules (`AccountDidNotSerialize` past the account's end; bytes after the new
  encoding are left as they were). The `msg!` lines (base58, `{:?}`) are rebuilt in the sBPF heap
  region because they can exceed the 4 KiB stack frame.
-/
import Sol2Lean

open LeanSVM
open Sol2Lean

namespace Ports.Favorites

/-- `ww9C83noARSQVBnqmCUmaVdbJjmiwcV9j2LkXYMoUCV` -/
abbrev programW0 : UInt64 := 0xfa720473d594120e
abbrev programW1 : UInt64 := 0x167d1842d6042ac7
abbrev programW2 : UInt64 := 0x5ab0b00f67c98eea
abbrev programW3 : UInt64 := 0x36b0a3bcd487613d
abbrev discIxSetFavorites : UInt64 := 0x78bbe0a1875789d3
abbrev discAcctFavorites  : UInt64 := 0x1b3060ac1930cd2c

/-- `8 + Favorites::INIT_SPACE` = 8 + 8 + (4 + 50) + (4 + 5 × (4 + 50)). -/
abbrev space : UInt64 := 344

/-- Borsh-validate a stored `Favorites` (`Account::try_from[_unchecked]`), `AccountDidNotDeserialize`
    on failure. -/
@[noinline] def validateFavorites (acc : AccountView) : SolanaM Unit := do
  let err := aerr AErr.accountDidNotDeserialize
  let r ← stackAlloc 24
  let dp := AccountView.dataPtr acc
  rdInit r (dp + 8) (dp + (← AccountView.dataLen acc))
  let _ ← rdU64 r err
  let s ← stackAlloc 24
  rdString r s err
  rdVecString r s err

/-! ### `msg!` lines -/

/-- `{hobbies:?}`: `["a", "b"]` from the Borsh encoding (`u32` count, then strings). -/
def debugHobbies (buf off p : UInt64) (first : Bool) (count : UInt64) : SolanaM UInt64 := do
  if h : count = 0 then return off
  else
    let o ← if first then pure off else do
      storeU8 buf off 0x2C     -- ","
      storeU8 buf (off + 1) 0x20
      pure (off + 2)
    let n := (← loadU32 p 0).toUInt64
    let o2 ← fmtDebugStr buf o (p + 4) n
    debugHobbies buf o2 (p + 4 + n) false (count - 1)
termination_by count.toNat
decreasing_by exact fuel_dec h

/-- `"User {key}'s favorite number is {number}, favorite color is: {color}, and their hobbies are {hobbies:?}"`. -/
@[noinline] def logUser (user : AccountView) (number colorPtr colorLen vecPtr count : UInt64) :
    SolanaM Unit := do
  let b := heapBase
  storeU64 b 0 0x2072657355                  -- "User "
  let o1 ← fmtBase58 b 5 (AccountView.keyPtr user)
  storeU64 b o1 0x726f766166207327           -- "'s favo"
  storeU64 b (o1 + 8) 0x626d756e20657469     -- "rite numb"
  storeU64 b (o1 + 16) 0x207369207265        -- "er is "
  let o2 ← fmtU64 b (o1 + 22) number
  storeU64 b o2 0x69726f766166202c           -- ", favori"
  storeU64 b (o2 + 8) 0x726f6c6f63206574     -- "te color"
  storeU64 b (o2 + 16) 0x203a736920          -- " is: "
  memcpy (b + o2 + 21) colorPtr colorLen
  let o3 := o2 + 21 + colorLen
  storeU64 b o3 0x687420646e61202c           -- ", and th"
  storeU64 b (o3 + 8) 0x62626f6820726965     -- "eir hobb"
  storeU64 b (o3 + 16) 0x2065726120736569    -- "ies are "
  storeU8 b (o3 + 24) 0x5B                   -- "["
  let o4 ← debugHobbies b (o3 + 25) (vecPtr + 4) true count
  storeU8 b o4 0x5D                          -- "]"
  logBuf b (o4 + 1)

/-! ### `set_favorites(number, color, hobbies)` -/

@[noinline] def handleSetFavorites (input progId ixPtr ixLen : Ptr) : SolanaM Unit := do
  LeanSVM.log "Instruction: SetFavorites"
  -- arguments (Borsh, in place)
  let err := aerr AErr.instructionDidNotDeserialize
  let r ← stackAlloc 24
  rdInit r (ixPtr + 8) (ixPtr + ixLen)
  let number ← rdU64 r err
  let color ← stackAlloc 16
  rdString r color err
  let hobbies ← stackAlloc 24
  rdVecString r hobbies err
  -- SetFavorites::try_accounts
  let w ← stackAlloc walkBytes
  walkInit w input
  let user ← nextAcc w
  chkSigner user
  let fav ← nextAcc w
  let sys ← nextAcc w
  chkProgram sys Ids.systemW0 Ids.systemW1 Ids.systemW2 Ids.systemW3
  -- seeds ["favorites", user], bump
  let sb ← stackAlloc 24   -- [0..9] "favorites" · [16] bump
  storeU64 sb 0 0x657469726f766166
  storeU8 sb 8 0x73
  let seeds ← stackAlloc 48
  seedAt seeds 0 sb 9
  seedAt seeds 1 (AccountView.keyPtr user) 32
  let pda ← stackAlloc 32
  let bump ← findPda seeds 2 progId pda
  requireA (← pubkeyEq (AccountView.keyPtr fav) pda) AErr.constraintSeeds
  storeU8 sb 16 bump
  seedAt seeds 2 (sb + 16) 1
  let signer ← stackAlloc 16
  signerAt signer seeds 3
  -- init_if_needed
  if ← isSystemKey (AccountView.ownerPtr fav) then
    anchorInitAccountV1 sys user fav space progId signer
    chkProgramAccount fav progId discAcctFavorites 0 false
  else
    chkProgramAccount fav progId discAcctFavorites 0 true
  validateFavorites fav
  requireA ((← AccountView.dataLen fav) == space) AErr.constraintSpace
  requireA (← pubkeyEq (AccountView.ownerPtr fav) progId) AErr.constraintOwner
  requireA ((← AccountView.lamports fav) >= (← rentMinBalance space)) AErr.constraintRentExempt
  chkMut fav
  chkRentExempt fav
  chkMut user
  -- handler
  LeanSVM.log "Greetings from ww9C83noARSQVBnqmCUmaVdbJjmiwcV9j2LkXYMoUCV"
  let colorPtr ← loadU64 color 0
  let colorLen ← loadU64 color 8
  let vecPtr ← loadU64 hobbies 0
  let vecLen ← loadU64 hobbies 8
  let count ← loadU64 hobbies 16
  logUser user number colorPtr colorLen vecPtr count
  -- exit: serialize `Favorites` (discriminator, number, color, hobbies)
  let dp := AccountView.dataPtr fav
  let wr ← stackAlloc 16
  storeU64 wr 0 dp
  storeU64 wr 8 (dp + (← AccountView.dataLen fav))
  wrU64 wr discAcctFavorites
  wrU64 wr number
  wrU32 wr colorLen
  wrBytes wr colorPtr colorLen
  wrBytes wr vecPtr vecLen

@[inline] def dispatch (input : Ptr) : SolanaM Unit := do
  let (ix, progId) ← Input.parse0 input
  requireA (← keyIs progId programW0 programW1 programW2 programW3) AErr.declaredProgramIdMismatch
  requireA (ix.len >= 8) AErr.instructionFallbackNotFound
  let d ← ixDisc ix
  if d == discIxSetFavorites then
    handleSetFavorites input progId ix.ptr ix.len
  else if d == eventIxTag then
    SolanaM.fail (aerr AErr.eventInstructionStub)
  else
    SolanaM.fail (aerr AErr.instructionFallbackNotFound)

def entrypoint (input : Ptr) : SolanaM Unit := unreported (dispatch input)

end Ports.Favorites
