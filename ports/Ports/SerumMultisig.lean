/-
  Ports.SerumMultisig — hand port of the multisig **deployed on mainnet** at
  `msigmtwzgXJHj2ext4XJjCDmpbcMuufFb5cHuwg6Xdt` (coral-xyz/multisig tag v0.7.0, Anchor 0.14.0,
  non-upgradeable since slot 96 098 730), to lean-svm.

  Differences from Ports.Multisig (anchor tests, Anchor 1.2): `owner_set_seqno` in both accounts
  (incremented by `set_owners`, wrapping, and required equal in `approve` / `execute` through
  `ConstraintRaw`); `set_owners_and_change_threshold`; `execute` only sets `is_signer` on the
  multisig signer (its `is_writable` is kept); `rent: Sysvar<Rent>` accounts; Anchor 0.14 codegen
  (Sol2Lean.Anchor014: error numbers, panics on missing `zero` accounts, no `Instruction:` log).
  Check order: docs/phase0/expanded/serum-multisig-0.14.rs.
-/
import Sol2Lean

open LeanSVM
open Sol2Lean

namespace Ports.SerumMultisig

/-- `msigmtwzgXJHj2ext4XJjCDmpbcMuufFb5cHuwg6Xdt` -/
abbrev programW0 : UInt64 := 0xea455cc447e77e0b
abbrev programW1 : UInt64 := 0xc7638093434580ae
abbrev programW2 : UInt64 := 0x334785d123a064f5
abbrev programW3 : UInt64 := 0x8b5223ed2c4e4232
abbrev discIxCreateMultisig     : UInt64 := 0xaea7d7e20af09294
abbrev discIxCreateTransaction  : UInt64 := 0x69707e37ef35c1e3
abbrev discIxApprove            : UInt64 := 0x4c61757324d94a45
abbrev discIxSetOwnersAndThr    : UInt64 := 0x350ee6f9f54a9037
abbrev discIxSetOwners          : UInt64 := 0xda4c405e7a2a9186
abbrev discIxChangeThreshold    : UInt64 := 0x1d094f793fd59792
abbrev discIxExecuteTransaction : UInt64 := 0x134418eb5b31ade7
abbrev discAcctMultisig    : UInt64 := 0xec4fa144ba7974e0
abbrev discAcctTransaction : UInt64 := 0x17f275cb81ae180b

/-- `ErrorCode` (`#[error]`, offset 300). -/
abbrev errInvalidOwner     : UInt64 := 300
abbrev errNotEnoughSigners : UInt64 := 301
abbrev errAlreadyExecuted  : UInt64 := 305
abbrev errInvalidThreshold : UInt64 := 306

abbrev ixErr : UInt64 := 102           -- InstructionDidNotDeserialize
abbrev bodyErr : UInt64 := 163         -- AccountDidNotDeserialize
abbrev serErr : UInt32 := 164          -- AccountDidNotSerialize

/-! ### Stored accounts -/

/-- `Multisig { owners, threshold, nonce, owner_set_seqno: u32 }`. Cells at `out`:
    `[0] n · [8] owners · [16] threshold · [24] nonce · [32] threshold address · [40] seqno`. -/
@[noinline] def loadMultisig (acc : AccountView) (out : Ptr) : SolanaM Unit := do
  let err := aerr AErr014.accountDidNotDeserialize
  let r ← stackAlloc 24
  let dp := AccountView.dataPtr acc
  rdInit r (dp + 8) (dp + (← AccountView.dataLen acc))
  let n ← rdU32 r err
  let owners ← rdBytes r (32 * n) err
  let thAddr ← loadU64 r 0
  let th ← rdU64 r err
  let nonce ← rdU8 r err
  let seq ← rdU32 r err
  storeU64 out 0 n
  storeU64 out 8 owners
  storeU64 out 16 th
  storeU64 out 24 nonce.toUInt64
  storeU64 out 32 thAddr
  storeU64 out 40 seq

def rdTxAccounts (r : Ptr) (err : UInt64) (n : UInt64) : SolanaM Unit := do
  if h : n = 0 then return ()
  else
    let _ ← rdBytes r 32 err
    let _ ← rdBool r err
    let _ ← rdBool r err
    rdTxAccounts r err (n - 1)
termination_by n.toNat
decreasing_by exact fuel_dec h

/-- `Transaction { multisig, program_id, accounts, data, signers, did_execute, owner_set_seqno }`.
    Cells: `[0] accounts · [8] k · [16] data · [24] d · [32] signers · [40] s ·
    [48] did_execute address · [56] end of the encoding · [64] seqno`. -/
@[noinline] def loadTransaction (acc : AccountView) (out : Ptr) : SolanaM Unit := do
  let err := aerr AErr014.accountDidNotDeserialize
  let r ← stackAlloc 24
  let dp := AccountView.dataPtr acc
  rdInit r (dp + 8) (dp + (← AccountView.dataLen acc))
  let _ ← rdBytes r 64 err
  let k ← rdU32 r err
  storeU64 out 0 (← loadU64 r 0)
  rdTxAccounts r err k
  let d ← rdU32 r err
  let data ← rdBytes r d err
  let s ← rdU32 r err
  storeU64 out 32 (← loadU64 r 0)
  rdBools r err s
  storeU64 out 48 (← loadU64 r 0)
  let _ ← rdBool r err
  let seq ← rdU32 r err
  storeU64 out 8 k
  storeU64 out 16 data
  storeU64 out 24 d
  storeU64 out 40 s
  storeU64 out 56 (← loadU64 r 0)
  storeU64 out 64 seq

/-! ### Helpers -/

def findOwner (owners key : Ptr) (i n : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return n
  else if i >= n then return n
  else if ← pubkeyEq (owners + 32 * i) key then return i
  else findOwner owners key (i + 1) n (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

def countTrue (p : Ptr) (i acc : UInt64) (s : UInt64) : SolanaM UInt64 := do
  if h : s = 0 then return acc
  else
    let b ← loadU8 p i
    countTrue p (i + 1) (if b == 1 then acc + 1 else acc) (s - 1)
termination_by s.toNat
decreasing_by exact fuel_dec h

@[noinline] def wrU8 (w : Ptr) (v : UInt8) : SolanaM Unit := do
  let t ← stackAlloc 8
  storeU8 t 0 v
  wrBytes w t 1

@[noinline] def wrZeros (w n : UInt64) : SolanaM Ptr := do
  let cur ← loadU64 w 0
  memset cur 0 n
  storeU64 w 0 (cur + n)
  return cur

/-- `exit` through `Cursor`: the whole encoding must fit (164), checked before writing. -/
@[noinline] def writerFor (wr : Ptr) (acc : AccountView) (total : UInt64) : SolanaM Unit := do
  let len ← AccountView.dataLen acc
  requireA (total <= len) serErr
  let dp := AccountView.dataPtr acc
  storeU64 wr 0 dp
  storeU64 wr 8 (dp + len)

/-- Rent exemption with Anchor 0.14's code (`ConstraintRentExempt` 145). -/
@[noinline] def chkRentExempt014 (acc : AccountView) : SolanaM Unit := do
  let minBal ← rentMinBalance (← AccountView.dataLen acc)
  requireA ((← AccountView.lamports acc) >= minBal) AErr014.constraintRentExempt

/-- Seeds `[multisig.key, [nonce]]` (56 B: `[0] nonce · [8..40] seeds · [40..56] signer`):
    `create_program_address` failure or another key is `ConstraintSeeds` (146). -/
@[noinline] def chkSignerSeeds (sb : Ptr) (ms signerAcc : AccountView) (nonce : UInt64) (progId : Ptr) :
    SolanaM Unit := do
  storeU8 sb 0 nonce.toUInt8
  seedAt (sb + 8) 0 (AccountView.keyPtr ms) 32
  seedAt (sb + 8) 1 sb 1
  signerAt (sb + 40) (sb + 8) 2
  let pda ← stackAlloc 32
  requireA (← createPda (sb + 8) 2 progId pda) AErr014.constraintSeeds
  requireA (← pubkeyEq (AccountView.keyPtr signerAcc) pda) AErr014.constraintSeeds

/-- Serialize a `Multisig` (size checked first). -/
@[noinline] def writeMultisig (ms : AccountView) (n owners th : UInt64) (nonce : UInt8) (seq : UInt64) :
    SolanaM Unit := do
  let wr ← stackAlloc 16
  writerFor wr ms (8 + 4 + 32 * n + 8 + 1 + 4)
  wrU64 wr discAcctMultisig
  wrU32 wr n
  wrBytes wr owners (32 * n)
  wrU64 wr th
  wrU8 wr nonce
  wrU32 wr seq

/-! ### `create_multisig(owners, threshold, nonce)` -/

@[noinline] def handleCreateMultisig (input progId ixPtr ixLen : Ptr) : SolanaM Unit := do
  let r ← stackAlloc 24
  rdInit r (ixPtr + 8) (ixPtr + ixLen)
  let n ← rdU32 r ixErr
  let owners ← rdBytes r (32 * n) ixErr
  let th ← rdU64 r ixErr
  let nonce ← rdU8 r ixErr
  let w ← stackAlloc walkBytes
  walkInit w input
  let ms ← nextAccPanic w
  let rent ← A014.next w
  A014.chkRentSysvar rent
  A014.chkZeroDisc ms
  A014.chkProgramAccount ms progId discAcctMultisig false
  let cells ← stackAlloc 48
  loadMultisig ms cells
  A014.chkMut ms
  chkRentExempt014 ms
  writeMultisig ms n owners th nonce 0

/-! ### `create_transaction(pid, accs, data)` -/

@[noinline] def handleCreateTransaction (input progId ixPtr ixLen : Ptr) : SolanaM Unit := do
  let r ← stackAlloc 24
  rdInit r (ixPtr + 8) (ixPtr + ixLen)
  let pid ← rdBytes r 32 ixErr
  let accsStart ← loadU64 r 0
  let k ← rdU32 r ixErr
  rdTxAccounts r ixErr k
  let dataStart ← loadU64 r 0
  let d ← rdU32 r ixErr
  let _ ← rdBytes r d ixErr
  let w ← stackAlloc walkBytes
  walkInit w input
  let ms ← A014.next w
  A014.chkProgramAccount ms progId discAcctMultisig true
  let m ← stackAlloc 48
  loadMultisig ms m
  let tx ← nextAccPanic w
  let proposer ← A014.next w
  let rent ← A014.next w
  A014.chkRentSysvar rent
  A014.chkZeroDisc tx
  A014.chkProgramAccount tx progId discAcctTransaction false
  let t ← stackAlloc 72
  loadTransaction tx t
  A014.chkMut tx
  chkRentExempt014 tx
  A014.chkSigner proposer
  -- handler
  let n ← loadU64 m 0
  let idx ← findOwner (← loadU64 m 8) (AccountView.keyPtr proposer) 0 n n
  SolanaM.require (idx < n) errInvalidOwner
  -- exit
  let wr ← stackAlloc 16
  writerFor wr tx (8 + 64 + (4 + 34 * k) + (4 + d) + (4 + n) + 1 + 4)
  wrU64 wr discAcctTransaction
  wrBytes wr (AccountView.keyPtr ms) 32
  wrBytes wr pid 32
  wrBytes wr accsStart (4 + 34 * k)
  wrBytes wr dataStart (4 + d)
  wrU32 wr n
  let sig ← wrZeros wr n
  storeU8 sig idx 1
  wrU8 wr 0
  wrU32 wr (← loadU64 m 40)

/-! ### `approve` -/

@[noinline] def handleApprove (input progId : Ptr) : SolanaM Unit := do
  let w ← stackAlloc walkBytes
  walkInit w input
  let ms ← A014.next w
  A014.chkProgramAccount ms progId discAcctMultisig true
  let m ← stackAlloc 48
  loadMultisig ms m
  let tx ← A014.next w
  A014.chkProgramAccount tx progId discAcctTransaction true
  let t ← stackAlloc 72
  loadTransaction tx t
  let owner ← A014.next w
  requireA ((← loadU64 m 40) == (← loadU64 t 64)) AErr014.constraintRaw
  A014.chkMut tx
  A014.chkHasOne (AccountView.dataPtr tx + 8) ms
  A014.chkSigner owner
  let n ← loadU64 m 0
  let idx ← findOwner (← loadU64 m 8) (AccountView.keyPtr owner) 0 n n
  SolanaM.require (idx < n) errInvalidOwner
  if idx >= (← loadU64 t 40) then rustPanic
  storeU8 (← loadU64 t 32) idx 1

/-! ### `Auth`: `set_owners`, `change_threshold`, `set_owners_and_change_threshold` -/

@[noinline] def authAccounts (input progId m out : Ptr) : SolanaM Unit := do
  let w ← stackAlloc walkBytes
  walkInit w input
  let ms ← A014.next w
  A014.chkProgramAccount ms progId discAcctMultisig true
  loadMultisig ms m
  let signer ← A014.next w
  A014.chkMut ms
  let sb ← stackAlloc 56
  chkSignerSeeds sb ms signer (← loadU64 m 24) progId
  A014.chkSigner signer
  storeU64 out 0 ms

/-- `owner_set_seqno += 1` (no overflow checks in the deployed build: wraps). -/
@[inline] def nextSeq (seq : UInt64) : UInt64 := (seq + 1) &&& 0xFFFFFFFF

@[noinline] def handleSetOwners (input progId ixPtr ixLen : Ptr) (withThreshold : Bool) : SolanaM Unit := do
  let r ← stackAlloc 24
  rdInit r (ixPtr + 8) (ixPtr + ixLen)
  let n' ← rdU32 r ixErr
  let owners' ← rdBytes r (32 * n') ixErr
  let t ← if withThreshold then rdU64 r ixErr else pure 0
  let m ← stackAlloc 48
  let a ← stackAlloc 8
  authAccounts input progId m a
  let ms ← loadU64 a 0
  let th ← loadU64 m 16
  let th1 := if n' < th then n' else th
  if withThreshold then
    SolanaM.require (t <= n') errInvalidThreshold
  let th2 := if withThreshold then t else th1
  writeMultisig ms n' owners' th2 (← loadU64 m 24).toUInt8 (nextSeq (← loadU64 m 40))

@[noinline] def handleChangeThreshold (input progId ixPtr ixLen : Ptr) : SolanaM Unit := do
  let r ← stackAlloc 24
  rdInit r (ixPtr + 8) (ixPtr + ixLen)
  let th ← rdU64 r ixErr
  let m ← stackAlloc 48
  let a ← stackAlloc 8
  authAccounts input progId m a
  SolanaM.require (th <= (← loadU64 m 0)) errInvalidThreshold
  storeU64 (← loadU64 m 32) 0 th

/-! ### `execute_transaction` -/

/-- Metas of the stored accounts; the multisig signer becomes a signer, its `is_writable` kept. -/
def writeMetas (metas accs signerKey : Ptr) (i : UInt64) (k : UInt64) : SolanaM Unit := do
  if h : k = 0 then return ()
  else
    let e := accs + 34 * i
    let mp := metas + 16 * i
    storeU64 mp 0 e
    storeU8 mp 8 (← loadU8 e 33)
    if ← pubkeyEq e signerKey then
      storeU8 mp 9 1
    else
      storeU8 mp 9 (← loadU8 e 32)
    writeMetas metas accs signerKey (i + 1) (k - 1)
termination_by k.toNat
decreasing_by exact fuel_dec h

def writeInfos (w infos : Ptr) (i : UInt64) (m : UInt64) : SolanaM Unit := do
  if h : m = 0 then return ()
  else
    let acc ← nextAcc w
    LeanSVM.CPI.writeAccountInfo (infos + 56 * i) acc
    writeInfos w infos (i + 1) (m - 1)
termination_by m.toNat
decreasing_by exact fuel_dec h

@[noinline] def handleExecute (input progId : Ptr) : SolanaM Unit := do
  let w := heapBase
  walkInitCap w input 256
  let ms ← A014.next w
  A014.chkProgramAccount ms progId discAcctMultisig true
  let m ← stackAlloc 48
  loadMultisig ms m
  let signer ← A014.next w
  let tx ← A014.next w
  A014.chkProgramAccount tx progId discAcctTransaction true
  let t ← stackAlloc 72
  loadTransaction tx t
  requireA ((← loadU64 m 40) == (← loadU64 t 64)) AErr014.constraintRaw
  let sb ← stackAlloc 56
  chkSignerSeeds sb ms signer (← loadU64 m 24) progId
  A014.chkMut tx
  A014.chkHasOne (AccountView.dataPtr tx + 8) ms
  -- handler
  SolanaM.require ((← loadU8 (← loadU64 t 48) 0) == 0) errAlreadyExecuted
  let cnt ← countTrue (← loadU64 t 32) 0 0 (← loadU64 t 40)
  SolanaM.require (cnt >= (← loadU64 m 16)) errNotEnoughSigners
  let dp := AccountView.dataPtr tx
  let snapLen := (← loadU64 t 56) - dp
  let didOff := (← loadU64 t 48) - dp
  let k ← loadU64 t 8
  let rem ← walkRemaining w
  let ix := w + walkBytesFor 256
  let metas := ix + 40
  let infos := metas + 16 * k
  let snap := infos + 56 * rem
  if snap + snapLen > heapBase + heapSize then rustPanic
  memcpy snap dp snapLen
  writeMetas metas (← loadU64 t 0) (AccountView.keyPtr signer) 0 k
  writeInfos w infos 0 rem
  LeanSVM.CPI.writeInstruction ix (dp + 40) metas k (← loadU64 t 16) (← loadU64 t 24)
  let rc ← sysInvokeSignedC ix infos rem (sb + 40) 1
  SolanaM.require (rc == 0) rc
  -- exit: Anchor's cached copy with `did_execute = true`
  memcpy dp snap snapLen
  storeU8 dp didOff 1

/-! ### Entrypoint (no `Instruction:` log in Anchor 0.14; `< 8` bytes is `InstructionMissing`) -/

@[inline] def dispatch (input : Ptr) : SolanaM Unit := do
  let (ix, progId) ← Input.parse0 input
  requireA (ix.len >= 8) AErr014.instructionMissing
  let d ← ixDisc ix
  if d == discIxCreateMultisig then
    handleCreateMultisig input progId ix.ptr ix.len
  else if d == discIxCreateTransaction then
    handleCreateTransaction input progId ix.ptr ix.len
  else if d == discIxApprove then
    handleApprove input progId
  else if d == discIxSetOwnersAndThr then
    handleSetOwners input progId ix.ptr ix.len true
  else if d == discIxSetOwners then
    handleSetOwners input progId ix.ptr ix.len false
  else if d == discIxChangeThreshold then
    handleChangeThreshold input progId ix.ptr ix.len
  else if d == discIxExecuteTransaction then
    handleExecute input progId
  else if d == idlIxTag then
    A014.idlDispatch input progId ix.ptr ix.len
  else
    SolanaM.fail (aerr AErr014.instructionFallbackNotFound)

def entrypoint (input : Ptr) : SolanaM Unit := unreported (dispatch input)

end Ports.SerumMultisig
