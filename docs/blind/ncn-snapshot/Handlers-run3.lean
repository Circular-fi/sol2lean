/- Handlers of `ncn_snapshot`: the instruction bodies, over the context cells of
   Gen.NcnSnapshot.Types (accounts, decoded records, arguments). Template generated once. -/
import Gen.NcnSnapshot.Types

open LeanSVM
open Sol2Lean

set_option linter.unusedVariables false  -- generated code: contexts and records are passed whole
namespace Gen.NcnSnapshot

/-! ### Helpers -/

/-- Copy 32 bytes (non-overlapping). -/
@[inline] def copy32 (dst src : Ptr) : SolanaM Unit := do
  storeU64 dst 0 (← loadU64 src 0)
  storeU64 dst 8 (← loadU64 src 8)
  storeU64 dst 16 (← loadU64 src 16)
  storeU64 dst 24 (← loadU64 src 24)

/-- `Clock::get()?` into a 40-byte buffer: slot (0), epoch (16), unix_timestamp (32). -/
@[noinline] def readClock (b : Ptr) : SolanaM Unit := do
  let rc ← getClock b
  SolanaM.require (rc == 0) rc

/-- Index of the first element (stride `stride`) whose first 32 bytes equal `key`, from `i`;
    `n` when none. -/
def findKey (p stride key : Ptr) (i n : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return n
  else if i >= n then return n
  else
    if ← pubkeyEq (p + stride * i) key then return i
    else findKey p stride key (i + 1) n (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- Index of the first `BallotTally` (66 bytes) whose ballot is `(root, shash)`; `n` when none. -/
def findBallot (p root shash : Ptr) (i n : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return n
  else if i >= n then return n
  else
    let e := p + 66 * i
    let a ← pubkeyEq (e + 1) root
    let b ← pubkeyEq (e + 33) shash
    if a && b then return i
    else findBallot p root shash (i + 1) n (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- `Hash` ordering: `a <= b` (lexicographic on the 32 bytes). -/
@[noinline] def hashLe (a b : Ptr) : SolanaM Bool := do
  let r ← stackAlloc 8
  storeU64 r 0 0
  sysMemcmp a b 32 r
  let c ← loadU32 r 0
  return c == 0 || c >= 0x80000000

/-- The sorted-pair walk of `verify_helper`: `node` is updated in place. -/
def merkleLoop (node proofP : Ptr) (i n : UInt64) (buf : Ptr) (fuel : UInt64) : SolanaM Unit := do
  if h : fuel = 0 then return ()
  else if i >= n then return ()
  else
    let p := proofP + 32 * i
    let le ← hashLe node p
    storeU8 buf 0 1
    if le then
      copy32 (buf + 1) node
      copy32 (buf + 33) p
    else
      copy32 (buf + 1) p
      copy32 (buf + 33) node
    sha256Hash buf 65 node
    merkleLoop node proofP (i + 1) n buf (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- `merkle_helper::verify_helper(leaf_content, proof, root)`. -/
@[noinline] def verifyHelper (leaf proofP proofN root : Ptr) : SolanaM Unit := do
  let buf ← stackAlloc 72
  let node ← stackAlloc 32
  storeU8 buf 0 0
  copy32 (buf + 1) leaf
  sha256Hash buf 33 node
  merkleLoop node proofP 0 proofN buf proofN
  if !(← pubkeyEq root node) then
    let lb ← stackAlloc 120
    let o ← litRoot lb 0
    let o ← fmtBase58 lb o root
    let o ← litNode lb o
    let o ← fmtBase58 lb o node
    logBuf lb o
    SolanaM.fail (aerr errInvalidMerkleProof)

/-- `MetaMerkleLeaf::hash()`. -/
@[noinline] def metaLeafHash (vw va smr stake out : Ptr) : SolanaM Unit := do
  let b ← stackAlloc 104
  copy32 b vw
  copy32 (b + 32) va
  copy32 (b + 64) smr
  storeU64 b 96 stake
  sha256Hash b 104 out

/-- `StakeMerkleLeaf::hash()`. -/
@[noinline] def stakeLeafHash (vw sa stake out : Ptr) : SolanaM Unit := do
  let b ← stackAlloc 72
  copy32 b vw
  copy32 (b + 32) sa
  storeU64 b 64 stake
  sha256Hash b 72 out

/-- Some key of `add` is in `remove`. -/
def anyOverlap (addP addN remP remN : UInt64) (i : UInt64) (fuel : UInt64) : SolanaM Bool := do
  if h : fuel = 0 then return false
  else if i >= addN then return false
  else
    let j ← findKey remP 32 (addP + 32 * i) 0 remN remN
    if j < remN then return true
    else anyOverlap addP addN remP remN (i + 1) (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- `retain(|op| !remove.contains(op))` of `n` keys at `src` into `dst` (from `k`). -/
def retainLoop (src n remP remN dst : UInt64) (i k : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return k
  else if i >= n then return k
  else
    let e := src + 32 * i
    let j ← findKey remP 32 e 0 remN remN
    let k' ← if j < remN then pure k else do
        copy32 (dst + 32 * k) e
        pure (k + 1)
    retainLoop src n remP remN dst (i + 1) k' (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- Push each key of `add` not yet among the `k` keys at `dst`. -/
def addLoop (addP addN dst : UInt64) (i k : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return k
  else if i >= addN then return k
  else
    let e := addP + 32 * i
    let j ← findKey dst 32 e 0 k k
    let k' ← if j < k then pure k else do
        copy32 (dst + 32 * k) e
        pure (k + 1)
    addLoop addP addN dst (i + 1) k' (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- Shift the 41-byte elements `j+1..n` one slot left (in place, element by element). -/
def shiftLeft41 (p : Ptr) (j n : UInt64) (fuel : UInt64) : SolanaM Unit := do
  if h : fuel = 0 then return ()
  else if j + 1 >= n then return ()
  else
    memcpy (p + 41 * j) (p + 41 * (j + 1)) 41
    shiftLeft41 p (j + 1) n (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-! ### Handlers -/

@[noinline] def handleInitProgramConfig (ctx progId : Ptr) : SolanaM Unit := do
  let pc := ctx + CtxInitProgramConfig.program_configRec
  let auth ← loadU64 ctx CtxInitProgramConfig.authority
  storeU64 pc ProgramConfig.f_authority (AccountView.keyPtr auth)
  storeU64 pc ProgramConfig.f_svmgov_program_pubkey
    (← loadU64 ctx CtxInitProgramConfig.arg_svmgov_program_pubkey)

@[noinline] def handleUpdateOperatorWhitelist (ctx progId : Ptr) : SolanaM Unit := do
  let pc := ctx + CtxUpdateOperatorWhitelist.program_configRec
  let addTag ← loadU64 ctx CtxUpdateOperatorWhitelist.arg_operators_to_add
  let remTag ← loadU64 ctx CtxUpdateOperatorWhitelist.arg_operators_to_remove
  let addP ← loadU64 ctx (CtxUpdateOperatorWhitelist.arg_operators_to_add + 8)
  let addN0 ← loadU64 ctx (CtxUpdateOperatorWhitelist.arg_operators_to_add + 16)
  let remP ← loadU64 ctx (CtxUpdateOperatorWhitelist.arg_operators_to_remove + 8)
  let remN0 ← loadU64 ctx (CtxUpdateOperatorWhitelist.arg_operators_to_remove + 16)
  let addN := if addTag == 1 then addN0 else 0
  let remN := if remTag == 1 then remN0 else 0
  if addTag == 1 && remTag == 1 then
    let ov ← anyOverlap addP addN remP remN 0 addN
    requireA (!ov) errOverlappingWhitelistEntries
  if addTag == 1 || remTag == 1 then
    let oldP ← loadU64 pc ProgramConfig.f_whitelisted_operators
    let oldN ← loadU64 pc (ProgramConfig.f_whitelisted_operators + 8)
    let dst := heapUser
    let n1 ← retainLoop oldP oldN remP remN dst 0 0 oldN
    let n2 ← addLoop addP addN dst 0 n1 addN
    storeU64 pc ProgramConfig.f_whitelisted_operators dst
    storeU64 pc (ProgramConfig.f_whitelisted_operators + 8) n2
    storeU64 pc (ProgramConfig.f_whitelisted_operators + 16) (32 * n2)
    if addTag == 1 then
      requireA (n2 <= 64) errVecFull

@[noinline] def handleUpdateProgramConfig (ctx progId : Ptr) : SolanaM Unit := do
  let pc := ctx + CtxUpdateProgramConfig.program_configRec
  if (← loadU64 ctx CtxUpdateProgramConfig.arg_proposed_authority) == 1 then
    storeU64 pc ProgramConfig.f_proposed_authority 1
    storeU64 pc (ProgramConfig.f_proposed_authority + 8)
      (← loadU64 ctx (CtxUpdateProgramConfig.arg_proposed_authority + 8))
  if (← loadU64 ctx CtxUpdateProgramConfig.arg_min_consensus_threshold_bps) == 1 then
    let v ← loadU64 ctx (CtxUpdateProgramConfig.arg_min_consensus_threshold_bps + 8)
    requireA (v > 0) AErr.requireGtViolated
    requireA (10000 >= v) AErr.requireGteViolated
    storeU64 pc ProgramConfig.f_min_consensus_threshold_bps v
  if (← loadU64 ctx CtxUpdateProgramConfig.arg_tie_breaker_admin) == 1 then
    storeU64 pc ProgramConfig.f_tie_breaker_admin
      (← loadU64 ctx (CtxUpdateProgramConfig.arg_tie_breaker_admin + 8))
  if (← loadU64 ctx CtxUpdateProgramConfig.arg_vote_duration) == 1 then
    let v ← loadU64 ctx (CtxUpdateProgramConfig.arg_vote_duration + 8)
    requireA (sGt v 0) AErr.requireGtViolated
    storeU64 pc ProgramConfig.f_vote_duration v
  if (← loadU64 ctx CtxUpdateProgramConfig.arg_svmgov_program_pubkey) == 1 then
    storeU64 pc ProgramConfig.f_svmgov_program_pubkey
      (← loadU64 ctx (CtxUpdateProgramConfig.arg_svmgov_program_pubkey + 8))

@[noinline] def handleFinalizeProposedAuthority (ctx progId : Ptr) : SolanaM Unit := do
  let pc := ctx + CtxFinalizeProposedAuthority.program_configRec
  let auth ← loadU64 ctx CtxFinalizeProposedAuthority.authority
  storeU64 pc ProgramConfig.f_authority (AccountView.keyPtr auth)
  storeU64 pc ProgramConfig.f_proposed_authority 0

@[noinline] def handleInitBallotBox (ctx progId : Ptr) : SolanaM Unit := do
  let bb := ctx + CtxInitBallotBox.ballot_boxRec
  let pc := ctx + CtxInitBallotBox.program_configRec
  let clk ← stackAlloc 40
  readClock clk
  let slot ← loadU64 clk 0
  let epoch ← loadU64 clk 16
  let ts ← loadU64 clk 32
  let snap ← loadU64 ctx CtxInitBallotBox.arg_snapshot_slot
  requireA (snap > slot) errInvalidSnapshotSlot
  storeU64 bb BallotBox.f_bump (← loadU64 ctx CtxInitBallotBox.bump_ballot_box)
  storeU64 bb BallotBox.f_epoch epoch
  storeU64 bb BallotBox.f_slot_created slot
  storeU64 bb BallotBox.f_snapshot_slot snap
  storeU64 bb BallotBox.f_min_consensus_threshold_bps
    (← loadU64 pc ProgramConfig.f_min_consensus_threshold_bps)
  let exp ← addChkI64 ts (← loadU64 pc ProgramConfig.f_vote_duration)
  storeU64 bb BallotBox.f_vote_expiry_timestamp exp
  storeU64 bb BallotBox.f_voter_list (← loadU64 pc ProgramConfig.f_whitelisted_operators)
  storeU64 bb (BallotBox.f_voter_list + 8) (← loadU64 pc (ProgramConfig.f_whitelisted_operators + 8))
  storeU64 bb (BallotBox.f_voter_list + 16) (← loadU64 pc (ProgramConfig.f_whitelisted_operators + 16))
  storeU64 bb BallotBox.f_tie_breaker_consensus 0

@[noinline] def handleCastVote (ctx progId : Ptr) : SolanaM Unit := do
  let opKey := AccountView.keyPtr (← loadU64 ctx CtxCastVote.operator)
  let bb := ctx + CtxCastVote.ballot_boxRec
  let vlP ← loadU64 bb BallotBox.f_voter_list
  let vlN ← loadU64 bb (BallotBox.f_voter_list + 8)
  let vi ← findKey vlP 32 opKey 0 vlN vlN
  requireA (vi < vlN) errOperatorNotWhitelisted
  let clk ← stackAlloc 40
  readClock clk
  let slot ← loadU64 clk 0
  let ts ← loadU64 clk 32
  requireA (!(sGe ts (← loadU64 bb BallotBox.f_vote_expiry_timestamp))) errVotingExpired
  let root ← loadU64 ctx (CtxCastVote.arg_ballot + Ballot.f_meta_merkle_root)
  let shash ← loadU64 ctx (CtxCastVote.arg_ballot + Ballot.f_snapshot_hash)
  requireA (!(← isSystemKey root)) errInvalidBallot
  requireA (slot > (← loadU64 bb BallotBox.f_snapshot_slot)) errSnapshotSlotNotReached
  let ovP ← loadU64 bb BallotBox.f_operator_votes
  let ovN ← loadU64 bb (BallotBox.f_operator_votes + 8)
  let oi ← findKey ovP 41 opKey 0 ovN ovN
  requireA (oi >= ovN) errOperatorHasVoted
  let btP ← loadU64 bb BallotBox.f_ballot_tallies
  let btN ← loadU64 bb (BallotBox.f_ballot_tallies + 8)
  let ti ← findBallot btP root shash 0 btN btN
  -- (ballot_index << 8) | tally
  let packed ← if ti < btN then do
      let e := btP + 66 * ti
      let t := (← loadU8 e 65).toUInt64
      if t == 255 then rustPanic
      storeU8 e 65 (t + 1).toUInt8
      let idx := (← loadU8 e 0).toUInt64
      pure ((idx <<< 8) ||| (t + 1))
    else do
      if btN > 255 then rustPanic
      requireA (btN + 1 <= 64) errVecFull
      let nb := heapUser + 0xC00
      if btN > 0 then memcpy nb btP (66 * btN)
      let e := nb + 66 * btN
      storeU8 e 0 btN.toUInt8
      copy32 (e + 1) root
      copy32 (e + 33) shash
      storeU8 e 65 1
      storeU64 bb BallotBox.f_ballot_tallies nb
      storeU64 bb (BallotBox.f_ballot_tallies + 8) (btN + 1)
      storeU64 bb (BallotBox.f_ballot_tallies + 16) (66 * (btN + 1))
      pure ((btN <<< 8) ||| 1)
  let bIdx := packed >>> 8
  let tally := packed &&& 0xff
  requireA (ovN + 1 <= 64) errVecFull
  let nv := heapUser
  if ovN > 0 then memcpy nv ovP (41 * ovN)
  let e := nv + 41 * ovN
  copy32 e opKey
  storeU64 e 32 slot
  storeU8 e 40 bIdx.toUInt8
  storeU64 bb BallotBox.f_operator_votes nv
  storeU64 bb (BallotBox.f_operator_votes + 8) (ovN + 1)
  storeU64 bb (BallotBox.f_operator_votes + 16) (41 * (ovN + 1))
  if (← loadU64 bb BallotBox.f_slot_consensus_reached) == 0 then
    let bps := tally * 10000 / vlN
    if bps >= (← loadU64 bb BallotBox.f_min_consensus_threshold_bps) then
      storeU64 bb BallotBox.f_slot_consensus_reached slot
      storeU64 bb (BallotBox.f_winning_ballot + Ballot.f_meta_merkle_root) root
      storeU64 bb (BallotBox.f_winning_ballot + Ballot.f_snapshot_hash) shash

@[noinline] def handleRemoveVote (ctx progId : Ptr) : SolanaM Unit := do
  let opKey := AccountView.keyPtr (← loadU64 ctx CtxRemoveVote.operator)
  let bb := ctx + CtxRemoveVote.ballot_boxRec
  let vlP ← loadU64 bb BallotBox.f_voter_list
  let vlN ← loadU64 bb (BallotBox.f_voter_list + 8)
  let vi ← findKey vlP 32 opKey 0 vlN vlN
  requireA (vi < vlN) errOperatorNotWhitelisted
  let ts ← clockUnixTimestamp
  requireA (!(sGe ts (← loadU64 bb BallotBox.f_vote_expiry_timestamp))) errVotingExpired
  requireA ((← loadU64 bb BallotBox.f_slot_consensus_reached) == 0) errConsensusReached
  let ovP ← loadU64 bb BallotBox.f_operator_votes
  let ovN ← loadU64 bb (BallotBox.f_operator_votes + 8)
  let oi ← findKey ovP 41 opKey 0 ovN ovN
  requireA (oi < ovN) errOperatorHasNotVoted
  let bi := (← loadU8 (ovP + 41 * oi) 40).toUInt64
  shiftLeft41 ovP oi ovN ovN
  storeU64 bb (BallotBox.f_operator_votes + 8) (ovN - 1)
  storeU64 bb (BallotBox.f_operator_votes + 16) (41 * (ovN - 1))
  let btP ← loadU64 bb BallotBox.f_ballot_tallies
  let btN ← loadU64 bb (BallotBox.f_ballot_tallies + 8)
  if bi >= btN then rustPanic
  let e := btP + 66 * bi
  let t := (← loadU8 e 65).toUInt64
  if t == 0 then rustPanic
  storeU8 e 65 (t - 1).toUInt8

@[noinline] def handleSetTieBreaker (ctx progId : Ptr) : SolanaM Unit := do
  let bb := ctx + CtxSetTieBreaker.ballot_boxRec
  let clk ← stackAlloc 40
  readClock clk
  let slot ← loadU64 clk 0
  let ts ← loadU64 clk 32
  requireA (sGe ts (← loadU64 bb BallotBox.f_vote_expiry_timestamp)) errVotingNotExpired
  requireA ((← loadU64 bb BallotBox.f_slot_consensus_reached) == 0) errConsensusReached
  storeU64 bb BallotBox.f_slot_consensus_reached slot
  storeU64 bb (BallotBox.f_winning_ballot + Ballot.f_meta_merkle_root)
    (← loadU64 ctx (CtxSetTieBreaker.arg_ballot + Ballot.f_meta_merkle_root))
  storeU64 bb (BallotBox.f_winning_ballot + Ballot.f_snapshot_hash)
    (← loadU64 ctx (CtxSetTieBreaker.arg_ballot + Ballot.f_snapshot_hash))
  storeU64 bb BallotBox.f_tie_breaker_consensus 1

@[noinline] def handleResetBallotBox (ctx progId : Ptr) : SolanaM Unit := do
  let bb := ctx + CtxResetBallotBox.ballot_boxRec
  let ts ← clockUnixTimestamp
  requireA ((← loadU64 bb BallotBox.f_slot_consensus_reached) == 0) errConsensusReached
  requireA (!(sGe ts (← loadU64 bb BallotBox.f_vote_expiry_timestamp))) errVotingExpired
  requireA ((← loadU64 bb (BallotBox.f_ballot_tallies + 8)) == 64) errBallotTalliesNotMaxLength
  storeU64 bb (BallotBox.f_operator_votes + 8) 0
  storeU64 bb (BallotBox.f_operator_votes + 16) 0
  storeU64 bb (BallotBox.f_ballot_tallies + 8) 0
  storeU64 bb (BallotBox.f_ballot_tallies + 16) 0

@[noinline] def handleFinalizeBallot (ctx progId : Ptr) : SolanaM Unit := do
  let bb := ctx + CtxFinalizeBallot.ballot_boxRec
  let cr := ctx + CtxFinalizeBallot.consensus_resultRec
  requireA ((← loadU64 bb BallotBox.f_slot_consensus_reached) != 0) errConsensusNotReached
  storeU64 cr ConsensusResult.f_snapshot_slot (← loadU64 bb BallotBox.f_snapshot_slot)
  storeU64 cr (ConsensusResult.f_ballot + Ballot.f_meta_merkle_root)
    (← loadU64 bb (BallotBox.f_winning_ballot + Ballot.f_meta_merkle_root))
  storeU64 cr (ConsensusResult.f_ballot + Ballot.f_snapshot_hash)
    (← loadU64 bb (BallotBox.f_winning_ballot + Ballot.f_snapshot_hash))
  storeU64 cr ConsensusResult.f_tie_breaker_consensus
    (← loadU64 bb BallotBox.f_tie_breaker_consensus)

@[noinline] def handleInitMetaMerkleProof (ctx progId : Ptr) : SolanaM Unit := do
  let mp := ctx + CtxInitMetaMerkleProof.merkle_proofRec
  let lf := ctx + CtxInitMetaMerkleProof.arg_meta_merkle_leaf
  let pf := ctx + CtxInitMetaMerkleProof.arg_meta_merkle_proof
  storeU64 mp MetaMerkleProof.f_payer
    (AccountView.keyPtr (← loadU64 ctx CtxInitMetaMerkleProof.payer))
  storeU64 mp MetaMerkleProof.f_consensus_result
    (AccountView.keyPtr (← loadU64 ctx CtxInitMetaMerkleProof.consensus_result))
  storeU64 mp (MetaMerkleProof.f_meta_merkle_leaf + 0) (← loadU64 lf 0)
  storeU64 mp (MetaMerkleProof.f_meta_merkle_leaf + 8) (← loadU64 lf 8)
  storeU64 mp (MetaMerkleProof.f_meta_merkle_leaf + 16) (← loadU64 lf 16)
  storeU64 mp (MetaMerkleProof.f_meta_merkle_leaf + 24) (← loadU64 lf 24)
  storeU64 mp (MetaMerkleProof.f_meta_merkle_proof + 0) (← loadU64 pf 0)
  storeU64 mp (MetaMerkleProof.f_meta_merkle_proof + 8) (← loadU64 pf 8)
  storeU64 mp (MetaMerkleProof.f_meta_merkle_proof + 16) (← loadU64 pf 16)
  storeU64 mp MetaMerkleProof.f_close_timestamp
    (← loadU64 ctx CtxInitMetaMerkleProof.arg_close_timestamp)
  let lc ← stackAlloc 32
  metaLeafHash (← loadU64 lf 0) (← loadU64 lf 8) (← loadU64 lf 16) (← loadU64 lf 24) lc
  let cr := ctx + CtxInitMetaMerkleProof.consensus_resultRec
  verifyHelper lc (← loadU64 pf 0) (← loadU64 pf 8)
    (← loadU64 cr (ConsensusResult.f_ballot + Ballot.f_meta_merkle_root))

@[noinline] def handleCloseMetaMerkleProof (ctx progId : Ptr) : SolanaM Unit := do
  let payer ← loadU64 ctx CtxCloseMetaMerkleProof.payer
  let mp := ctx + CtxCloseMetaMerkleProof.meta_merkle_proofRec
  if !(← AccountView.isSigner payer) then
    let ts ← clockUnixTimestamp
    requireA (sGe ts (← loadU64 mp MetaMerkleProof.f_close_timestamp)) AErr.requireGteViolated

@[noinline] def handleVerifyMerkleProof (ctx progId : Ptr) : SolanaM Unit := do
  let mp := ctx + CtxVerifyMerkleProof.meta_merkle_proofRec
  let cr := ctx + CtxVerifyMerkleProof.consensus_resultRec
  let sp := ctx + CtxVerifyMerkleProof.arg_stake_merkle_proof
  let sl := ctx + CtxVerifyMerkleProof.arg_stake_merkle_leaf
  let pTag ← loadU64 sp 0
  let lTag ← loadU64 sl 0
  let lc ← stackAlloc 32
  if lTag == 1 && pTag == 1 then
    stakeLeafHash (← loadU64 sl 8) (← loadU64 sl 16) (← loadU64 sl 24) lc
    verifyHelper lc (← loadU64 sp 8) (← loadU64 sp 16)
      (← loadU64 mp (MetaMerkleProof.f_meta_merkle_leaf + MetaMerkleLeaf.f_stake_merkle_root))
  else if lTag == 1 || pTag == 1 then
    SolanaM.fail (aerr errInvalidMerkleInputs)
  let lf := mp + MetaMerkleProof.f_meta_merkle_leaf
  metaLeafHash (← loadU64 lf 0) (← loadU64 lf 8) (← loadU64 lf 16) (← loadU64 lf 24) lc
  verifyHelper lc (← loadU64 mp MetaMerkleProof.f_meta_merkle_proof)
    (← loadU64 mp (MetaMerkleProof.f_meta_merkle_proof + 8))
    (← loadU64 cr (ConsensusResult.f_ballot + Ballot.f_meta_merkle_root))

end Gen.NcnSnapshot
