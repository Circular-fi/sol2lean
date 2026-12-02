/- Handlers of `ncn_snapshot`: the instruction bodies, over the context cells of
   Gen.NcnSnapshot.Types (accounts, decoded records, arguments). Template generated once. -/
import Gen.NcnSnapshot.Types

open LeanSVM
open Sol2Lean

set_option linter.unusedVariables false  -- generated code: contexts and records are passed whole
namespace Gen.NcnSnapshot

/-! ### Helpers -/

/-- `Clock::get()?`: the 40-byte sysvar at `b` (slot 0, epoch 16, unix_timestamp 32). -/
@[noinline] def readClock (b : Ptr) : SolanaM Unit := do
  let rc ← getClock b
  SolanaM.require (rc == 0) rc

/-- Copy 32 bytes. -/
@[inline] def copy32 (dst src : Ptr) : SolanaM Unit := do
  storeU64 dst 0 (← loadU64 src 0)
  storeU64 dst 8 (← loadU64 src 8)
  storeU64 dst 16 (← loadU64 src 16)
  storeU64 dst 24 (← loadU64 src 24)

/-- Index of the first entry (of `stride` bytes, key first) equal to `key` among the `n` at
    `p`, from `i` on; `n` when none. -/
def findKey (p stride key i n : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return n
  else if ← pubkeyEq (p + stride * i) key then return i
  else findKey p stride key (i + 1) n (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- Index of the first `BallotTally` (66 bytes) whose ballot is `(root, sh)`; `n` when none. -/
def findBallot (p root sh i n : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return n
  else
    let e := p + 66 * i
    let a ← pubkeyEq (e + 1) root
    let b ← pubkeyEq (e + 33) sh
    if a && b then return i
    else findBallot p root sh (i + 1) n (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- Some key of `a[i..n)` is among the `m` keys at `b`. -/
def anyIn (a b m i n : UInt64) (fuel : UInt64) : SolanaM Bool := do
  if h : fuel = 0 then return false
  else
    let j ← findKey b 32 (a + 32 * i) 0 m m
    if j < m then return true
    else anyIn a b m (i + 1) n (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- `retain(|op| !remove.contains(op))` of `src[i..)` into `dst` from `k`; returns the count. -/
def retainLoop (src dst rp rn i k : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return k
  else
    let key := src + 32 * i
    let j ← findKey rp 32 key 0 rn rn
    if j < rn then retainLoop src dst rp rn (i + 1) k (fuel - 1)
    else
      copy32 (dst + 32 * k) key
      retainLoop src dst rp rn (i + 1) (k + 1) (fuel - 1)
termination_by fuel.toNat
decreasing_by all_goals exact fuel_dec h

/-- `add_operators`: push each key of `addP[i..)` not already in `dst[0..k)`; returns the count.
    Once a push would pass 64 the final `VecFull` is certain: fail there. -/
def addLoop (addP dst i k : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return k
  else
    let key := addP + 32 * i
    let j ← findKey dst 32 key 0 k k
    if j < k then addLoop addP dst (i + 1) k (fuel - 1)
    else
      requireA (k < 64) errVecFull
      copy32 (dst + 32 * k) key
      addLoop addP dst (i + 1) (k + 1) (fuel - 1)
termination_by fuel.toNat
decreasing_by all_goals exact fuel_dec h

/-- `a <= b` on two `Hash`es (lexicographic bytes), from byte `i`. -/
def hashLe (a b i : UInt64) (fuel : UInt64) : SolanaM Bool := do
  if h : fuel = 0 then return true
  else
    let x ← loadU8 a i
    let y ← loadU8 b i
    if x < y then return true
    else if y < x then return false
    else hashLe a b (i + 1) (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- The proof walk of `verify_helper`: `node = hashv([1], min, max)` for each sibling. `sl` holds
    3 slices with slice 0 = the prefix `[1]`. -/
def proofLoop (node tmp sl proofP i : UInt64) (fuel : UInt64) : SolanaM Unit := do
  if h : fuel = 0 then return ()
  else
    let sib := proofP + 32 * i
    if ← hashLe node sib 0 32 then
      seedAt sl 1 node 32
      seedAt sl 2 sib 32
    else
      seedAt sl 1 sib 32
      seedAt sl 2 node 32
    let _ ← sha256 sl 3 tmp
    copy32 node tmp
    proofLoop node tmp sl proofP (i + 1) (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- `verify_helper(leaf_content, proof, root)`. -/
@[noinline] def verifyHelper (leaf proofP proofN root : Ptr) : SolanaM Unit := do
  let b ← stackAlloc 256
  let node := b
  let tmp := b + 32
  let pre := b + 64
  let sl := b + 72      -- 3 slices (48 bytes)
  storeU8 pre 0 0
  seedAt sl 0 pre 1
  seedAt sl 1 leaf 32
  let _ ← sha256 sl 2 node
  storeU8 pre 0 1
  proofLoop node tmp sl proofP 0 proofN
  if !(← pubkeyEq root node) then
    let buf := b + 128
    let o ← litRoot buf 0
    let o ← fmtBase58 buf o root
    let o ← litNode buf o
    let o ← fmtBase58 buf o node
    logBuf buf o
    SolanaM.fail (aerr errInvalidMerkleProof)

/-- `MetaMerkleLeaf::hash()` of the record at `leaf`, written at `out`. -/
@[noinline] def metaLeafHash (leaf out : Ptr) : SolanaM Unit := do
  let s ← stackAlloc 72
  let amt := s + 64
  storeU64 amt 0 (← loadU64 leaf MetaMerkleLeaf.f_active_stake)
  seedAt s 0 (← loadU64 leaf MetaMerkleLeaf.f_voting_wallet) 32
  seedAt s 1 (← loadU64 leaf MetaMerkleLeaf.f_vote_account) 32
  seedAt s 2 (← loadU64 leaf MetaMerkleLeaf.f_stake_merkle_root) 32
  seedAt s 3 amt 8
  let _ ← sha256 s 4 out
  pure ()

/-- `StakeMerkleLeaf::hash()` of the record at `leaf`, written at `out`. -/
@[noinline] def stakeLeafHash (leaf out : Ptr) : SolanaM Unit := do
  let s ← stackAlloc 56
  let amt := s + 48
  storeU64 amt 0 (← loadU64 leaf StakeMerkleLeaf.f_active_stake)
  seedAt s 0 (← loadU64 leaf StakeMerkleLeaf.f_voting_wallet) 32
  seedAt s 1 (← loadU64 leaf StakeMerkleLeaf.f_stake_account) 32
  seedAt s 2 amt 8
  let _ ← sha256 s 3 out
  pure ()

/-- `verify_shared_handler(meta_merkle_proof, consensus_result, stake_merkle_proof,
    stake_merkle_leaf)`: `proofOpt` / `leafOpt` are option cells (tag first). -/
@[noinline] def verifyShared (mp cr proofOpt leafOpt : Ptr) : SolanaM Unit := do
  let pTag ← loadU64 proofOpt 0
  let lTag ← loadU64 leafOpt 0
  let hb ← stackAlloc 32
  if pTag == 1 && lTag == 1 then
    stakeLeafHash (leafOpt + 8) hb
    let pp ← loadU64 proofOpt 8
    let pn ← loadU64 proofOpt 16
    let root ← loadU64 mp (MetaMerkleProof.f_meta_merkle_leaf + MetaMerkleLeaf.f_stake_merkle_root)
    verifyHelper hb pp pn root
  else if pTag == 1 || lTag == 1 then
    SolanaM.fail (aerr errInvalidMerkleInputs)
  metaLeafHash (mp + MetaMerkleProof.f_meta_merkle_leaf) hb
  let pp ← loadU64 mp MetaMerkleProof.f_meta_merkle_proof
  let pn ← loadU64 mp (MetaMerkleProof.f_meta_merkle_proof + 8)
  let root ← loadU64 cr (ConsensusResult.f_ballot + Ballot.f_meta_merkle_root)
  verifyHelper hb pp pn root

/-! ### Program config -/

@[noinline] def handleInitProgramConfig (ctx progId : Ptr) : SolanaM Unit := do
  let r := ctx + CtxInitProgramConfig.program_configRec
  let auth ← loadU64 ctx CtxInitProgramConfig.authority
  storeU64 r ProgramConfig.f_authority (AccountView.keyPtr auth)
  storeU64 r ProgramConfig.f_svmgov_program_pubkey
    (← loadU64 ctx CtxInitProgramConfig.arg_svmgov_program_pubkey)

@[noinline] def handleUpdateOperatorWhitelist (ctx progId : Ptr) : SolanaM Unit := do
  let r := ctx + CtxUpdateOperatorWhitelist.program_configRec
  let addA := ctx + CtxUpdateOperatorWhitelist.arg_operators_to_add
  let remA := ctx + CtxUpdateOperatorWhitelist.arg_operators_to_remove
  let addSome := (← loadU64 addA 0) == 1
  let remSome := (← loadU64 remA 0) == 1
  let addP ← loadU64 addA 8
  let addN ← loadU64 addA 16
  let remP ← loadU64 remA 8
  let remN ← loadU64 remA 16
  if addSome && remSome then
    let ov ← anyIn addP remP remN 0 addN addN
    requireA (!ov) errOverlappingWhitelistEntries
  if addSome || remSome then
    let wl := r + ProgramConfig.f_whitelisted_operators
    let wlP ← loadU64 wl 0
    let wlN ← loadU64 wl 8
    let buf := heapUser
    let st ← stackAlloc 8
    if remSome then
      storeU64 st 0 (← retainLoop wlP buf remP remN 0 0 wlN)
    else
      if wlN != 0 then memcpy buf wlP (32 * wlN)
      storeU64 st 0 wlN
    if addSome then
      let k ← addLoop addP buf 0 (← loadU64 st 0) addN
      requireA (k <= 64) errVecFull
      storeU64 st 0 k
    let k ← loadU64 st 0
    storeU64 wl 0 buf
    storeU64 wl 8 k
    storeU64 wl 16 (32 * k)

@[noinline] def handleUpdateProgramConfig (ctx progId : Ptr) : SolanaM Unit := do
  let r := ctx + CtxUpdateProgramConfig.program_configRec
  let pa := ctx + CtxUpdateProgramConfig.arg_proposed_authority
  if (← loadU64 pa 0) == 1 then
    storeU64 r ProgramConfig.f_proposed_authority 1
    storeU64 r (ProgramConfig.f_proposed_authority + 8) (← loadU64 pa 8)
  let mc := ctx + CtxUpdateProgramConfig.arg_min_consensus_threshold_bps
  if (← loadU64 mc 0) == 1 then
    let v ← loadU64 mc 8
    requireA (v > 0) AErr.requireGtViolated
    requireA (v <= 10000) AErr.requireGteViolated
    storeU64 r ProgramConfig.f_min_consensus_threshold_bps v
  let tb := ctx + CtxUpdateProgramConfig.arg_tie_breaker_admin
  if (← loadU64 tb 0) == 1 then
    storeU64 r ProgramConfig.f_tie_breaker_admin (← loadU64 tb 8)
  let vd := ctx + CtxUpdateProgramConfig.arg_vote_duration
  if (← loadU64 vd 0) == 1 then
    let v ← loadU64 vd 8
    requireA (sGt v 0) AErr.requireGtViolated
    storeU64 r ProgramConfig.f_vote_duration v
  let sg := ctx + CtxUpdateProgramConfig.arg_svmgov_program_pubkey
  if (← loadU64 sg 0) == 1 then
    storeU64 r ProgramConfig.f_svmgov_program_pubkey (← loadU64 sg 8)

@[noinline] def handleFinalizeProposedAuthority (ctx progId : Ptr) : SolanaM Unit := do
  let r := ctx + CtxFinalizeProposedAuthority.program_configRec
  let auth ← loadU64 ctx CtxFinalizeProposedAuthority.authority
  storeU64 r ProgramConfig.f_authority (AccountView.keyPtr auth)
  storeU64 r ProgramConfig.f_proposed_authority 0

/-! ### Ballot box -/

@[noinline] def handleInitBallotBox (ctx progId : Ptr) : SolanaM Unit := do
  let clk ← stackAlloc 40
  readClock clk
  let slot ← loadU64 clk 0
  let epoch ← loadU64 clk 16
  let ts ← loadU64 clk 32
  let snap ← loadU64 ctx CtxInitBallotBox.arg_snapshot_slot
  requireA (snap > slot) errInvalidSnapshotSlot
  let pc := ctx + CtxInitBallotBox.program_configRec
  let bb := ctx + CtxInitBallotBox.ballot_boxRec
  storeU64 bb BallotBox.f_bump (← loadU64 ctx CtxInitBallotBox.bump_ballot_box)
  storeU64 bb BallotBox.f_epoch epoch
  storeU64 bb BallotBox.f_slot_created slot
  storeU64 bb BallotBox.f_snapshot_slot snap
  storeU64 bb BallotBox.f_min_consensus_threshold_bps
    (← loadU64 pc ProgramConfig.f_min_consensus_threshold_bps)
  let exp ← addChkI64 ts (← loadU64 pc ProgramConfig.f_vote_duration)
  storeU64 bb BallotBox.f_vote_expiry_timestamp exp
  let wl := pc + ProgramConfig.f_whitelisted_operators
  let vl := bb + BallotBox.f_voter_list
  storeU64 vl 0 (← loadU64 wl 0)
  storeU64 vl 8 (← loadU64 wl 8)
  storeU64 vl 16 (← loadU64 wl 16)
  storeU64 bb BallotBox.f_tie_breaker_consensus 0

@[noinline] def handleCastVote (ctx progId : Ptr) : SolanaM Unit := do
  let op ← loadU64 ctx CtxCastVote.operator
  let opKey := AccountView.keyPtr op
  let bb := ctx + CtxCastVote.ballot_boxRec
  let vlP ← loadU64 bb BallotBox.f_voter_list
  let vlN ← loadU64 bb (BallotBox.f_voter_list + 8)
  let vi ← findKey vlP 32 opKey 0 vlN vlN
  requireA (vi < vlN) errOperatorNotWhitelisted
  let clk ← stackAlloc 40
  readClock clk
  let slot ← loadU64 clk 0
  let ts ← loadU64 clk 32
  requireA (sLt ts (← loadU64 bb BallotBox.f_vote_expiry_timestamp)) errVotingExpired
  let ab := ctx + CtxCastVote.arg_ballot
  let root ← loadU64 ab Ballot.f_meta_merkle_root
  let sh ← loadU64 ab Ballot.f_snapshot_hash
  let zero ← isSystemKey root
  requireA (!zero) errInvalidBallot
  requireA (slot > (← loadU64 bb BallotBox.f_snapshot_slot)) errSnapshotSlotNotReached
  let ov := bb + BallotBox.f_operator_votes
  let ovP ← loadU64 ov 0
  let ovN ← loadU64 ov 8
  let oi ← findKey ovP 41 opKey 0 ovN ovN
  requireA (oi >= ovN) errOperatorHasVoted
  let bt := bb + BallotBox.f_ballot_tallies
  let btP ← loadU64 bt 0
  let btN ← loadU64 bt 8
  let ti ← findBallot btP root sh 0 btN btN
  let st ← stackAlloc 16   -- [0] ballot_index · [8] tally
  if ti < btN then
    let e := btP + 66 * ti
    let t := (← loadU8 e 65).toUInt64
    if t >= 255 then rustPanic
    storeU8 e 65 (t + 1).toUInt8
    storeU64 st 0 (← loadU8 e 0).toUInt64
    storeU64 st 8 (t + 1)
  else
    if btN > 255 then rustPanic
    requireA (btN < 64) errVecFull
    let nb := heapUser
    if btN != 0 then memcpy nb btP (66 * btN)
    let e := nb + 66 * btN
    storeU8 e 0 btN.toUInt8
    copy32 (e + 1) root
    copy32 (e + 33) sh
    storeU8 e 65 1
    storeU64 bt 0 nb
    storeU64 bt 8 (btN + 1)
    storeU64 bt 16 (66 * (btN + 1))
    storeU64 st 0 btN
    storeU64 st 8 1
  let bi ← loadU64 st 0
  let tally ← loadU64 st 8
  requireA (ovN < 64) errVecFull
  let nv := heapUser + 4352
  if ovN != 0 then memcpy nv ovP (41 * ovN)
  let e := nv + 41 * ovN
  copy32 e opKey
  storeU64 e 32 slot
  storeU8 e 40 bi.toUInt8
  storeU64 ov 0 nv
  storeU64 ov 8 (ovN + 1)
  storeU64 ov 16 (41 * (ovN + 1))
  if (← loadU64 bb BallotBox.f_slot_consensus_reached) == 0 then
    let bps := tally * 10000 / vlN
    if bps >= (← loadU64 bb BallotBox.f_min_consensus_threshold_bps) then
      storeU64 bb BallotBox.f_slot_consensus_reached slot
      storeU64 bb (BallotBox.f_winning_ballot + Ballot.f_meta_merkle_root) root
      storeU64 bb (BallotBox.f_winning_ballot + Ballot.f_snapshot_hash) sh

@[noinline] def handleRemoveVote (ctx progId : Ptr) : SolanaM Unit := do
  let op ← loadU64 ctx CtxRemoveVote.operator
  let opKey := AccountView.keyPtr op
  let bb := ctx + CtxRemoveVote.ballot_boxRec
  let vlP ← loadU64 bb BallotBox.f_voter_list
  let vlN ← loadU64 bb (BallotBox.f_voter_list + 8)
  let vi ← findKey vlP 32 opKey 0 vlN vlN
  requireA (vi < vlN) errOperatorNotWhitelisted
  let clk ← stackAlloc 40
  readClock clk
  let ts ← loadU64 clk 32
  requireA (sLt ts (← loadU64 bb BallotBox.f_vote_expiry_timestamp)) errVotingExpired
  requireA ((← loadU64 bb BallotBox.f_slot_consensus_reached) == 0) errConsensusReached
  let ov := bb + BallotBox.f_operator_votes
  let ovP ← loadU64 ov 0
  let ovN ← loadU64 ov 8
  let oi ← findKey ovP 41 opKey 0 ovN ovN
  requireA (oi < ovN) errOperatorHasNotVoted
  let bi := (← loadU8 (ovP + 41 * oi) 40).toUInt64
  let nv := heapUser
  if oi != 0 then memcpy nv ovP (41 * oi)
  let rest := ovN - oi - 1
  if rest != 0 then memcpy (nv + 41 * oi) (ovP + 41 * (oi + 1)) (41 * rest)
  storeU64 ov 0 nv
  storeU64 ov 8 (ovN - 1)
  storeU64 ov 16 (41 * (ovN - 1))
  let bt := bb + BallotBox.f_ballot_tallies
  let btP ← loadU64 bt 0
  let btN ← loadU64 bt 8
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
  let ab := ctx + CtxSetTieBreaker.arg_ballot
  storeU64 bb BallotBox.f_slot_consensus_reached slot
  storeU64 bb (BallotBox.f_winning_ballot + Ballot.f_meta_merkle_root)
    (← loadU64 ab Ballot.f_meta_merkle_root)
  storeU64 bb (BallotBox.f_winning_ballot + Ballot.f_snapshot_hash)
    (← loadU64 ab Ballot.f_snapshot_hash)
  storeU64 bb BallotBox.f_tie_breaker_consensus 1

@[noinline] def handleResetBallotBox (ctx progId : Ptr) : SolanaM Unit := do
  let bb := ctx + CtxResetBallotBox.ballot_boxRec
  let clk ← stackAlloc 40
  readClock clk
  let ts ← loadU64 clk 32
  requireA ((← loadU64 bb BallotBox.f_slot_consensus_reached) == 0) errConsensusReached
  requireA (sLt ts (← loadU64 bb BallotBox.f_vote_expiry_timestamp)) errVotingExpired
  requireA ((← loadU64 bb (BallotBox.f_ballot_tallies + 8)) == 64) errBallotTalliesNotMaxLength
  let ov := bb + BallotBox.f_operator_votes
  storeU64 ov 0 heapUser
  storeU64 ov 8 0
  storeU64 ov 16 0
  let bt := bb + BallotBox.f_ballot_tallies
  storeU64 bt 0 heapUser
  storeU64 bt 8 0
  storeU64 bt 16 0

@[noinline] def handleFinalizeBallot (ctx progId : Ptr) : SolanaM Unit := do
  let bb := ctx + CtxFinalizeBallot.ballot_boxRec
  requireA ((← loadU64 bb BallotBox.f_slot_consensus_reached) != 0) errConsensusNotReached
  let cr := ctx + CtxFinalizeBallot.consensus_resultRec
  storeU64 cr ConsensusResult.f_snapshot_slot (← loadU64 bb BallotBox.f_snapshot_slot)
  storeU64 cr (ConsensusResult.f_ballot + Ballot.f_meta_merkle_root)
    (← loadU64 bb (BallotBox.f_winning_ballot + Ballot.f_meta_merkle_root))
  storeU64 cr (ConsensusResult.f_ballot + Ballot.f_snapshot_hash)
    (← loadU64 bb (BallotBox.f_winning_ballot + Ballot.f_snapshot_hash))
  storeU64 cr ConsensusResult.f_tie_breaker_consensus
    (← loadU64 bb BallotBox.f_tie_breaker_consensus)

/-! ### Merkle proofs -/

@[noinline] def handleInitMetaMerkleProof (ctx progId : Ptr) : SolanaM Unit := do
  let mp := ctx + CtxInitMetaMerkleProof.merkle_proofRec
  let payer ← loadU64 ctx CtxInitMetaMerkleProof.payer
  let crAcc ← loadU64 ctx CtxInitMetaMerkleProof.consensus_result
  storeU64 mp MetaMerkleProof.f_payer (AccountView.keyPtr payer)
  storeU64 mp MetaMerkleProof.f_consensus_result (AccountView.keyPtr crAcc)
  let leafA := ctx + CtxInitMetaMerkleProof.arg_meta_merkle_leaf
  let leafR := mp + MetaMerkleProof.f_meta_merkle_leaf
  storeU64 leafR 0 (← loadU64 leafA 0)
  storeU64 leafR 8 (← loadU64 leafA 8)
  storeU64 leafR 16 (← loadU64 leafA 16)
  storeU64 leafR 24 (← loadU64 leafA 24)
  let prA := ctx + CtxInitMetaMerkleProof.arg_meta_merkle_proof
  let prR := mp + MetaMerkleProof.f_meta_merkle_proof
  storeU64 prR 0 (← loadU64 prA 0)
  storeU64 prR 8 (← loadU64 prA 8)
  storeU64 prR 16 (← loadU64 prA 16)
  storeU64 mp MetaMerkleProof.f_close_timestamp
    (← loadU64 ctx CtxInitMetaMerkleProof.arg_close_timestamp)
  let none ← stackAlloc 8
  storeU64 none 0 0
  verifyShared mp (ctx + CtxInitMetaMerkleProof.consensus_resultRec) none none

@[noinline] def handleCloseMetaMerkleProof (ctx progId : Ptr) : SolanaM Unit := do
  let payer ← loadU64 ctx CtxCloseMetaMerkleProof.payer
  let signed ← AccountView.isSigner payer
  if !signed then
    let mp := ctx + CtxCloseMetaMerkleProof.meta_merkle_proofRec
    let clk ← stackAlloc 40
    readClock clk
    let ts ← loadU64 clk 32
    requireA (sGe ts (← loadU64 mp MetaMerkleProof.f_close_timestamp)) AErr.requireGteViolated

@[noinline] def handleVerifyMerkleProof (ctx progId : Ptr) : SolanaM Unit := do
  verifyShared (ctx + CtxVerifyMerkleProof.meta_merkle_proofRec)
    (ctx + CtxVerifyMerkleProof.consensus_resultRec)
    (ctx + CtxVerifyMerkleProof.arg_stake_merkle_proof)
    (ctx + CtxVerifyMerkleProof.arg_stake_merkle_leaf)

end Gen.NcnSnapshot
