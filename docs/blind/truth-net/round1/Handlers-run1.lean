/- Handlers of `truth_network`: the instruction bodies, over the context cells of
   Gen.TruthNet.Types (accounts, decoded records, arguments). -/
import Gen.TruthNet.Types

open LeanSVM
open Sol2Lean

namespace Gen.TruthNet

/-! ### Small helpers -/

/-- `Clock::get()?.unix_timestamp` (i64 bit pattern). -/
@[noinline] def nowTs : SolanaM UInt64 := do
  let c ← stackAlloc 40
  let _ ← getClock c
  loadU64 c 32

/-- Signed `a < b` on i64 bit patterns. -/
@[inline] def sLt (a b : UInt64) : Bool :=
  (a ^^^ 0x8000000000000000) < (b ^^^ 0x8000000000000000)

/-- Signed `a <= b` on i64 bit patterns. -/
@[inline] def sLe (a b : UInt64) : Bool :=
  (a ^^^ 0x8000000000000000) <= (b ^^^ 0x8000000000000000)

/-- `a + b` with Rust's overflow check (panic). -/
@[noinline] def addChk (a b : UInt64) : SolanaM UInt64 := do
  let s := a + b
  if s < a then rustPanic
  return s

/-- `a * b` with Rust's overflow check (panic). -/
@[noinline] def mulChk (a b : UInt64) : SolanaM UInt64 := do
  let p := a * b
  if a != 0 && p / a != b then rustPanic
  return p

/-- `a.saturating_sub(b)`. -/
@[inline] def satSub (a b : UInt64) : UInt64 := if a >= b then a - b else 0

/-- 32 bytes at `p` are all zero (`== Pubkey::default()`). -/
@[noinline] def isZeroKey (p : Ptr) : SolanaM Bool := do
  let a ← loadU64 p 0
  let b ← loadU64 p 8
  let c ← loadU64 p 16
  let d ← loadU64 p 24
  return (a ||| b ||| c ||| d) == 0

/-- `calculate_reputation(revealed, correct)`. -/
@[noinline] def calcRep (revealed correct : UInt64) : SolanaM UInt64 := do
  let s ← addChk revealed correct
  if s <= 1 then return 1
  else if s <= 6 then return s
  else if s <= 9 then return 7
  else if s <= 12 then return 8
  else if s <= 17 then return 9
  else if s <= 25 then return 10
  else if s <= 34 then return 11
  else if s <= 46 then return 12
  else if s <= 62 then return 13
  else if s <= 87 then return 14
  else if s <= 118 then return 15
  else if s <= 163 then return 16
  else if s <= 224 then return 17
  else if s <= 308 then return 18
  else return 19

/-! ### Soft float (binary64, round to nearest, ties to even) -/

/-- Bit length of `v`. -/
def bitLenLoop (v n : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return n
  else
    if v == 0 then return n
    else bitLenLoop (v >>> 1) (n + 1) (fuel - 1)
termination_by fuel.toNat
decreasing_by all_goals exact fuel_dec h

/-- Bits of the double nearest to `(m + s) · 2^(E - 4096)`, `m ≠ 0`, `s ∈ (0,1)` iff
    `sticky` (then `m` must have at least 55 bits). Normal range only. -/
@[noinline] def packF64 (m E : UInt64) (sticky : Bool) : SolanaM UInt64 := do
  let L ← bitLenLoop m 0 65
  if L <= 53 then
    let s := 53 - L
    let mm := m <<< s
    let be := E - s + 1075 - 4096
    return (be <<< 52) ||| (mm &&& 0xFFFFFFFFFFFFF)
  else
    let sh := L - 53
    let kept := m >>> sh
    let rem := m &&& (((1 : UInt64) <<< sh) - 1)
    let half := (1 : UInt64) <<< (sh - 1)
    let up := rem > half || (rem == half && (sticky || (kept &&& 1) == 1))
    let k2 := if up then kept + 1 else kept
    let ovf := k2 == 0x20000000000000
    let k3 := if ovf then k2 >>> 1 else k2
    let be := (if ovf then E + sh + 1 else E + sh) + 1075 - 4096
    return (be <<< 52) ||| (k3 &&& 0xFFFFFFFFFFFFF)

/-- Restoring division: after the loop `out[0] = ⌊r0 · 2^63 / d⌋`, `out[8]` = 2 · remainder. -/
def fdivLoop (r q d : UInt64) (out : Ptr) (fuel : UInt64) : SolanaM Unit := do
  if h : fuel = 0 then
    storeU64 out 0 q
    storeU64 out 8 r
  else
    let bit := r >= d
    let r1 := if bit then r - d else r
    let q1 := (q <<< 1) ||| (if bit then 1 else 0)
    fdivLoop (r1 <<< 1) q1 d out (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- `(a as f64 / b as f64) * 100.0` as bits (`0.0` when `a = 0` or `b = 0`). -/
@[noinline] def percentF64 (a b : UInt64) : SolanaM UInt64 := do
  if a == 0 || b == 0 then return 0
  else
    let fa ← packF64 a 4096 false
    let fb ← packF64 b 4096 false
    let ma := (fa &&& 0xFFFFFFFFFFFFF) ||| 0x10000000000000
    let mb := (fb &&& 0xFFFFFFFFFFFFF) ||| 0x10000000000000
    let ea := (fa >>> 52) &&& 0x7FF
    let eb := (fb >>> 52) &&& 0x7FF
    let out ← stackAlloc 16
    fdivLoop ma 0 mb out 64
    let q ← loadU64 out 0
    let r ← loadU64 out 8
    let fq ← packF64 q (ea - eb - 63 + 4096) (r != 0)
    let mq := (fq &&& 0xFFFFFFFFFFFFF) ||| 0x10000000000000
    let eq := (fq >>> 52) &&& 0x7FF
    packF64 (mq * 100) (eq - 1075 + 4096) false

/-- `{:.0}` of a non-negative double: nearest integer, ties to even. -/
@[noinline] def roundF64 (bits : UInt64) : SolanaM UInt64 := do
  if bits == 0 then return 0
  else
    let m := (bits &&& 0xFFFFFFFFFFFFF) ||| 0x10000000000000
    let ex := (bits >>> 52) &&& 0x7FF
    if ex >= 1075 then return m <<< (ex - 1075)
    else
      let s := 1075 - ex
      if s >= 64 then return 0
      else
        let q := m >>> s
        let r := m &&& (((1 : UInt64) <<< s) - 1)
        let half := (1 : UInt64) <<< (s - 1)
        if r > half || (r == half && (q &&& 1) == 1) then return q + 1 else return q

/-! ### Log literals (written as zero-padded words; later writes overwrite the padding) -/

@[noinline] def litUserJoined (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x696f6a2072657355
  storeU64 p 8 0x000000203a64656e
  return off + 13

@[noinline] def litGoodbye (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x6e6120746c756156
  storeU64 p 8 0x6552726573552064
  storeU64 p 16 0x6f6c632064726f63
  storeU64 p 24 0x6363757320646573
  storeU64 p 32 0x796c6c7566737365
  storeU64 p 40 0x7962646f6f47202e
  storeU64 p 48 0x0000000000202c65
  return off + 51

@[noinline] def litBang (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x0000000000000021
  return off + 1

@[noinline] def litQCreated (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x6e6f697473657551
  storeU64 p 8 0x6465746165724320
  storeU64 p 16 0x000000000000203a
  return off + 18

@[noinline] def litVaultPda (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x445020746c756156
  storeU64 p 8 0x0000000000203a41
  return off + 11

@[noinline] def litExpired (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x2064657269707845
  storeU64 p 8 0x6e6f697473657571
  storeU64 p 16 0x646574656c656420
  storeU64 p 24 0x7220746e6552202e
  storeU64 p 32 0x206465646e756665
  storeU64 p 40 0x0000000000206f74
  return off + 43

@[noinline] def litFin1 (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x4620676e69746f56
  storeU64 p 8 0x64657a696c616e69
  storeU64 p 16 0x206c61746f54202e
  storeU64 p 24 0x00203a7365746f56
  return off + 31

@[noinline] def litFin2 (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x6e6f6974704f202e
  storeU64 p 8 0x00000000203a3120
  return off + 12

@[noinline] def litFin3 (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x202c7365746f7620
  storeU64 p 8 0x32206e6f6974704f
  storeU64 p 16 0x000000000000203a
  return off + 18

@[noinline] def litFin4 (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x202e7365746f7620
  storeU64 p 8 0x20676e696e6e6957
  storeU64 p 16 0x203a6e6f6974704f
  return off + 24

@[noinline] def litFin5 (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x0000206874697720
  return off + 6

@[noinline] def litFin6 (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x007365746f762025
  return off + 7

@[noinline] def litVrCreated (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x6552207265746f56
  storeU64 p 8 0x6572432064726f63
  storeU64 p 16 0x0000203a64657461
  return off + 22

@[noinline] def litCommitted (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x6d6f632065746f56
  storeU64 p 8 0x622064657474696d
  storeU64 p 16 0x0000000000002079
  return off + 18

@[noinline] def litRevealed (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x7665522065746f56
  storeU64 p 8 0x75532064656c6165
  storeU64 p 16 0x6c75667373656363
  storeU64 p 24 0x6974704f2021796c
  storeU64 p 32 0x0000000000206e6f
  return off + 35

@[noinline] def litNewRep (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x757065722077654e
  storeU64 p 8 0x203a6e6f69746174
  return off + 16

@[noinline] def litSnap (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x7320647261776552
  storeU64 p 8 0x20746f687370616e
  storeU64 p 16 0x696c616974696e69
  storeU64 p 24 0x746f54202e64657a
  storeU64 p 32 0x6867696577206c61
  storeU64 p 40 0x0000000000203a74
  return off + 43

@[noinline] def litClaimed (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x6320647261776552
  storeU64 p 8 0x732064656d69616c
  storeU64 p 16 0x7566737365636375
  storeU64 p 24 0x7261452021796c6c
  storeU64 p 32 0x000000203a64656e
  return off + 37

@[noinline] def litLamports (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x74726f706d616c20
  storeU64 p 8 0x0000000000000073
  return off + 9

@[noinline] def litDrain1 (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x656d69616c636e55
  storeU64 p 8 0x6472617765722064
  storeU64 p 16 0x0000000020666f20
  return off + 20

@[noinline] def litDrain2 (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x74726f706d616c20
  storeU64 p 8 0x7420746e65732073
  storeU64 p 16 0x657220656566206f
  storeU64 p 24 0x203a726576696563
  return off + 32

@[noinline] def litVoter (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x0000207265746f56
  return off + 6

@[noinline] def litReclaim (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x6d69616c63657220
  storeU64 p 8 0x746e657220676e69
  storeU64 p 16 0x206f742065756420
  storeU64 p 24 0x6c61657665726e75
  storeU64 p 32 0x6e6920726f206465
  storeU64 p 40 0x2074636572726f63
  storeU64 p 48 0x0000002e65746f76
  return off + 53

/-! ### Handlers -/

@[noinline] def handleJoinNetwork (ctx progId : Ptr) : SolanaM Unit := do
  let ur := ctx + CtxJoinNetwork.user_recordRec
  let user ← loadU64 ctx CtxJoinNetwork.user
  let vault ← loadU64 ctx CtxJoinNetwork.vault
  let sys ← loadU64 ctx CtxJoinNetwork.system_program
  requireA (← isZeroKey (← loadU64 ur UserRecord.f_user)) errAlreadyJoined
  sysTransfer sys user vault 500000000 0 0
  storeU64 ur UserRecord.f_user (AccountView.keyPtr user)
  storeU64 ur UserRecord.f_reputation 0
  storeU64 ur UserRecord.f_total_earnings 0
  storeU64 ur UserRecord.f_total_revealed_votes 0
  storeU64 ur UserRecord.f_total_correct_votes 0
  storeU64 ur UserRecord.f_created_at (← nowTs)
  let buf ← stackAlloc 320
  let o ← litUserJoined buf 0
  let o ← fmtBase58 buf o (AccountView.keyPtr user)
  logBuf buf o

@[noinline] def handleLeaveNetwork (ctx progId : Ptr) : SolanaM Unit := do
  let user ← loadU64 ctx CtxLeaveNetwork.user
  let buf ← stackAlloc 320
  let o ← litGoodbye buf 0
  let o ← fmtBase58 buf o (AccountView.keyPtr user)
  let o ← litBang buf o
  logBuf buf o

@[noinline] def handleCreateQuestion (ctx progId : Ptr) : SolanaM Unit := do
  let counter := ctx + CtxCreateQuestion.question_counterRec
  let q := ctx + CtxCreateQuestion.questionRec
  let qAcc ← loadU64 ctx CtxCreateQuestion.question
  let vault ← loadU64 ctx CtxCreateQuestion.vault
  let asker ← loadU64 ctx CtxCreateQuestion.asker
  let sys ← loadU64 ctx CtxCreateQuestion.system_program
  let textPtr ← loadU64 ctx CtxCreateQuestion.arg_question_text
  let textCnt ← loadU64 ctx (CtxCreateQuestion.arg_question_text + 8)
  let textLen ← loadU64 ctx (CtxCreateQuestion.arg_question_text + 16)
  let reward ← loadU64 ctx CtxCreateQuestion.arg_reward
  let commitEnd ← loadU64 ctx CtxCreateQuestion.arg_commit_end_time
  let revealEnd ← loadU64 ctx CtxCreateQuestion.arg_reveal_end_time
  requireA (textLen >= 10) errQuestionTooShort
  requireA (textLen <= 150) errQuestionTooLong
  requireA (sLt (← nowTs) commitEnd) errVotingEnded
  requireA (sLt commitEnd revealEnd) errInvalidTimeframe
  requireA (reward >= 50000000) errRewardTooSmall
  sysTransfer sys asker vault reward 0 0
  let count ← loadU64 counter QuestionCounter.f_count
  storeU64 q Question.f_id count
  storeU64 q Question.f_asker (AccountView.keyPtr asker)
  storeU64 q Question.f_question_text textPtr
  storeU64 q (Question.f_question_text + 8) textCnt
  storeU64 q (Question.f_question_text + 16) textLen
  storeU64 heapUser 0 0x0000000065757254      -- "True"
  storeU64 heapUser 8 0x00000065736c6146      -- "False"
  storeU64 q Question.f_option_1 heapUser
  storeU64 q (Question.f_option_1 + 8) 4
  storeU64 q (Question.f_option_1 + 16) 4
  storeU64 q Question.f_option_2 (heapUser + 8)
  storeU64 q (Question.f_option_2 + 8) 5
  storeU64 q (Question.f_option_2 + 16) 5
  storeU64 q Question.f_commit_end_time commitEnd
  storeU64 q Question.f_reveal_end_time revealEnd
  storeU64 q Question.f_rent_expiration (← nowTs)
  storeU64 q Question.f_votes_option_1 0
  storeU64 q Question.f_votes_option_2 0
  storeU64 q Question.f_finalized 0
  storeU64 q Question.f_committed_voters 0
  storeU64 q Question.f_question_key (AccountView.keyPtr qAcc)
  storeU64 q Question.f_winning_option 255
  storeU64 q Question.f_vault_address (AccountView.keyPtr vault)
  storeU64 q Question.f_claimed_weight 0
  storeU64 q Question.f_reward_drained 0
  storeU64 q Question.f_bump (← loadU64 ctx CtxCreateQuestion.bump_question)
  storeU64 counter QuestionCounter.f_count (← addChk count 1)
  let buf ← stackAlloc 320
  let o ← litQCreated buf 0
  let o ← fmtU64 buf o count
  logBuf buf o
  let o ← litVaultPda buf 0
  let o ← fmtBase58 buf o (AccountView.keyPtr vault)
  logBuf buf o

@[noinline] def handleDeleteExpiredQuestion (ctx progId : Ptr) : SolanaM Unit := do
  let q := ctx + CtxDeleteExpiredQuestion.questionRec
  let vault ← loadU64 ctx CtxDeleteExpiredQuestion.vault
  let asker ← loadU64 ctx CtxDeleteExpiredQuestion.asker
  let minBal ← rentMinBalance (← AccountView.dataLen vault)
  let bal ← AccountView.lamports vault
  let now ← nowTs
  requireA (sLe (← loadU64 q Question.f_rent_expiration) now) errRentNotExpired
  let committed ← loadU64 q Question.f_committed_voters
  let commitEnd ← loadU64 q Question.f_commit_end_time
  let revealEnd ← loadU64 q Question.f_reveal_end_time
  let v1 ← loadU64 q Question.f_votes_option_1
  let v2 ← loadU64 q Question.f_votes_option_2
  let td ← loadU64 q Question.f_total_distributed
  let sr ← loadU64 q Question.f_snapshot_reward
  let vClosed ← loadU64 q Question.f_voter_records_closed
  let vCount ← loadU64 q Question.f_voter_records_count
  let noOne := committed == 0 && sLe commitEnd now
  let revealOver := sLe revealEnd now
  let noVotes := v1 == 0 && v2 == 0
  let allClaimed := td >= sr
  let allRent := vClosed == vCount
  requireA (noOne || (revealOver && noVotes) || (revealOver && allClaimed && allRent))
    errCannotDeleteQuestion
  requireA (bal <= minBal) errRemainingRewardExists
  let buf ← stackAlloc 320
  let o ← litExpired buf 0
  let o ← fmtBase58 buf o (AccountView.keyPtr asker)
  logBuf buf o

@[noinline] def handleFinalizeVoting (ctx progId : Ptr) : SolanaM Unit := do
  let q := ctx + CtxFinalizeVoting.questionRec
  requireA ((← loadU64 q Question.f_id) == (← loadU64 ctx CtxFinalizeVoting.arg_question_id))
    errQuestionIdMismatch
  requireA (sLe (← loadU64 q Question.f_reveal_end_time) (← nowTs)) errVotingStillActive
  requireA ((← loadU64 q Question.f_finalized) == 0) errAlreadyFinalized
  let v1 ← loadU64 q Question.f_votes_option_1
  let v2 ← loadU64 q Question.f_votes_option_2
  let total ← addChk v1 v2
  let win1 := v1 >= v2
  let winVotes := if win1 then v1 else v2
  let winOpt : UInt64 := if win1 then 1 else 2
  let pct ← percentF64 winVotes total
  storeU64 q Question.f_eligible_voters winVotes
  storeU64 q Question.f_winning_option winOpt
  storeU64 q Question.f_winning_percent pct
  storeU64 q Question.f_finalized 1
  let rounded ← roundF64 pct
  let buf ← stackAlloc 320
  let o ← litFin1 buf 0
  let o ← fmtU64 buf o total
  let o ← litFin2 buf o
  let o ← fmtU64 buf o v1
  let o ← litFin3 buf o
  let o ← fmtU64 buf o v2
  let o ← litFin4 buf o
  let o ← fmtU64 buf o winOpt
  let o ← litFin5 buf o
  let o ← fmtU64 buf o rounded
  let o ← litFin6 buf o
  logBuf buf o

@[noinline] def handleInitializeCounter (ctx progId : Ptr) : SolanaM Unit := do
  let c := ctx + CtxInitializeCounter.question_counterRec
  let asker ← loadU64 ctx CtxInitializeCounter.asker
  requireA ((← loadU64 c QuestionCounter.f_count) == 0) errAlreadyInitialized
  storeU64 c QuestionCounter.f_asker (AccountView.keyPtr asker)
  storeU64 c QuestionCounter.f_count 0
  LeanSVM.log "Initialized Question Counter"

@[noinline] def handleCreateVoterRecord (ctx progId : Ptr) : SolanaM Unit := do
  let vr := ctx + CtxCreateVoterRecord.voter_recordRec
  let qAcc ← loadU64 ctx CtxCreateVoterRecord.question
  let voter ← loadU64 ctx CtxCreateVoterRecord.voter
  if ← isZeroKey (← loadU64 vr VoterRecord.f_voter) then
    storeU64 vr VoterRecord.f_question (AccountView.keyPtr qAcc)
    storeU64 vr VoterRecord.f_voter (AccountView.keyPtr voter)
    let buf ← stackAlloc 320
    let o ← litVrCreated buf 0
    let o ← fmtBase58 buf o (AccountView.keyPtr voter)
    logBuf buf o
  else
    LeanSVM.log "Voter Record already exists"

@[noinline] def handleCommitVote (ctx progId : Ptr) : SolanaM Unit := do
  let q := ctx + CtxCommitVote.questionRec
  let vr := ctx + CtxCommitVote.voter_recordRec
  let qAcc ← loadU64 ctx CtxCommitVote.question
  let voter ← loadU64 ctx CtxCommitVote.voter
  requireA (sLt (← nowTs) (← loadU64 q Question.f_commit_end_time)) errCommitPhaseEnded
  storeU64 vr VoterRecord.f_commitment (← loadU64 ctx CtxCommitVote.arg_commitment)
  storeU64 vr VoterRecord.f_voter (AccountView.keyPtr voter)
  storeU64 vr VoterRecord.f_question (AccountView.keyPtr qAcc)
  storeU64 vr VoterRecord.f_user_record_join_time (← nowTs)
  storeU64 q Question.f_committed_voters (← addChk (← loadU64 q Question.f_committed_voters) 1)
  storeU64 q Question.f_voter_records_count (← addChk (← loadU64 q Question.f_voter_records_count) 1)
  let buf ← stackAlloc 320
  let o ← litCommitted buf 0
  let o ← fmtBase58 buf o (AccountView.keyPtr voter)
  logBuf buf o

/-- The option `v ∈ {1, 2}` with `keccak(format!("{}{}", v, password)) == commitment`, or 0. -/
@[noinline] def findVote (pw pwLen commit : UInt64) : SolanaM UInt64 := do
  let buf := heapUser
  let out ← stackAlloc 32
  storeU8 buf 0 0x31
  if pwLen > 0 then memcpy (buf + 1) pw pwLen
  keccakHash buf (pwLen + 1) out
  if ← pubkeyEq out commit then return 1
  storeU8 buf 0 0x32
  keccakHash buf (pwLen + 1) out
  if ← pubkeyEq out commit then return 2
  return 0

@[noinline] def handleRevealVote (ctx progId : Ptr) : SolanaM Unit := do
  let q := ctx + CtxRevealVote.questionRec
  let vr := ctx + CtxRevealVote.voter_recordRec
  let ur := ctx + CtxRevealVote.user_recordRec
  requireA (sLe (← loadU64 ur UserRecord.f_created_at) (← loadU64 vr VoterRecord.f_user_record_join_time))
    errRejoinedAfterCommit
  requireA ((← loadU64 vr VoterRecord.f_revealed) == 0) errAlreadyRevealed
  requireA (sLt (← nowTs) (← loadU64 q Question.f_reveal_end_time)) errRevealPhaseEnded
  let pw ← loadU64 ctx CtxRevealVote.arg_password
  let pwLen ← loadU64 ctx (CtxRevealVote.arg_password + 16)
  let vote ← findVote pw pwLen (← loadU64 vr VoterRecord.f_commitment)
  requireA (vote != 0) errInvalidReveal
  storeU64 vr VoterRecord.f_revealed 1
  storeU64 vr VoterRecord.f_selected_option vote
  let rep ← loadU64 ur UserRecord.f_reputation
  let w := if rep == 0 then 1 else rep
  storeU64 vr VoterRecord.f_vote_weight w
  if vote == 1 then
    storeU64 q Question.f_votes_option_1 (← addChk (← loadU64 q Question.f_votes_option_1) w)
  else
    storeU64 q Question.f_votes_option_2 (← addChk (← loadU64 q Question.f_votes_option_2) w)
  let revealed ← addChk (← loadU64 ur UserRecord.f_total_revealed_votes) 1
  storeU64 ur UserRecord.f_total_revealed_votes revealed
  let newRep ← calcRep revealed (← loadU64 ur UserRecord.f_total_correct_votes)
  storeU64 ur UserRecord.f_reputation newRep
  let buf ← stackAlloc 320
  let o ← litRevealed buf 0
  let o ← fmtU64 buf o vote
  logBuf buf o
  let o ← litNewRep buf 0
  let o ← fmtU64 buf o newRep
  logBuf buf o

/-- The reward snapshot of `claim_reward` (first claim): fee to the fee receiver. -/
@[noinline] def claimSnapshot (q vault feeR bal minBal win : UInt64) : SolanaM Unit := do
  let avail := satSub bal minBal
  let fee := (← mulChk avail 2) / 100
  let snap := satSub avail fee
  let vl ← AccountView.lamports vault
  if vl < fee then rustPanic
  AccountView.setLamports vault (vl - fee)
  let fl ← AccountView.lamports feeR
  AccountView.setLamports feeR (← addChk fl fee)
  storeU64 q Question.f_original_reward avail
  storeU64 q Question.f_snapshot_reward snap
  let v1 ← loadU64 q Question.f_votes_option_1
  let v2 ← loadU64 q Question.f_votes_option_2
  if win == 0 then
    storeU64 q Question.f_snapshot_total_weight (← addChk v1 v2)
  else
    storeU64 q Question.f_snapshot_total_weight (if win == 1 then v1 else v2)
  storeU64 q Question.f_claimed_weight 0
  storeU64 q Question.f_claimed_voters_count 0
  storeU64 q Question.f_claimed_remainder_count 0
  storeU64 q Question.f_total_distributed 0
  storeU64 q Question.f_reward_fee_taken 1
  let buf ← stackAlloc 320
  let o ← litSnap buf 0
  let o ← fmtU64 buf o (← loadU64 q Question.f_snapshot_total_weight)
  logBuf buf o

/-- The voter's share in `claim_reward`. -/
@[noinline] def claimShare (isLast : Bool) (base snap td avail : UInt64) : SolanaM UInt64 := do
  if isLast then
    let rem := satSub snap td
    return (if rem < avail then rem else avail)
  else
    let s ← addChk td base
    requireA (s <= snap) errInsufficientFunds
    return (if base < avail then base else avail)

@[noinline] def handleClaimReward (ctx progId : Ptr) : SolanaM Unit := do
  let voter ← loadU64 ctx CtxClaimReward.voter
  let vault ← loadU64 ctx CtxClaimReward.vault
  let feeR ← loadU64 ctx CtxClaimReward.fee_receiver
  let vr := ctx + CtxClaimReward.voter_recordRec
  let q := ctx + CtxClaimReward.questionRec
  let ur := ctx + CtxClaimReward.user_recordRec
  requireA ((← loadU64 vr VoterRecord.f_claimed) == 0) errAlreadyClaimed
  requireA (← pubkeyEq (AccountView.keyPtr voter) (← loadU64 vr VoterRecord.f_voter)) errNotEligible
  if (← loadU64 q Question.f_winning_option) == 255 then
    let v1 ← loadU64 q Question.f_votes_option_1
    let v2 ← loadU64 q Question.f_votes_option_2
    storeU64 q Question.f_winning_option (if v1 == v2 then 0 else if v1 > v2 then 1 else 2)
  let win ← loadU64 q Question.f_winning_option
  let isTie := win == 0
  let sel ← loadU64 vr VoterRecord.f_selected_option
  if !isTie then
    requireA (sel == win) errNotEligible
  let minBal ← rentMinBalance (← AccountView.dataLen vault)
  let bal ← AccountView.lamports vault
  if (← loadU64 q Question.f_reward_fee_taken) == 0 then
    claimSnapshot q vault feeR bal minBal win
  let w ← loadU64 vr VoterRecord.f_vote_weight
  let snap ← loadU64 q Question.f_snapshot_reward
  let tw ← loadU64 q Question.f_snapshot_total_weight
  requireA (tw > 0) errNoEligibleVoters
  let cw ← loadU64 q Question.f_claimed_weight
  let isLast := (← addChk cw w) == tw
  let base := (← mulChk snap w) / tw
  let avail := satSub bal minBal
  let td ← loadU64 q Question.f_total_distributed
  let share ← claimShare isLast base snap td avail
  storeU64 vr VoterRecord.f_claimed 1
  storeU64 q Question.f_total_distributed (← addChk td share)
  storeU64 q Question.f_claimed_weight (← addChk cw w)
  storeU64 q Question.f_claimed_voters_count (← addChk (← loadU64 q Question.f_claimed_voters_count) 1)
  storeU64 q Question.f_voter_records_closed (← addChk (← loadU64 q Question.f_voter_records_closed) 1)
  let vl ← AccountView.lamports vault
  if vl < share then rustPanic
  AccountView.setLamports vault (vl - share)
  let vo ← AccountView.lamports voter
  AccountView.setLamports voter (← addChk vo share)
  -- `claim_tx_id` is written into the voter record, which `close = voter` discards at exit.
  let te ← loadU64 ur UserRecord.f_total_earnings
  let te2 := te + share
  requireA (te2 >= te) errOverflow
  storeU64 ur UserRecord.f_total_earnings te2
  if !isTie && sel == win then
    let c ← addChk (← loadU64 ur UserRecord.f_total_correct_votes) 1
    storeU64 ur UserRecord.f_total_correct_votes c
    storeU64 ur UserRecord.f_reputation (← calcRep (← loadU64 ur UserRecord.f_total_revealed_votes) c)
  let buf ← stackAlloc 320
  let o ← litClaimed buf 0
  let o ← fmtU64 buf o share
  let o ← litLamports buf o
  logBuf buf o

@[noinline] def handleDrainUnclaimedReward (ctx progId : Ptr) : SolanaM Unit := do
  let q := ctx + CtxDrainUnclaimedReward.questionRec
  let vault ← loadU64 ctx CtxDrainUnclaimedReward.vault
  let feeR ← loadU64 ctx CtxDrainUnclaimedReward.fee_receiver
  requireA ((← loadU64 q Question.f_reward_drained) == 0) errAlreadyDrained
  let now ← nowTs
  let committed ← loadU64 q Question.f_committed_voters
  let commitEnd ← loadU64 q Question.f_commit_end_time
  let revealEnd ← loadU64 q Question.f_reveal_end_time
  let v1 ← loadU64 q Question.f_votes_option_1
  let v2 ← loadU64 q Question.f_votes_option_2
  let noCommit := sLe commitEnd now && committed == 0
  let noVotes := v1 == 0 && v2 == 0
  let noReveal := sLe revealEnd now && noVotes
  requireA (noCommit || noReveal) errCannotDrainReward
  let rent ← rentMinBalance (← AccountView.dataLen vault)
  let bal ← AccountView.lamports vault
  let tr := satSub bal rent
  requireA (tr > 0) errInsufficientFunds
  let vl ← AccountView.lamports vault
  if vl < tr then rustPanic
  AccountView.setLamports vault (vl - tr)
  let fl ← AccountView.lamports feeR
  AccountView.setLamports feeR (← addChk fl tr)
  storeU64 q Question.f_reward_drained 1
  let buf ← stackAlloc 320
  let o ← litDrain1 buf 0
  let o ← fmtU64 buf o tr
  let o ← litDrain2 buf o
  let o ← fmtBase58 buf o (AccountView.keyPtr feeR)
  logBuf buf o

@[noinline] def handleReclaimCommitOrLoserRent (ctx progId : Ptr) : SolanaM Unit := do
  let q := ctx + CtxReclaimCommitOrLoserRent.questionRec
  let vr := ctx + CtxReclaimCommitOrLoserRent.voter_recordRec
  let voter ← loadU64 ctx CtxReclaimCommitOrLoserRent.voter
  let now ← nowTs
  requireA (sLe (← loadU64 q Question.f_reveal_end_time) now) errRevealPhaseNotOver
  requireA ((← loadU64 vr VoterRecord.f_claimed) == 0) errAlreadyClaimed
  let win ← loadU64 q Question.f_winning_option
  let sel ← loadU64 vr VoterRecord.f_selected_option
  let revealed ← loadU64 vr VoterRecord.f_revealed
  requireA (revealed == 0 || win == 0 || sel != win) errAlreadyEligibleOrWinner
  storeU64 q Question.f_voter_records_closed (← addChk (← loadU64 q Question.f_voter_records_closed) 1)
  let buf ← stackAlloc 320
  let o ← litVoter buf 0
  let o ← fmtBase58 buf o (AccountView.keyPtr voter)
  let o ← litReclaim buf o
  logBuf buf o

end Gen.TruthNet
