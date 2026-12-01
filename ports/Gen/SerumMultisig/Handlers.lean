/- Handlers of the mainnet Serum multisig (coral-xyz/multisig v0.7.0, Anchor 0.14), over the
   context cells of Gen.SerumMultisig.Types. Validation, argument decoding and `exit` (the
   re-serialization of `mut` accounts) are generated; this file is the instruction bodies only.
   Ported from `programs/serum-multisig-v070/programs/multisig/src/lib.rs`. -/
import Gen.SerumMultisig.Types

open LeanSVM
open Sol2Lean

namespace Gen.SerumMultisig

/-- `owners.iter().position(|a| a == key)`, or `n`. -/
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

/-- Copy the 3 cells of a `Vec` / `String` value (pointer, count, byte length). -/
@[inline] def copyVec (dst src : Ptr) : SolanaM Unit := do
  storeU64 dst 0 (← loadU64 src 0)
  storeU64 dst 8 (← loadU64 src 8)
  storeU64 dst 16 (← loadU64 src 16)

@[noinline] def handleCreateMultisig (ctx _progId : Ptr) : SolanaM Unit := do
  let m := ctx + CtxCreateMultisig.multisigRec
  copyVec (m + Multisig.f_owners) (ctx + CtxCreateMultisig.arg_owners)
  storeU64 m Multisig.f_threshold (← loadU64 ctx CtxCreateMultisig.arg_threshold)
  storeU64 m Multisig.f_nonce (← loadU64 ctx CtxCreateMultisig.arg_nonce)
  storeU64 m Multisig.f_owner_set_seqno 0

@[noinline] def handleCreateTransaction (ctx _progId : Ptr) : SolanaM Unit := do
  let m := ctx + CtxCreateTransaction.multisigRec
  let t := ctx + CtxCreateTransaction.transactionRec
  let n ← loadU64 m (Multisig.f_owners + 8)
  let proposer ← loadU64 ctx CtxCreateTransaction.proposer
  let idx ← findOwner (← loadU64 m Multisig.f_owners) (AccountView.keyPtr proposer) 0 n n
  SolanaM.require (idx < n) (aerr errInvalidOwner)
  -- signers: vec![false; owners.len()] with signers[owner_index] = true
  let sig := heapUser
  memset sig 0 n
  storeU8 sig idx 1
  storeU64 t Transaction.f_program_id (← loadU64 ctx CtxCreateTransaction.arg_pid)
  copyVec (t + Transaction.f_accounts) (ctx + CtxCreateTransaction.arg_accs)
  copyVec (t + Transaction.f_data) (ctx + CtxCreateTransaction.arg_data)
  storeU64 t Transaction.f_signers sig
  storeU64 t (Transaction.f_signers + 8) n
  storeU64 t (Transaction.f_signers + 16) n
  storeU64 t Transaction.f_multisig (AccountView.keyPtr (← loadU64 ctx CtxCreateTransaction.multisig))
  storeU64 t Transaction.f_did_execute 0
  storeU64 t Transaction.f_owner_set_seqno (← loadU64 m Multisig.f_owner_set_seqno)

@[noinline] def handleApprove (ctx _progId : Ptr) : SolanaM Unit := do
  let m := ctx + CtxApprove.multisigRec
  let t := ctx + CtxApprove.transactionRec
  let n ← loadU64 m (Multisig.f_owners + 8)
  let owner ← loadU64 ctx CtxApprove.owner
  let idx ← findOwner (← loadU64 m Multisig.f_owners) (AccountView.keyPtr owner) 0 n n
  SolanaM.require (idx < n) (aerr errInvalidOwner)
  -- `signers[owner_index] = true`: past the end, Rust panics
  if idx >= (← loadU64 t (Transaction.f_signers + 8)) then rustPanic
  storeU8 (← loadU64 t Transaction.f_signers) idx 1

/-- `set_owners`: the threshold is lowered to the new owner count, `owner_set_seqno` wraps (the
    deployed build has no overflow checks). -/
@[noinline] def setOwners (m owners : Ptr) : SolanaM Unit := do
  let n' ← loadU64 owners 8
  if n' < (← loadU64 m Multisig.f_threshold) then
    storeU64 m Multisig.f_threshold n'
  copyVec (m + Multisig.f_owners) owners
  storeU64 m Multisig.f_owner_set_seqno (((← loadU64 m Multisig.f_owner_set_seqno) + 1) &&& 0xFFFFFFFF)

@[noinline] def changeThreshold (m : Ptr) (th : UInt64) : SolanaM Unit := do
  SolanaM.require (th <= (← loadU64 m (Multisig.f_owners + 8))) (aerr errInvalidThreshold)
  storeU64 m Multisig.f_threshold th

@[noinline] def handleSetOwnersAndChangeThreshold (ctx _progId : Ptr) : SolanaM Unit := do
  let m := ctx + CtxSetOwnersAndChangeThreshold.multisigRec
  setOwners m (ctx + CtxSetOwnersAndChangeThreshold.arg_owners)
  changeThreshold m (← loadU64 ctx CtxSetOwnersAndChangeThreshold.arg_threshold)

@[noinline] def handleSetOwners (ctx _progId : Ptr) : SolanaM Unit := do
  setOwners (ctx + CtxSetOwners.multisigRec) (ctx + CtxSetOwners.arg_owners)

@[noinline] def handleChangeThreshold (ctx _progId : Ptr) : SolanaM Unit := do
  changeThreshold (ctx + CtxChangeThreshold.multisigRec) (← loadU64 ctx CtxChangeThreshold.arg_threshold)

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

/-- Every remaining account, in order (`ctx.remaining_accounts`). -/
def writeInfos (w infos : Ptr) (i : UInt64) (m : UInt64) : SolanaM Unit := do
  if h : m = 0 then return ()
  else
    let acc ← nextAcc w
    LeanSVM.CPI.writeAccountInfo (infos + 56 * i) acc
    writeInfos w infos (i + 1) (m - 1)
termination_by m.toNat
decreasing_by exact fuel_dec h

@[noinline] def handleExecuteTransaction (ctx _progId : Ptr) : SolanaM Unit := do
  let m := ctx + CtxExecuteTransaction.multisigRec
  let t := ctx + CtxExecuteTransaction.transactionRec
  SolanaM.require ((← loadU64 t Transaction.f_did_execute) == 0) (aerr errAlreadyExecuted)
  let cnt ← countTrue (← loadU64 t Transaction.f_signers) 0 0 (← loadU64 t (Transaction.f_signers + 8))
  SolanaM.require (cnt >= (← loadU64 m Multisig.f_threshold)) (aerr errNotEnoughSigners)
  -- Anchor holds a deserialized copy of the transaction: the CPI below may rewrite the account
  -- (an `approve` of itself); `exit` writes the copy back.
  Transaction.detach t
  let k ← loadU64 t (Transaction.f_accounts + 8)
  let w := heapWalker
  let rem ← walkRemaining w
  let ix := heapUser
  let metas := ix + 40
  let infos := metas + 16 * k
  if infos + 56 * rem > heapBase + heapSize then rustPanic
  let signer ← loadU64 ctx CtxExecuteTransaction.multisig_signer
  writeMetas metas (← loadU64 t Transaction.f_accounts) (AccountView.keyPtr signer) 0 k
  writeInfos w infos 0 rem
  LeanSVM.CPI.writeInstruction ix (← loadU64 t Transaction.f_program_id) metas k
    (← loadU64 t Transaction.f_data) (← loadU64 t (Transaction.f_data + 8))
  -- signer seeds `[multisig.key, [nonce]]`
  let sb ← stackAlloc 56
  storeU8 sb 0 (← loadU64 m Multisig.f_nonce).toUInt8
  seedAt (sb + 8) 0 (AccountView.keyPtr (← loadU64 ctx CtxExecuteTransaction.multisig)) 32
  seedAt (sb + 8) 1 sb 1
  signerAt (sb + 40) (sb + 8) 2
  let rc ← sysInvokeSignedC ix infos rem (sb + 40) 1
  SolanaM.require (rc == 0) rc
  storeU64 t Transaction.f_did_execute 1

end Gen.SerumMultisig
