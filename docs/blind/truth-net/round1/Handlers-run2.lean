/- Handlers of `truth_network`: the instruction bodies, over the context cells of
   Gen.TruthNet.Types (accounts, decoded records, arguments). Template generated once. -/
import Gen.TruthNet.Types

open LeanSVM
open Sol2Lean

namespace Gen.TruthNet

/-! ### Small helpers -/

/-- `i64` `a < b` on two's-complement bit patterns. -/
@[inline] def slt (a b : UInt64) : Bool := (a + 0x8000000000000000) < (b + 0x8000000000000000)
/-- `i64` `a <= b`. -/
@[inline] def sle (a b : UInt64) : Bool := (a + 0x8000000000000000) <= (b + 0x8000000000000000)

@[inline] def satSub (a b : UInt64) : UInt64 := if a > b then a - b else 0
@[inline] def minU (a b : UInt64) : UInt64 := if a < b then a else b

/-- `Clock::get()?.unix_timestamp` (bit pattern of the `i64`). -/
@[noinline] def nowTs (dummy : UInt64) : SolanaM UInt64 := do
  let b ← stackAlloc 48
  let rc ← getClock (b + dummy)
  SolanaM.require (rc == 0) rc
  loadU64 b 32

/-- `x + y` with Rust's overflow check (panic). -/
@[noinline] def addChk (x y : UInt64) : SolanaM UInt64 := do
  let s := x + y
  if s < x then rustPanic
  return s

/-- `calculate_reputation(revealed, correct)`. -/
@[noinline] def calcRep (revealed correct : UInt64) : SolanaM UInt64 := do
  let s ← addChk revealed correct
  return (if s <= 1 then 1 else if s <= 6 then s else if s <= 9 then 7 else if s <= 12 then 8
    else if s <= 17 then 9 else if s <= 25 then 10 else if s <= 34 then 11 else if s <= 46 then 12
    else if s <= 62 then 13 else if s <= 87 then 14 else if s <= 118 then 15 else if s <= 163 then 16
    else if s <= 224 then 17 else if s <= 308 then 18 else 19)

/-! ### Soft-float (IEEE 754 binary64, round to nearest, ties to even) for `finalize_voting` -/

abbrev mask52 : UInt64 := 0xFFFFFFFFFFFFF
abbrev hidden52 : UInt64 := 0x10000000000000

/-- Index of the highest set bit of `v` (`v ≥ 1`). -/
def hiBit (v acc : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return acc
  else if v <= 1 then return acc
  else hiBit (v >>> 1) (acc + 1) (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- Round `x` (whose top bit is `52 + s`, `s ≥ 1`) to 53 bits, ties to even (`sticky ≠ 0`: nonzero
    bits below `x`), and pack with biased exponent `e`. -/
@[noinline] def roundPack (x s e sticky : UInt64) : SolanaM UInt64 := do
  let m := x >>> s
  let low := x &&& ((1 <<< s) - 1)
  let half : UInt64 := 1 <<< (s - 1)
  let up := low > half || (low == half && (sticky != 0 || (m &&& 1) == 1))
  let m2 := if up then m + 1 else m
  if m2 == 0x20000000000000 then
    return (e + 1) <<< 52
  else
    return (e <<< 52) ||| (m2 &&& mask52)

/-- `v as f64`. -/
@[noinline] def u64ToF64 (v : UInt64) : SolanaM UInt64 := do
  if v == 0 then return 0
  let h ← hiBit v 0 64
  if h <= 52 then
    return ((1023 + h) <<< 52) ||| ((v <<< (52 - h)) &&& mask52)
  else
    roundPack v (h - 52) (1023 + h) 0

/-- Restoring division of mantissas: after `n` steps from `(r, 0)`, `out[0] = ⌊r·2^(n-1) / mb⌋`
    and `out[8]` is nonzero iff the division is inexact. -/
def divBits (r q mb out : UInt64) (fuel : UInt64) : SolanaM Unit := do
  if h : fuel = 0 then
    storeU64 out 0 q
    storeU64 out 8 r
  else
    if r >= mb then
      divBits ((r - mb) <<< 1) ((q <<< 1) ||| 1) mb out (fuel - 1)
    else
      divBits (r <<< 1) (q <<< 1) mb out (fuel - 1)
termination_by fuel.toNat
decreasing_by all_goals exact fuel_dec h

/-- `a / b` for positive normal `a`, `b` (or `a = 0`). -/
@[noinline] def f64Div (a b : UInt64) : SolanaM UInt64 := do
  if a == 0 then return 0
  let ma := (a &&& mask52) ||| hidden52
  let mb := (b &&& mask52) ||| hidden52
  let ea := a >>> 52
  let eb := b >>> 52
  let out ← stackAlloc 16
  divBits ma 0 mb out 62
  let q ← loadU64 out 0
  let r ← loadU64 out 8
  if q >= 0x2000000000000000 then
    roundPack q 9 (ea + 1023 - eb) (if r != 0 then 1 else 0)
  else
    roundPack q 8 (ea + 1022 - eb) (if r != 0 then 1 else 0)

/-- `a * 100.0` for positive normal `a` (or `a = 0`). -/
@[noinline] def f64Mul100 (a : UInt64) : SolanaM UInt64 := do
  if a == 0 then return 0
  let ma := (a &&& mask52) ||| hidden52
  let ea := a >>> 52
  let p := ma * 100
  let h ← hiBit p 0 64
  roundPack p (h - 52) (ea + (h - 52)) 0

/-- `(v as f64 / t as f64) * 100.0`, `tf = t as f64`. -/
@[noinline] def pctOf (v tf : UInt64) : SolanaM UInt64 := do
  let vf ← u64ToF64 v
  let d ← f64Div vf tf
  f64Mul100 d

/-- The integer `format!("{:.0}", x)` prints for `0 ≤ x < 2^52` (ties to even). -/
@[noinline] def roundHalfEven (a : UInt64) : SolanaM UInt64 := do
  if a == 0 then return 0
  let ma := (a &&& mask52) ||| hidden52
  let ea := a >>> 52
  if ea >= 1075 then return ma <<< (ea - 1075)
  let k := 1075 - ea
  if k > 53 then return 0
  let ip := ma >>> k
  let frac := ma &&& ((1 <<< k) - 1)
  let half : UInt64 := 1 <<< (k - 1)
  if frac > half || (frac == half && (ip &&& 1) == 1) then
    return ip + 1
  else
    return ip

/-! ### Log literals (generated) -/

/-- `"User joined: "` at `buf + off`; returns the new offset. -/
@[noinline] def litUserJoined (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x696f6a2072657355
  storeU8 p 8 0x6e
  storeU8 p 9 0x65
  storeU8 p 10 0x64
  storeU8 p 11 0x3a
  storeU8 p 12 0x20
  return off + 13

/-- `"Vault and UserRecord closed successfully. Goodbye, "` at `buf + off`; returns the new offset. -/
@[noinline] def litGoodbye (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x6e6120746c756156
  storeU64 p 8 0x6552726573552064
  storeU64 p 16 0x6f6c632064726f63
  storeU64 p 24 0x6363757320646573
  storeU64 p 32 0x796c6c7566737365
  storeU64 p 40 0x7962646f6f47202e
  storeU8 p 48 0x65
  storeU8 p 49 0x2c
  storeU8 p 50 0x20
  return off + 51

/-- `"!"` at `buf + off`; returns the new offset. -/
@[noinline] def litBang (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU8 p 0 0x21
  return off + 1

/-- `"Question Created: "` at `buf + off`; returns the new offset. -/
@[noinline] def litQCreated (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x6e6f697473657551
  storeU64 p 8 0x6465746165724320
  storeU8 p 16 0x3a
  storeU8 p 17 0x20
  return off + 18

/-- `"Vault PDA: "` at `buf + off`; returns the new offset. -/
@[noinline] def litVaultPda (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x445020746c756156
  storeU8 p 8 0x41
  storeU8 p 9 0x3a
  storeU8 p 10 0x20
  return off + 11

/-- `"Expired question deleted. Rent refunded to "` at `buf + off`; returns the new offset. -/
@[noinline] def litDeleted (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x2064657269707845
  storeU64 p 8 0x6e6f697473657571
  storeU64 p 16 0x646574656c656420
  storeU64 p 24 0x7220746e6552202e
  storeU64 p 32 0x206465646e756665
  storeU8 p 40 0x74
  storeU8 p 41 0x6f
  storeU8 p 42 0x20
  return off + 43

/-- `"Voting Finalized. Total Votes: "` at `buf + off`; returns the new offset. -/
@[noinline] def litFin1 (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x4620676e69746f56
  storeU64 p 8 0x64657a696c616e69
  storeU64 p 16 0x206c61746f54202e
  storeU8 p 24 0x56
  storeU8 p 25 0x6f
  storeU8 p 26 0x74
  storeU8 p 27 0x65
  storeU8 p 28 0x73
  storeU8 p 29 0x3a
  storeU8 p 30 0x20
  return off + 31

/-- `". Option 1: "` at `buf + off`; returns the new offset. -/
@[noinline] def litFin2 (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x6e6f6974704f202e
  storeU8 p 8 0x20
  storeU8 p 9 0x31
  storeU8 p 10 0x3a
  storeU8 p 11 0x20
  return off + 12

/-- `" votes, Option 2: "` at `buf + off`; returns the new offset. -/
@[noinline] def litFin3 (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x202c7365746f7620
  storeU64 p 8 0x32206e6f6974704f
  storeU8 p 16 0x3a
  storeU8 p 17 0x20
  return off + 18

/-- `" votes. Winning Option: "` at `buf + off`; returns the new offset. -/
@[noinline] def litFin4 (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x202e7365746f7620
  storeU64 p 8 0x20676e696e6e6957
  storeU64 p 16 0x203a6e6f6974704f
  return off + 24

/-- `" with "` at `buf + off`; returns the new offset. -/
@[noinline] def litFin5 (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU8 p 0 0x20
  storeU8 p 1 0x77
  storeU8 p 2 0x69
  storeU8 p 3 0x74
  storeU8 p 4 0x68
  storeU8 p 5 0x20
  return off + 6

/-- `"% votes"` at `buf + off`; returns the new offset. -/
@[noinline] def litFin6 (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU8 p 0 0x25
  storeU8 p 1 0x20
  storeU8 p 2 0x76
  storeU8 p 3 0x6f
  storeU8 p 4 0x74
  storeU8 p 5 0x65
  storeU8 p 6 0x73
  return off + 7

/-- `"Voter Record Created: "` at `buf + off`; returns the new offset. -/
@[noinline] def litVrCreated (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x6552207265746f56
  storeU64 p 8 0x6572432064726f63
  storeU8 p 16 0x61
  storeU8 p 17 0x74
  storeU8 p 18 0x65
  storeU8 p 19 0x64
  storeU8 p 20 0x3a
  storeU8 p 21 0x20
  return off + 22

/-- `"Vote committed by "` at `buf + off`; returns the new offset. -/
@[noinline] def litCommitted (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x6d6f632065746f56
  storeU64 p 8 0x622064657474696d
  storeU8 p 16 0x79
  storeU8 p 17 0x20
  return off + 18

/-- `"Vote Revealed Successfully! Option "` at `buf + off`; returns the new offset. -/
@[noinline] def litRevealed (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x7665522065746f56
  storeU64 p 8 0x75532064656c6165
  storeU64 p 16 0x6c75667373656363
  storeU64 p 24 0x6974704f2021796c
  storeU8 p 32 0x6f
  storeU8 p 33 0x6e
  storeU8 p 34 0x20
  return off + 35

/-- `"New reputation: "` at `buf + off`; returns the new offset. -/
@[noinline] def litNewRep (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x757065722077654e
  storeU64 p 8 0x203a6e6f69746174
  return off + 16

/-- `"Reward snapshot initialized. Total weight: "` at `buf + off`; returns the new offset. -/
@[noinline] def litSnapshot (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x7320647261776552
  storeU64 p 8 0x20746f687370616e
  storeU64 p 16 0x696c616974696e69
  storeU64 p 24 0x746f54202e64657a
  storeU64 p 32 0x6867696577206c61
  storeU8 p 40 0x74
  storeU8 p 41 0x3a
  storeU8 p 42 0x20
  return off + 43

/-- `"Reward claimed successfully! Earned: "` at `buf + off`; returns the new offset. -/
@[noinline] def litClaimed (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x6320647261776552
  storeU64 p 8 0x732064656d69616c
  storeU64 p 16 0x7566737365636375
  storeU64 p 24 0x7261452021796c6c
  storeU8 p 32 0x6e
  storeU8 p 33 0x65
  storeU8 p 34 0x64
  storeU8 p 35 0x3a
  storeU8 p 36 0x20
  return off + 37

/-- `" lamports"` at `buf + off`; returns the new offset. -/
@[noinline] def litLamports (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x74726f706d616c20
  storeU8 p 8 0x73
  return off + 9

/-- `"Unclaimed reward of "` at `buf + off`; returns the new offset. -/
@[noinline] def litUnclaimed (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x656d69616c636e55
  storeU64 p 8 0x6472617765722064
  storeU8 p 16 0x20
  storeU8 p 17 0x6f
  storeU8 p 18 0x66
  storeU8 p 19 0x20
  return off + 20

/-- `" lamports sent to fee receiver: "` at `buf + off`; returns the new offset. -/
@[noinline] def litSentTo (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x74726f706d616c20
  storeU64 p 8 0x7420746e65732073
  storeU64 p 16 0x657220656566206f
  storeU64 p 24 0x203a726576696563
  return off + 32

/-- `"Voter "` at `buf + off`; returns the new offset. -/
@[noinline] def litVoter (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU8 p 0 0x56
  storeU8 p 1 0x6f
  storeU8 p 2 0x74
  storeU8 p 3 0x65
  storeU8 p 4 0x72
  storeU8 p 5 0x20
  return off + 6

/-- `" reclaiming rent due to unrevealed or incorrect vote."` at `buf + off`; returns the new offset. -/
@[noinline] def litReclaiming (buf off : UInt64) : SolanaM UInt64 := do
  let p := buf + off
  storeU64 p 0 0x6d69616c63657220
  storeU64 p 8 0x746e657220676e69
  storeU64 p 16 0x206f742065756420
  storeU64 p 24 0x6c61657665726e75
  storeU64 p 32 0x6e6920726f206465
  storeU64 p 40 0x2074636572726f63
  storeU8 p 48 0x76
  storeU8 p 49 0x6f
  storeU8 p 50 0x74
  storeU8 p 51 0x65
  storeU8 p 52 0x2e
  return off + 53

/-! ### Handlers -/

@[noinline] def handleJoinNetwork (ctx progId : Ptr) : SolanaM Unit := do
  let user ← loadU64 ctx CtxJoinNetwork.user
  let vault ← loadU64 ctx CtxJoinNetwork.vault
  let sys ← loadU64 ctx CtxJoinNetwork.system_program
  let ur := ctx + CtxJoinNetwork.user_recordRec
  requireA (← keyIs (← loadU64 ur UserRecord.f_user) 0 0 0 0) errAlreadyJoined
  sysTransfer sys user vault 500000000 0 0
  storeU64 ur UserRecord.f_user (AccountView.keyPtr user)
  storeU64 ur UserRecord.f_reputation 0
  storeU64 ur UserRecord.f_total_earnings 0
  storeU64 ur UserRecord.f_total_revealed_votes 0
  storeU64 ur UserRecord.f_total_correct_votes 0
  storeU64 ur UserRecord.f_created_at (← nowTs 0)
  let buf ← stackAlloc 128
  let o ← litUserJoined buf 0
  let o ← fmtBase58 buf o (AccountView.keyPtr user)
  logBuf buf o

@[noinline] def handleLeaveNetwork (ctx progId : Ptr) : SolanaM Unit := do
  let user ← loadU64 ctx CtxLeaveNetwork.user
  let buf ← stackAlloc 160
  let o ← litGoodbye buf 0
  let o ← fmtBase58 buf o (AccountView.keyPtr user)
  let o ← litBang buf o
  logBuf buf o

@[noinline] def handleCreateQuestion (ctx progId : Ptr) : SolanaM Unit := do
  let question ← loadU64 ctx CtxCreateQuestion.question
  let vault ← loadU64 ctx CtxCreateQuestion.vault
  let asker ← loadU64 ctx CtxCreateQuestion.asker
  let sys ← loadU64 ctx CtxCreateQuestion.system_program
  let qc := ctx + CtxCreateQuestion.question_counterRec
  let q := ctx + CtxCreateQuestion.questionRec
  let tA := ctx + CtxCreateQuestion.arg_question_text
  let tlen ← loadU64 tA 16
  requireA (tlen >= 10) errQuestionTooShort
  requireA (tlen <= 150) errQuestionTooLong
  let cet ← loadU64 ctx CtxCreateQuestion.arg_commit_end_time
  let ret ← loadU64 ctx CtxCreateQuestion.arg_reveal_end_time
  let reward ← loadU64 ctx CtxCreateQuestion.arg_reward
  let now ← nowTs 0
  requireA (slt now cet) errVotingEnded
  requireA (slt cet ret) errInvalidTimeframe
  requireA (reward >= 50000000) errRewardTooSmall
  sysTransfer sys asker vault reward 0 0
  let count ← loadU64 qc QuestionCounter.f_count
  storeU64 q Question.f_id count
  storeU64 q Question.f_asker (AccountView.keyPtr asker)
  storeU64 q Question.f_question_text (← loadU64 tA 0)
  storeU64 q (Question.f_question_text + 8) (← loadU64 tA 8)
  storeU64 q (Question.f_question_text + 16) tlen
  -- "True" / "False" live on the heap until `exit`
  storeU64 heapUser 0 0x0000000065757254
  storeU64 heapUser 8 0x00000065736c6146
  storeU64 q Question.f_option_1 heapUser
  storeU64 q (Question.f_option_1 + 8) 4
  storeU64 q (Question.f_option_1 + 16) 4
  storeU64 q Question.f_option_2 (heapUser + 8)
  storeU64 q (Question.f_option_2 + 8) 5
  storeU64 q (Question.f_option_2 + 16) 5
  storeU64 q Question.f_commit_end_time cet
  storeU64 q Question.f_reveal_end_time ret
  storeU64 q Question.f_rent_expiration (← nowTs 0)
  storeU64 q Question.f_votes_option_1 0
  storeU64 q Question.f_votes_option_2 0
  storeU64 q Question.f_finalized 0
  storeU64 q Question.f_committed_voters 0
  storeU64 q Question.f_question_key (AccountView.keyPtr question)
  storeU64 q Question.f_winning_option 255
  storeU64 q Question.f_vault_address (AccountView.keyPtr vault)
  storeU64 q Question.f_claimed_weight 0
  storeU64 q Question.f_reward_drained 0
  storeU64 q Question.f_bump (← loadU64 ctx CtxCreateQuestion.bump_question)
  storeU64 qc QuestionCounter.f_count (← addChk count 1)
  let buf ← stackAlloc 96
  let o ← litQCreated buf 0
  let o ← fmtU64 buf o count
  logBuf buf o
  let o ← litVaultPda buf 0
  let o ← fmtBase58 buf o (AccountView.keyPtr vault)
  logBuf buf o

@[noinline] def handleDeleteExpiredQuestion (ctx progId : Ptr) : SolanaM Unit := do
  let vault ← loadU64 ctx CtxDeleteExpiredQuestion.vault
  let asker ← loadU64 ctx CtxDeleteExpiredQuestion.asker
  let q := ctx + CtxDeleteExpiredQuestion.questionRec
  let minBal ← rentMinBalance (← AccountView.dataLen vault)
  let vb ← AccountView.lamports vault
  let now ← nowTs 0
  requireA (sle (← loadU64 q Question.f_rent_expiration) now) errRentNotExpired
  let committed ← loadU64 q Question.f_committed_voters
  let cet ← loadU64 q Question.f_commit_end_time
  let ret ← loadU64 q Question.f_reveal_end_time
  let v1 ← loadU64 q Question.f_votes_option_1
  let v2 ← loadU64 q Question.f_votes_option_2
  let td ← loadU64 q Question.f_total_distributed
  let sr ← loadU64 q Question.f_snapshot_reward
  let vrc ← loadU64 q Question.f_voter_records_count
  let vrcl ← loadU64 q Question.f_voter_records_closed
  let noOne := committed == 0 && sle cet now
  let revealOver := sle ret now
  let noVotes := v1 == 0 && v2 == 0
  let allClaimed := td >= sr
  let allRent := vrcl == vrc
  requireA (noOne || (revealOver && noVotes) || (revealOver && allClaimed && allRent)) errCannotDeleteQuestion
  requireA (vb <= minBal) errRemainingRewardExists
  let buf ← stackAlloc 128
  let o ← litDeleted buf 0
  let o ← fmtBase58 buf o (AccountView.keyPtr asker)
  logBuf buf o

@[noinline] def handleFinalizeVoting (ctx progId : Ptr) : SolanaM Unit := do
  let q := ctx + CtxFinalizeVoting.questionRec
  requireA ((← loadU64 q Question.f_id) == (← loadU64 ctx CtxFinalizeVoting.arg_question_id)) errQuestionIdMismatch
  let now ← nowTs 0
  requireA (sle (← loadU64 q Question.f_reveal_end_time) now) errVotingStillActive
  requireA ((← loadU64 q Question.f_finalized) == 0) errAlreadyFinalized
  let v1 ← loadU64 q Question.f_votes_option_1
  let v2 ← loadU64 q Question.f_votes_option_2
  let total ← addChk v1 v2
  let tf ← u64ToF64 total
  let p1 ← if total > 0 then pctOf v1 tf else pure 0
  let p2 ← if total > 0 then pctOf v2 tf else pure 0
  let win : UInt64 := if v1 >= v2 then 1 else 2
  let wp := if v1 >= v2 then p1 else p2
  storeU64 q Question.f_eligible_voters (if win == 1 then v1 else v2)
  storeU64 q Question.f_winning_option win
  storeU64 q Question.f_winning_percent wp
  storeU64 q Question.f_finalized 1
  let buf ← stackAlloc 256
  let o ← litFin1 buf 0
  let o ← fmtU64 buf o total
  let o ← litFin2 buf o
  let o ← fmtU64 buf o v1
  let o ← litFin3 buf o
  let o ← fmtU64 buf o v2
  let o ← litFin4 buf o
  let o ← fmtU64 buf o win
  let o ← litFin5 buf o
  let o ← fmtU64 buf o (← roundHalfEven wp)
  let o ← litFin6 buf o
  logBuf buf o

@[noinline] def handleInitializeCounter (ctx progId : Ptr) : SolanaM Unit := do
  let asker ← loadU64 ctx CtxInitializeCounter.asker
  let qc := ctx + CtxInitializeCounter.question_counterRec
  requireA ((← loadU64 qc QuestionCounter.f_count) == 0) errAlreadyInitialized
  storeU64 qc QuestionCounter.f_asker (AccountView.keyPtr asker)
  storeU64 qc QuestionCounter.f_count 0
  LeanSVM.log "Initialized Question Counter"

@[noinline] def handleCreateVoterRecord (ctx progId : Ptr) : SolanaM Unit := do
  let question ← loadU64 ctx CtxCreateVoterRecord.question
  let voter ← loadU64 ctx CtxCreateVoterRecord.voter
  let vr := ctx + CtxCreateVoterRecord.voter_recordRec
  if ← keyIs (← loadU64 vr VoterRecord.f_voter) 0 0 0 0 then
    storeU64 vr VoterRecord.f_question (AccountView.keyPtr question)
    storeU64 vr VoterRecord.f_voter (AccountView.keyPtr voter)
    let buf ← stackAlloc 96
    let o ← litVrCreated buf 0
    let o ← fmtBase58 buf o (AccountView.keyPtr voter)
    logBuf buf o
  else
    LeanSVM.log "Voter Record already exists"

@[noinline] def handleCommitVote (ctx progId : Ptr) : SolanaM Unit := do
  let question ← loadU64 ctx CtxCommitVote.question
  let voter ← loadU64 ctx CtxCommitVote.voter
  let q := ctx + CtxCommitVote.questionRec
  let vr := ctx + CtxCommitVote.voter_recordRec
  let now ← nowTs 0
  requireA (slt now (← loadU64 q Question.f_commit_end_time)) errCommitPhaseEnded
  storeU64 vr VoterRecord.f_commitment (← loadU64 ctx CtxCommitVote.arg_commitment)
  storeU64 vr VoterRecord.f_voter (AccountView.keyPtr voter)
  storeU64 vr VoterRecord.f_question (AccountView.keyPtr question)
  storeU64 vr VoterRecord.f_user_record_join_time (← nowTs 0)
  storeU64 q Question.f_committed_voters (← addChk (← loadU64 q Question.f_committed_voters) 1)
  storeU64 q Question.f_voter_records_count (← addChk (← loadU64 q Question.f_voter_records_count) 1)
  let buf ← stackAlloc 96
  let o ← litCommitted buf 0
  let o ← fmtBase58 buf o (AccountView.keyPtr voter)
  logBuf buf o

/-- The option (1 or 2) whose `keccak(format!("{}{}", vote, password))` is the commitment, else 0. -/
@[noinline] def findVote (pw pwLen commit : UInt64) : SolanaM UInt64 := do
  let b ← stackAlloc 96
  -- slices: [digit (1 byte), password]
  storeU64 b 0 (b + 32)
  storeU64 b 8 1
  storeU64 b 16 pw
  storeU64 b 24 pwLen
  storeU8 b 32 0x31
  let _ ← keccak256 b 2 (b + 64)
  if ← pubkeyEq (b + 64) commit then return 1
  storeU8 b 32 0x32
  let _ ← keccak256 b 2 (b + 64)
  if ← pubkeyEq (b + 64) commit then return 2
  return 0

@[noinline] def handleRevealVote (ctx progId : Ptr) : SolanaM Unit := do
  let q := ctx + CtxRevealVote.questionRec
  let vr := ctx + CtxRevealVote.voter_recordRec
  let ur := ctx + CtxRevealVote.user_recordRec
  requireA (sle (← loadU64 ur UserRecord.f_created_at) (← loadU64 vr VoterRecord.f_user_record_join_time)) errRejoinedAfterCommit
  requireA ((← loadU64 vr VoterRecord.f_revealed) == 0) errAlreadyRevealed
  let now ← nowTs 0
  requireA (slt now (← loadU64 q Question.f_reveal_end_time)) errRevealPhaseEnded
  let pw ← loadU64 ctx CtxRevealVote.arg_password
  let pwLen ← loadU64 ctx (CtxRevealVote.arg_password + 16)
  let vote ← findVote pw pwLen (← loadU64 vr VoterRecord.f_commitment)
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
  let rv ← addChk (← loadU64 ur UserRecord.f_total_revealed_votes) 1
  storeU64 ur UserRecord.f_total_revealed_votes rv
  let newRep ← calcRep rv (← loadU64 ur UserRecord.f_total_correct_votes)
  storeU64 ur UserRecord.f_reputation newRep
  let buf ← stackAlloc 96
  let o ← litRevealed buf 0
  let o ← fmtU64 buf o vote
  logBuf buf o
  let o ← litNewRep buf 0
  let o ← fmtU64 buf o newRep
  logBuf buf o

/-- `claim_reward`'s first-claim snapshot (`!question.reward_fee_taken`). -/
@[noinline] def claimSnapshot (q vault feeR vaultBal minBal w v1 v2 : UInt64) : SolanaM Unit := do
  let avail := satSub vaultBal minBal
  if avail >= 0x8000000000000000 then rustPanic
  let fee := (avail * 2) / 100
  let snap := satSub avail fee
  let vl ← AccountView.lamports vault
  if vl < fee then rustPanic
  AccountView.setLamports vault (vl - fee)
  let fl ← AccountView.lamports feeR
  AccountView.setLamports feeR (← addChk fl fee)
  storeU64 q Question.f_original_reward avail
  storeU64 q Question.f_snapshot_reward snap
  let tw ← if w == 0 then addChk v1 v2 else pure (if w == 1 then v1 else v2)
  storeU64 q Question.f_snapshot_total_weight tw
  storeU64 q Question.f_claimed_weight 0
  storeU64 q Question.f_claimed_voters_count 0
  storeU64 q Question.f_claimed_remainder_count 0
  storeU64 q Question.f_total_distributed 0
  storeU64 q Question.f_reward_fee_taken 1
  let buf ← stackAlloc 96
  let o ← litSnapshot buf 0
  let o ← fmtU64 buf o tw
  logBuf buf o

/-- `claim_reward` after the snapshot: the share, the bookkeeping, the lamport moves. -/
@[noinline] def claimShare (ctx vaultBal minBal w sel : UInt64) : SolanaM Unit := do
  let voter ← loadU64 ctx CtxClaimReward.voter
  let vault ← loadU64 ctx CtxClaimReward.vault
  let vr := ctx + CtxClaimReward.voter_recordRec
  let q := ctx + CtxClaimReward.questionRec
  let ur := ctx + CtxClaimReward.user_recordRec
  let vw ← loadU64 vr VoterRecord.f_vote_weight
  let tsr ← loadU64 q Question.f_snapshot_reward
  let tw ← loadU64 q Question.f_snapshot_total_weight
  requireA (tw > 0) errNoEligibleVoters
  let cw ← loadU64 q Question.f_claimed_weight
  let cwNew ← addChk cw vw
  let isLast := cwNew == tw
  if vw != 0 && tsr > 0xFFFFFFFFFFFFFFFF / vw then rustPanic
  let base := (tsr * vw) / tw
  let avail := satSub vaultBal minBal
  let td ← loadU64 q Question.f_total_distributed
  let share ← if isLast then
      pure (minU (satSub tsr td) avail)
    else do
      let s ← addChk td base
      requireA (s <= tsr) errInsufficientFunds
      pure (minU base avail)
  storeU64 vr VoterRecord.f_claimed 1
  storeU64 q Question.f_total_distributed (← addChk td share)
  storeU64 q Question.f_claimed_weight cwNew
  storeU64 q Question.f_claimed_voters_count (← addChk (← loadU64 q Question.f_claimed_voters_count) 1)
  storeU64 q Question.f_voter_records_closed (← addChk (← loadU64 q Question.f_voter_records_closed) 1)
  let vl ← AccountView.lamports vault
  if vl < share then rustPanic
  AccountView.setLamports vault (vl - share)
  let ol ← AccountView.lamports voter
  AccountView.setLamports voter (← addChk ol share)
  let te ← loadU64 ur UserRecord.f_total_earnings
  requireA (te + share >= te) errOverflow
  storeU64 ur UserRecord.f_total_earnings (te + share)
  if w != 0 && sel == w then
    let tc ← addChk (← loadU64 ur UserRecord.f_total_correct_votes) 1
    storeU64 ur UserRecord.f_total_correct_votes tc
    storeU64 ur UserRecord.f_reputation (← calcRep (← loadU64 ur UserRecord.f_total_revealed_votes) tc)
  let buf ← stackAlloc 96
  let o ← litClaimed buf 0
  let o ← fmtU64 buf o share
  let o ← litLamports buf o
  logBuf buf o

@[noinline] def handleClaimReward (ctx progId : Ptr) : SolanaM Unit := do
  let voter ← loadU64 ctx CtxClaimReward.voter
  let vault ← loadU64 ctx CtxClaimReward.vault
  let feeR ← loadU64 ctx CtxClaimReward.fee_receiver
  let vr := ctx + CtxClaimReward.voter_recordRec
  let q := ctx + CtxClaimReward.questionRec
  requireA ((← loadU64 vr VoterRecord.f_claimed) == 0) errAlreadyClaimed
  requireA (← pubkeyEq (AccountView.keyPtr voter) (← loadU64 vr VoterRecord.f_voter)) errNotEligible
  let v1 ← loadU64 q Question.f_votes_option_1
  let v2 ← loadU64 q Question.f_votes_option_2
  if (← loadU64 q Question.f_winning_option) == 255 then
    storeU64 q Question.f_winning_option (if v1 == v2 then 0 else if v1 > v2 then 1 else 2)
  let w ← loadU64 q Question.f_winning_option
  let sel ← loadU64 vr VoterRecord.f_selected_option
  if w != 0 then
    requireA (sel == w) errNotEligible
  let minBal ← rentMinBalance (← AccountView.dataLen vault)
  let vaultBal ← AccountView.lamports vault
  if (← loadU64 q Question.f_reward_fee_taken) == 0 then
    claimSnapshot q vault feeR vaultBal minBal w v1 v2
  claimShare ctx vaultBal minBal w sel

@[noinline] def handleDrainUnclaimedReward (ctx progId : Ptr) : SolanaM Unit := do
  let vault ← loadU64 ctx CtxDrainUnclaimedReward.vault
  let feeR ← loadU64 ctx CtxDrainUnclaimedReward.fee_receiver
  let q := ctx + CtxDrainUnclaimedReward.questionRec
  requireA ((← loadU64 q Question.f_reward_drained) == 0) errAlreadyDrained
  let now ← nowTs 0
  let noCommit := sle (← loadU64 q Question.f_commit_end_time) now && (← loadU64 q Question.f_committed_voters) == 0
  let noVotes := (← loadU64 q Question.f_votes_option_1) == 0 && (← loadU64 q Question.f_votes_option_2) == 0
  let noReveal := sle (← loadU64 q Question.f_reveal_end_time) now && noVotes
  requireA (noCommit || noReveal) errCannotDrainReward
  let minBal ← rentMinBalance (← AccountView.dataLen vault)
  let vb ← AccountView.lamports vault
  let t := satSub vb minBal
  requireA (t > 0) errInsufficientFunds
  let vl ← AccountView.lamports vault
  if vl < t then rustPanic
  AccountView.setLamports vault (vl - t)
  let fl ← AccountView.lamports feeR
  AccountView.setLamports feeR (← addChk fl t)
  storeU64 q Question.f_reward_drained 1
  let buf ← stackAlloc 160
  let o ← litUnclaimed buf 0
  let o ← fmtU64 buf o t
  let o ← litSentTo buf o
  let o ← fmtBase58 buf o (AccountView.keyPtr feeR)
  logBuf buf o

@[noinline] def handleReclaimCommitOrLoserRent (ctx progId : Ptr) : SolanaM Unit := do
  let voter ← loadU64 ctx CtxReclaimCommitOrLoserRent.voter
  let vr := ctx + CtxReclaimCommitOrLoserRent.voter_recordRec
  let q := ctx + CtxReclaimCommitOrLoserRent.questionRec
  let now ← nowTs 0
  requireA (sle (← loadU64 q Question.f_reveal_end_time) now) errRevealPhaseNotOver
  requireA ((← loadU64 vr VoterRecord.f_claimed) == 0) errAlreadyClaimed
  let w ← loadU64 q Question.f_winning_option
  let sel ← loadU64 vr VoterRecord.f_selected_option
  let rev ← loadU64 vr VoterRecord.f_revealed
  requireA (rev == 0 || w == 0 || sel != w) errAlreadyEligibleOrWinner
  storeU64 q Question.f_voter_records_closed (← addChk (← loadU64 q Question.f_voter_records_closed) 1)
  let buf ← stackAlloc 160
  let o ← litVoter buf 0
  let o ← fmtBase58 buf o (AccountView.keyPtr voter)
  let o ← litReclaiming buf o
  logBuf buf o

end Gen.TruthNet
