/- Handlers of `bootstrap_bond_program`: the instruction bodies, over the context cells of
   Gen.BootstrapBond.Types (accounts, decoded records, arguments). Template generated once. -/
import Gen.BootstrapBond.Types

open LeanSVM
open Sol2Lean

set_option linter.unusedVariables false  -- generated code: contexts and records are passed whole
namespace Gen.BootstrapBond

/-! ### `math.rs` -/

/-- `current_epoch()`: `Clock::get()?.unix_timestamp` floor-divided by `SECONDS_PER_DAY`
    (as `current_epoch_from_timestamp` computes it, an `i64` as its bits). -/
@[noinline] def currentEpoch : SolanaM UInt64 := do
  let ts ← clockUnixTimestamp
  if sNeg ts then
    let t ← subChkI64 ts 86399
    let mag := (0 : UInt64) - t
    return (0 : UInt64) - (mag / 86400)
  else
    return ts / 86400

/-- `checked_pow10` loop: `v * 10^n`, `MathOverflow` on overflow. -/
def pow10Loop (v n : UInt64) : SolanaM UInt64 := do
  if h : n = 0 then return v
  else
    let v2 ← mulOr v 10 (aerr errMathOverflow)
    pow10Loop v2 (n - 1)
termination_by n.toNat
decreasing_by exact fuel_dec h

/-- `min_bond_amount_from_decimals(decimals)`. -/
@[noinline] def minBondAmount (decimals : UInt64) : SolanaM UInt64 := do
  let p ← pow10Loop 1 decimals
  mulOr p 1000 (aerr errMathOverflow)

/-- `a.checked_add(b).ok_or(err)?` on `u128` cells (lo, hi) at `a`, `b`; result at `out`. -/
@[noinline] def add128Or (a b out err : UInt64) : SolanaM Unit := do
  let aLo ← loadU64 a 0
  let aHi ← loadU64 a 8
  let bLo ← loadU64 b 0
  let bHi ← loadU64 b 8
  let lo := aLo + bLo
  let c : UInt64 := if lo < aLo then 1 else 0
  let hi1 := aHi + bHi
  let hi := hi1 + c
  SolanaM.require (!(hi1 < aHi) && !(hi < hi1)) err
  storeU64 out 0 lo
  storeU64 out 8 hi

/-- `a.checked_sub(b).ok_or(err)?` on `u128` cells (lo, hi) at `a`, `b`; result at `out`. -/
@[noinline] def sub128Or (a b out err : UInt64) : SolanaM Unit := do
  let aLo ← loadU64 a 0
  let aHi ← loadU64 a 8
  let bLo ← loadU64 b 0
  let bHi ← loadU64 b 8
  SolanaM.require (!(lt128 aHi aLo bHi bLo)) err
  let borrow : UInt64 := if aLo < bLo then 1 else 0
  storeU64 out 0 (aLo - bLo)
  storeU64 out 8 (aHi - bHi - borrow)

/-- `accrued_rewards(weight, accumulator, precision)` at `out` (all `u128` cells). -/
@[noinline] def accruedRewards (w acc prec out : UInt64) : SolanaM Unit := do
  let prod ← stackAlloc 32
  let wLo ← loadU64 w 0
  let wHi ← loadU64 w 8
  let aLo ← loadU64 acc 0
  let aHi ← loadU64 acc 8
  mul128x128 wHi wLo aHi aLo prod
  let p2 ← loadU64 prod 16
  let p3 ← loadU64 prod 24
  requireA (p2 == 0 && p3 == 0) errMathOverflow
  let pLo ← loadU64 prec 0
  let pHi ← loadU64 prec 8
  requireA (pLo != 0 || pHi != 0) errMathOverflow
  let n0 ← loadU64 prod 0
  let n1 ← loadU64 prod 8
  div128 n1 n0 pHi pLo out

/-- `checked_bps_amount(amount, bps)`. -/
@[noinline] def bpsAmount (amount bps : UInt64) : SolanaM UInt64 := do
  requireA (bps <= 10000) errInvalidBasisPoints
  let p ← stackAlloc 16
  mul64x64 amount bps p
  let q ← stackAlloc 16
  let lo ← loadU64 p 0
  let hi ← loadU64 p 8
  div128 hi lo 0 10000 q
  let qHi ← loadU64 q 8
  requireA (qHi == 0) errMathOverflow
  loadU64 q 0

/-- `decayed_early_exit_penalty_bps(start, maturity, current, max, min)`. -/
@[noinline] def decayedPenalty (start mat cur maxp minp : UInt64) : SolanaM UInt64 := do
  requireA (maxp <= 10000 && minp <= 10000) errInvalidBasisPoints
  requireA (maxp >= minp) errInvalidPenaltyBps
  let dur ← subOrI64 mat start (aerr errMathOverflow)
  requireA (sGt dur 0) errInvalidConfig
  if dur == 1 then
    return maxp
  else
    let ms1 : UInt64 := if mat == 0x8000000000000000 then mat else mat - 1
    let c1 : UInt64 := if sGe cur start then cur else start
    let clamped : UInt64 := if sLe c1 ms1 then c1 else ms1
    let elapsed ← subOrI64 clamped start (aerr errMathOverflow)
    let window ← subOrI64 dur 1 (aerr errMathOverflow)
    let range := maxp - minp
    let eHi : UInt64 := if sNeg elapsed then 0xFFFFFFFFFFFFFFFF else 0
    let prod ← stackAlloc 16
    let ok ← mul64x128Checked range eHi elapsed prod
    requireA ok errMathOverflow
    let wHi : UInt64 := if sNeg window then 0xFFFFFFFFFFFFFFFF else 0
    requireA (window != 0 || wHi != 0) errMathOverflow
    let q ← stackAlloc 16
    let n0 ← loadU64 prod 0
    let n1 ← loadU64 prod 8
    div128 n1 n0 wHi window q
    let qLo ← loadU64 q 0
    let qHi ← loadU64 q 8
    requireA (qHi == 0 && qLo <= maxp) errMathOverflow
    return maxp - qLo

/-! ### Epoch buckets (`instructions/mod.rs`) -/

/-- `find_program_address([EPOCH_BUCKET_SEED, epoch.to_le_bytes()])`. `sd` is 128 bytes:
    seeds [0, 48), literal [48, 64), epoch [64, 72), bump [72, 80), address [80, 112). -/
@[noinline] def bucketPda (progId epoch sd : UInt64) : SolanaM UInt8 := do
  storeU64 sd 48 0x75622d68636f7065
  storeU64 sd 56 0x0000000074656b63
  storeU64 sd 64 epoch
  seedAt sd 0 (sd + 48) 12
  seedAt sd 1 (sd + 64) 8
  findPda sd 2 progId (sd + 80)

/-- `EpochBucket::try_deserialize` of the account's data into the record `bk`. -/
@[noinline] def bucketDeser (bucket bk : UInt64) : SolanaM Unit := do
  let len ← AccountView.dataLen bucket
  requireA (len >= 8) AErr.accountDiscriminatorNotFound
  let d ← AccountView.readDataU64 bucket 0
  requireA (d == acctEpochBucket) AErr.accountDiscriminatorMismatch
  EpochBucket.loadAcc bucket bk

/-- The creation branch of `load_or_create_epoch_bucket`. -/
@[noinline] def createBucket (bucket payer sys progId epoch bump sd bk : UInt64) : SolanaM Unit := do
  storeU8 sd 72 bump.toUInt8
  seedAt sd 2 (sd + 72) 1
  let signer ← stackAlloc 16
  signerAt signer sd 3
  let lamports ← rentMinBalance 66
  sysCreateAccount sys payer bucket lamports 66 progId signer 1
  storeU64 bk 0 epoch
  storeU64 bk 8 0
  storeU64 bk 16 0
  storeU64 bk 24 0
  storeU64 bk 32 0
  storeU64 bk 40 0
  storeU64 bk 48 0
  storeU64 bk 56 0
  storeU64 bk 64 bump
  EpochBucket.exit bucket bk

/-- `load_or_create_epoch_bucket(bucket, payer, system_program, program_id, epoch)` into `bk`. -/
@[noinline] def loadOrCreateBucket (bucket payer sys progId epoch bk : UInt64) : SolanaM Unit := do
  let sd ← stackAlloc 128
  let bump ← bucketPda progId epoch sd
  requireA (← pubkeyEq (AccountView.keyPtr bucket) (sd + 80)) errEpochBucketMismatch
  let len ← AccountView.dataLen bucket
  if len == 0 then
    createBucket bucket payer sys progId epoch bump.toUInt64 sd bk
  else
    requireA (← pubkeyEq (AccountView.ownerPtr bucket) progId) errInvalidPda
  bucketDeser bucket bk
  let e ← loadU64 bk 0
  requireA (e == epoch) errEpochBucketMismatch

/-- `load_epoch_bucket(bucket, program_id, epoch)` into `bk`. -/
@[noinline] def loadBucket (bucket progId epoch bk : UInt64) : SolanaM Unit := do
  let sd ← stackAlloc 128
  let _ ← bucketPda progId epoch sd
  requireA (← pubkeyEq (AccountView.keyPtr bucket) (sd + 80)) errEpochBucketMismatch
  let len ← AccountView.dataLen bucket
  requireA (len != 0) errEpochBucketNotProcessed
  requireA (← pubkeyEq (AccountView.ownerPtr bucket) progId) errInvalidPda
  bucketDeser bucket bk
  let e ← loadU64 bk 0
  requireA (e == epoch) errEpochBucketMismatch

/-- `mark_reward_eligible(bond, activation_bucket, program_id, reward_precision)`. -/
@[noinline] def markRewardEligible (bd bucket progId prec : UInt64) : SolanaM Unit := do
  let el ← loadU64 bd Bond.f_reward_eligible
  if el != 0 then pure ()
  else
    let bk ← stackAlloc 72
    let act ← loadU64 bd Bond.f_activation_epoch
    loadBucket bucket progId act bk
    let pr ← loadU64 bk EpochBucket.f_processed
    requireA (pr != 0) errEpochBucketNotProcessed
    accruedRewards (bd + Bond.f_initial_weight) (bk + EpochBucket.f_reward_per_weight_at_epoch) prec
      (bd + Bond.f_reward_debt)
    storeU64 bd Bond.f_reward_eligible 1

/-- `transfer_from_vault(token_program, mint, decimals, from, to, vault_authority, bump, amount)`. -/
@[noinline] def transferFromVault (tok mint src dst auth bump amount : UInt64) : SolanaM Unit := do
  if amount == 0 then pure ()
  else
    let sd ← stackAlloc 56
    storeU64 sd 32 0x75612d746c756176
    storeU64 sd 40 0x00797469726f6874
    storeU8 sd 48 bump.toUInt8
    seedAt sd 0 (sd + 32) 15
    seedAt sd 1 (sd + 48) 1
    let signer ← stackAlloc 16
    signerAt signer sd 2
    let dec ← mintDecimals mint
    tokTransferChecked tok src mint dst auth amount dec signer 1

/-- `claimed_rewards += pending` after the transfer of a positive `pending`. -/
@[noinline] def payPending (bd pending vaultAmt tok mint rewardVault dest vaultAuth bump : UInt64) :
    SolanaM Unit := do
  requireA (vaultAmt >= pending) errRewardVaultInsufficient
  transferFromVault tok mint rewardVault dest vaultAuth bump pending
  let cr ← loadU64 bd Bond.f_claimed_rewards
  let c ← addOr cr pending (aerr errMathOverflow)
  storeU64 bd Bond.f_claimed_rewards c

/-- `settle_rewards_at_accumulator(bond, accumulator, precision, reward_vault_amount, …)`. -/
@[noinline] def settleRewards (bd acc prec vaultAmt tok mint rewardVault dest vaultAuth bump : UInt64) :
    SolanaM Unit := do
  let newDebt ← stackAlloc 16
  accruedRewards (bd + Bond.f_initial_weight) acc prec newDebt
  let pend ← stackAlloc 16
  sub128Or newDebt (bd + Bond.f_reward_debt) pend (aerr errMathOverflow)
  let pHi ← loadU64 pend 8
  requireA (pHi == 0) errPendingRewardsOverflow
  let pending ← loadU64 pend 0
  if pending != 0 then
    payPending bd pending vaultAmt tok mint rewardVault dest vaultAuth bump
  let d0 ← loadU64 newDebt 0
  let d1 ← loadU64 newDebt 8
  storeU64 bd Bond.f_reward_debt d0
  storeU64 bd (Bond.f_reward_debt + 8) d1

/-- The accumulator a matured bond settles at: the maturity bucket's snapshot, with the
    accounting and processing checks (`claim_rewards`, `settle_mature_bond`, `withdraw_mature`). -/
@[noinline] def matureAccumulator (cfg mb progId mat acc : UInt64) : SolanaM Unit := do
  let cae ← loadU64 cfg Config.f_current_accounting_epoch
  requireA (sGe cae mat) errAccountingNotCurrent
  let bk ← stackAlloc 72
  loadBucket mb progId mat bk
  let pr ← loadU64 bk EpochBucket.f_processed
  requireA (pr != 0) errEpochBucketNotProcessed
  let r0 ← loadU64 bk EpochBucket.f_reward_per_weight_at_epoch
  let r1 ← loadU64 bk (EpochBucket.f_reward_per_weight_at_epoch + 8)
  storeU64 acc 0 r0
  storeU64 acc 8 r1

/-- Copy the config's live accumulator to `acc`. -/
@[noinline] def configAccumulator (cfg acc : UInt64) : SolanaM Unit := do
  let r0 ← loadU64 cfg Config.f_reward_per_weight_accumulator
  let r1 ← loadU64 cfg (Config.f_reward_per_weight_accumulator + 8)
  storeU64 acc 0 r0
  storeU64 acc 8 r1

/-- `finalize_withdrawal` (also the tail of `settle_mature_bond`). -/
@[noinline] def finalizeWithdrawal (bd us cfg status : UInt64) : SolanaM Unit := do
  storeU64 bd Bond.f_status status
  let abc ← loadU64 us UserState.f_active_bond_count
  requireA (abc != 0) errMathOverflow
  storeU64 us UserState.f_active_bond_count (abc - 1)
  let tab ← loadU64 cfg Config.f_total_active_bonds
  let tab2 ← subOr tab 1 (aerr errMathOverflow)
  storeU64 cfg Config.f_total_active_bonds tab2
  let tpb ← loadU64 cfg Config.f_total_principal_bonded
  let amt ← loadU64 bd Bond.f_amount_base_units
  let tpb2 ← subOr tpb amt (aerr errMathOverflow)
  storeU64 cfg Config.f_total_principal_bonded tpb2

/-! ### Handlers -/

@[noinline] def handleInitializeConfig (ctx progId : Ptr) : SolanaM Unit := do
  let cfg := ctx + CtxInitializeConfig.configRec
  let mint ← loadU64 ctx CtxInitializeConfig.bootstrap_token_mint
  let dec ← mintDecimals mint
  let minAmt ← minBondAmount dec.toUInt64
  let auth ← loadU64 ctx CtxInitializeConfig.authority
  let tok ← loadU64 ctx CtxInitializeConfig.token_program
  let pv ← loadU64 ctx CtxInitializeConfig.principal_vault
  let rv ← loadU64 ctx CtxInitializeConfig.reward_vault
  let tv ← loadU64 ctx CtxInitializeConfig.treasury_vault
  let vaBump ← loadU64 ctx CtxInitializeConfig.bump_vault_authority
  let cfgBump ← loadU64 ctx CtxInitializeConfig.bump_config
  storeU64 cfg Config.f_authority (AccountView.keyPtr auth)
  storeU64 cfg Config.f_bootstrap_token_mint (AccountView.keyPtr mint)
  storeU64 cfg Config.f_bootstrap_token_program (AccountView.keyPtr tok)
  storeU64 cfg Config.f_vault_authority_bump vaBump
  storeU64 cfg Config.f_config_bump cfgBump
  storeU64 cfg Config.f_principal_vault (AccountView.keyPtr pv)
  storeU64 cfg Config.f_reward_vault (AccountView.keyPtr rv)
  storeU64 cfg Config.f_treasury_vault (AccountView.keyPtr tv)
  storeU64 cfg Config.f_min_bond_amount_base_units minAmt
  storeU64 cfg Config.f_min_duration_days 1
  storeU64 cfg Config.f_max_duration_days 365
  storeU64 cfg Config.f_max_active_bonds_per_wallet 64
  storeU64 cfg Config.f_max_early_exit_penalty_bps 4000
  storeU64 cfg Config.f_min_early_exit_penalty_bps 1000
  storeU64 cfg Config.f_treasury_daily_reward_bps 19
  storeU64 cfg Config.f_reward_activation_delay_epochs 1
  storeU64 cfg Config.f_reward_precision 1000000000000
  storeU64 cfg (Config.f_reward_precision + 8) 0
  let now ← currentEpoch
  storeU64 cfg Config.f_current_accounting_epoch now
  storeU64 cfg Config.f_total_reward_weight 0
  storeU64 cfg (Config.f_total_reward_weight + 8) 0
  storeU64 cfg Config.f_total_principal_bonded 0
  storeU64 cfg Config.f_total_active_bonds 0
  storeU64 cfg Config.f_undistributed_rewards 0
  storeU64 cfg Config.f_reward_per_weight_accumulator 0
  storeU64 cfg (Config.f_reward_per_weight_accumulator + 8) 0
  storeU64 cfg Config.f_paused 0
  storeU64 cfg Config.f_version 1

@[noinline] def handleSetPause (ctx progId : Ptr) : SolanaM Unit := do
  let cfg := ctx + CtxSetPause.configRec
  let p ← loadU64 ctx CtxSetPause.arg_paused
  storeU64 cfg Config.f_paused p

@[noinline] def handleMigrateTreasuryDripRate (ctx progId : Ptr) : SolanaM Unit := do
  let cfg := ctx + CtxMigrateTreasuryDripRate.configRec
  let bps ← loadU64 cfg Config.f_treasury_daily_reward_bps
  requireA (bps == 5) errTreasuryDripRateMigrationNotNeeded
  storeU64 cfg Config.f_treasury_daily_reward_bps 19

/-- `user_state` fields on its first use (`init_if_needed` created it). -/
@[noinline] def initUserState (us ownerKey now bump : UInt64) : SolanaM Unit := do
  storeU64 us UserState.f_owner ownerKey
  storeU64 us UserState.f_active_bond_count 0
  storeU64 us UserState.f_next_bond_id 0
  storeU64 us UserState.f_created_at_epoch now
  storeU64 us UserState.f_bump bump

/-- `create_bond`, `activation_epoch == maturity_epoch`: one bucket. -/
@[noinline] def createBondOneBucket (ab mb owner sys progId epoch w : UInt64) : SolanaM Unit := do
  let bk ← stackAlloc 72
  loadOrCreateBucket ab owner sys progId epoch bk
  requireA (← pubkeyEq (AccountView.keyPtr ab) (AccountView.keyPtr mb)) errEpochBucketMismatch
  let pr ← loadU64 bk EpochBucket.f_processed
  requireA (pr == 0) errEpochBucketAlreadyProcessed
  add128Or (bk + EpochBucket.f_weight_to_activate) w (bk + EpochBucket.f_weight_to_activate)
    (aerr errMathOverflow)
  add128Or (bk + EpochBucket.f_weight_to_expire) w (bk + EpochBucket.f_weight_to_expire)
    (aerr errMathOverflow)
  EpochBucket.exit ab bk

/-- `create_bond`, distinct activation and maturity buckets. -/
@[noinline] def createBondTwoBuckets (ab mb owner sys progId act mat w : UInt64) : SolanaM Unit := do
  let bk ← stackAlloc 72
  loadOrCreateBucket ab owner sys progId act bk
  let pr ← loadU64 bk EpochBucket.f_processed
  requireA (pr == 0) errEpochBucketAlreadyProcessed
  add128Or (bk + EpochBucket.f_weight_to_activate) w (bk + EpochBucket.f_weight_to_activate)
    (aerr errMathOverflow)
  EpochBucket.exit ab bk
  let bk2 ← stackAlloc 72
  loadOrCreateBucket mb owner sys progId mat bk2
  let pr2 ← loadU64 bk2 EpochBucket.f_processed
  requireA (pr2 == 0) errEpochBucketAlreadyProcessed
  add128Or (bk2 + EpochBucket.f_weight_to_expire) w (bk2 + EpochBucket.f_weight_to_expire)
    (aerr errMathOverflow)
  EpochBucket.exit mb bk2

/-- The bond's fields, after the principal transfer. -/
@[noinline] def fillBond (bd cfg ownerKey bondId amount now act mat duration w bump : UInt64) :
    SolanaM Unit := do
  let maxp ← loadU64 cfg Config.f_max_early_exit_penalty_bps
  let minp ← loadU64 cfg Config.f_min_early_exit_penalty_bps
  let w0 ← loadU64 w 0
  let w1 ← loadU64 w 8
  storeU64 bd Bond.f_owner ownerKey
  storeU64 bd Bond.f_bond_id bondId
  storeU64 bd Bond.f_amount_base_units amount
  storeU64 bd Bond.f_start_epoch now
  storeU64 bd Bond.f_activation_epoch act
  storeU64 bd Bond.f_maturity_epoch mat
  storeU64 bd Bond.f_duration_days duration
  storeU64 bd Bond.f_max_early_exit_penalty_bps maxp
  storeU64 bd Bond.f_min_early_exit_penalty_bps minp
  storeU64 bd Bond.f_formula_version 1
  storeU64 bd Bond.f_initial_weight w0
  storeU64 bd (Bond.f_initial_weight + 8) w1
  storeU64 bd Bond.f_reward_debt 0
  storeU64 bd (Bond.f_reward_debt + 8) 0
  storeU64 bd Bond.f_claimed_rewards 0
  storeU64 bd Bond.f_reward_eligible 0
  storeU64 bd Bond.f_status 0
  storeU64 bd Bond.f_bump bump

@[noinline] def handleCreateBond (ctx progId : Ptr) : SolanaM Unit := do
  let cfg := ctx + CtxCreateBond.configRec
  let us := ctx + CtxCreateBond.user_stateRec
  let bd := ctx + CtxCreateBond.bondRec
  let amount ← loadU64 ctx CtxCreateBond.arg_amount_base_units
  let duration ← loadU64 ctx CtxCreateBond.arg_duration_days
  let paused ← loadU64 cfg Config.f_paused
  requireA (paused == 0) errProgramPaused
  let minAmt ← loadU64 cfg Config.f_min_bond_amount_base_units
  requireA (amount >= minAmt) errBondAmountTooSmall
  let minD ← loadU64 cfg Config.f_min_duration_days
  requireA (duration >= minD) errDurationTooShort
  let maxD ← loadU64 cfg Config.f_max_duration_days
  requireA (duration <= maxD) errDurationTooLong
  let uta ← loadU64 ctx CtxCreateBond.user_token_account
  let bal ← tokAmount uta
  requireA (bal >= amount) errInsufficientTokenBalance
  let now ← currentEpoch
  let owner ← loadU64 ctx CtxCreateBond.owner
  let ownerKey := AccountView.keyPtr owner
  let usOwner ← loadU64 us UserState.f_owner
  let fresh ← isSystemKey usOwner
  let usBump ← loadU64 ctx CtxCreateBond.bump_user_state
  if fresh then
    initUserState us ownerKey now usBump
  let usOwner2 ← loadU64 us UserState.f_owner
  requireA (← pubkeyEq usOwner2 ownerKey) errInvalidUserStateOwner
  let abc ← loadU64 us UserState.f_active_bond_count
  let maxB ← loadU64 cfg Config.f_max_active_bonds_per_wallet
  requireA (abc < maxB) errTooManyActiveBonds
  let bondId ← loadU64 us UserState.f_next_bond_id
  let delay ← loadU64 cfg Config.f_reward_activation_delay_epochs
  let act ← addOrI64 now delay (aerr errMathOverflow)
  let mat ← addOrI64 now duration (aerr errMathOverflow)
  let sq ← isqrt128 0 duration
  let w ← stackAlloc 16
  mul64x64 amount sq w
  let tok ← loadU64 ctx CtxCreateBond.token_program
  let mint ← loadU64 ctx CtxCreateBond.bootstrap_token_mint
  let pv ← loadU64 ctx CtxCreateBond.principal_vault
  let dec ← mintDecimals mint
  tokTransferChecked tok uta mint pv owner amount dec 0 0
  let bondBump ← loadU64 ctx CtxCreateBond.bump_bond
  fillBond bd cfg ownerKey bondId amount now act mat duration w bondBump
  requireA (abc < 0xFFFF) errMathOverflow
  storeU64 us UserState.f_active_bond_count (abc + 1)
  let nb ← addOr bondId 1 (aerr errMathOverflow)
  storeU64 us UserState.f_next_bond_id nb
  let tpb ← loadU64 cfg Config.f_total_principal_bonded
  let tpb2 ← addOr tpb amount (aerr errMathOverflow)
  storeU64 cfg Config.f_total_principal_bonded tpb2
  let tab ← loadU64 cfg Config.f_total_active_bonds
  let tab2 ← addOr tab 1 (aerr errMathOverflow)
  storeU64 cfg Config.f_total_active_bonds tab2
  let ab ← loadU64 ctx CtxCreateBond.activation_bucket
  let mb ← loadU64 ctx CtxCreateBond.maturity_bucket
  let sys ← loadU64 ctx CtxCreateBond.system_program
  if act == mat then
    createBondOneBucket ab mb owner sys progId act w
  else
    createBondTwoBuckets ab mb owner sys progId act mat w

@[noinline] def handleActivateBond (ctx progId : Ptr) : SolanaM Unit := do
  let now ← currentEpoch
  let cfg := ctx + CtxActivateBond.configRec
  let bd := ctx + CtxActivateBond.bondRec
  let st ← loadU64 bd Bond.f_status
  requireA (st == 0) errInvalidBondStatus
  let act ← loadU64 bd Bond.f_activation_epoch
  requireA (sGe now act) errBondNotRewardEligible
  let mat ← loadU64 bd Bond.f_maturity_epoch
  requireA (sLt now mat) errBondNotRewardEligible
  let el ← loadU64 bd Bond.f_reward_eligible
  requireA (el == 0) errBondAlreadyRewardEligible
  let cae ← loadU64 cfg Config.f_current_accounting_epoch
  requireA (sGe cae act) errAccountingNotCurrent
  let ab ← loadU64 ctx CtxActivateBond.activation_bucket
  markRewardEligible bd ab progId (cfg + Config.f_reward_precision)

@[noinline] def handleBootstrapTreasury (ctx progId : Ptr) : SolanaM Unit := do
  let amount ← loadU64 ctx CtxBootstrapTreasury.arg_amount_base_units
  requireA (amount > 0) errInvalidAmount
  let cta ← loadU64 ctx CtxBootstrapTreasury.contributor_token_account
  let bal ← tokAmount cta
  requireA (bal >= amount) errInsufficientTokenBalance
  let tok ← loadU64 ctx CtxBootstrapTreasury.token_program
  let mint ← loadU64 ctx CtxBootstrapTreasury.bootstrap_token_mint
  let tv ← loadU64 ctx CtxBootstrapTreasury.treasury_vault
  let contributor ← loadU64 ctx CtxBootstrapTreasury.contributor
  let dec ← mintDecimals mint
  tokTransferChecked tok cta mint tv contributor amount dec 0 0

/-- `flush_epoch`: the treasury drip (`treasury_drip > 0`). -/
@[noinline] def flushDrip (ctx cfg drip : UInt64) : SolanaM Unit := do
  let tok ← loadU64 ctx CtxFlushEpoch.token_program
  let mint ← loadU64 ctx CtxFlushEpoch.bootstrap_token_mint
  let tv ← loadU64 ctx CtxFlushEpoch.treasury_vault
  let rv ← loadU64 ctx CtxFlushEpoch.reward_vault
  let va ← loadU64 ctx CtxFlushEpoch.vault_authority
  let bump ← loadU64 cfg Config.f_vault_authority_bump
  transferFromVault tok mint tv rv va bump drip
  let und ← loadU64 cfg Config.f_undistributed_rewards
  let und2 ← addOr und drip (aerr errMathOverflow)
  storeU64 cfg Config.f_undistributed_rewards und2

/-- `flush_epoch`: distribute the undistributed rewards over the reward weight. -/
@[noinline] def flushDistribute (cfg : UInt64) : SolanaM Unit := do
  let und ← loadU64 cfg Config.f_undistributed_rewards
  let tLo ← loadU64 cfg Config.f_total_reward_weight
  let tHi ← loadU64 cfg (Config.f_total_reward_weight + 8)
  if und != 0 && (tLo != 0 || tHi != 0) then
    let pLo ← loadU64 cfg Config.f_reward_precision
    let pHi ← loadU64 cfg (Config.f_reward_precision + 8)
    let prod ← stackAlloc 16
    let ok ← mul64x128Checked und pHi pLo prod
    requireA ok errMathOverflow
    let delta ← stackAlloc 16
    let n0 ← loadU64 prod 0
    let n1 ← loadU64 prod 8
    div128 n1 n0 tHi tLo delta
    add128Or (cfg + Config.f_reward_per_weight_accumulator) delta
      (cfg + Config.f_reward_per_weight_accumulator) (aerr errMathOverflow)
    storeU64 cfg Config.f_undistributed_rewards 0
  else
    pure ()

@[noinline] def handleFlushEpoch (ctx progId : Ptr) : SolanaM Unit := do
  let now ← currentEpoch
  let cfg := ctx + CtxFlushEpoch.configRec
  let cae ← loadU64 cfg Config.f_current_accounting_epoch
  requireA (sLt cae now) errAccountingAlreadyCurrent
  let next ← addOrI64 cae 1 (aerr errMathOverflow)
  let eb ← loadU64 ctx CtxFlushEpoch.epoch_bucket
  let payer ← loadU64 ctx CtxFlushEpoch.payer
  let sys ← loadU64 ctx CtxFlushEpoch.system_program
  let bk ← stackAlloc 72
  loadOrCreateBucket eb payer sys progId next bk
  let pr ← loadU64 bk EpochBucket.f_processed
  requireA (pr == 0) errEpochBucketAlreadyProcessed
  let trw := cfg + Config.f_total_reward_weight
  add128Or trw (bk + EpochBucket.f_weight_to_activate) trw (aerr errMathOverflow)
  sub128Or trw (bk + EpochBucket.f_weight_to_expire) trw (aerr errInvalidWeightState)
  let r0 ← loadU64 cfg Config.f_reward_per_weight_accumulator
  let r1 ← loadU64 cfg (Config.f_reward_per_weight_accumulator + 8)
  storeU64 bk EpochBucket.f_reward_per_weight_at_epoch r0
  storeU64 bk (EpochBucket.f_reward_per_weight_at_epoch + 8) r1
  storeU64 bk EpochBucket.f_processed 1
  storeU64 cfg Config.f_current_accounting_epoch next
  let tv ← loadU64 ctx CtxFlushEpoch.treasury_vault
  let tvAmt ← tokAmount tv
  let bps ← loadU64 cfg Config.f_treasury_daily_reward_bps
  let drip ← bpsAmount tvAmt bps
  if drip != 0 then
    flushDrip ctx cfg drip
  flushDistribute cfg
  EpochBucket.exit eb bk

@[noinline] def handleClaimRewards (ctx progId : Ptr) : SolanaM Unit := do
  let now ← currentEpoch
  let cfg := ctx + CtxClaimRewards.configRec
  let bd := ctx + CtxClaimRewards.bondRec
  let st ← loadU64 bd Bond.f_status
  requireA (st == 0) errInvalidBondStatus
  let act ← loadU64 bd Bond.f_activation_epoch
  requireA (sGe now act) errBondNotRewardEligible
  let ab ← loadU64 ctx CtxClaimRewards.activation_bucket
  markRewardEligible bd ab progId (cfg + Config.f_reward_precision)
  let acc ← stackAlloc 16
  let mat ← loadU64 bd Bond.f_maturity_epoch
  let mb ← loadU64 ctx CtxClaimRewards.maturity_bucket
  if sGe now mat then
    matureAccumulator cfg mb progId mat acc
  else
    configAccumulator cfg acc
  let rv ← loadU64 ctx CtxClaimRewards.reward_vault
  let rvAmt ← tokAmount rv
  let tok ← loadU64 ctx CtxClaimRewards.token_program
  let mint ← loadU64 ctx CtxClaimRewards.bootstrap_token_mint
  let dest ← loadU64 ctx CtxClaimRewards.destination
  let va ← loadU64 ctx CtxClaimRewards.vault_authority
  let bump ← loadU64 cfg Config.f_vault_authority_bump
  settleRewards bd acc (cfg + Config.f_reward_precision) rvAmt tok mint rv dest va bump

@[noinline] def handleSettleMatureBond (ctx progId : Ptr) : SolanaM Unit := do
  let now ← currentEpoch
  let cfg := ctx + CtxSettleMatureBond.configRec
  let us := ctx + CtxSettleMatureBond.user_stateRec
  let bd := ctx + CtxSettleMatureBond.bondRec
  let st ← loadU64 bd Bond.f_status
  requireA (st == 0) errInvalidBondStatus
  let mat ← loadU64 bd Bond.f_maturity_epoch
  requireA (sGe now mat) errBondNotMature
  let acc ← stackAlloc 16
  let mb ← loadU64 ctx CtxSettleMatureBond.maturity_bucket
  matureAccumulator cfg mb progId mat acc
  let ab ← loadU64 ctx CtxSettleMatureBond.activation_bucket
  markRewardEligible bd ab progId (cfg + Config.f_reward_precision)
  let rv ← loadU64 ctx CtxSettleMatureBond.reward_vault
  let rvAmt ← tokAmount rv
  let tok ← loadU64 ctx CtxSettleMatureBond.token_program
  let mint ← loadU64 ctx CtxSettleMatureBond.bootstrap_token_mint
  let dest ← loadU64 ctx CtxSettleMatureBond.destination
  let va ← loadU64 ctx CtxSettleMatureBond.vault_authority
  let pv ← loadU64 ctx CtxSettleMatureBond.principal_vault
  let bump ← loadU64 cfg Config.f_vault_authority_bump
  settleRewards bd acc (cfg + Config.f_reward_precision) rvAmt tok mint rv dest va bump
  let amt ← loadU64 bd Bond.f_amount_base_units
  transferFromVault tok mint pv dest va bump amt
  finalizeWithdrawal bd us cfg 2

/-- `withdraw_mature`. -/
@[noinline] def withdrawMature (ctx progId : Ptr) : SolanaM Unit := do
  let cfg := ctx + CtxWithdrawBond.configRec
  let us := ctx + CtxWithdrawBond.user_stateRec
  let bd := ctx + CtxWithdrawBond.bondRec
  let mat ← loadU64 bd Bond.f_maturity_epoch
  let acc ← stackAlloc 16
  let mb ← loadU64 ctx CtxWithdrawBond.maturity_bucket
  matureAccumulator cfg mb progId mat acc
  let ab ← loadU64 ctx CtxWithdrawBond.activation_bucket
  markRewardEligible bd ab progId (cfg + Config.f_reward_precision)
  let rv ← loadU64 ctx CtxWithdrawBond.reward_vault
  let rvAmt ← tokAmount rv
  let tok ← loadU64 ctx CtxWithdrawBond.token_program
  let mint ← loadU64 ctx CtxWithdrawBond.bootstrap_token_mint
  let dest ← loadU64 ctx CtxWithdrawBond.destination
  let va ← loadU64 ctx CtxWithdrawBond.vault_authority
  let pv ← loadU64 ctx CtxWithdrawBond.principal_vault
  let bump ← loadU64 cfg Config.f_vault_authority_bump
  settleRewards bd acc (cfg + Config.f_reward_precision) rvAmt tok mint rv dest va bump
  let amt ← loadU64 bd Bond.f_amount_base_units
  transferFromVault tok mint pv dest va bump amt
  finalizeWithdrawal bd us cfg 2

/-- `withdraw_early`, `now_epoch >= activation_epoch`: mark eligible, settle at the live accumulator. -/
@[noinline] def earlySettle (ctx progId : Ptr) : SolanaM Unit := do
  let cfg := ctx + CtxWithdrawBond.configRec
  let bd := ctx + CtxWithdrawBond.bondRec
  let ab ← loadU64 ctx CtxWithdrawBond.activation_bucket
  markRewardEligible bd ab progId (cfg + Config.f_reward_precision)
  let rv ← loadU64 ctx CtxWithdrawBond.reward_vault
  let rvAmt ← tokAmount rv
  let tok ← loadU64 ctx CtxWithdrawBond.token_program
  let mint ← loadU64 ctx CtxWithdrawBond.bootstrap_token_mint
  let dest ← loadU64 ctx CtxWithdrawBond.destination
  let va ← loadU64 ctx CtxWithdrawBond.vault_authority
  let bump ← loadU64 cfg Config.f_vault_authority_bump
  settleRewards bd (cfg + Config.f_reward_per_weight_accumulator) (cfg + Config.f_reward_precision)
    rvAmt tok mint rv dest va bump

/-- Remove `w` from the maturity bucket's `weight_to_expire`. -/
@[noinline] def removeMaturityWeight (mb progId mat w : UInt64) : SolanaM Unit := do
  let bk ← stackAlloc 72
  loadBucket mb progId mat bk
  let pr ← loadU64 bk EpochBucket.f_processed
  requireA (pr == 0) errEpochBucketAlreadyProcessed
  sub128Or (bk + EpochBucket.f_weight_to_expire) w (bk + EpochBucket.f_weight_to_expire)
    (aerr errInvalidWeightState)
  EpochBucket.exit mb bk

/-- `remove_early_exit_weight`, before activation, one bucket. -/
@[noinline] def removeOneBucket (ab progId act w : UInt64) : SolanaM Unit := do
  let bk ← stackAlloc 72
  loadBucket ab progId act bk
  let pr ← loadU64 bk EpochBucket.f_processed
  requireA (pr == 0) errEpochBucketAlreadyProcessed
  sub128Or (bk + EpochBucket.f_weight_to_activate) w (bk + EpochBucket.f_weight_to_activate)
    (aerr errInvalidWeightState)
  sub128Or (bk + EpochBucket.f_weight_to_expire) w (bk + EpochBucket.f_weight_to_expire)
    (aerr errInvalidWeightState)
  EpochBucket.exit ab bk

/-- `remove_early_exit_weight`, before activation, two buckets. -/
@[noinline] def removeTwoBuckets (ab mb progId act mat w : UInt64) : SolanaM Unit := do
  let bk ← stackAlloc 72
  loadBucket ab progId act bk
  let pr ← loadU64 bk EpochBucket.f_processed
  requireA (pr == 0) errEpochBucketAlreadyProcessed
  sub128Or (bk + EpochBucket.f_weight_to_activate) w (bk + EpochBucket.f_weight_to_activate)
    (aerr errInvalidWeightState)
  EpochBucket.exit ab bk
  removeMaturityWeight mb progId mat w

/-- `remove_early_exit_weight`, after activation. -/
@[noinline] def removeActiveWeight (cfg mb progId mat w : UInt64) : SolanaM Unit := do
  let trw := cfg + Config.f_total_reward_weight
  sub128Or trw w trw (aerr errInvalidWeightState)
  removeMaturityWeight mb progId mat w

/-- `remove_early_exit_weight`. -/
@[noinline] def removeEarlyExitWeight (ctx progId now : UInt64) : SolanaM Unit := do
  let cfg := ctx + CtxWithdrawBond.configRec
  let bd := ctx + CtxWithdrawBond.bondRec
  let w := bd + Bond.f_initial_weight
  let act ← loadU64 bd Bond.f_activation_epoch
  let mat ← loadU64 bd Bond.f_maturity_epoch
  let ab ← loadU64 ctx CtxWithdrawBond.activation_bucket
  let mb ← loadU64 ctx CtxWithdrawBond.maturity_bucket
  if sLt now act then
    if act == mat then
      removeOneBucket ab progId act w
    else
      removeTwoBuckets ab mb progId act mat w
  else
    removeActiveWeight cfg mb progId mat w

/-- `withdraw_early`. -/
@[noinline] def withdrawEarly (ctx progId now : UInt64) : SolanaM Unit := do
  let cfg := ctx + CtxWithdrawBond.configRec
  let us := ctx + CtxWithdrawBond.user_stateRec
  let bd := ctx + CtxWithdrawBond.bondRec
  let cae ← loadU64 cfg Config.f_current_accounting_epoch
  requireA (sGe cae now) errAccountingNotCurrent
  let act ← loadU64 bd Bond.f_activation_epoch
  if sGe now act then
    earlySettle ctx progId
  removeEarlyExitWeight ctx progId now
  let start ← loadU64 bd Bond.f_start_epoch
  let mat ← loadU64 bd Bond.f_maturity_epoch
  let maxp ← loadU64 bd Bond.f_max_early_exit_penalty_bps
  let minp ← loadU64 bd Bond.f_min_early_exit_penalty_bps
  let pen ← decayedPenalty start mat now maxp minp
  let amt ← loadU64 bd Bond.f_amount_base_units
  let slashed ← bpsAmount amt pen
  let userReturn ← subOr amt slashed (aerr errMathOverflow)
  let tok ← loadU64 ctx CtxWithdrawBond.token_program
  let mint ← loadU64 ctx CtxWithdrawBond.bootstrap_token_mint
  let dest ← loadU64 ctx CtxWithdrawBond.destination
  let va ← loadU64 ctx CtxWithdrawBond.vault_authority
  let pv ← loadU64 ctx CtxWithdrawBond.principal_vault
  let tv ← loadU64 ctx CtxWithdrawBond.treasury_vault
  let bump ← loadU64 cfg Config.f_vault_authority_bump
  transferFromVault tok mint pv dest va bump userReturn
  transferFromVault tok mint pv tv va bump slashed
  finalizeWithdrawal bd us cfg 3

@[noinline] def handleWithdrawBond (ctx progId : Ptr) : SolanaM Unit := do
  let now ← currentEpoch
  let bd := ctx + CtxWithdrawBond.bondRec
  let st ← loadU64 bd Bond.f_status
  requireA (st == 0) errInvalidBondStatus
  let mat ← loadU64 bd Bond.f_maturity_epoch
  if sGe now mat then
    withdrawMature ctx progId
  else
    withdrawEarly ctx progId now

end Gen.BootstrapBond
