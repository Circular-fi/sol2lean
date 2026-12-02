/- Handlers of `truth_network`: the instruction bodies, over the context cells of
   Gen.TruthNet.Types (accounts, decoded records, arguments). Template generated once. -/
import Gen.TruthNet.Types

open LeanSVM
open Sol2Lean

namespace Gen.TruthNet

/-! ### Helpers -/

/-- `key == Pubkey::default()`: the 32 bytes at `p` are all zero. -/
@[noinline] def keyIsZero (p : Ptr) : SolanaM Bool := do
  let a ← loadU64 p 0
  let b ← loadU64 p 8
  let c ← loadU64 p 16
  let d ← loadU64 p 24
  return (a ||| b ||| c ||| d) == 0

/-- `calculate_reputation(revealed, correct)` (the sum is overflow-checked). -/
@[noinline] def calcReputation (revealed correct : UInt64) : SolanaM UInt64 := do
  let sum ← addChk revealed correct
  if sum <= 1 then return 1
  else if sum <= 6 then return sum
  else if sum <= 9 then return 7
  else if sum <= 12 then return 8
  else if sum <= 17 then return 9
  else if sum <= 25 then return 10
  else if sum <= 34 then return 11
  else if sum <= 46 then return 12
  else if sum <= 62 then return 13
  else if sum <= 87 then return 14
  else if sum <= 118 then return 15
  else if sum <= 163 then return 16
  else if sum <= 224 then return 17
  else if sum <= 308 then return 18
  else return 19

/-- `msg!("<lit>{}")` of a pubkey, for the lines whose only argument is a key. -/
@[noinline] def logKeyLine (which : UInt64) (key : Ptr) : SolanaM Unit := do
  let b ← stackAlloc 160
  if which == 0 then
    let o ← litUserJoined b 0
    let o ← fmtBase58 b o key
    logBuf b o
  else if which == 1 then
    let o ← litVaultPDA b 0
    let o ← fmtBase58 b o key
    logBuf b o
  else if which == 2 then
    let o ← litExpiredQuestionDeletedRent b 0
    let o ← fmtBase58 b o key
    logBuf b o
  else if which == 3 then
    let o ← litVoterRecordCreated b 0
    let o ← fmtBase58 b o key
    logBuf b o
  else if which == 4 then
    let o ← litVoteCommittedBy b 0
    let o ← fmtBase58 b o key
    logBuf b o
  else if which == 5 then
    let o ← litVaultAndUserRecordClosed b 0
    let o ← fmtBase58 b o key
    let o ← litBang b o
    logBuf b o
  else
    let o ← litVoter b 0
    let o ← fmtBase58 b o key
    let o ← litReclaimingRentDueTo b o
    logBuf b o

/-! ### Handlers -/

@[noinline] def handleJoinNetwork (ctx progId : Ptr) : SolanaM Unit := do
  let ur := ctx + CtxJoinNetwork.user_recordRec
  let user ← loadU64 ctx CtxJoinNetwork.user
  let vault ← loadU64 ctx CtxJoinNetwork.vault
  let sys ← loadU64 ctx CtxJoinNetwork.system_program
  requireA (← keyIsZero (← loadU64 ur UserRecord.f_user)) errAlreadyJoined
  sysTransfer sys user vault 500000000 0 0
  storeU64 ur UserRecord.f_user (AccountView.keyPtr user)
  storeU64 ur UserRecord.f_reputation 0
  storeU64 ur UserRecord.f_total_earnings 0
  storeU64 ur UserRecord.f_total_revealed_votes 0
  storeU64 ur UserRecord.f_total_correct_votes 0
  storeU64 ur UserRecord.f_created_at (← clockUnixTimestamp)
  logKeyLine 0 (AccountView.keyPtr user)

@[noinline] def handleLeaveNetwork (ctx progId : Ptr) : SolanaM Unit := do
  let user ← loadU64 ctx CtxLeaveNetwork.user
  logKeyLine 5 (AccountView.keyPtr user)

@[noinline] def handleCreateQuestion (ctx progId : Ptr) : SolanaM Unit := do
  let qc := ctx + CtxCreateQuestion.question_counterRec
  let q := ctx + CtxCreateQuestion.questionRec
  let qAcc ← loadU64 ctx CtxCreateQuestion.question
  let vault ← loadU64 ctx CtxCreateQuestion.vault
  let asker ← loadU64 ctx CtxCreateQuestion.asker
  let sys ← loadU64 ctx CtxCreateQuestion.system_program
  let txt := ctx + CtxCreateQuestion.arg_question_text
  let txtLen ← loadU64 txt 16
  let reward ← loadU64 ctx CtxCreateQuestion.arg_reward
  let commitEnd ← loadU64 ctx CtxCreateQuestion.arg_commit_end_time
  let revealEnd ← loadU64 ctx CtxCreateQuestion.arg_reveal_end_time
  requireA (txtLen >= 10) errQuestionTooShort
  requireA (txtLen <= 150) errQuestionTooLong
  let now ← clockUnixTimestamp
  requireA (sLt now commitEnd) errVotingEnded
  requireA (sLt commitEnd revealEnd) errInvalidTimeframe
  requireA (reward >= 50000000) errRewardTooSmall
  sysTransfer sys asker vault reward 0 0
  let count ← loadU64 qc QuestionCounter.f_count
  storeU64 q Question.f_id count
  storeU64 q Question.f_asker (AccountView.keyPtr asker)
  -- question_text: the argument's cells
  storeU64 q Question.f_question_text (← loadU64 txt 0)
  storeU64 q (Question.f_question_text + 8) (← loadU64 txt 8)
  storeU64 q (Question.f_question_text + 16) txtLen
  -- "True" / "False" live in the handlers' heap area (they must outlive this frame)
  let strs := heapUser
  storeU32 strs 0 0x65757254          -- "True"
  storeU32 strs 8 0x736c6146          -- "Fals"
  storeU8 strs 12 0x65                -- "e"
  storeU64 q Question.f_option_1 strs
  storeU64 q (Question.f_option_1 + 8) 4
  storeU64 q (Question.f_option_1 + 16) 4
  storeU64 q Question.f_option_2 (strs + 8)
  storeU64 q (Question.f_option_2 + 8) 5
  storeU64 q (Question.f_option_2 + 16) 5
  storeU64 q Question.f_commit_end_time commitEnd
  storeU64 q Question.f_reveal_end_time revealEnd
  storeU64 q Question.f_rent_expiration (← clockUnixTimestamp)
  storeU64 q Question.f_votes_option_1 0
  storeU64 q Question.f_votes_option_2 0
  storeU64 q Question.f_finalized 0
  storeU64 q Question.f_committed_voters 0
  storeU64 q Question.f_question_key (AccountView.keyPtr qAcc)
  storeU64 q Question.f_winning_option 255
  storeU64 q Question.f_vault_address (AccountView.keyPtr vault)
  storeU64 q Question.f_claimed_weight 0
  storeU64 q Question.f_reward_drained 0
  -- the bump of `find_program_address([b"question", asker, count])`: validation found it
  storeU64 q Question.f_bump ((← loadU64 ctx CtxCreateQuestion.bump_question) &&& 0xff)
  storeU64 qc QuestionCounter.f_count (← addChk count 1)
  let b ← stackAlloc 64
  let o ← litQuestionCreated b 0
  let o ← fmtU64 b o count
  logBuf b o
  logKeyLine 1 (AccountView.keyPtr vault)

@[noinline] def handleDeleteExpiredQuestion (ctx progId : Ptr) : SolanaM Unit := do
  let q := ctx + CtxDeleteExpiredQuestion.questionRec
  let vault ← loadU64 ctx CtxDeleteExpiredQuestion.vault
  let asker ← loadU64 ctx CtxDeleteExpiredQuestion.asker
  let minBal ← rentMinBalance (← AccountView.dataLen vault)
  let vaultBal ← AccountView.lamports vault
  let now ← clockUnixTimestamp
  requireA (sGe now (← loadU64 q Question.f_rent_expiration)) errRentNotExpired
  let committed ← loadU64 q Question.f_committed_voters
  let commitEnd ← loadU64 q Question.f_commit_end_time
  let revealEnd ← loadU64 q Question.f_reveal_end_time
  let v1 ← loadU64 q Question.f_votes_option_1
  let v2 ← loadU64 q Question.f_votes_option_2
  let dist ← loadU64 q Question.f_total_distributed
  let snap ← loadU64 q Question.f_snapshot_reward
  let closed ← loadU64 q Question.f_voter_records_closed
  let cnt ← loadU64 q Question.f_voter_records_count
  let noOneCommitted := committed == 0 && sGe now commitEnd
  let revealOver := sGe now revealEnd
  let noVotes := v1 == 0 && v2 == 0
  let allClaimed := dist >= snap
  let allReclaimed := closed == cnt
  let canDelete := noOneCommitted || (revealOver && noVotes) || (revealOver && allClaimed && allReclaimed)
  requireA canDelete errCannotDeleteQuestion
  requireA (vaultBal <= minBal) errRemainingRewardExists
  logKeyLine 2 (AccountView.keyPtr asker)

@[noinline] def handleFinalizeVoting (ctx progId : Ptr) : SolanaM Unit := do
  let q := ctx + CtxFinalizeVoting.questionRec
  let qid ← loadU64 ctx CtxFinalizeVoting.arg_question_id
  requireA ((← loadU64 q Question.f_id) == qid) errQuestionIdMismatch
  let now ← clockUnixTimestamp
  requireA (sGe now (← loadU64 q Question.f_reveal_end_time)) errVotingStillActive
  requireA ((← loadU64 q Question.f_finalized) == 0) errAlreadyFinalized
  let v1 ← loadU64 q Question.f_votes_option_1
  let v2 ← loadU64 q Question.f_votes_option_2
  let total ← addChk v1 v2
  let hundred : UInt64 := 0x4059000000000000
  let mut p1 : UInt64 := 0
  let mut p2 : UInt64 := 0
  if total > 0 then
    let ft ← f64OfU64 total
    p1 ← f64Mul (← f64Div (← f64OfU64 v1) ft) hundred
    p2 ← f64Mul (← f64Div (← f64OfU64 v2) ft) hundred
  let w : UInt64 := if v1 >= v2 then 1 else 2
  let pct := if v1 >= v2 then p1 else p2
  storeU64 q Question.f_eligible_voters (if w == 1 then v1 else v2)
  storeU64 q Question.f_winning_option w
  storeU64 q Question.f_winning_percent pct
  storeU64 q Question.f_finalized 1
  let b ← stackAlloc 400
  let o ← litVotingFinalizedTotalVotes b 0
  let o ← fmtU64 b o total
  let o ← litOption1 b o
  let o ← fmtU64 b o v1
  let o ← litVotesOption2 b o
  let o ← fmtU64 b o v2
  let o ← litVotesWinningOption b o
  let o ← fmtU64 b o w
  let o ← litWith b o
  let o ← fmtF64Fixed b o pct 0
  let o ← litVotes b o
  logBuf b o

@[noinline] def handleInitializeCounter (ctx progId : Ptr) : SolanaM Unit := do
  let qc := ctx + CtxInitializeCounter.question_counterRec
  let asker ← loadU64 ctx CtxInitializeCounter.asker
  requireA ((← loadU64 qc QuestionCounter.f_count) == 0) errAlreadyInitialized
  storeU64 qc QuestionCounter.f_asker (AccountView.keyPtr asker)
  storeU64 qc QuestionCounter.f_count 0
  LeanSVM.log "Initialized Question Counter"

@[noinline] def handleCreateVoterRecord (ctx progId : Ptr) : SolanaM Unit := do
  let vr := ctx + CtxCreateVoterRecord.voter_recordRec
  let qAcc ← loadU64 ctx CtxCreateVoterRecord.question
  let voter ← loadU64 ctx CtxCreateVoterRecord.voter
  if ← keyIsZero (← loadU64 vr VoterRecord.f_voter) then
    storeU64 vr VoterRecord.f_question (AccountView.keyPtr qAcc)
    storeU64 vr VoterRecord.f_voter (AccountView.keyPtr voter)
    logKeyLine 3 (AccountView.keyPtr voter)
  else
    LeanSVM.log "Voter Record already exists"

@[noinline] def handleCommitVote (ctx progId : Ptr) : SolanaM Unit := do
  let q := ctx + CtxCommitVote.questionRec
  let vr := ctx + CtxCommitVote.voter_recordRec
  let qAcc ← loadU64 ctx CtxCommitVote.question
  let voter ← loadU64 ctx CtxCommitVote.voter
  let now ← clockUnixTimestamp
  requireA (sLt now (← loadU64 q Question.f_commit_end_time)) errCommitPhaseEnded
  storeU64 vr VoterRecord.f_commitment (← loadU64 ctx CtxCommitVote.arg_commitment)
  storeU64 vr VoterRecord.f_voter (AccountView.keyPtr voter)
  storeU64 vr VoterRecord.f_question (AccountView.keyPtr qAcc)
  storeU64 vr VoterRecord.f_user_record_join_time (← clockUnixTimestamp)
  storeU64 q Question.f_committed_voters (← addChk (← loadU64 q Question.f_committed_voters) 1)
  storeU64 q Question.f_voter_records_count (← addChk (← loadU64 q Question.f_voter_records_count) 1)
  logKeyLine 4 (AccountView.keyPtr voter)

/-- `hash(format!("{}{}", vote, password)).0 == commitment`. -/
@[noinline] def revealMatches (digit pw pwLen commit : UInt64) : SolanaM Bool := do
  let d ← stackAlloc 8
  storeU8 d 0 digit.toUInt8
  let sl ← stackAlloc 32
  storeU64 sl 0 d
  storeU64 sl 8 1
  storeU64 sl 16 pw
  storeU64 sl 24 pwLen
  let out ← stackAlloc 32
  let _ ← keccak256 sl 2 out
  pubkeyEq out commit

@[noinline] def handleRevealVote (ctx progId : Ptr) : SolanaM Unit := do
  let q := ctx + CtxRevealVote.questionRec
  let vr := ctx + CtxRevealVote.voter_recordRec
  let ur := ctx + CtxRevealVote.user_recordRec
  let pw := ctx + CtxRevealVote.arg_password
  requireA (sLe (← loadU64 ur UserRecord.f_created_at) (← loadU64 vr VoterRecord.f_user_record_join_time))
    errRejoinedAfterCommit
  requireA ((← loadU64 vr VoterRecord.f_revealed) == 0) errAlreadyRevealed
  let now ← clockUnixTimestamp
  requireA (sLt now (← loadU64 q Question.f_reveal_end_time)) errRevealPhaseEnded
  let pwPtr ← loadU64 pw 0
  let pwLen ← loadU64 pw 16
  let commit ← loadU64 vr VoterRecord.f_commitment
  let mut vote : UInt64 := 0
  if ← revealMatches 0x31 pwPtr pwLen commit then
    vote := 1
  else if ← revealMatches 0x32 pwPtr pwLen commit then
    vote := 2
  requireA (vote != 0) errInvalidReveal
  storeU64 vr VoterRecord.f_revealed 1
  storeU64 vr VoterRecord.f_selected_option vote
  let rep ← loadU64 ur UserRecord.f_reputation
  let weight : UInt64 := if rep == 0 then 1 else rep
  storeU64 vr VoterRecord.f_vote_weight weight
  if vote == 1 then
    storeU64 q Question.f_votes_option_1 (← addChk (← loadU64 q Question.f_votes_option_1) weight)
  else
    storeU64 q Question.f_votes_option_2 (← addChk (← loadU64 q Question.f_votes_option_2) weight)
  let revealed ← addChk (← loadU64 ur UserRecord.f_total_revealed_votes) 1
  storeU64 ur UserRecord.f_total_revealed_votes revealed
  let newRep ← calcReputation revealed (← loadU64 ur UserRecord.f_total_correct_votes)
  storeU64 ur UserRecord.f_reputation newRep
  let b ← stackAlloc 96
  let o ← litVoteRevealedSuccessfullyOption b 0
  let o ← fmtU64 b o vote
  logBuf b o
  let o ← litNewReputation b 0
  let o ← fmtU64 b o newRep
  logBuf b o

@[noinline] def handleClaimReward (ctx progId : Ptr) : SolanaM Unit := do
  let vr := ctx + CtxClaimReward.voter_recordRec
  let q := ctx + CtxClaimReward.questionRec
  let ur := ctx + CtxClaimReward.user_recordRec
  let voter ← loadU64 ctx CtxClaimReward.voter
  let vault ← loadU64 ctx CtxClaimReward.vault
  let feeRx ← loadU64 ctx CtxClaimReward.fee_receiver
  requireA ((← loadU64 vr VoterRecord.f_claimed) == 0) errAlreadyClaimed
  requireA (← pubkeyEq (AccountView.keyPtr voter) (← loadU64 vr VoterRecord.f_voter)) errNotEligible
  let v1 ← loadU64 q Question.f_votes_option_1
  let v2 ← loadU64 q Question.f_votes_option_2
  if (← loadU64 q Question.f_winning_option) == 255 then
    let wo : UInt64 := if v1 == v2 then 0 else if v1 > v2 then 1 else 2
    storeU64 q Question.f_winning_option wo
  let w ← loadU64 q Question.f_winning_option
  let isTie := w == 0
  let sel ← loadU64 vr VoterRecord.f_selected_option
  if !isTie then
    requireA (sel == w) errNotEligible
  let minBal ← rentMinBalance (← AccountView.dataLen vault)
  let vaultBal ← AccountView.lamports vault
  if (← loadU64 q Question.f_reward_fee_taken) == 0 then
    let avail := satSub vaultBal minBal
    let fee := (← mulChk avail 2) / 100
    let snapshot := satSub avail fee
    AccountView.setLamports vault (← subChk (← AccountView.lamports vault) fee)
    AccountView.setLamports feeRx (← addChk (← AccountView.lamports feeRx) fee)
    storeU64 q Question.f_original_reward avail
    storeU64 q Question.f_snapshot_reward snapshot
    let tw ← if isTie then addChk v1 v2 else pure (if w == 1 then v1 else v2)
    storeU64 q Question.f_snapshot_total_weight tw
    storeU64 q Question.f_claimed_weight 0
    storeU64 q Question.f_claimed_voters_count 0
    storeU64 q Question.f_claimed_remainder_count 0
    storeU64 q Question.f_total_distributed 0
    storeU64 q Question.f_reward_fee_taken 1
    let b ← stackAlloc 96
    let o ← litRewardSnapshotInitializedTotal b 0
    let o ← fmtU64 b o tw
    logBuf b o
  let voterWeight ← loadU64 vr VoterRecord.f_vote_weight
  let totalSnap ← loadU64 q Question.f_snapshot_reward
  let totalWeight ← loadU64 q Question.f_snapshot_total_weight
  requireA (totalWeight > 0) errNoEligibleVoters
  let claimedW ← loadU64 q Question.f_claimed_weight
  let isLast := (← addChk claimedW voterWeight) == totalWeight
  let baseShare := (← mulChk totalSnap voterWeight) / totalWeight
  let available := satSub vaultBal minBal
  let dist ← loadU64 q Question.f_total_distributed
  let mut share : UInt64 := baseShare
  if isLast then
    share := minU (satSub totalSnap dist) available
  else
    requireA ((← addChk dist share) <= totalSnap) errInsufficientFunds
    share := minU share available
  storeU64 vr VoterRecord.f_claimed 1
  storeU64 q Question.f_total_distributed (← addChk dist share)
  storeU64 q Question.f_claimed_weight (← addChk claimedW voterWeight)
  storeU64 q Question.f_claimed_voters_count (← addChk (← loadU64 q Question.f_claimed_voters_count) 1)
  storeU64 q Question.f_voter_records_closed (← addChk (← loadU64 q Question.f_voter_records_closed) 1)
  AccountView.setLamports vault (← subChk (← AccountView.lamports vault) share)
  AccountView.setLamports voter (← addChk (← AccountView.lamports voter) share)
  -- claim_tx_id: the voter record is closed at exit, its bytes are not observable
  storeU64 ur UserRecord.f_total_earnings
    (← addOr (← loadU64 ur UserRecord.f_total_earnings) share (aerr errOverflow))
  if !isTie && sel == w then
    let correct ← addChk (← loadU64 ur UserRecord.f_total_correct_votes) 1
    storeU64 ur UserRecord.f_total_correct_votes correct
    storeU64 ur UserRecord.f_reputation
      (← calcReputation (← loadU64 ur UserRecord.f_total_revealed_votes) correct)
  let b ← stackAlloc 96
  let o ← litRewardClaimedSuccessfullyEarned b 0
  let o ← fmtU64 b o share
  let o ← litLamports b o
  logBuf b o

@[noinline] def handleDrainUnclaimedReward (ctx progId : Ptr) : SolanaM Unit := do
  let q := ctx + CtxDrainUnclaimedReward.questionRec
  let vault ← loadU64 ctx CtxDrainUnclaimedReward.vault
  let feeRx ← loadU64 ctx CtxDrainUnclaimedReward.fee_receiver
  requireA ((← loadU64 q Question.f_reward_drained) == 0) errAlreadyDrained
  let now ← clockUnixTimestamp
  let canNoCommit := sGe now (← loadU64 q Question.f_commit_end_time) && (← loadU64 q Question.f_committed_voters) == 0
  let noVotes := (← loadU64 q Question.f_votes_option_1) == 0 && (← loadU64 q Question.f_votes_option_2) == 0
  let canNoReveal := sGe now (← loadU64 q Question.f_reveal_end_time) && noVotes
  requireA (canNoCommit || canNoReveal) errCannotDrainReward
  let rent ← rentMinBalance (← AccountView.dataLen vault)
  let bal ← AccountView.lamports vault
  let transferable := satSub bal rent
  requireA (transferable > 0) errInsufficientFunds
  AccountView.setLamports vault (← subChk (← AccountView.lamports vault) transferable)
  AccountView.setLamports feeRx (← addChk (← AccountView.lamports feeRx) transferable)
  storeU64 q Question.f_reward_drained 1
  let b ← stackAlloc 160
  let o ← litUnclaimedRewardOf b 0
  let o ← fmtU64 b o transferable
  let o ← litLamportsSentToFee b o
  let o ← fmtBase58 b o (AccountView.keyPtr feeRx)
  logBuf b o

@[noinline] def handleReclaimCommitOrLoserRent (ctx progId : Ptr) : SolanaM Unit := do
  let vr := ctx + CtxReclaimCommitOrLoserRent.voter_recordRec
  let q := ctx + CtxReclaimCommitOrLoserRent.questionRec
  let voter ← loadU64 ctx CtxReclaimCommitOrLoserRent.voter
  let now ← clockUnixTimestamp
  requireA (sGe now (← loadU64 q Question.f_reveal_end_time)) errRevealPhaseNotOver
  requireA ((← loadU64 vr VoterRecord.f_claimed) == 0) errAlreadyClaimed
  let w ← loadU64 q Question.f_winning_option
  let sel ← loadU64 vr VoterRecord.f_selected_option
  let revealed ← loadU64 vr VoterRecord.f_revealed
  let canReclaim := revealed == 0 || w == 0 || sel != w
  requireA canReclaim errAlreadyEligibleOrWinner
  storeU64 q Question.f_voter_records_closed (← addChk (← loadU64 q Question.f_voter_records_closed) 1)
  logKeyLine 6 (AccountView.keyPtr voter)

end Gen.TruthNet
