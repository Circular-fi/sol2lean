/-
  Ports.Multisig — hand port of solana-foundation/anchor tests/multisig (@0856c92, the Serum
  multisig), built against anchor-lang 1.2.2, to lean-svm.

  Stored collections mutated in place, without a heap:
  - `set_owners` replaces `owners: Vec<Pubkey>` by a vector of another length: `threshold` and
    `nonce` move. They are read before the owners are rewritten.
  - `approve` sets `signers[i] = true` inside `Transaction` (a Rust panic when `i` is past the
    end, which happens once the owners have grown).
  - `create_transaction` stores `Vec<TransactionAccount>`, `Vec<u8>`, `Vec<bool>`.
  - `execute_transaction` rebuilds an instruction from the stored data and invokes it with every
    remaining account. Anchor writes back its cached copy of the transaction after the CPI, so a
    CPI that modifies the transaction (e.g. an `approve` of itself) is overwritten; the port keeps
    a snapshot to do the same.
-/
import Sol2Lean

open LeanSVM
open Sol2Lean

namespace Ports.Multisig

/-- `Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS` -/
abbrev programW0 : UInt64 := 0x81c65effb25c07da
abbrev programW1 : UInt64 := 0x872a690b53de1376
abbrev programW2 : UInt64 := 0x0c4347da69774735
abbrev programW3 : UInt64 := 0x27834a5c335481bd
abbrev discIxCreateMultisig     : UInt64 := 0xaea7d7e20af09294
abbrev discIxCreateTransaction  : UInt64 := 0x69707e37ef35c1e3
abbrev discIxApprove            : UInt64 := 0x4c61757324d94a45
abbrev discIxSetOwners          : UInt64 := 0xda4c405e7a2a9186
abbrev discIxChangeThreshold    : UInt64 := 0x1d094f793fd59792
abbrev discIxExecuteTransaction : UInt64 := 0x134418eb5b31ade7
abbrev discAcctMultisig    : UInt64 := 0xec4fa144ba7974e0
abbrev discAcctTransaction : UInt64 := 0x17f275cb81ae180b

abbrev errInvalidOwner      : UInt32 := 6000
abbrev errNotEnoughSigners  : UInt32 := 6001
abbrev errAlreadyExecuted   : UInt32 := 6005
abbrev errInvalidThreshold  : UInt32 := 6006

/-! ### Stored accounts (Borsh-validated in place) -/

/-- `Multisig { owners: Vec<Pubkey>, threshold: u64, nonce: u8 }`. Cells at `out`:
    `[0] n · [8] owners · [16] threshold · [24] nonce · [32] threshold address`. -/
@[noinline] def loadMultisig (acc : AccountView) (out : Ptr) : SolanaM Unit := do
  let err := aerr AErr.accountDidNotDeserialize
  let r ← stackAlloc 24
  let dp := AccountView.dataPtr acc
  rdInit r (dp + 8) (dp + (← AccountView.dataLen acc))
  let n ← rdU32 r err
  let owners ← rdBytes r (32 * n) err
  let thAddr ← loadU64 r 0
  let th ← rdU64 r err
  let nonce ← rdU8 r err
  storeU64 out 0 n
  storeU64 out 8 owners
  storeU64 out 16 th
  storeU64 out 24 nonce.toUInt64
  storeU64 out 32 thAddr

/-- `n` × `TransactionAccount { pubkey, is_signer: bool, is_writable: bool }` (34 bytes). -/
def rdTxAccounts (r : Ptr) (err : UInt64) (n : UInt64) : SolanaM Unit := do
  if h : n = 0 then return ()
  else
    let _ ← rdBytes r 32 err
    let _ ← rdBool r err
    let _ ← rdBool r err
    rdTxAccounts r err (n - 1)
termination_by n.toNat
decreasing_by exact fuel_dec h

/-- `Transaction { multisig, program_id, accounts, data, signers, did_execute }`. Cells at `out`:
    `[0] accounts (first element) · [8] k · [16] data · [24] d · [32] signers (first element) ·
     [40] s · [48] did_execute address · [56] end of the encoding`. -/
@[noinline] def loadTransaction (acc : AccountView) (out : Ptr) : SolanaM Unit := do
  let err := aerr AErr.accountDidNotDeserialize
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
  storeU64 out 8 k
  storeU64 out 16 data
  storeU64 out 24 d
  storeU64 out 40 s
  storeU64 out 56 (← loadU64 r 0)

/-! ### Helpers -/

/-- `owners.iter().position(|a| a == key)`, or `n` when absent. -/
def findOwner (owners key : Ptr) (i n : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return n
  else if i >= n then return n
  else if ← pubkeyEq (owners + 32 * i) key then return i
  else findOwner owners key (i + 1) n (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- Number of `true` among `s` Borsh bools at `p`. -/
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

/-- `n` zero bytes; returns where they start. -/
@[noinline] def wrZeros (w n : UInt64) : SolanaM Ptr := do
  let cur ← loadU64 w 0
  let stop ← loadU64 w 8
  requireA (cur <= stop && n <= stop - cur) AErr.accountDidNotSerialize
  memset cur 0 n
  storeU64 w 0 (cur + n)
  return cur

@[inline] def writerOver (wr : Ptr) (acc : AccountView) : SolanaM Unit := do
  let dp := AccountView.dataPtr acc
  storeU64 wr 0 dp
  storeU64 wr 8 (dp + (← AccountView.dataLen acc))

/-- Seeds `[multisig.key, [nonce]]` in a 56-byte buffer: `[0] nonce · [8..40] seeds×2 · [40..56] signer`;
    `ConstraintSeeds` unless `signerAcc` is `create_program_address` of them. -/
@[noinline] def chkSignerSeeds (sb : Ptr) (ms signerAcc : AccountView) (nonce : UInt64) (progId : Ptr) :
    SolanaM Unit := do
  storeU8 sb 0 nonce.toUInt8
  seedAt (sb + 8) 0 (AccountView.keyPtr ms) 32
  seedAt (sb + 8) 1 sb 1
  signerAt (sb + 40) (sb + 8) 2
  let pda ← stackAlloc 32
  requireA (← createPda (sb + 8) 2 progId pda) AErr.constraintSeeds
  requireA (← pubkeyEq (AccountView.keyPtr signerAcc) pda) AErr.constraintSeeds

/-! ### `create_multisig(owners, threshold, nonce)` — `multisig` is `#[account(zero)]` -/

@[noinline] def handleCreateMultisig (input progId ixPtr ixLen : Ptr) : SolanaM Unit := do
  LeanSVM.log "Instruction: CreateMultisig"
  let err := aerr AErr.instructionDidNotDeserialize
  let r ← stackAlloc 24
  rdInit r (ixPtr + 8) (ixPtr + ixLen)
  let n ← rdU32 r err
  let owners ← rdBytes r (32 * n) err
  let th ← rdU64 r err
  let nonce ← rdU8 r err
  let w ← stackAlloc walkBytes
  walkInit w input
  let ms ← nextAcc w
  chkZeroDisc ms
  chkProgramAccount ms progId discAcctMultisig 0 false
  let cells ← stackAlloc 40
  loadMultisig ms cells
  chkMut ms
  chkRentExempt ms
  let wr ← stackAlloc 16
  writerOver wr ms
  wrU64 wr discAcctMultisig
  wrU32 wr n
  wrBytes wr owners (32 * n)
  wrU64 wr th
  wrU8 wr nonce

/-! ### `create_transaction(pid, accs, data)` — `transaction` is `#[account(zero)]` -/

@[noinline] def handleCreateTransaction (input progId ixPtr ixLen : Ptr) : SolanaM Unit := do
  LeanSVM.log "Instruction: CreateTransaction"
  let err := aerr AErr.instructionDidNotDeserialize
  let r ← stackAlloc 24
  rdInit r (ixPtr + 8) (ixPtr + ixLen)
  let pid ← rdBytes r 32 err
  let accsStart ← loadU64 r 0
  let k ← rdU32 r err
  rdTxAccounts r err k
  let dataStart ← loadU64 r 0
  let d ← rdU32 r err
  let _ ← rdBytes r d err
  let w ← stackAlloc walkBytes
  walkInit w input
  let ms ← nextAcc w
  chkProgramAccount ms progId discAcctMultisig 0 true
  let m ← stackAlloc 40
  loadMultisig ms m
  let tx ← nextAcc w
  let proposer ← nextAcc w
  chkSigner proposer
  chkZeroDisc tx
  chkProgramAccount tx progId discAcctTransaction 0 false
  let t ← stackAlloc 64
  loadTransaction tx t
  chkMut tx
  chkRentExempt tx
  -- handler
  let n ← loadU64 m 0
  let idx ← findOwner (← loadU64 m 8) (AccountView.keyPtr proposer) 0 n n
  requireA (idx < n) errInvalidOwner
  -- exit: serialize the new Transaction
  let wr ← stackAlloc 16
  writerOver wr tx
  wrU64 wr discAcctTransaction
  wrBytes wr (AccountView.keyPtr ms) 32
  wrBytes wr pid 32
  wrBytes wr accsStart (4 + 34 * k)
  wrBytes wr dataStart (4 + d)
  wrU32 wr n
  let sig ← wrZeros wr n
  storeU8 sig idx 1
  wrU8 wr 0

/-! ### `approve` -/

@[noinline] def handleApprove (input progId : Ptr) : SolanaM Unit := do
  LeanSVM.log "Instruction: Approve"
  let w ← stackAlloc walkBytes
  walkInit w input
  let ms ← nextAcc w
  chkProgramAccount ms progId discAcctMultisig 0 true
  let m ← stackAlloc 40
  loadMultisig ms m
  let tx ← nextAcc w
  chkProgramAccount tx progId discAcctTransaction 0 true
  let t ← stackAlloc 64
  loadTransaction tx t
  let owner ← nextAcc w
  chkSigner owner
  chkMut tx
  chkHasOne (AccountView.dataPtr tx + 8) ms
  -- handler: `signers[owner_index] = true` (index past the end: Rust panics)
  let n ← loadU64 m 0
  let idx ← findOwner (← loadU64 m 8) (AccountView.keyPtr owner) 0 n n
  requireA (idx < n) errInvalidOwner
  if idx >= (← loadU64 t 40) then rustPanic
  -- exit: the re-serialization differs from the stored bytes only in this flag
  storeU8 (← loadU64 t 32) idx 1

/-! ### `set_owners(owners)` / `change_threshold(threshold)` (accounts `Auth`) -/

/-- `Auth::try_accounts`; multisig cells in `m`, accounts at `out` (`[0] multisig`). -/
@[noinline] def authAccounts (input progId m out : Ptr) : SolanaM Unit := do
  let w ← stackAlloc walkBytes
  walkInit w input
  let ms ← nextAcc w
  chkProgramAccount ms progId discAcctMultisig 0 true
  loadMultisig ms m
  let signer ← nextAcc w
  chkMut ms
  let sb ← stackAlloc 56
  chkSignerSeeds sb ms signer (← loadU64 m 24) progId
  requireA (← AccountView.isSigner signer) AErr.constraintSigner
  storeU64 out 0 ms

@[noinline] def handleSetOwners (input progId ixPtr ixLen : Ptr) : SolanaM Unit := do
  LeanSVM.log "Instruction: SetOwners"
  let err := aerr AErr.instructionDidNotDeserialize
  let r ← stackAlloc 24
  rdInit r (ixPtr + 8) (ixPtr + ixLen)
  let n' ← rdU32 r err
  let owners' ← rdBytes r (32 * n') err
  let m ← stackAlloc 40
  let a ← stackAlloc 8
  authAccounts input progId m a
  let ms ← loadU64 a 0
  -- handler (threshold and nonce read before the owners move them)
  let th ← loadU64 m 16
  let nonce ← loadU64 m 24
  let th' := if n' < th then n' else th
  -- exit: serialize with the new owners
  let wr ← stackAlloc 16
  writerOver wr ms
  wrU64 wr discAcctMultisig
  wrU32 wr n'
  wrBytes wr owners' (32 * n')
  wrU64 wr th'
  wrU8 wr nonce.toUInt8

@[noinline] def handleChangeThreshold (input progId ixPtr ixLen : Ptr) : SolanaM Unit := do
  LeanSVM.log "Instruction: ChangeThreshold"
  let r ← stackAlloc 24
  rdInit r (ixPtr + 8) (ixPtr + ixLen)
  let th ← rdU64 r (aerr AErr.instructionDidNotDeserialize)
  let m ← stackAlloc 40
  let a ← stackAlloc 8
  authAccounts input progId m a
  requireA (th <= (← loadU64 m 0)) errInvalidThreshold
  -- exit: the owners are unchanged, so only the threshold bytes differ
  storeU64 (← loadU64 m 32) 0 th

/-! ### `execute_transaction` -/

/-- Metas of the stored accounts: `pubkey` points into the transaction data; the multisig
    signer is forced to a read-only signer. -/
def writeMetas (metas accs signerKey : Ptr) (i : UInt64) (k : UInt64) : SolanaM Unit := do
  if h : k = 0 then return ()
  else
    let e := accs + 34 * i
    let mp := metas + 16 * i
    storeU64 mp 0 e
    if ← pubkeyEq e signerKey then
      storeU8 mp 8 0
      storeU8 mp 9 1
    else
      storeU8 mp 8 (← loadU8 e 33)   -- is_writable
      storeU8 mp 9 (← loadU8 e 32)   -- is_signer
    writeMetas metas accs signerKey (i + 1) (k - 1)
termination_by k.toNat
decreasing_by exact fuel_dec h

/-- Infos of every remaining account, in order. -/
def writeInfos (w infos : Ptr) (i : UInt64) (m : UInt64) : SolanaM Unit := do
  if h : m = 0 then return ()
  else
    let acc ← nextAcc w
    LeanSVM.CPI.writeAccountInfo (infos + 56 * i) acc
    writeInfos w infos (i + 1) (m - 1)
termination_by m.toNat
decreasing_by exact fuel_dec h

@[noinline] def handleExecute (input progId : Ptr) : SolanaM Unit := do
  LeanSVM.log "Instruction: ExecuteTransaction"
  -- the walker goes past the declared accounts: keep it in the heap arena
  let w := heapBase
  walkInitCap w input 256
  let ms ← nextAcc w
  chkProgramAccount ms progId discAcctMultisig 0 true
  let m ← stackAlloc 40
  loadMultisig ms m
  let signer ← nextAcc w
  let tx ← nextAcc w
  chkProgramAccount tx progId discAcctTransaction 0 true
  let t ← stackAlloc 64
  loadTransaction tx t
  let sb ← stackAlloc 56
  chkSignerSeeds sb ms signer (← loadU64 m 24) progId
  chkMut tx
  chkHasOne (AccountView.dataPtr tx + 8) ms
  -- handler
  requireA ((← loadU8 (← loadU64 t 48) 0) == 0) errAlreadyExecuted
  let cnt ← countTrue (← loadU64 t 32) 0 0 (← loadU64 t 40)
  requireA (cnt >= (← loadU64 m 16)) errNotEnoughSigners
  -- Anchor's cached copy of the transaction (written back at exit)
  let dp := AccountView.dataPtr tx
  let encEnd ← loadU64 t 56
  let snapLen := encEnd - dp
  let k ← loadU64 t 8
  let rem ← walkRemaining w
  let ix := w + walkBytesFor 256
  let metas := ix + 40
  let infos := metas + 16 * k
  let snap := infos + 56 * rem
  -- Rust would have run out of its 32 KiB heap long before these buffers do
  if snap + snapLen > heapBase + heapSize then rustPanic
  memcpy snap dp snapLen
  writeMetas metas (← loadU64 t 0) (AccountView.keyPtr signer) 0 k
  writeInfos w infos 0 rem
  LeanSVM.CPI.writeInstruction ix (dp + 40) metas k (← loadU64 t 16) (← loadU64 t 24)
  let rc ← sysInvokeSignedC ix infos rem (sb + 40) 1
  SolanaM.require (rc == 0) rc
  -- exit: the cached transaction with `did_execute = true`
  memcpy dp snap snapLen
  storeU8 dp (snapLen - 1) 1

/-! ### Entrypoint -/

@[inline] def dispatch (input : Ptr) : SolanaM Unit := do
  let (ix, progId) ← Input.parse0 input
  requireA (← keyIs progId programW0 programW1 programW2 programW3) AErr.declaredProgramIdMismatch
  requireA (ix.len >= 8) AErr.instructionFallbackNotFound
  let d ← ixDisc ix
  if d == discIxCreateMultisig then
    handleCreateMultisig input progId ix.ptr ix.len
  else if d == discIxCreateTransaction then
    handleCreateTransaction input progId ix.ptr ix.len
  else if d == discIxApprove then
    handleApprove input progId
  else if d == discIxSetOwners then
    handleSetOwners input progId ix.ptr ix.len
  else if d == discIxChangeThreshold then
    handleChangeThreshold input progId ix.ptr ix.len
  else if d == discIxExecuteTransaction then
    handleExecute input progId
  else if d == eventIxTag then
    SolanaM.fail (aerr AErr.eventInstructionStub)
  else
    SolanaM.fail (aerr AErr.instructionFallbackNotFound)

def entrypoint (input : Ptr) : SolanaM Unit := unreported (dispatch input)

end Ports.Multisig
