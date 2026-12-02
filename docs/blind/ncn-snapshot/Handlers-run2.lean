/- Handlers of `ncn_snapshot`: the instruction bodies, over the context cells of
   Gen.NcnSnapshot.Types (accounts, decoded records, arguments). Template generated once. -/
import Gen.NcnSnapshot.Types

open LeanSVM
open Sol2Lean

set_option linter.unusedVariables false  -- generated code: contexts and records are passed whole
namespace Gen.NcnSnapshot

/-! ### Helpers -/

/-- `Clock::get()?` into the 40-byte buffer `b`: slot (0), epoch (16), unix_timestamp (32). -/
@[noinline] def readClock (b : Ptr) : SolanaM Unit := do
  let rc ← getClock b
  SolanaM.require (rc == 0) rc

/-- Index of the first element of `arr[0..n)` (elements of `stride` bytes, a 32-byte key at
    offset 0) whose key equals the 32 bytes at `key`, starting at `i`; `n` when none. -/
def findKey (arr stride n key : UInt64) (i : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return n
  else
    if i >= n then return n
    else
      let eq ← pubkeyEq (arr + i * stride) key
      if eq then return i
      else findKey arr stride n key (i + 1) (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- Some key of `a[0..na)` is also in `b[0..nb)` (32-byte keys). -/
def anyCommon (a na b nb : UInt64) (i : UInt64) (fuel : UInt64) : SolanaM Bool := do
  if h : fuel = 0 then return false
  else
    if i >= na then return false
    else
      let j ← findKey b 32 nb (a + i * 32) 0 (nb + 1)
      if j < nb then return true
      else anyCommon a na b nb (i + 1) (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- `Vec::retain(|k| !rm.contains(k))`: copy the keys of `src[0..n)` absent from `rm[0..nrm)` to
    `dst` from index `cnt`; returns the new count. -/
def retainLoop (src n rm nrm dst cnt : UInt64) (i : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return cnt
  else
    if i >= n then return cnt
    else
      let k := src + i * 32
      let j ← findKey rm 32 nrm k 0 (nrm + 1)
      if j < nrm then
        retainLoop src n rm nrm dst cnt (i + 1) (fuel - 1)
      else
        pubkeyCopy (dst + cnt * 32) k
        retainLoop src n rm nrm dst (cnt + 1) (i + 1) (fuel - 1)
termination_by fuel.toNat
decreasing_by all_goals exact fuel_dec h

/-- `for op in add { if set.insert(op) { list.push(op) } }` with `list = dst[0..cnt)`. -/
def addLoop (add nadd dst cnt : UInt64) (i : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return cnt
  else
    if i >= nadd then return cnt
    else
      let k := add + i * 32
      let j ← findKey dst 32 cnt k 0 (cnt + 1)
      if j < cnt then
        addLoop add nadd dst cnt (i + 1) (fuel - 1)
      else
        pubkeyCopy (dst + cnt * 32) k
        addLoop add nadd dst (cnt + 1) (i + 1) (fuel - 1)
termination_by fuel.toNat
decreasing_by all_goals exact fuel_dec h

/-- Index of the `BallotTally` (66 bytes: index, ballot (64), tally) of `pt[0..nt)` whose ballot
    is `(mroot, shash)`; `nt` when none. -/
def findTally (pt nt mroot shash : UInt64) (i : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return nt
  else
    if i >= nt then return nt
    else
      let e := pt + i * 66
      let a ← pubkeyEq (e + 1) mroot
      let b ← pubkeyEq (e + 33) shash
      if a && b then return i
      else findTally pt nt mroot shash (i + 1) (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- `a[i..32] <= b[i..32]` lexicographically (`Hash`'s `Ord`), given equal prefixes. -/
def leBytes (a b i : UInt64) (fuel : UInt64) : SolanaM Bool := do
  if h : fuel = 0 then return true
  else
    let x ← loadU8 a i
    let y ← loadU8 b i
    if x < y then return true
    else
      if x > y then return false
      else leBytes a b (i + 1) (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- `node = hashv([1, l, r])` for the 32-byte `l`, `r`; the digest is written at `out`. -/
@[noinline] def hashIntermediate (pre l r out : Ptr) : SolanaM Unit := do
  let sl ← stackAlloc 48
  storeU64 sl 0 pre
  storeU64 sl 8 1
  storeU64 sl 16 l
  storeU64 sl 24 32
  storeU64 sl 32 r
  storeU64 sl 40 32
  let _ ← sha256 sl 3 out
  pure ()

/-- The proof loop of `verify_helper` over `proof[i..n)`; `node` is updated in place. -/
def merkleLoop (node tmp pre proof n : Ptr) (i : UInt64) (fuel : UInt64) : SolanaM Unit := do
  if h : fuel = 0 then return ()
  else
    if i >= n then return ()
    else
      let p := proof + i * 32
      let le ← leBytes node p 0 32
      if le then hashIntermediate pre node p tmp
      else hashIntermediate pre p node tmp
      memcpy node tmp 32
      merkleLoop node tmp pre proof n (i + 1) (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- `merkle_helper::verify_helper(leaf (32 bytes), proof[0..n), root)`. -/
@[noinline] def verifyHelper (leaf proof n root : Ptr) : SolanaM Unit := do
  let node ← stackAlloc 32
  let tmp ← stackAlloc 32
  let pre ← stackAlloc 8
  storeU8 pre 0 0
  storeU8 pre 1 1
  let sl ← stackAlloc 32
  storeU64 sl 0 pre
  storeU64 sl 8 1
  storeU64 sl 16 leaf
  storeU64 sl 24 32
  let _ ← sha256 sl 2 node
  merkleLoop node tmp (pre + 1) proof n 0 (n + 1)
  let eq ← pubkeyEq root node
  if !eq then
    let b ← stackAlloc 128
    let o ← litRoot b 0
    let o ← fmtBase58 b o root
    let o ← litNode b o
    let o ← fmtBase58 b o node
    logBuf b o
    SolanaM.fail (aerr errInvalidMerkleProof)

/-- `MetaMerkleLeaf::hash` of the record at `lf`, written at `out`. -/
@[noinline] def metaLeafHash (lf out : Ptr) : SolanaM Unit := do
  let sl ← stackAlloc 64
  storeU64 sl 0 (← loadU64 lf MetaMerkleLeaf.f_voting_wallet)
  storeU64 sl 8 32
  storeU64 sl 16 (← loadU64 lf MetaMerkleLeaf.f_vote_account)
  storeU64 sl 24 32
  storeU64 sl 32 (← loadU64 lf MetaMerkleLeaf.f_stake_merkle_root)
  storeU64 sl 40 32
  storeU64 sl 48 (lf + MetaMerkleLeaf.f_active_stake)
  storeU64 sl 56 8
  let _ ← sha256 sl 4 out
  pure ()

/-- `StakeMerkleLeaf::hash` of the record at `lf`, written at `out`. -/
@[noinline] def stakeLeafHash (lf out : Ptr) : SolanaM Unit := do
  let sl ← stackAlloc 48
  storeU64 sl 0 (← loadU64 lf StakeMerkleLeaf.f_voting_wallet)
  storeU64 sl 8 32
  storeU64 sl 16 (← loadU64 lf StakeMerkleLeaf.f_stake_account)
  storeU64 sl 24 32
  storeU64 sl 32 (lf + StakeMerkleLeaf.f_active_stake)
  storeU64 sl 40 8
  let _ ← sha256 sl 3 out
  pure ()

/-- `verify_shared_handler(meta_merkle_proof, consensus_result, stake_proof, stake_leaf)`:
    `mp` / `cr` are the records; `leafSome` / `proofSome` the option tags (1 = `Some`),
    `proofP` / `proofN` the stake proof's hashes, `leafRec` the `StakeMerkleLeaf` cells. -/
@[noinline] def verifyShared (mp cr leafSome proofSome proofP proofN leafRec : UInt64) :
    SolanaM Unit := do
  let h ← stackAlloc 32
  if leafSome == 1 && proofSome == 1 then
    stakeLeafHash leafRec h
    let root ← loadU64 mp (MetaMerkleProof.f_meta_merkle_leaf + MetaMerkleLeaf.f_stake_merkle_root)
    verifyHelper h proofP proofN root
  else if leafSome == 1 || proofSome == 1 then
    SolanaM.fail (aerr errInvalidMerkleInputs)
  metaLeafHash (mp + MetaMerkleProof.f_meta_merkle_leaf) h
  let pp ← loadU64 mp MetaMerkleProof.f_meta_merkle_proof
  let pn ← loadU64 mp (MetaMerkleProof.f_meta_merkle_proof + 8)
  let root ← loadU64 cr (ConsensusResult.f_ballot + Ballot.f_meta_merkle_root)
  verifyHelper h pp pn root

/-! ### Program config -/

@[noinline] def handleInitProgramConfig (ctx progId : Ptr) : SolanaM Unit := do
  let r := ctx + CtxInitProgramConfig.program_configRec
  let auth ← loadU64 ctx CtxInitProgramConfig.authority
  storeU64 r ProgramConfig.f_authority (AccountView.keyPtr auth)
  storeU64 r ProgramConfig.f_svmgov_program_pubkey
    (← loadU64 ctx CtxInitProgramConfig.arg_svmgov_program_pubkey)

@[noinline] def handleUpdateOperatorWhitelist (ctx progId : Ptr) : SolanaM Unit := do
  let r := ctx + CtxUpdateOperatorWhitelist.program_configRec
  let addO := ctx + CtxUpdateOperatorWhitelist.arg_operators_to_add
  let rmO := ctx + CtxUpdateOperatorWhitelist.arg_operators_to_remove
  let addSome := (← loadU64 addO 0) == 1
  let rmSome := (← loadU64 rmO 0) == 1
  let addP ← loadU64 addO 8
  let addN ← loadU64 addO 16
  let rmP ← loadU64 rmO 8
  let rmN ← loadU64 rmO 16
  if addSome && rmSome then
    let ov ← anyCommon addP addN rmP rmN 0 (addN + 1)
    requireA (!ov) errOverlappingWhitelistEntries
  let wl := r + ProgramConfig.f_whitelisted_operators
  let src ← loadU64 wl 0
  let n ← loadU64 wl 8
  let dst := heapUser
  let cnt ← retainLoop src n rmP (if rmSome then rmN else 0) dst 0 0 (n + 1)
  let cnt ← addLoop addP (if addSome then addN else 0) dst cnt 0 (addN + 1)
  if addSome then
    requireA (cnt <= 64) errVecFull
  storeU64 wl 0 dst
  storeU64 wl 8 cnt
  storeU64 wl 16 (cnt * 32)

@[noinline] def handleUpdateProgramConfig (ctx progId : Ptr) : SolanaM Unit := do
  let r := ctx + CtxUpdateProgramConfig.program_configRec
  let pa := ctx + CtxUpdateProgramConfig.arg_proposed_authority
  if (← loadU64 pa 0) == 1 then
    storeU64 r ProgramConfig.f_proposed_authority 1
    storeU64 r (ProgramConfig.f_proposed_authority + 8) (← loadU64 pa 8)
  let th := ctx + CtxUpdateProgramConfig.arg_min_consensus_threshold_bps
  if (← loadU64 th 0) == 1 then
    let v ← loadU64 th 8
    requireA (v > 0) AErr.requireGtViolated
    requireA (10000 >= v) AErr.requireGteViolated
    storeU64 r ProgramConfig.f_min_consensus_threshold_bps v
  let tb := ctx + CtxUpdateProgramConfig.arg_tie_breaker_admin
  if (← loadU64 tb 0) == 1 then
    storeU64 r ProgramConfig.f_tie_breaker_admin (← loadU64 tb 8)
  let vd := ctx + CtxUpdateProgramConfig.arg_vote_duration
  if (← loadU64 vd 0) == 1 then
    let v ← loadU64 vd 8
    requireA (sGt v 0) AErr.requireGtViolated
    storeU64 r ProgramConfig.f_vote_duration v
  let sp := ctx + CtxUpdateProgramConfig.arg_svmgov_program_pubkey
  if (← loadU64 sp 0) == 1 then
    storeU64 r ProgramConfig.f_svmgov_program_pubkey (← loadU64 sp 8)

@[noinline] def handleFinalizeProposedAuthority (ctx progId : Ptr) : SolanaM Unit := do
  let r := ctx + CtxFinalizeProposedAuthority.program_configRec
  let auth ← loadU64 ctx CtxFinalizeProposedAuthority.authority
  storeU64 r ProgramConfig.f_authority (AccountView.keyPtr auth)
  storeU64 r ProgramConfig.f_proposed_authority 0

/-! ### Ballot box -/

@[noinline] def handleInitBallotBox (ctx progId : Ptr) : SolanaM Unit := do
  let ck ← stackAlloc 40
  readClock ck
  let slot ← loadU64 ck 0
  let epoch ← loadU64 ck 16
  let ts ← loadU64 ck 32
  let snap ← loadU64 ctx CtxInitBallotBox.arg_snapshot_slot
  requireA (snap > slot) errInvalidSnapshotSlot
  let b := ctx + CtxInitBallotBox.ballot_boxRec
  let pc := ctx + CtxInitBallotBox.program_configRec
  storeU64 b BallotBox.f_bump (← loadU64 ctx CtxInitBallotBox.bump_ballot_box)
  storeU64 b BallotBox.f_epoch epoch
  storeU64 b BallotBox.f_slot_created slot
  storeU64 b BallotBox.f_snapshot_slot snap
  storeU64 b BallotBox.f_min_consensus_threshold_bps (← loadU64 pc ProgramConfig.f_min_consensus_threshold_bps)
  let exp ← addChkI64 ts (← loadU64 pc ProgramConfig.f_vote_duration)
  storeU64 b BallotBox.f_vote_expiry_timestamp exp
  storeU64 b BallotBox.f_voter_list (← loadU64 pc ProgramConfig.f_whitelisted_operators)
  storeU64 b (BallotBox.f_voter_list + 8) (← loadU64 pc (ProgramConfig.f_whitelisted_operators + 8))
  storeU64 b (BallotBox.f_voter_list + 16) (← loadU64 pc (ProgramConfig.f_whitelisted_operators + 16))
  storeU64 b BallotBox.f_tie_breaker_consensus 0

/-- The tally step of `cast_vote` on the `BallotBox` record `b`: increment the tally of the
    ballot `(mroot, shash)`, or push a new one. Returns `ballot_index * 256 + tally`. -/
@[noinline] def castTally (b mroot shash : Ptr) : SolanaM UInt64 := do
  let pt ← loadU64 b BallotBox.f_ballot_tallies
  let nt ← loadU64 b (BallotBox.f_ballot_tallies + 8)
  let ti ← findTally pt nt mroot shash 0 (nt + 1)
  if ti < nt then
    let e := pt + ti * 66
    let t ← loadU8 e 65
    if t == 255 then rustPanic
    storeU8 e 65 (t + 1)
    let bi ← loadU8 e 0
    return bi.toUInt64 * 256 + (t + 1).toUInt64
  else
    if nt > 255 then rustPanic
    requireA (nt + 1 <= 64) errVecFull
    let dst := heapUser
    if nt > 0 then memcpy dst pt (nt * 66)
    let e := dst + nt * 66
    storeU8 e 0 nt.toUInt8
    memcpy (e + 1) mroot 32
    memcpy (e + 33) shash 32
    storeU8 e 65 1
    storeU64 b BallotBox.f_ballot_tallies dst
    storeU64 b (BallotBox.f_ballot_tallies + 8) (nt + 1)
    storeU64 b (BallotBox.f_ballot_tallies + 16) ((nt + 1) * 66)
    return nt * 256 + 1

@[noinline] def handleCastVote (ctx progId : Ptr) : SolanaM Unit := do
  let b := ctx + CtxCastVote.ballot_boxRec
  let op ← loadU64 ctx CtxCastVote.operator
  let kp := AccountView.keyPtr op
  let vl ← loadU64 b BallotBox.f_voter_list
  let nvl ← loadU64 b (BallotBox.f_voter_list + 8)
  let vi ← findKey vl 32 nvl kp 0 (nvl + 1)
  requireA (vi < nvl) errOperatorNotWhitelisted
  let ck ← stackAlloc 40
  readClock ck
  let slot ← loadU64 ck 0
  let ts ← loadU64 ck 32
  requireA (!(sGe ts (← loadU64 b BallotBox.f_vote_expiry_timestamp))) errVotingExpired
  let mroot ← loadU64 ctx (CtxCastVote.arg_ballot + Ballot.f_meta_merkle_root)
  let shash ← loadU64 ctx (CtxCastVote.arg_ballot + Ballot.f_snapshot_hash)
  requireA (!(← isSystemKey mroot)) errInvalidBallot
  requireA (slot > (← loadU64 b BallotBox.f_snapshot_slot)) errSnapshotSlotNotReached
  let ov ← loadU64 b BallotBox.f_operator_votes
  let nov ← loadU64 b (BallotBox.f_operator_votes + 8)
  let oi ← findKey ov 41 nov kp 0 (nov + 1)
  requireA (oi >= nov) errOperatorHasVoted
  let bt ← castTally b mroot shash
  let ballotIndex := bt >>> 8
  let tally := bt &&& 0xff
  -- push the operator vote
  requireA (nov + 1 <= 64) errVecFull
  let dst := heapUser + 0x1200
  if nov > 0 then memcpy dst ov (nov * 41)
  let e := dst + nov * 41
  pubkeyCopy e kp
  storeU64 e 32 slot
  storeU8 e 40 ballotIndex.toUInt8
  storeU64 b BallotBox.f_operator_votes dst
  storeU64 b (BallotBox.f_operator_votes + 8) (nov + 1)
  storeU64 b (BallotBox.f_operator_votes + 16) ((nov + 1) * 41)
  -- consensus
  if (← loadU64 b BallotBox.f_slot_consensus_reached) == 0 then
    let bps ← divChk (tally * 10000) nvl
    if bps >= (← loadU64 b BallotBox.f_min_consensus_threshold_bps) then
      storeU64 b BallotBox.f_slot_consensus_reached slot
      storeU64 b (BallotBox.f_winning_ballot + Ballot.f_meta_merkle_root) mroot
      storeU64 b (BallotBox.f_winning_ballot + Ballot.f_snapshot_hash) shash

@[noinline] def handleRemoveVote (ctx progId : Ptr) : SolanaM Unit := do
  let b := ctx + CtxRemoveVote.ballot_boxRec
  let op ← loadU64 ctx CtxRemoveVote.operator
  let kp := AccountView.keyPtr op
  let vl ← loadU64 b BallotBox.f_voter_list
  let nvl ← loadU64 b (BallotBox.f_voter_list + 8)
  let vi ← findKey vl 32 nvl kp 0 (nvl + 1)
  requireA (vi < nvl) errOperatorNotWhitelisted
  let ck ← stackAlloc 40
  readClock ck
  let ts ← loadU64 ck 32
  requireA (!(sGe ts (← loadU64 b BallotBox.f_vote_expiry_timestamp))) errVotingExpired
  requireA ((← loadU64 b BallotBox.f_slot_consensus_reached) == 0) errConsensusReached
  let ov ← loadU64 b BallotBox.f_operator_votes
  let nov ← loadU64 b (BallotBox.f_operator_votes + 8)
  let idx ← findKey ov 41 nov kp 0 (nov + 1)
  requireA (idx < nov) errOperatorHasNotVoted
  let bi := (← loadU8 (ov + idx * 41) 40).toUInt64
  -- operator_votes.remove(idx)
  let dst := heapUser
  if idx > 0 then memcpy dst ov (idx * 41)
  let rest := nov - idx - 1
  if rest > 0 then memcpy (dst + idx * 41) (ov + (idx + 1) * 41) (rest * 41)
  storeU64 b BallotBox.f_operator_votes dst
  storeU64 b (BallotBox.f_operator_votes + 8) (nov - 1)
  storeU64 b (BallotBox.f_operator_votes + 16) ((nov - 1) * 41)
  -- ballot_tallies[bi].tally -= 1
  let pt ← loadU64 b BallotBox.f_ballot_tallies
  let nt ← loadU64 b (BallotBox.f_ballot_tallies + 8)
  if bi >= nt then rustPanic
  let e := pt + bi * 66
  let t ← loadU8 e 65
  if t == 0 then rustPanic
  storeU8 e 65 (t - 1)

@[noinline] def handleSetTieBreaker (ctx progId : Ptr) : SolanaM Unit := do
  let b := ctx + CtxSetTieBreaker.ballot_boxRec
  let ck ← stackAlloc 40
  readClock ck
  let slot ← loadU64 ck 0
  let ts ← loadU64 ck 32
  requireA (sGe ts (← loadU64 b BallotBox.f_vote_expiry_timestamp)) errVotingNotExpired
  requireA ((← loadU64 b BallotBox.f_slot_consensus_reached) == 0) errConsensusReached
  storeU64 b BallotBox.f_slot_consensus_reached slot
  storeU64 b (BallotBox.f_winning_ballot + Ballot.f_meta_merkle_root)
    (← loadU64 ctx (CtxSetTieBreaker.arg_ballot + Ballot.f_meta_merkle_root))
  storeU64 b (BallotBox.f_winning_ballot + Ballot.f_snapshot_hash)
    (← loadU64 ctx (CtxSetTieBreaker.arg_ballot + Ballot.f_snapshot_hash))
  storeU64 b BallotBox.f_tie_breaker_consensus 1

@[noinline] def handleResetBallotBox (ctx progId : Ptr) : SolanaM Unit := do
  let b := ctx + CtxResetBallotBox.ballot_boxRec
  let ck ← stackAlloc 40
  readClock ck
  let ts ← loadU64 ck 32
  requireA ((← loadU64 b BallotBox.f_slot_consensus_reached) == 0) errConsensusReached
  requireA (!(sGe ts (← loadU64 b BallotBox.f_vote_expiry_timestamp))) errVotingExpired
  requireA ((← loadU64 b (BallotBox.f_ballot_tallies + 8)) == 64) errBallotTalliesNotMaxLength
  storeU64 b (BallotBox.f_operator_votes + 8) 0
  storeU64 b (BallotBox.f_operator_votes + 16) 0
  storeU64 b (BallotBox.f_ballot_tallies + 8) 0
  storeU64 b (BallotBox.f_ballot_tallies + 16) 0

@[noinline] def handleFinalizeBallot (ctx progId : Ptr) : SolanaM Unit := do
  let b := ctx + CtxFinalizeBallot.ballot_boxRec
  let c := ctx + CtxFinalizeBallot.consensus_resultRec
  requireA ((← loadU64 b BallotBox.f_slot_consensus_reached) != 0) errConsensusNotReached
  storeU64 c ConsensusResult.f_snapshot_slot (← loadU64 b BallotBox.f_snapshot_slot)
  storeU64 c (ConsensusResult.f_ballot + Ballot.f_meta_merkle_root)
    (← loadU64 b (BallotBox.f_winning_ballot + Ballot.f_meta_merkle_root))
  storeU64 c (ConsensusResult.f_ballot + Ballot.f_snapshot_hash)
    (← loadU64 b (BallotBox.f_winning_ballot + Ballot.f_snapshot_hash))
  storeU64 c ConsensusResult.f_tie_breaker_consensus (← loadU64 b BallotBox.f_tie_breaker_consensus)

/-! ### Merkle proofs -/

@[noinline] def handleInitMetaMerkleProof (ctx progId : Ptr) : SolanaM Unit := do
  let m := ctx + CtxInitMetaMerkleProof.merkle_proofRec
  let payer ← loadU64 ctx CtxInitMetaMerkleProof.payer
  let cra ← loadU64 ctx CtxInitMetaMerkleProof.consensus_result
  storeU64 m MetaMerkleProof.f_payer (AccountView.keyPtr payer)
  storeU64 m MetaMerkleProof.f_consensus_result (AccountView.keyPtr cra)
  let lf := ctx + CtxInitMetaMerkleProof.arg_meta_merkle_leaf
  storeU64 m (MetaMerkleProof.f_meta_merkle_leaf + 0) (← loadU64 lf 0)
  storeU64 m (MetaMerkleProof.f_meta_merkle_leaf + 8) (← loadU64 lf 8)
  storeU64 m (MetaMerkleProof.f_meta_merkle_leaf + 16) (← loadU64 lf 16)
  storeU64 m (MetaMerkleProof.f_meta_merkle_leaf + 24) (← loadU64 lf 24)
  let pf := ctx + CtxInitMetaMerkleProof.arg_meta_merkle_proof
  storeU64 m (MetaMerkleProof.f_meta_merkle_proof + 0) (← loadU64 pf 0)
  storeU64 m (MetaMerkleProof.f_meta_merkle_proof + 8) (← loadU64 pf 8)
  storeU64 m (MetaMerkleProof.f_meta_merkle_proof + 16) (← loadU64 pf 16)
  storeU64 m MetaMerkleProof.f_close_timestamp (← loadU64 ctx CtxInitMetaMerkleProof.arg_close_timestamp)
  verifyShared m (ctx + CtxInitMetaMerkleProof.consensus_resultRec) 0 0 0 0 0

@[noinline] def handleCloseMetaMerkleProof (ctx progId : Ptr) : SolanaM Unit := do
  let payer ← loadU64 ctx CtxCloseMetaMerkleProof.payer
  let signed ← AccountView.isSigner payer
  if !signed then
    let ck ← stackAlloc 40
    readClock ck
    let ts ← loadU64 ck 32
    let m := ctx + CtxCloseMetaMerkleProof.meta_merkle_proofRec
    requireA (sGe ts (← loadU64 m MetaMerkleProof.f_close_timestamp)) AErr.requireGteViolated

@[noinline] def handleVerifyMerkleProof (ctx progId : Ptr) : SolanaM Unit := do
  let po := ctx + CtxVerifyMerkleProof.arg_stake_merkle_proof
  let lo := ctx + CtxVerifyMerkleProof.arg_stake_merkle_leaf
  let ps ← loadU64 po 0
  let ls ← loadU64 lo 0
  let pp ← loadU64 po 8
  let pn ← loadU64 po 16
  verifyShared (ctx + CtxVerifyMerkleProof.meta_merkle_proofRec)
    (ctx + CtxVerifyMerkleProof.consensus_resultRec) ls ps pp pn (lo + 8)

end Gen.NcnSnapshot
