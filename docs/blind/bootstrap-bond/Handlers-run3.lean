/- Handlers of `bootstrap_bond_program`: the instruction bodies, over the context cells of
   Gen.BootstrapBond.Types (accounts, decoded records, arguments). Template generated once. -/
import Gen.BootstrapBond.Types

open LeanSVM
open Sol2Lean

set_option linter.unusedVariables false  -- generated code: contexts and records are passed whole
namespace Gen.BootstrapBond

/-! ### `math.rs` -/

/-- `current_epoch()`: `current_epoch_from_timestamp(Clock::get()?.unix_timestamp)`. -/
@[noinline] def curEpoch : SolanaM UInt64 := do
  let ts ← clockUnixTimestamp
  if sNeg ts then
    let t2 ← subChkI64 ts 86399
    return (0 : UInt64) - ((0 - t2) / 86400)
  else
    return ts / 86400

/-- `checked_pow10`: `v * 10^n`, `MathOverflow` at the first overflowing step. -/
def pow10Loop (v : UInt64) (n : UInt64) : SolanaM UInt64 := do
  if h : n = 0 then return v
  else
    let v2 ← mulOr v 10 (aerr errMathOverflow)
    pow10Loop v2 (n - 1)
termination_by n.toNat
decreasing_by exact fuel_dec h

/-- `integer_sqrt`'s loop: from `x0`, Newton steps while they decrease. -/
def isqrtLoop (v x0 : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return x0
  else
    let x1 := (x0 + v / x0) / 2
    if x1 < x0 then isqrtLoop v x1 (fuel - 1)
    else return x0
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- `integer_sqrt(value)` (value fits in 64 bits here: a `u16`). -/
@[noinline] def isqrtU (v : UInt64) : SolanaM UInt64 := do
  if v < 2 then return v
  else isqrtLoop v (v / 2) 128

/-- `a.checked_add(b).ok_or(err)?` on `u128` (hi, lo): the sum at `out` (lo, hi). -/
@[noinline] def add128Or (aHi aLo bHi bLo out err : UInt64) : SolanaM Unit := do
  let lo := aLo + bLo
  let c : UInt64 := if lo < aLo then 1 else 0
  let t := aHi + bHi
  let hi := t + c
  SolanaM.require (!(t < aHi || hi < t)) err
  storeU64 out 0 lo
  storeU64 out 8 hi

/-- `a.checked_sub(b).ok_or(err)?` on `u128` (hi, lo): the difference at `out` (lo, hi). -/
@[noinline] def sub128Or (aHi aLo bHi bLo out err : UInt64) : SolanaM Unit := do
  SolanaM.require (!(lt128 aHi aLo bHi bLo)) err
  let br : UInt64 := if aLo < bLo then 1 else 0
  storeU64 out 0 (aLo - bLo)
  storeU64 out 8 (aHi - bHi - br)

/-- `accrued_rewards(weight, accumulator, precision)`: `w * a / p` (u128, checked,
    `MathOverflow`), at `out` (lo, hi). -/
@[noinline] def accrued128 (wHi wLo aHi aLo pHi pLo out : UInt64) : SolanaM Unit := do
  let p ← stackAlloc 32
  mul128x128 wHi wLo aHi aLo p
  let w2 ← loadU64 p 16
  let w3 ← loadU64 p 24
  requireA (w2 == 0 && w3 == 0) errMathOverflow
  requireA (pHi != 0 || pLo != 0) errMathOverflow
  let lo ← loadU64 p 0
  let hi ← loadU64 p 8
  div128 hi lo pHi pLo out

/-- `checked_bps_amount(amount, bps)`. -/
@[noinline] def bpsAmount (amount bps : UInt64) : SolanaM UInt64 := do
  let q ← stackAlloc 16
  requireA (bps <= 10000) errInvalidBasisPoints
  mulDiv128 amount bps 0 10000 q
  let hi ← loadU64 q 8
  requireA (hi == 0) errMathOverflow
  loadU64 q 0

/-- `decayed_early_exit_penalty_bps(start, maturity, current, max, min)`. -/
@[noinline] def decayedPenalty (start mat cur maxB minB : UInt64) : SolanaM UInt64 := do
  let q ← stackAlloc 16
  requireA (maxB <= 10000 && minB <= 10000) errInvalidBasisPoints
  requireA (maxB >= minB) errInvalidPenaltyBps
  let dur ← subOrI64 mat start (aerr errMathOverflow)
  requireA (sGt dur 0) errInvalidConfig
  if dur == 1 then return maxB
  else
    let m1 : UInt64 := if mat == 0x8000000000000000 then mat else mat - 1
    let c1 : UInt64 := if sGe cur start then cur else start
    let clamped : UInt64 := if sLe c1 m1 then c1 else m1
    let elapsed ← subOrI64 clamped start (aerr errMathOverflow)
    let window ← subOrI64 dur 1 (aerr errMathOverflow)
    let range := maxB - minB
    mulDiv128 range elapsed 0 window q
    let dLo ← loadU64 q 0
    let dHi ← loadU64 q 8
    requireA (dHi == 0 && dLo <= maxB) errMathOverflow
    let pen := maxB - dLo
    requireA (pen <= 0xFFFF) errMathOverflow
    return pen

/-! ### Epoch buckets (`instructions/mod.rs`) -/

/-- `EpochBucket::try_deserialize` of the account's data into `rec`. -/
@[noinline] def bucketDeser (acc : AccountView) (rec : Ptr) : SolanaM Unit := do
  let len ← AccountView.dataLen acc
  requireA (len >= 8) AErr.accountDiscriminatorNotFound
  let d ← AccountView.readDataU64 acc 0
  requireA (d == acctEpochBucket) AErr.accountDiscriminatorMismatch
  EpochBucket.loadAcc acc rec

/-- `load_epoch_bucket(bucket, program_id, epoch)` into `rec`. -/
@[noinline] def loadBucket (acc : AccountView) (rec progId epoch : UInt64) : SolanaM Unit := do
  let lit ← stackAlloc 16
  let eb ← stackAlloc 8
  let sd ← stackAlloc 32
  let pda ← stackAlloc 32
  storeU64 lit 0 0x75622d68636f7065
  storeU64 lit 8 0x0000000074656b63
  storeU64 eb 0 epoch
  seedAt sd 0 lit 12
  seedAt sd 1 eb 8
  let _ ← findPda sd 2 progId pda
  requireA (← pubkeyEq (AccountView.keyPtr acc) pda) errEpochBucketMismatch
  let len ← AccountView.dataLen acc
  requireA (len != 0) errEpochBucketNotProcessed
  requireA (← pubkeyEq (AccountView.ownerPtr acc) progId) errInvalidPda
  bucketDeser acc rec
  let e ← loadU64 rec EpochBucket.f_epoch
  requireA (e == epoch) errEpochBucketMismatch

/-- `load_or_create_epoch_bucket(bucket, payer, system_program, program_id, epoch)` into `rec`. -/
@[noinline] def loadOrCreateBucket (acc payer sys : AccountView) (rec progId epoch : UInt64) :
    SolanaM Unit := do
  let lit ← stackAlloc 16
  let eb ← stackAlloc 16
  let sd ← stackAlloc 48
  let pda ← stackAlloc 32
  let sg ← stackAlloc 16
  storeU64 lit 0 0x75622d68636f7065
  storeU64 lit 8 0x0000000074656b63
  storeU64 eb 0 epoch
  seedAt sd 0 lit 12
  seedAt sd 1 eb 8
  let bump ← findPda sd 2 progId pda
  requireA (← pubkeyEq (AccountView.keyPtr acc) pda) errEpochBucketMismatch
  let len ← AccountView.dataLen acc
  if len == 0 then
    let lamports ← rentMinBalance 66
    storeU64 eb 8 bump.toUInt64
    seedAt sd 2 (eb + 8) 1
    signerAt sg sd 3
    sysCreateAccount sys payer acc lamports 66 progId sg 1
    storeU64 rec 0 epoch
    storeU64 rec 8 0
    storeU64 rec 16 0
    storeU64 rec 24 0
    storeU64 rec 32 0
    storeU64 rec 40 0
    storeU64 rec 48 0
    storeU64 rec 56 0
    storeU64 rec 64 bump.toUInt64
    EpochBucket.exit acc rec
  else
    requireA (← pubkeyEq (AccountView.ownerPtr acc) progId) errInvalidPda
  bucketDeser acc rec
  let e ← loadU64 rec EpochBucket.f_epoch
  requireA (e == epoch) errEpochBucketMismatch

/-- `transfer_from_vault`. `env`: [0] token program · [8] mint · [16] decimals ·
    [24] vault authority · [32] vault authority bump. -/
@[noinline] def vaultTransfer (env src dst amount : UInt64) : SolanaM Unit := do
  let lit ← stackAlloc 16
  let bb ← stackAlloc 8
  let sd ← stackAlloc 32
  let sg ← stackAlloc 16
  if amount != 0 then
    storeU64 lit 0 0x75612d746c756176
    storeU64 lit 8 0x00797469726f6874
    let bump ← loadU64 env 32
    storeU64 bb 0 (bump &&& 0xff)
    seedAt sd 0 lit 15
    seedAt sd 1 bb 1
    signerAt sg sd 2
    let tok ← loadU64 env 0
    let mint ← loadU64 env 8
    let dec ← loadU64 env 16
    let va ← loadU64 env 24
    tokTransferChecked tok src mint dst va amount dec.toUInt8 sg 1

/-- Fill a `vaultTransfer` environment. -/
@[noinline] def fillEnv (env tok mint va bump : UInt64) : SolanaM Unit := do
  storeU64 env 0 tok
  storeU64 env 8 mint
  let dec ← mintDecimals mint
  storeU64 env 16 dec.toUInt64
  storeU64 env 24 va
  storeU64 env 32 bump

/-- `mark_reward_eligible(bond, activation_bucket, program_id, reward_precision)`. -/
@[noinline] def markRewardEligible (bond acc progId pHi pLo : UInt64) : SolanaM Unit := do
  let bk ← stackAlloc 72
  let el ← loadU64 bond Bond.f_reward_eligible
  if el == 0 then
    let act ← loadU64 bond Bond.f_activation_epoch
    loadBucket acc bk progId act
    let pr ← loadU64 bk EpochBucket.f_processed
    requireA (pr != 0) errEpochBucketNotProcessed
    let wLo ← loadU64 bond Bond.f_initial_weight
    let wHi ← loadU64 bond (Bond.f_initial_weight + 8)
    let rLo ← loadU64 bk EpochBucket.f_reward_per_weight_at_epoch
    let rHi ← loadU64 bk (EpochBucket.f_reward_per_weight_at_epoch + 8)
    accrued128 wHi wLo rHi rLo pHi pLo (bond + Bond.f_reward_debt)
    storeU64 bond Bond.f_reward_eligible 1

/-- `settle_rewards_at_accumulator(bond, accumulator, precision, reward_vault_amount, …)`:
    `rv` the reward vault, `dest` the destination. -/
@[noinline] def settleRewards (bond accHi accLo pHi pLo rvAmt env rv dest : UInt64) :
    SolanaM Unit := do
  let nd ← stackAlloc 16
  let wLo ← loadU64 bond Bond.f_initial_weight
  let wHi ← loadU64 bond (Bond.f_initial_weight + 8)
  accrued128 wHi wLo accHi accLo pHi pLo nd
  let ndLo ← loadU64 nd 0
  let ndHi ← loadU64 nd 8
  let dLo ← loadU64 bond Bond.f_reward_debt
  let dHi ← loadU64 bond (Bond.f_reward_debt + 8)
  requireA (!(lt128 ndHi ndLo dHi dLo)) errMathOverflow
  let br : UInt64 := if ndLo < dLo then 1 else 0
  let pend := ndLo - dLo
  requireA (ndHi - dHi - br == 0) errPendingRewardsOverflow
  if pend != 0 then
    requireA (rvAmt >= pend) errRewardVaultInsufficient
    vaultTransfer env rv dest pend
    let cl0 ← loadU64 bond Bond.f_claimed_rewards
    let cl ← addOr cl0 pend (aerr errMathOverflow)
    storeU64 bond Bond.f_claimed_rewards cl
  storeU64 bond Bond.f_reward_debt ndLo
  storeU64 bond (Bond.f_reward_debt + 8) ndHi

/-- `finalize_withdrawal` (and the end of `settle_mature_bond`). -/
@[noinline] def finalizeWithdrawal (b u c status : UInt64) : SolanaM Unit := do
  storeU64 b Bond.f_status status
  let n1 ← subOr (← loadU64 u UserState.f_active_bond_count) 1 (aerr errMathOverflow)
  storeU64 u UserState.f_active_bond_count n1
  let n2 ← subOr (← loadU64 c Config.f_total_active_bonds) 1 (aerr errMathOverflow)
  storeU64 c Config.f_total_active_bonds n2
  let amt ← loadU64 b Bond.f_amount_base_units
  let n3 ← subOr (← loadU64 c Config.f_total_principal_bonded) amt (aerr errMathOverflow)
  storeU64 c Config.f_total_principal_bonded n3

/-! ### Instructions -/

@[noinline] def handleInitializeConfig (ctx progId : Ptr) : SolanaM Unit := do
  let authority ← loadU64 ctx CtxInitializeConfig.authority
  let mint ← loadU64 ctx CtxInitializeConfig.bootstrap_token_mint
  let va ← loadU64 ctx CtxInitializeConfig.vault_authority
  let pv ← loadU64 ctx CtxInitializeConfig.principal_vault
  let rv ← loadU64 ctx CtxInitializeConfig.reward_vault
  let tv ← loadU64 ctx CtxInitializeConfig.treasury_vault
  let tok ← loadU64 ctx CtxInitializeConfig.token_program
  let c := ctx + CtxInitializeConfig.configRec
  let configBump ← loadU64 ctx CtxInitializeConfig.bump_config
  let vaBump ← loadU64 ctx CtxInitializeConfig.bump_vault_authority
  let dec ← mintDecimals mint
  let p ← pow10Loop 1 dec.toUInt64
  let minBond ← mulOr p 1000 (aerr errMathOverflow)
  storeU64 c Config.f_authority (AccountView.keyPtr authority)
  storeU64 c Config.f_bootstrap_token_mint (AccountView.keyPtr mint)
  storeU64 c Config.f_bootstrap_token_program (AccountView.keyPtr tok)
  storeU64 c Config.f_vault_authority_bump vaBump
  storeU64 c Config.f_config_bump configBump
  storeU64 c Config.f_principal_vault (AccountView.keyPtr pv)
  storeU64 c Config.f_reward_vault (AccountView.keyPtr rv)
  storeU64 c Config.f_treasury_vault (AccountView.keyPtr tv)
  storeU64 c Config.f_min_bond_amount_base_units minBond
  storeU64 c Config.f_min_duration_days 1
  storeU64 c Config.f_max_duration_days 365
  storeU64 c Config.f_max_active_bonds_per_wallet 64
  storeU64 c Config.f_max_early_exit_penalty_bps 4000
  storeU64 c Config.f_min_early_exit_penalty_bps 1000
  storeU64 c Config.f_treasury_daily_reward_bps 19
  storeU64 c Config.f_reward_activation_delay_epochs 1
  storeU64 c Config.f_reward_precision 1000000000000
  storeU64 c (Config.f_reward_precision + 8) 0
  let now ← curEpoch
  storeU64 c Config.f_current_accounting_epoch now
  storeU64 c Config.f_total_reward_weight 0
  storeU64 c (Config.f_total_reward_weight + 8) 0
  storeU64 c Config.f_total_principal_bonded 0
  storeU64 c Config.f_total_active_bonds 0
  storeU64 c Config.f_undistributed_rewards 0
  storeU64 c Config.f_reward_per_weight_accumulator 0
  storeU64 c (Config.f_reward_per_weight_accumulator + 8) 0
  storeU64 c Config.f_paused 0
  storeU64 c Config.f_version 1

@[noinline] def handleSetPause (ctx progId : Ptr) : SolanaM Unit := do
  let paused ← loadU64 ctx CtxSetPause.arg_paused
  storeU64 (ctx + CtxSetPause.configRec) Config.f_paused paused

@[noinline] def handleMigrateTreasuryDripRate (ctx progId : Ptr) : SolanaM Unit := do
  let c := ctx + CtxMigrateTreasuryDripRate.configRec
  let bps ← loadU64 c Config.f_treasury_daily_reward_bps
  requireA (bps == 5) errTreasuryDripRateMigrationNotNeeded
  storeU64 c Config.f_treasury_daily_reward_bps 19

/-- The bucket updates at the end of `create_bond`. -/
@[noinline] def createBondBuckets (ctx progId actEp matEp wHi wLo : UInt64) : SolanaM Unit := do
  let bk ← stackAlloc 72
  let owner ← loadU64 ctx CtxCreateBond.owner
  let ab ← loadU64 ctx CtxCreateBond.activation_bucket
  let mb ← loadU64 ctx CtxCreateBond.maturity_bucket
  let sys ← loadU64 ctx CtxCreateBond.system_program
  if actEp == matEp then
    loadOrCreateBucket ab owner sys bk progId actEp
    requireA (← pubkeyEq (AccountView.keyPtr ab) (AccountView.keyPtr mb)) errEpochBucketMismatch
    let pr ← loadU64 bk EpochBucket.f_processed
    requireA (pr == 0) errEpochBucketAlreadyProcessed
    let aLo ← loadU64 bk EpochBucket.f_weight_to_activate
    let aHi ← loadU64 bk (EpochBucket.f_weight_to_activate + 8)
    add128Or aHi aLo wHi wLo (bk + EpochBucket.f_weight_to_activate) (aerr errMathOverflow)
    let eLo ← loadU64 bk EpochBucket.f_weight_to_expire
    let eHi ← loadU64 bk (EpochBucket.f_weight_to_expire + 8)
    add128Or eHi eLo wHi wLo (bk + EpochBucket.f_weight_to_expire) (aerr errMathOverflow)
    EpochBucket.exit ab bk
  else
    loadOrCreateBucket ab owner sys bk progId actEp
    let pr ← loadU64 bk EpochBucket.f_processed
    requireA (pr == 0) errEpochBucketAlreadyProcessed
    let aLo ← loadU64 bk EpochBucket.f_weight_to_activate
    let aHi ← loadU64 bk (EpochBucket.f_weight_to_activate + 8)
    add128Or aHi aLo wHi wLo (bk + EpochBucket.f_weight_to_activate) (aerr errMathOverflow)
    EpochBucket.exit ab bk
    loadOrCreateBucket mb owner sys bk progId matEp
    let pr2 ← loadU64 bk EpochBucket.f_processed
    requireA (pr2 == 0) errEpochBucketAlreadyProcessed
    let eLo ← loadU64 bk EpochBucket.f_weight_to_expire
    let eHi ← loadU64 bk (EpochBucket.f_weight_to_expire + 8)
    add128Or eHi eLo wHi wLo (bk + EpochBucket.f_weight_to_expire) (aerr errMathOverflow)
    EpochBucket.exit mb bk

@[noinline] def handleCreateBond (ctx progId : Ptr) : SolanaM Unit := do
  let w ← stackAlloc 16
  let owner ← loadU64 ctx CtxCreateBond.owner
  let mint ← loadU64 ctx CtxCreateBond.bootstrap_token_mint
  let uta ← loadU64 ctx CtxCreateBond.user_token_account
  let pv ← loadU64 ctx CtxCreateBond.principal_vault
  let tok ← loadU64 ctx CtxCreateBond.token_program
  let c := ctx + CtxCreateBond.configRec
  let u := ctx + CtxCreateBond.user_stateRec
  let b := ctx + CtxCreateBond.bondRec
  let amount ← loadU64 ctx CtxCreateBond.arg_amount_base_units
  let dur ← loadU64 ctx CtxCreateBond.arg_duration_days
  let paused ← loadU64 c Config.f_paused
  requireA (paused == 0) errProgramPaused
  let minAmt ← loadU64 c Config.f_min_bond_amount_base_units
  requireA (amount >= minAmt) errBondAmountTooSmall
  let minDur ← loadU64 c Config.f_min_duration_days
  requireA (dur >= minDur) errDurationTooShort
  let maxDur ← loadU64 c Config.f_max_duration_days
  requireA (dur <= maxDur) errDurationTooLong
  let bal ← tokAmount uta
  requireA (bal >= amount) errInsufficientTokenBalance
  let now ← curEpoch
  let uOwner ← loadU64 u UserState.f_owner
  if ← isSystemKey uOwner then
    storeU64 u UserState.f_owner (AccountView.keyPtr owner)
    storeU64 u UserState.f_active_bond_count 0
    storeU64 u UserState.f_next_bond_id 0
    storeU64 u UserState.f_created_at_epoch now
    let ub ← loadU64 ctx CtxCreateBond.bump_user_state
    storeU64 u UserState.f_bump ub
  let uOwner2 ← loadU64 u UserState.f_owner
  requireA (← pubkeyEq uOwner2 (AccountView.keyPtr owner)) errInvalidUserStateOwner
  let cnt ← loadU64 u UserState.f_active_bond_count
  let maxCnt ← loadU64 c Config.f_max_active_bonds_per_wallet
  requireA (cnt < maxCnt) errTooManyActiveBonds
  let bondId ← loadU64 u UserState.f_next_bond_id
  let delay ← loadU64 c Config.f_reward_activation_delay_epochs
  let actEp ← addOrI64 now delay (aerr errMathOverflow)
  let matEp ← addOrI64 now dur (aerr errMathOverflow)
  let sq ← isqrtU dur
  mul64x64 amount sq w
  let wLo ← loadU64 w 0
  let wHi ← loadU64 w 8
  let dec ← mintDecimals mint
  tokTransferChecked tok uta mint pv owner amount dec 0 0
  storeU64 b Bond.f_owner (AccountView.keyPtr owner)
  storeU64 b Bond.f_bond_id bondId
  storeU64 b Bond.f_amount_base_units amount
  storeU64 b Bond.f_start_epoch now
  storeU64 b Bond.f_activation_epoch actEp
  storeU64 b Bond.f_maturity_epoch matEp
  storeU64 b Bond.f_duration_days dur
  storeU64 b Bond.f_max_early_exit_penalty_bps (← loadU64 c Config.f_max_early_exit_penalty_bps)
  storeU64 b Bond.f_min_early_exit_penalty_bps (← loadU64 c Config.f_min_early_exit_penalty_bps)
  storeU64 b Bond.f_formula_version 1
  storeU64 b Bond.f_initial_weight wLo
  storeU64 b (Bond.f_initial_weight + 8) wHi
  storeU64 b Bond.f_reward_debt 0
  storeU64 b (Bond.f_reward_debt + 8) 0
  storeU64 b Bond.f_claimed_rewards 0
  storeU64 b Bond.f_reward_eligible 0
  storeU64 b Bond.f_status 0
  storeU64 b Bond.f_bump (← loadU64 ctx CtxCreateBond.bump_bond)
  let cnt2 := cnt + 1
  requireA (cnt2 <= 0xFFFF) errMathOverflow
  storeU64 u UserState.f_active_bond_count cnt2
  let nid ← addOr bondId 1 (aerr errMathOverflow)
  storeU64 u UserState.f_next_bond_id nid
  let tpb ← addOr (← loadU64 c Config.f_total_principal_bonded) amount (aerr errMathOverflow)
  storeU64 c Config.f_total_principal_bonded tpb
  let tab ← addOr (← loadU64 c Config.f_total_active_bonds) 1 (aerr errMathOverflow)
  storeU64 c Config.f_total_active_bonds tab
  createBondBuckets ctx progId actEp matEp wHi wLo

@[noinline] def handleActivateBond (ctx progId : Ptr) : SolanaM Unit := do
  let now ← curEpoch
  let b := ctx + CtxActivateBond.bondRec
  let c := ctx + CtxActivateBond.configRec
  let st ← loadU64 b Bond.f_status
  requireA (st == 0) errInvalidBondStatus
  let act ← loadU64 b Bond.f_activation_epoch
  requireA (sGe now act) errBondNotRewardEligible
  let mat ← loadU64 b Bond.f_maturity_epoch
  requireA (sLt now mat) errBondNotRewardEligible
  let el ← loadU64 b Bond.f_reward_eligible
  requireA (el == 0) errBondAlreadyRewardEligible
  let cae ← loadU64 c Config.f_current_accounting_epoch
  requireA (sGe cae act) errAccountingNotCurrent
  let ab ← loadU64 ctx CtxActivateBond.activation_bucket
  let pLo ← loadU64 c Config.f_reward_precision
  let pHi ← loadU64 c (Config.f_reward_precision + 8)
  markRewardEligible b ab progId pHi pLo

@[noinline] def handleBootstrapTreasury (ctx progId : Ptr) : SolanaM Unit := do
  let contributor ← loadU64 ctx CtxBootstrapTreasury.contributor
  let mint ← loadU64 ctx CtxBootstrapTreasury.bootstrap_token_mint
  let cta ← loadU64 ctx CtxBootstrapTreasury.contributor_token_account
  let tv ← loadU64 ctx CtxBootstrapTreasury.treasury_vault
  let tok ← loadU64 ctx CtxBootstrapTreasury.token_program
  let amount ← loadU64 ctx CtxBootstrapTreasury.arg_amount_base_units
  requireA (amount > 0) errInvalidAmount
  let bal ← tokAmount cta
  requireA (bal >= amount) errInsufficientTokenBalance
  let dec ← mintDecimals mint
  tokTransferChecked tok cta mint tv contributor amount dec 0 0

@[noinline] def handleFlushEpoch (ctx progId : Ptr) : SolanaM Unit := do
  let bk ← stackAlloc 72
  let env ← stackAlloc 40
  let dl ← stackAlloc 16
  let payer ← loadU64 ctx CtxFlushEpoch.payer
  let mint ← loadU64 ctx CtxFlushEpoch.bootstrap_token_mint
  let eb ← loadU64 ctx CtxFlushEpoch.epoch_bucket
  let tv ← loadU64 ctx CtxFlushEpoch.treasury_vault
  let rv ← loadU64 ctx CtxFlushEpoch.reward_vault
  let va ← loadU64 ctx CtxFlushEpoch.vault_authority
  let tok ← loadU64 ctx CtxFlushEpoch.token_program
  let sys ← loadU64 ctx CtxFlushEpoch.system_program
  let c := ctx + CtxFlushEpoch.configRec
  let now ← curEpoch
  let cae ← loadU64 c Config.f_current_accounting_epoch
  requireA (sLt cae now) errAccountingAlreadyCurrent
  let next ← addOrI64 cae 1 (aerr errMathOverflow)
  loadOrCreateBucket eb payer sys bk progId next
  let pr ← loadU64 bk EpochBucket.f_processed
  requireA (pr == 0) errEpochBucketAlreadyProcessed
  let tLo ← loadU64 c Config.f_total_reward_weight
  let tHi ← loadU64 c (Config.f_total_reward_weight + 8)
  let aLo ← loadU64 bk EpochBucket.f_weight_to_activate
  let aHi ← loadU64 bk (EpochBucket.f_weight_to_activate + 8)
  add128Or tHi tLo aHi aLo (c + Config.f_total_reward_weight) (aerr errMathOverflow)
  let t2Lo ← loadU64 c Config.f_total_reward_weight
  let t2Hi ← loadU64 c (Config.f_total_reward_weight + 8)
  let eLo ← loadU64 bk EpochBucket.f_weight_to_expire
  let eHi ← loadU64 bk (EpochBucket.f_weight_to_expire + 8)
  sub128Or t2Hi t2Lo eHi eLo (c + Config.f_total_reward_weight) (aerr errInvalidWeightState)
  storeU64 bk EpochBucket.f_reward_per_weight_at_epoch (← loadU64 c Config.f_reward_per_weight_accumulator)
  storeU64 bk (EpochBucket.f_reward_per_weight_at_epoch + 8) (← loadU64 c (Config.f_reward_per_weight_accumulator + 8))
  storeU64 bk EpochBucket.f_processed 1
  storeU64 c Config.f_current_accounting_epoch next
  let tvAmt ← tokAmount tv
  let bps ← loadU64 c Config.f_treasury_daily_reward_bps
  let drip ← bpsAmount tvAmt bps
  if drip != 0 then
    fillEnv env tok mint va (← loadU64 c Config.f_vault_authority_bump)
    vaultTransfer env tv rv drip
    let u0 ← loadU64 c Config.f_undistributed_rewards
    let u1 ← addOr u0 drip (aerr errMathOverflow)
    storeU64 c Config.f_undistributed_rewards u1
  let und ← loadU64 c Config.f_undistributed_rewards
  let wLo ← loadU64 c Config.f_total_reward_weight
  let wHi ← loadU64 c (Config.f_total_reward_weight + 8)
  if und != 0 && (wLo != 0 || wHi != 0) then
    let pLo ← loadU64 c Config.f_reward_precision
    let pHi ← loadU64 c (Config.f_reward_precision + 8)
    let ok ← mul64x128Checked und pHi pLo dl
    requireA ok errMathOverflow
    let nLo ← loadU64 dl 0
    let nHi ← loadU64 dl 8
    div128 nHi nLo wHi wLo dl
    let dLo ← loadU64 dl 0
    let dHi ← loadU64 dl 8
    let rLo ← loadU64 c Config.f_reward_per_weight_accumulator
    let rHi ← loadU64 c (Config.f_reward_per_weight_accumulator + 8)
    add128Or rHi rLo dHi dLo (c + Config.f_reward_per_weight_accumulator) (aerr errMathOverflow)
    storeU64 c Config.f_undistributed_rewards 0
  EpochBucket.exit eb bk

@[noinline] def handleClaimRewards (ctx progId : Ptr) : SolanaM Unit := do
  let bk ← stackAlloc 72
  let env ← stackAlloc 40
  let ea ← stackAlloc 16
  let now ← curEpoch
  let c := ctx + CtxClaimRewards.configRec
  let b := ctx + CtxClaimRewards.bondRec
  let st ← loadU64 b Bond.f_status
  requireA (st == 0) errInvalidBondStatus
  let act ← loadU64 b Bond.f_activation_epoch
  requireA (sGe now act) errBondNotRewardEligible
  let pLo ← loadU64 c Config.f_reward_precision
  let pHi ← loadU64 c (Config.f_reward_precision + 8)
  let ab ← loadU64 ctx CtxClaimRewards.activation_bucket
  markRewardEligible b ab progId pHi pLo
  let mat ← loadU64 b Bond.f_maturity_epoch
  if sGe now mat then
    let cae ← loadU64 c Config.f_current_accounting_epoch
    requireA (sGe cae mat) errAccountingNotCurrent
    let mb ← loadU64 ctx CtxClaimRewards.maturity_bucket
    loadBucket mb bk progId mat
    let pr ← loadU64 bk EpochBucket.f_processed
    requireA (pr != 0) errEpochBucketNotProcessed
    storeU64 ea 0 (← loadU64 bk EpochBucket.f_reward_per_weight_at_epoch)
    storeU64 ea 8 (← loadU64 bk (EpochBucket.f_reward_per_weight_at_epoch + 8))
  else
    storeU64 ea 0 (← loadU64 c Config.f_reward_per_weight_accumulator)
    storeU64 ea 8 (← loadU64 c (Config.f_reward_per_weight_accumulator + 8))
  let rv ← loadU64 ctx CtxClaimRewards.reward_vault
  let dest ← loadU64 ctx CtxClaimRewards.destination
  let rvAmt ← tokAmount rv
  fillEnv env (← loadU64 ctx CtxClaimRewards.token_program) (← loadU64 ctx CtxClaimRewards.bootstrap_token_mint)
    (← loadU64 ctx CtxClaimRewards.vault_authority) (← loadU64 c Config.f_vault_authority_bump)
  let eLo ← loadU64 ea 0
  let eHi ← loadU64 ea 8
  settleRewards b eHi eLo pHi pLo rvAmt env rv dest

@[noinline] def handleSettleMatureBond (ctx progId : Ptr) : SolanaM Unit := do
  let bk ← stackAlloc 72
  let env ← stackAlloc 40
  let now ← curEpoch
  let c := ctx + CtxSettleMatureBond.configRec
  let u := ctx + CtxSettleMatureBond.user_stateRec
  let b := ctx + CtxSettleMatureBond.bondRec
  let st ← loadU64 b Bond.f_status
  requireA (st == 0) errInvalidBondStatus
  let mat ← loadU64 b Bond.f_maturity_epoch
  requireA (sGe now mat) errBondNotMature
  let cae ← loadU64 c Config.f_current_accounting_epoch
  requireA (sGe cae mat) errAccountingNotCurrent
  let mb ← loadU64 ctx CtxSettleMatureBond.maturity_bucket
  loadBucket mb bk progId mat
  let pr ← loadU64 bk EpochBucket.f_processed
  requireA (pr != 0) errEpochBucketNotProcessed
  let pLo ← loadU64 c Config.f_reward_precision
  let pHi ← loadU64 c (Config.f_reward_precision + 8)
  let ab ← loadU64 ctx CtxSettleMatureBond.activation_bucket
  markRewardEligible b ab progId pHi pLo
  let rv ← loadU64 ctx CtxSettleMatureBond.reward_vault
  let pv ← loadU64 ctx CtxSettleMatureBond.principal_vault
  let dest ← loadU64 ctx CtxSettleMatureBond.destination
  let rvAmt ← tokAmount rv
  fillEnv env (← loadU64 ctx CtxSettleMatureBond.token_program) (← loadU64 ctx CtxSettleMatureBond.bootstrap_token_mint)
    (← loadU64 ctx CtxSettleMatureBond.vault_authority) (← loadU64 c Config.f_vault_authority_bump)
  let rLo ← loadU64 bk EpochBucket.f_reward_per_weight_at_epoch
  let rHi ← loadU64 bk (EpochBucket.f_reward_per_weight_at_epoch + 8)
  settleRewards b rHi rLo pHi pLo rvAmt env rv dest
  let amt ← loadU64 b Bond.f_amount_base_units
  vaultTransfer env pv dest amt
  finalizeWithdrawal b u c 2

/-- `withdraw_mature`. -/
@[noinline] def withdrawMature (ctx progId env : UInt64) : SolanaM Unit := do
  let bk ← stackAlloc 72
  let c := ctx + CtxWithdrawBond.configRec
  let u := ctx + CtxWithdrawBond.user_stateRec
  let b := ctx + CtxWithdrawBond.bondRec
  let mat ← loadU64 b Bond.f_maturity_epoch
  let cae ← loadU64 c Config.f_current_accounting_epoch
  requireA (sGe cae mat) errAccountingNotCurrent
  let mb ← loadU64 ctx CtxWithdrawBond.maturity_bucket
  loadBucket mb bk progId mat
  let pr ← loadU64 bk EpochBucket.f_processed
  requireA (pr != 0) errEpochBucketNotProcessed
  let pLo ← loadU64 c Config.f_reward_precision
  let pHi ← loadU64 c (Config.f_reward_precision + 8)
  let ab ← loadU64 ctx CtxWithdrawBond.activation_bucket
  markRewardEligible b ab progId pHi pLo
  let rv ← loadU64 ctx CtxWithdrawBond.reward_vault
  let pv ← loadU64 ctx CtxWithdrawBond.principal_vault
  let dest ← loadU64 ctx CtxWithdrawBond.destination
  let rvAmt ← tokAmount rv
  let rLo ← loadU64 bk EpochBucket.f_reward_per_weight_at_epoch
  let rHi ← loadU64 bk (EpochBucket.f_reward_per_weight_at_epoch + 8)
  settleRewards b rHi rLo pHi pLo rvAmt env rv dest
  let amt ← loadU64 b Bond.f_amount_base_units
  vaultTransfer env pv dest amt
  finalizeWithdrawal b u c 2

/-- `remove_early_exit_weight`. -/
@[noinline] def removeEarlyExitWeight (ctx progId now : UInt64) : SolanaM Unit := do
  let bk ← stackAlloc 72
  let c := ctx + CtxWithdrawBond.configRec
  let b := ctx + CtxWithdrawBond.bondRec
  let ab ← loadU64 ctx CtxWithdrawBond.activation_bucket
  let mb ← loadU64 ctx CtxWithdrawBond.maturity_bucket
  let wLo ← loadU64 b Bond.f_initial_weight
  let wHi ← loadU64 b (Bond.f_initial_weight + 8)
  let act ← loadU64 b Bond.f_activation_epoch
  let mat ← loadU64 b Bond.f_maturity_epoch
  if sLt now act then
    if act == mat then
      loadBucket ab bk progId act
      let pr ← loadU64 bk EpochBucket.f_processed
      requireA (pr == 0) errEpochBucketAlreadyProcessed
      let aLo ← loadU64 bk EpochBucket.f_weight_to_activate
      let aHi ← loadU64 bk (EpochBucket.f_weight_to_activate + 8)
      sub128Or aHi aLo wHi wLo (bk + EpochBucket.f_weight_to_activate) (aerr errInvalidWeightState)
      let eLo ← loadU64 bk EpochBucket.f_weight_to_expire
      let eHi ← loadU64 bk (EpochBucket.f_weight_to_expire + 8)
      sub128Or eHi eLo wHi wLo (bk + EpochBucket.f_weight_to_expire) (aerr errInvalidWeightState)
      EpochBucket.exit ab bk
    else
      loadBucket ab bk progId act
      let pr ← loadU64 bk EpochBucket.f_processed
      requireA (pr == 0) errEpochBucketAlreadyProcessed
      let aLo ← loadU64 bk EpochBucket.f_weight_to_activate
      let aHi ← loadU64 bk (EpochBucket.f_weight_to_activate + 8)
      sub128Or aHi aLo wHi wLo (bk + EpochBucket.f_weight_to_activate) (aerr errInvalidWeightState)
      EpochBucket.exit ab bk
      loadBucket mb bk progId mat
      let pr2 ← loadU64 bk EpochBucket.f_processed
      requireA (pr2 == 0) errEpochBucketAlreadyProcessed
      let eLo ← loadU64 bk EpochBucket.f_weight_to_expire
      let eHi ← loadU64 bk (EpochBucket.f_weight_to_expire + 8)
      sub128Or eHi eLo wHi wLo (bk + EpochBucket.f_weight_to_expire) (aerr errInvalidWeightState)
      EpochBucket.exit mb bk
  else
    let tLo ← loadU64 c Config.f_total_reward_weight
    let tHi ← loadU64 c (Config.f_total_reward_weight + 8)
    sub128Or tHi tLo wHi wLo (c + Config.f_total_reward_weight) (aerr errInvalidWeightState)
    loadBucket mb bk progId mat
    let pr ← loadU64 bk EpochBucket.f_processed
    requireA (pr == 0) errEpochBucketAlreadyProcessed
    let eLo ← loadU64 bk EpochBucket.f_weight_to_expire
    let eHi ← loadU64 bk (EpochBucket.f_weight_to_expire + 8)
    sub128Or eHi eLo wHi wLo (bk + EpochBucket.f_weight_to_expire) (aerr errInvalidWeightState)
    EpochBucket.exit mb bk

/-- `withdraw_early`. -/
@[noinline] def withdrawEarly (ctx progId env now : UInt64) : SolanaM Unit := do
  let c := ctx + CtxWithdrawBond.configRec
  let u := ctx + CtxWithdrawBond.user_stateRec
  let b := ctx + CtxWithdrawBond.bondRec
  let cae ← loadU64 c Config.f_current_accounting_epoch
  requireA (sGe cae now) errAccountingNotCurrent
  let rv ← loadU64 ctx CtxWithdrawBond.reward_vault
  let pv ← loadU64 ctx CtxWithdrawBond.principal_vault
  let tv ← loadU64 ctx CtxWithdrawBond.treasury_vault
  let dest ← loadU64 ctx CtxWithdrawBond.destination
  let act ← loadU64 b Bond.f_activation_epoch
  if sGe now act then
    let pLo ← loadU64 c Config.f_reward_precision
    let pHi ← loadU64 c (Config.f_reward_precision + 8)
    let ab ← loadU64 ctx CtxWithdrawBond.activation_bucket
    markRewardEligible b ab progId pHi pLo
    let rvAmt ← tokAmount rv
    let rLo ← loadU64 c Config.f_reward_per_weight_accumulator
    let rHi ← loadU64 c (Config.f_reward_per_weight_accumulator + 8)
    settleRewards b rHi rLo pHi pLo rvAmt env rv dest
  removeEarlyExitWeight ctx progId now
  let start ← loadU64 b Bond.f_start_epoch
  let mat ← loadU64 b Bond.f_maturity_epoch
  let maxB ← loadU64 b Bond.f_max_early_exit_penalty_bps
  let minB ← loadU64 b Bond.f_min_early_exit_penalty_bps
  let pen ← decayedPenalty start mat now maxB minB
  let amt ← loadU64 b Bond.f_amount_base_units
  let slashed ← bpsAmount amt pen
  let ret ← subOr amt slashed (aerr errMathOverflow)
  vaultTransfer env pv dest ret
  vaultTransfer env pv tv slashed
  finalizeWithdrawal b u c 3

@[noinline] def handleWithdrawBond (ctx progId : Ptr) : SolanaM Unit := do
  let env ← stackAlloc 40
  let now ← curEpoch
  let c := ctx + CtxWithdrawBond.configRec
  let b := ctx + CtxWithdrawBond.bondRec
  let st ← loadU64 b Bond.f_status
  requireA (st == 0) errInvalidBondStatus
  fillEnv env (← loadU64 ctx CtxWithdrawBond.token_program) (← loadU64 ctx CtxWithdrawBond.bootstrap_token_mint)
    (← loadU64 ctx CtxWithdrawBond.vault_authority) (← loadU64 c Config.f_vault_authority_bump)
  let mat ← loadU64 b Bond.f_maturity_epoch
  if sGe now mat then
    withdrawMature ctx progId env
  else
    withdrawEarly ctx progId env now

end Gen.BootstrapBond
