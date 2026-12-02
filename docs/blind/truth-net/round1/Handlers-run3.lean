/- Handlers of `truth_network`: the instruction bodies, over the context cells of
   Gen.TruthNet.Types (accounts, decoded records, arguments). Template generated once. -/
import Gen.TruthNet.Types

open LeanSVM
open Sol2Lean

namespace Gen.TruthNet

/-! ### Small helpers -/

/-- Signed `i64` comparison `a < b` on the bit patterns. -/
@[inline] def sLt (a b : UInt64) : Bool :=
  (a + 0x8000000000000000) < (b + 0x8000000000000000)

/-- Signed `i64` comparison `a >= b`. -/
@[inline] def sGe (a b : UInt64) : Bool := !(sLt a b)

/-- `a.saturating_sub(b)`. -/
@[inline] def satSub (a b : UInt64) : UInt64 := if a >= b then a - b else 0

/-- `a.min(b)`. -/
@[inline] def minU (a b : UInt64) : UInt64 := if a <= b then a else b

/-- `Clock::get()?.unix_timestamp`. -/
@[noinline] def clockNow : SolanaM UInt64 := do
  let b ← stackAlloc 40
  let rc ← getClock b
  SolanaM.require (rc == 0) rc
  loadU64 b 32

/-- `a + b` with overflow checks (panic). -/
@[noinline] def addChk (a b : UInt64) : SolanaM UInt64 := do
  let s := a + b
  if s < a then rustPanic
  return s

/-- `a - b` with overflow checks (panic). -/
@[noinline] def subChk (a b : UInt64) : SolanaM UInt64 := do
  if a < b then rustPanic
  return a - b

/-- `a * b` with overflow checks (panic). -/
@[noinline] def mulChk (a b : UInt64) : SolanaM UInt64 := do
  let p ← stackAlloc 16
  mul64x64 a b p
  if (← loadU64 p 8) != 0 then rustPanic
  loadU64 p 0

/-- The 32 bytes at `p` are all zero (`Pubkey::default()`). -/
@[inline] def isZeroKey (p : Ptr) : SolanaM Bool := keyIs p 0 0 0 0

/-- `calculate_reputation` on the sum `revealed + correct`. -/
@[inline] def repOf (s : UInt64) : UInt64 :=
  if s <= 1 then 1
  else if s <= 6 then s
  else if s <= 9 then 7
  else if s <= 12 then 8
  else if s <= 17 then 9
  else if s <= 25 then 10
  else if s <= 34 then 11
  else if s <= 46 then 12
  else if s <= 62 then 13
  else if s <= 87 then 14
  else if s <= 118 then 15
  else if s <= 163 then 16
  else if s <= 224 then 17
  else if s <= 308 then 18
  else 19

/-- `calculate_reputation(revealed, correct)` (the sum is overflow-checked). -/
@[noinline] def calcRep (revealed correct : UInt64) : SolanaM UInt64 := do
  let s ← addChk revealed correct
  return repOf s

/-! ### Soft float (`f64`, round to nearest even), integers only -/

/-- `floor(log2 v)` for `v ≠ 0`. -/
@[inline] def msb64 (v : UInt64) : UInt64 :=
  let a : UInt64 := if v >= 0x100000000 then 32 else 0
  let v1 := v >>> a
  let b : UInt64 := if v1 >= 0x10000 then 16 else 0
  let v2 := v1 >>> b
  let c : UInt64 := if v2 >= 0x100 then 8 else 0
  let v3 := v2 >>> c
  let d : UInt64 := if v3 >= 0x10 then 4 else 0
  let v4 := v3 >>> d
  let e : UInt64 := if v4 >= 0x4 then 2 else 0
  let v5 := v4 >>> e
  let f : UInt64 := if v5 >= 0x2 then 1 else 0
  a + b + c + d + e + f

/-- `v as f64` for `v ≠ 0`: mantissa `m ∈ [2^52, 2^53)` at `out`, exponent `X` at `out + 8`
    (value `m · 2^(X - 52)`). -/
@[noinline] def u64ToF (v out : UInt64) : SolanaM Unit := do
  let p := msb64 v
  if p <= 52 then
    storeU64 out 0 (v <<< (52 - p))
    storeU64 out 8 p
  else
    let sh := p - 52
    let m := v >>> sh
    let rem := v &&& ((1 <<< sh) - 1)
    let half : UInt64 := 1 <<< (sh - 1)
    let up := rem > half || (rem == half && (m &&& 1) == 1)
    let m2 := if up then m + 1 else m
    if m2 == 0x20000000000000 then
      storeU64 out 0 0x10000000000000
      storeU64 out 8 (p + 1)
    else
      storeU64 out 0 m2
      storeU64 out 8 p

/-- Restoring division: shifts `r` left `steps` times, a quotient bit entering `q` each time;
    the final remainder goes to `out`. -/
def divSteps (r d q out : UInt64) (steps : UInt64) : SolanaM UInt64 := do
  if h : steps = 0 then
    storeU64 out 0 r
    return q
  else
    let r2 := r <<< 1
    if r2 >= d then
      divSteps (r2 - d) d ((q <<< 1) ||| 1) out (steps - 1)
    else
      divSteps r2 d (q <<< 1) out (steps - 1)
termination_by steps.toNat
decreasing_by all_goals exact fuel_dec h

/-- Bits of `(a as f64 / b as f64) * 100.0` for `0 < a ≤ b`. -/
@[noinline] def pctBits (a b : UInt64) : SolanaM UInt64 := do
  let fa ← stackAlloc 16
  let fb ← stackAlloc 16
  let rem ← stackAlloc 8
  u64ToF a fa
  u64ToF b fb
  let ma ← loadU64 fa 0
  let xa ← loadU64 fa 8
  let mb ← loadU64 fb 0
  let xb ← loadU64 fb 8
  let q0 : UInt64 := if ma >= mb then 1 else 0
  let r0 := if ma >= mb then ma - mb else ma
  let q ← divSteps r0 mb q0 rem 55
  let sticky := (← loadU64 rem 0) != 0
  -- q = floor(ma · 2^55 / mb) ∈ [2^54, 2^56)
  let big := q >= 0x80000000000000
  let sh : UInt64 := if big then 3 else 2
  let m := q >>> sh
  let rb := q &&& ((1 <<< sh) - 1)
  let half : UInt64 := 1 <<< (sh - 1)
  let up := rb > half || (rb == half && (sticky || (m &&& 1) == 1))
  let m1 := if up then m + 1 else m
  let e0 := 1023 + xa - xb - (if big then 0 else 1)
  let ovf := m1 == 0x20000000000000
  let mq := if ovf then 0x10000000000000 else m1
  let eq := if ovf then e0 + 1 else e0
  -- × 100.0 (exact product, then one rounding)
  let pr := mq * 100
  let s := msb64 pr - 52
  let m2 := pr >>> s
  let r2 := pr &&& ((1 <<< s) - 1)
  let h2 : UInt64 := 1 <<< (s - 1)
  let up2 := r2 > h2 || (r2 == h2 && (m2 &&& 1) == 1)
  let m3 := if up2 then m2 + 1 else m2
  let ovf2 := m3 == 0x20000000000000
  let mf := if ovf2 then 0x10000000000000 else m3
  let ef := (if ovf2 then eq + 1 else eq) + s
  return (ef <<< 52) ||| (mf - 0x10000000000000)

/-- `format!("{:.0}", x)` of a non-negative finite `f64` below `2^63` given its bits
    (round half to even, as Rust's exact formatting). -/
@[noinline] def roundF (bits : UInt64) : SolanaM UInt64 := do
  let e := bits >>> 52
  let m := (bits &&& 0xFFFFFFFFFFFFF) ||| 0x10000000000000
  if bits == 0 then return 0
  else if e < 1022 then return 0
  else if e >= 1075 then return m <<< (e - 1075)
  else
    let k := 1075 - e
    let ip := m >>> k
    let fr := m &&& ((1 <<< k) - 1)
    let half : UInt64 := 1 <<< (k - 1)
    if fr > half || (fr == half && (ip &&& 1) == 1) then return ip + 1
    else return ip

/-! ### Log literals -/

/-- `User joined: ` (8-byte stores; the buffer has room for the padding). -/
@[noinline] def litUserJoined (buf off : UInt64) : SolanaM UInt64 := do
  storeU64 buf (off + 0) 0x696f6a2072657355
  storeU64 buf (off + 8) 0x000000203a64656e
  return off + 13

/-- `Vault and UserRecord closed successfully. Goodbye, ` (8-byte stores; the buffer has room for the padding). -/
@[noinline] def litGoodbye (buf off : UInt64) : SolanaM UInt64 := do
  storeU64 buf (off + 0) 0x6e6120746c756156
  storeU64 buf (off + 8) 0x6552726573552064
  storeU64 buf (off + 16) 0x6f6c632064726f63
  storeU64 buf (off + 24) 0x6363757320646573
  storeU64 buf (off + 32) 0x796c6c7566737365
  storeU64 buf (off + 40) 0x7962646f6f47202e
  storeU64 buf (off + 48) 0x0000000000202c65
  return off + 51

/-- `!` (8-byte stores; the buffer has room for the padding). -/
@[noinline] def litBang (buf off : UInt64) : SolanaM UInt64 := do
  storeU64 buf (off + 0) 0x0000000000000021
  return off + 1

/-- `Question Created: ` (8-byte stores; the buffer has room for the padding). -/
@[noinline] def litQCreated (buf off : UInt64) : SolanaM UInt64 := do
  storeU64 buf (off + 0) 0x6e6f697473657551
  storeU64 buf (off + 8) 0x6465746165724320
  storeU64 buf (off + 16) 0x000000000000203a
  return off + 18

/-- `Vault PDA: ` (8-byte stores; the buffer has room for the padding). -/
@[noinline] def litVaultPda (buf off : UInt64) : SolanaM UInt64 := do
  storeU64 buf (off + 0) 0x445020746c756156
  storeU64 buf (off + 8) 0x0000000000203a41
  return off + 11

/-- `Expired question deleted. Rent refunded to ` (8-byte stores; the buffer has room for the padding). -/
@[noinline] def litDeleted (buf off : UInt64) : SolanaM UInt64 := do
  storeU64 buf (off + 0) 0x2064657269707845
  storeU64 buf (off + 8) 0x6e6f697473657571
  storeU64 buf (off + 16) 0x646574656c656420
  storeU64 buf (off + 24) 0x7220746e6552202e
  storeU64 buf (off + 32) 0x206465646e756665
  storeU64 buf (off + 40) 0x0000000000206f74
  return off + 43

/-- `Voting Finalized. Total Votes: ` (8-byte stores; the buffer has room for the padding). -/
@[noinline] def litFin0 (buf off : UInt64) : SolanaM UInt64 := do
  storeU64 buf (off + 0) 0x4620676e69746f56
  storeU64 buf (off + 8) 0x64657a696c616e69
  storeU64 buf (off + 16) 0x206c61746f54202e
  storeU64 buf (off + 24) 0x00203a7365746f56
  return off + 31

/-- `. Option 1: ` (8-byte stores; the buffer has room for the padding). -/
@[noinline] def litFin1 (buf off : UInt64) : SolanaM UInt64 := do
  storeU64 buf (off + 0) 0x6e6f6974704f202e
  storeU64 buf (off + 8) 0x00000000203a3120
  return off + 12

/-- ` votes, Option 2: ` (8-byte stores; the buffer has room for the padding). -/
@[noinline] def litFin2 (buf off : UInt64) : SolanaM UInt64 := do
  storeU64 buf (off + 0) 0x202c7365746f7620
  storeU64 buf (off + 8) 0x32206e6f6974704f
  storeU64 buf (off + 16) 0x000000000000203a
  return off + 18

/-- ` votes. Winning Option: ` (8-byte stores; the buffer has room for the padding). -/
@[noinline] def litFin3 (buf off : UInt64) : SolanaM UInt64 := do
  storeU64 buf (off + 0) 0x202e7365746f7620
  storeU64 buf (off + 8) 0x20676e696e6e6957
  storeU64 buf (off + 16) 0x203a6e6f6974704f
  return off + 24

/-- ` with ` (8-byte stores; the buffer has room for the padding). -/
@[noinline] def litFin4 (buf off : UInt64) : SolanaM UInt64 := do
  storeU64 buf (off + 0) 0x0000206874697720
  return off + 6

/-- `% votes` (8-byte stores; the buffer has room for the padding). -/
@[noinline] def litFin5 (buf off : UInt64) : SolanaM UInt64 := do
  storeU64 buf (off + 0) 0x007365746f762025
  return off + 7

/-- `Voter Record Created: ` (8-byte stores; the buffer has room for the padding). -/
@[noinline] def litVRCreated (buf off : UInt64) : SolanaM UInt64 := do
  storeU64 buf (off + 0) 0x6552207265746f56
  storeU64 buf (off + 8) 0x6572432064726f63
  storeU64 buf (off + 16) 0x0000203a64657461
  return off + 22

/-- `Vote committed by ` (8-byte stores; the buffer has room for the padding). -/
@[noinline] def litCommitted (buf off : UInt64) : SolanaM UInt64 := do
  storeU64 buf (off + 0) 0x6d6f632065746f56
  storeU64 buf (off + 8) 0x622064657474696d
  storeU64 buf (off + 16) 0x0000000000002079
  return off + 18

/-- `Vote Revealed Successfully! Option ` (8-byte stores; the buffer has room for the padding). -/
@[noinline] def litRevealed (buf off : UInt64) : SolanaM UInt64 := do
  storeU64 buf (off + 0) 0x7665522065746f56
  storeU64 buf (off + 8) 0x75532064656c6165
  storeU64 buf (off + 16) 0x6c75667373656363
  storeU64 buf (off + 24) 0x6974704f2021796c
  storeU64 buf (off + 32) 0x0000000000206e6f
  return off + 35

/-- `New reputation: ` (8-byte stores; the buffer has room for the padding). -/
@[noinline] def litNewRep (buf off : UInt64) : SolanaM UInt64 := do
  storeU64 buf (off + 0) 0x757065722077654e
  storeU64 buf (off + 8) 0x203a6e6f69746174
  return off + 16

/-- `Reward snapshot initialized. Total weight: ` (8-byte stores; the buffer has room for the padding). -/
@[noinline] def litSnapshot (buf off : UInt64) : SolanaM UInt64 := do
  storeU64 buf (off + 0) 0x7320647261776552
  storeU64 buf (off + 8) 0x20746f687370616e
  storeU64 buf (off + 16) 0x696c616974696e69
  storeU64 buf (off + 24) 0x746f54202e64657a
  storeU64 buf (off + 32) 0x6867696577206c61
  storeU64 buf (off + 40) 0x0000000000203a74
  return off + 43

/-- `Reward claimed successfully! Earned: ` (8-byte stores; the buffer has room for the padding). -/
@[noinline] def litClaimed (buf off : UInt64) : SolanaM UInt64 := do
  storeU64 buf (off + 0) 0x6320647261776552
  storeU64 buf (off + 8) 0x732064656d69616c
  storeU64 buf (off + 16) 0x7566737365636375
  storeU64 buf (off + 24) 0x7261452021796c6c
  storeU64 buf (off + 32) 0x000000203a64656e
  return off + 37

/-- ` lamports` (8-byte stores; the buffer has room for the padding). -/
@[noinline] def litLamports (buf off : UInt64) : SolanaM UInt64 := do
  storeU64 buf (off + 0) 0x74726f706d616c20
  storeU64 buf (off + 8) 0x0000000000000073
  return off + 9

/-- `Unclaimed reward of ` (8-byte stores; the buffer has room for the padding). -/
@[noinline] def litUnclaimed (buf off : UInt64) : SolanaM UInt64 := do
  storeU64 buf (off + 0) 0x656d69616c636e55
  storeU64 buf (off + 8) 0x6472617765722064
  storeU64 buf (off + 16) 0x0000000020666f20
  return off + 20

/-- ` lamports sent to fee receiver: ` (8-byte stores; the buffer has room for the padding). -/
@[noinline] def litSentTo (buf off : UInt64) : SolanaM UInt64 := do
  storeU64 buf (off + 0) 0x74726f706d616c20
  storeU64 buf (off + 8) 0x7420746e65732073
  storeU64 buf (off + 16) 0x657220656566206f
  storeU64 buf (off + 24) 0x203a726576696563
  return off + 32

/-- `Voter ` (8-byte stores; the buffer has room for the padding). -/
@[noinline] def litVoter (buf off : UInt64) : SolanaM UInt64 := do
  storeU64 buf (off + 0) 0x0000207265746f56
  return off + 6

/-- ` reclaiming rent due to unrevealed or incorrect vote.` (8-byte stores; the buffer has room for the padding). -/
@[noinline] def litReclaim (buf off : UInt64) : SolanaM UInt64 := do
  storeU64 buf (off + 0) 0x6d69616c63657220
  storeU64 buf (off + 8) 0x746e657220676e69
  storeU64 buf (off + 16) 0x206f742065756420
  storeU64 buf (off + 24) 0x6c61657665726e75
  storeU64 buf (off + 32) 0x6e6920726f206465
  storeU64 buf (off + 40) 0x2074636572726f63
  storeU64 buf (off + 48) 0x0000002e65746f76
  return off + 53
/-- Log `lit ++ base58(key)`. -/
@[noinline] def logKeyMsg (which key : UInt64) : SolanaM Unit := do
  let buf ← stackAlloc 160
  let o ← if which == 0 then litUserJoined buf 0
    else if which == 1 then litDeleted buf 0
    else if which == 2 then litVRCreated buf 0
    else if which == 3 then litCommitted buf 0
    else litVaultPda buf 0
  let o ← fmtBase58 buf o key
  logBuf buf o

/-- Log `lit ++ n`. -/
@[noinline] def logNumMsg (which n : UInt64) : SolanaM Unit := do
  let buf ← stackAlloc 128
  let o ← if which == 0 then litQCreated buf 0
    else if which == 1 then litRevealed buf 0
    else if which == 2 then litNewRep buf 0
    else litSnapshot buf 0
  let o ← fmtU64 buf o n
  logBuf buf o

/-! ### Handlers -/

@[noinline] def handleJoinNetwork (ctx progId : Ptr) : SolanaM Unit := do
  let vault ← loadU64 ctx CtxJoinNetwork.vault
  let user ← loadU64 ctx CtxJoinNetwork.user
  let sys ← loadU64 ctx CtxJoinNetwork.system_program
  let ur := ctx + CtxJoinNetwork.user_recordRec
  requireA (← isZeroKey (← loadU64 ur UserRecord.f_user)) errAlreadyJoined
  sysTransfer sys user vault 500000000 0 0
  storeU64 ur UserRecord.f_user (AccountView.keyPtr user)
  storeU64 ur UserRecord.f_reputation 0
  storeU64 ur UserRecord.f_total_earnings 0
  storeU64 ur UserRecord.f_total_revealed_votes 0
  storeU64 ur UserRecord.f_total_correct_votes 0
  storeU64 ur UserRecord.f_created_at (← clockNow)
  logKeyMsg 0 (AccountView.keyPtr user)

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
  let textPtr ← loadU64 ctx CtxCreateQuestion.arg_question_text
  let textCnt ← loadU64 ctx (CtxCreateQuestion.arg_question_text + 8)
  let textLen ← loadU64 ctx (CtxCreateQuestion.arg_question_text + 16)
  requireA (textLen >= 10) errQuestionTooShort
  requireA (textLen <= 150) errQuestionTooLong
  let cet ← loadU64 ctx CtxCreateQuestion.arg_commit_end_time
  let ret ← loadU64 ctx CtxCreateQuestion.arg_reveal_end_time
  let reward ← loadU64 ctx CtxCreateQuestion.arg_reward
  requireA (sLt (← clockNow) cet) errVotingEnded
  requireA (sLt cet ret) errInvalidTimeframe
  requireA (reward >= 50000000) errRewardTooSmall
  sysTransfer sys asker vault reward 0 0
  let count ← loadU64 qc QuestionCounter.f_count
  storeU64 q Question.f_id count
  storeU64 q Question.f_asker (AccountView.keyPtr asker)
  storeU64 q Question.f_question_text textPtr
  storeU64 q (Question.f_question_text + 8) textCnt
  storeU64 q (Question.f_question_text + 16) textLen
  let strs := heapUser
  storeU64 strs 0 0x0000000065757254      -- "True"
  storeU64 strs 8 0x00000065736c6146      -- "False"
  storeU64 q Question.f_option_1 strs
  storeU64 q (Question.f_option_1 + 8) 4
  storeU64 q (Question.f_option_1 + 16) 4
  storeU64 q Question.f_option_2 (strs + 8)
  storeU64 q (Question.f_option_2 + 8) 5
  storeU64 q (Question.f_option_2 + 16) 5
  storeU64 q Question.f_commit_end_time cet
  storeU64 q Question.f_reveal_end_time ret
  storeU64 q Question.f_rent_expiration (← clockNow)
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
  logNumMsg 0 count
  logKeyMsg 4 (AccountView.keyPtr vault)

@[noinline] def handleDeleteExpiredQuestion (ctx progId : Ptr) : SolanaM Unit := do
  let vault ← loadU64 ctx CtxDeleteExpiredQuestion.vault
  let asker ← loadU64 ctx CtxDeleteExpiredQuestion.asker
  let q := ctx + CtxDeleteExpiredQuestion.questionRec
  let minBal ← rentMinBalance (← AccountView.dataLen vault)
  let vbal ← AccountView.lamports vault
  let now ← clockNow
  requireA (sGe now (← loadU64 q Question.f_rent_expiration)) errRentNotExpired
  let committed ← loadU64 q Question.f_committed_voters
  let cet ← loadU64 q Question.f_commit_end_time
  let ret ← loadU64 q Question.f_reveal_end_time
  let v1 ← loadU64 q Question.f_votes_option_1
  let v2 ← loadU64 q Question.f_votes_option_2
  let td ← loadU64 q Question.f_total_distributed
  let snap ← loadU64 q Question.f_snapshot_reward
  let vrc ← loadU64 q Question.f_voter_records_closed
  let vrn ← loadU64 q Question.f_voter_records_count
  let noOne := committed == 0 && sGe now cet
  let revealOver := sGe now ret
  let noVotes := v1 == 0 && v2 == 0
  let allClaimed := td >= snap
  let allRent := vrc == vrn
  let canDelete := noOne || (revealOver && noVotes) || (revealOver && allClaimed && allRent)
  requireA canDelete errCannotDeleteQuestion
  requireA (vbal <= minBal) errRemainingRewardExists
  logKeyMsg 1 (AccountView.keyPtr asker)

@[noinline] def logFinalize (total v1 v2 wo pct : UInt64) : SolanaM Unit := do
  let buf ← stackAlloc 256
  let o ← litFin0 buf 0
  let o ← fmtU64 buf o total
  let o ← litFin1 buf o
  let o ← fmtU64 buf o v1
  let o ← litFin2 buf o
  let o ← fmtU64 buf o v2
  let o ← litFin3 buf o
  let o ← fmtU64 buf o wo
  let o ← litFin4 buf o
  let o ← fmtU64 buf o (← roundF pct)
  let o ← litFin5 buf o
  logBuf buf o

@[noinline] def handleFinalizeVoting (ctx progId : Ptr) : SolanaM Unit := do
  let q := ctx + CtxFinalizeVoting.questionRec
  let qid ← loadU64 ctx CtxFinalizeVoting.arg_question_id
  requireA ((← loadU64 q Question.f_id) == qid) errQuestionIdMismatch
  requireA (sGe (← clockNow) (← loadU64 q Question.f_reveal_end_time)) errVotingStillActive
  requireA ((← loadU64 q Question.f_finalized) == 0) errAlreadyFinalized
  let v1 ← loadU64 q Question.f_votes_option_1
  let v2 ← loadU64 q Question.f_votes_option_2
  let total ← addChk v1 v2
  let win1 := v1 >= v2
  let wv := if win1 then v1 else v2
  let wo : UInt64 := if win1 then 1 else 2
  let pct ← if total == 0 || wv == 0 then pure 0 else pctBits wv total
  storeU64 q Question.f_eligible_voters wv
  storeU64 q Question.f_winning_option wo
  storeU64 q Question.f_winning_percent pct
  storeU64 q Question.f_finalized 1
  logFinalize total v1 v2 wo pct

@[noinline] def handleInitializeCounter (ctx progId : Ptr) : SolanaM Unit := do
  let asker ← loadU64 ctx CtxInitializeCounter.asker
  let c := ctx + CtxInitializeCounter.question_counterRec
  requireA ((← loadU64 c QuestionCounter.f_count) == 0) errAlreadyInitialized
  storeU64 c QuestionCounter.f_asker (AccountView.keyPtr asker)
  storeU64 c QuestionCounter.f_count 0
  LeanSVM.log "Initialized Question Counter"

@[noinline] def handleCreateVoterRecord (ctx progId : Ptr) : SolanaM Unit := do
  let question ← loadU64 ctx CtxCreateVoterRecord.question
  let voter ← loadU64 ctx CtxCreateVoterRecord.voter
  let vr := ctx + CtxCreateVoterRecord.voter_recordRec
  if ← isZeroKey (← loadU64 vr VoterRecord.f_voter) then
    storeU64 vr VoterRecord.f_question (AccountView.keyPtr question)
    storeU64 vr VoterRecord.f_voter (AccountView.keyPtr voter)
    logKeyMsg 2 (AccountView.keyPtr voter)
  else
    LeanSVM.log "Voter Record already exists"

@[noinline] def handleCommitVote (ctx progId : Ptr) : SolanaM Unit := do
  let question ← loadU64 ctx CtxCommitVote.question
  let voter ← loadU64 ctx CtxCommitVote.voter
  let q := ctx + CtxCommitVote.questionRec
  let vr := ctx + CtxCommitVote.voter_recordRec
  requireA (sLt (← clockNow) (← loadU64 q Question.f_commit_end_time)) errCommitPhaseEnded
  storeU64 vr VoterRecord.f_commitment (← loadU64 ctx CtxCommitVote.arg_commitment)
  storeU64 vr VoterRecord.f_voter (AccountView.keyPtr voter)
  storeU64 vr VoterRecord.f_question (AccountView.keyPtr question)
  storeU64 vr VoterRecord.f_user_record_join_time (← clockNow)
  storeU64 q Question.f_committed_voters (← addChk (← loadU64 q Question.f_committed_voters) 1)
  storeU64 q Question.f_voter_records_count (← addChk (← loadU64 q Question.f_voter_records_count) 1)
  logKeyMsg 3 (AccountView.keyPtr voter)

/-- `hash(format!("{}{}", digit, password))` (Keccak-256) equals the 32 bytes at `commit`. -/
@[noinline] def voteMatches (digit pw len commit : UInt64) : SolanaM Bool := do
  let d ← stackAlloc 8
  storeU8 d 0 digit.toUInt8
  let sl ← stackAlloc 32
  storeU64 sl 0 d
  storeU64 sl 8 1
  storeU64 sl 16 pw
  storeU64 sl 24 len
  let out ← stackAlloc 32
  let _ ← keccak256 sl 2 out
  pubkeyEq out commit

@[noinline] def handleRevealVote (ctx progId : Ptr) : SolanaM Unit := do
  let q := ctx + CtxRevealVote.questionRec
  let vr := ctx + CtxRevealVote.voter_recordRec
  let ur := ctx + CtxRevealVote.user_recordRec
  let created ← loadU64 ur UserRecord.f_created_at
  let joined ← loadU64 vr VoterRecord.f_user_record_join_time
  requireA (!(sLt joined created)) errRejoinedAfterCommit
  requireA ((← loadU64 vr VoterRecord.f_revealed) == 0) errAlreadyRevealed
  requireA (sLt (← clockNow) (← loadU64 q Question.f_reveal_end_time)) errRevealPhaseEnded
  let pw ← loadU64 ctx CtxRevealVote.arg_password
  let pwLen ← loadU64 ctx (CtxRevealVote.arg_password + 16)
  let commit ← loadU64 vr VoterRecord.f_commitment
  let m1 ← voteMatches 0x31 pw pwLen commit
  let m2 ← voteMatches 0x32 pw pwLen commit
  let vote : UInt64 := if m1 then 1 else if m2 then 2 else 0
  requireA (vote != 0) errInvalidReveal
  storeU64 vr VoterRecord.f_revealed 1
  storeU64 vr VoterRecord.f_selected_option vote
  let rep ← loadU64 ur UserRecord.f_reputation
  let w : UInt64 := if rep == 0 then 1 else rep
  storeU64 vr VoterRecord.f_vote_weight w
  if vote == 1 then
    storeU64 q Question.f_votes_option_1 (← addChk (← loadU64 q Question.f_votes_option_1) w)
  else
    storeU64 q Question.f_votes_option_2 (← addChk (← loadU64 q Question.f_votes_option_2) w)
  let tr ← addChk (← loadU64 ur UserRecord.f_total_revealed_votes) 1
  storeU64 ur UserRecord.f_total_revealed_votes tr
  let newRep ← calcRep tr (← loadU64 ur UserRecord.f_total_correct_votes)
  storeU64 ur UserRecord.f_reputation newRep
  logNumMsg 1 vote
  logNumMsg 2 newRep

/-- The reward snapshot of `claim_reward` (first claim). -/
@[noinline] def claimSnapshot (q vault feeAcc vbal minBal isTie wo : UInt64) : SolanaM Unit := do
  let avail := satSub vbal minBal
  let fee := (← mulChk avail 2) / 100
  let snapshot := satSub avail fee
  AccountView.setLamports vault (← subChk (← AccountView.lamports vault) fee)
  AccountView.setLamports feeAcc (← addChk (← AccountView.lamports feeAcc) fee)
  storeU64 q Question.f_original_reward avail
  storeU64 q Question.f_snapshot_reward snapshot
  let v1 ← loadU64 q Question.f_votes_option_1
  let v2 ← loadU64 q Question.f_votes_option_2
  let tw ← if isTie == 1 then addChk v1 v2 else pure (if wo == 1 then v1 else v2)
  storeU64 q Question.f_snapshot_total_weight tw
  storeU64 q Question.f_claimed_weight 0
  storeU64 q Question.f_claimed_voters_count 0
  storeU64 q Question.f_claimed_remainder_count 0
  storeU64 q Question.f_total_distributed 0
  storeU64 q Question.f_reward_fee_taken 1
  logNumMsg 3 tw

@[noinline] def logClaimed (share : UInt64) : SolanaM Unit := do
  let buf ← stackAlloc 128
  let o ← litClaimed buf 0
  let o ← fmtU64 buf o share
  let o ← litLamports buf o
  logBuf buf o

@[noinline] def handleClaimReward (ctx progId : Ptr) : SolanaM Unit := do
  let voter ← loadU64 ctx CtxClaimReward.voter
  let vault ← loadU64 ctx CtxClaimReward.vault
  let feeAcc ← loadU64 ctx CtxClaimReward.fee_receiver
  let vr := ctx + CtxClaimReward.voter_recordRec
  let q := ctx + CtxClaimReward.questionRec
  let ur := ctx + CtxClaimReward.user_recordRec
  requireA ((← loadU64 vr VoterRecord.f_claimed) == 0) errAlreadyClaimed
  requireA (← pubkeyEq (AccountView.keyPtr voter) (← loadU64 vr VoterRecord.f_voter)) errNotEligible
  if (← loadU64 q Question.f_winning_option) == 255 then
    let v1 ← loadU64 q Question.f_votes_option_1
    let v2 ← loadU64 q Question.f_votes_option_2
    storeU64 q Question.f_winning_option (if v1 == v2 then 0 else if v1 > v2 then 1 else 2)
  let wo ← loadU64 q Question.f_winning_option
  let isTie := wo == 0
  let sel ← loadU64 vr VoterRecord.f_selected_option
  if !isTie then
    requireA (sel == wo) errNotEligible
  let minBal ← rentMinBalance (← AccountView.dataLen vault)
  let vbal ← AccountView.lamports vault
  if (← loadU64 q Question.f_reward_fee_taken) == 0 then
    claimSnapshot q vault feeAcc vbal minBal (if isTie then 1 else 0) wo
  let vw ← loadU64 vr VoterRecord.f_vote_weight
  let tsr ← loadU64 q Question.f_snapshot_reward
  let tw ← loadU64 q Question.f_snapshot_total_weight
  requireA (tw > 0) errNoEligibleVoters
  let cw ← loadU64 q Question.f_claimed_weight
  let isLast := (← addChk cw vw) == tw
  let base := (← mulChk tsr vw) / tw
  let avail := satSub vbal minBal
  let td ← loadU64 q Question.f_total_distributed
  let share ←
    if isLast then
      pure (minU (satSub tsr td) avail)
    else do
      requireA ((← addChk td base) <= tsr) errInsufficientFunds
      pure (minU base avail)
  storeU64 vr VoterRecord.f_claimed 1
  storeU64 q Question.f_total_distributed (← addChk td share)
  storeU64 q Question.f_claimed_weight (← addChk cw vw)
  storeU64 q Question.f_claimed_voters_count (← addChk (← loadU64 q Question.f_claimed_voters_count) 1)
  storeU64 q Question.f_voter_records_closed (← addChk (← loadU64 q Question.f_voter_records_closed) 1)
  AccountView.setLamports vault (← subChk (← AccountView.lamports vault) share)
  AccountView.setLamports voter (← addChk (← AccountView.lamports voter) share)
  let te ← loadU64 ur UserRecord.f_total_earnings
  let ne := te + share
  requireA (ne >= te) errOverflow
  storeU64 ur UserRecord.f_total_earnings ne
  if !isTie && sel == wo then
    let tc ← addChk (← loadU64 ur UserRecord.f_total_correct_votes) 1
    storeU64 ur UserRecord.f_total_correct_votes tc
    storeU64 ur UserRecord.f_reputation (← calcRep (← loadU64 ur UserRecord.f_total_revealed_votes) tc)
  logClaimed share

@[noinline] def logDrained (amount key : UInt64) : SolanaM Unit := do
  let buf ← stackAlloc 160
  let o ← litUnclaimed buf 0
  let o ← fmtU64 buf o amount
  let o ← litSentTo buf o
  let o ← fmtBase58 buf o key
  logBuf buf o

@[noinline] def handleDrainUnclaimedReward (ctx progId : Ptr) : SolanaM Unit := do
  let vault ← loadU64 ctx CtxDrainUnclaimedReward.vault
  let feeAcc ← loadU64 ctx CtxDrainUnclaimedReward.fee_receiver
  let q := ctx + CtxDrainUnclaimedReward.questionRec
  requireA ((← loadU64 q Question.f_reward_drained) == 0) errAlreadyDrained
  let now ← clockNow
  let committed ← loadU64 q Question.f_committed_voters
  let cet ← loadU64 q Question.f_commit_end_time
  let ret ← loadU64 q Question.f_reveal_end_time
  let v1 ← loadU64 q Question.f_votes_option_1
  let v2 ← loadU64 q Question.f_votes_option_2
  let noCommit := sGe now cet && committed == 0
  let noReveal := sGe now ret && (v1 == 0 && v2 == 0)
  requireA (noCommit || noReveal) errCannotDrainReward
  let rent ← rentMinBalance (← AccountView.dataLen vault)
  let vbal ← AccountView.lamports vault
  let tr := satSub vbal rent
  requireA (tr > 0) errInsufficientFunds
  AccountView.setLamports vault (← subChk (← AccountView.lamports vault) tr)
  AccountView.setLamports feeAcc (← addChk (← AccountView.lamports feeAcc) tr)
  storeU64 q Question.f_reward_drained 1
  logDrained tr (AccountView.keyPtr feeAcc)

@[noinline] def handleReclaimCommitOrLoserRent (ctx progId : Ptr) : SolanaM Unit := do
  let voter ← loadU64 ctx CtxReclaimCommitOrLoserRent.voter
  let vr := ctx + CtxReclaimCommitOrLoserRent.voter_recordRec
  let q := ctx + CtxReclaimCommitOrLoserRent.questionRec
  requireA (sGe (← clockNow) (← loadU64 q Question.f_reveal_end_time)) errRevealPhaseNotOver
  requireA ((← loadU64 vr VoterRecord.f_claimed) == 0) errAlreadyClaimed
  let wo ← loadU64 q Question.f_winning_option
  let sel ← loadU64 vr VoterRecord.f_selected_option
  let revealed ← loadU64 vr VoterRecord.f_revealed
  requireA (revealed == 0 || wo == 0 || sel != wo) errAlreadyEligibleOrWinner
  storeU64 q Question.f_voter_records_closed (← addChk (← loadU64 q Question.f_voter_records_closed) 1)
  let buf ← stackAlloc 160
  let o ← litVoter buf 0
  let o ← fmtBase58 buf o (AccountView.keyPtr voter)
  let o ← litReclaim buf o
  logBuf buf o

end Gen.TruthNet
