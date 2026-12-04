/- Handlers of `bootstrap_bond_program`: the instruction bodies, over the context cells of
   Gen.BootstrapBond.Types (accounts, decoded records, arguments). Template generated once. -/
import Gen.BootstrapBond.Types

open LeanSVM
open Sol2Lean

set_option linter.unusedVariables false  -- generated code: contexts and records are passed whole
namespace Gen.BootstrapBond

/-! ### `math.rs` -/

/-- `math::current_epoch()`: `Clock::get()?.unix_timestamp` floored to days (i64). -/
@[noinline] def currentEpoch : SolanaM UInt64 := do
  let t ← clockUnixTimestamp
  if sNeg t then
    -- (timestamp - (SECONDS_PER_DAY - 1)) / SECONDS_PER_DAY, truncating toward zero
    let x ← subChkI64 t 86399
    let mag := (0 : UInt64) - x
    return (0 : UInt64) - mag / 86400
  else
    return t / 86400

/-- The Newton loop of `math::integer_sqrt`, from `x0`. -/
def isqrtLoop (v x0 : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return x0
  else
    let x1 := (x0 + v / x0) / 2
    if x1 < x0 then isqrtLoop v x1 (fuel - 1)
    else return x0
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- `math::integer_sqrt` for a value below 2^32 (a `u16` duration here). -/
@[noinline] def integerSqrt (v : UInt64) : SolanaM UInt64 := do
  if v < 2 then return v
  else isqrtLoop v (v / 2) 64

/-- `value = value.checked_mul(10).ok_or(MathOverflow)?`, `fuel` times. -/
def pow10Loop (v : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return v
  else
    let v' ← mulOr v 10 (aerr errMathOverflow)
    pow10Loop v' (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-! ### `u128` on 16-byte values (low word first): the `checked_*` forms -/

/-- `a.checked_add(b).ok_or(err)?` into `out` (may alias). -/
@[noinline] def add128Or (a b out : Ptr) (err : UInt64) : SolanaM Unit := do
  let aLo ← loadU64 a 0
  let aHi ← loadU64 a 8
  let bLo ← loadU64 b 0
  let bHi ← loadU64 b 8
  let lo := aLo + bLo
  let c : UInt64 := if lo < aLo then 1 else 0
  let h1 := aHi + bHi
  let hi := h1 + c
  SolanaM.require (!(h1 < aHi || hi < h1)) err
  storeU64 out 0 lo
  storeU64 out 8 hi

/-- `a.checked_sub(b).ok_or(err)?` into `out` (may alias). -/
@[noinline] def sub128Or (a b out : Ptr) (err : UInt64) : SolanaM Unit := do
  let aLo ← loadU64 a 0
  let aHi ← loadU64 a 8
  let bLo ← loadU64 b 0
  let bHi ← loadU64 b 8
  SolanaM.require (!(lt128 aHi aLo bHi bLo)) err
  let br : UInt64 := if aLo < bLo then 1 else 0
  storeU64 out 0 (aLo - bLo)
  storeU64 out 8 (aHi - bHi - br)

/-- `a.checked_mul(b).ok_or(err)?` into `out` (may alias). -/
@[noinline] def mul128Or (a b out : Ptr) (err : UInt64) : SolanaM Unit := do
  let aLo ← loadU64 a 0
  let aHi ← loadU64 a 8
  let bLo ← loadU64 b 0
  let bHi ← loadU64 b 8
  let p ← stackAlloc 32
  mul128x128 aHi aLo bHi bLo p
  let w2 ← loadU64 p 16
  let w3 ← loadU64 p 24
  SolanaM.require (w2 == 0 && w3 == 0) err
  let w0 ← loadU64 p 0
  let w1 ← loadU64 p 8
  storeU64 out 0 w0
  storeU64 out 8 w1

/-- `a.checked_div(d).ok_or(err)?` into `out` (may alias). -/
@[noinline] def div128Or (a d out : Ptr) (err : UInt64) : SolanaM Unit := do
  let aLo ← loadU64 a 0
  let aHi ← loadU64 a 8
  let dLo ← loadU64 d 0
  let dHi ← loadU64 d 8
  SolanaM.require (dLo != 0 || dHi != 0) err
  div128 aHi aLo dHi dLo out

/-- `math::accrued_rewards(weight, accumulator, precision)` into `out`. -/
@[noinline] def accruedRewards (w acc prec out : Ptr) : SolanaM Unit := do
  let t ← stackAlloc 16
  mul128Or w acc t (aerr errMathOverflow)
  div128Or t prec out (aerr errMathOverflow)

/-- `math::checked_bps_amount(amount, bps)`. -/
@[noinline] def bpsAmount (amount bps : UInt64) : SolanaM UInt64 := do
  requireA (bps <= 10000) errInvalidBasisPoints
  let q ← stackAlloc 16
  mulDiv128 amount bps 0 10000 q
  -- bps ≤ 10_000: the quotient is ≤ amount, it fits in a u64
  loadU64 q 0

/-- `math::decayed_early_exit_penalty_bps`. -/
@[noinline] def decayedPenalty (start mat cur maxB minB : UInt64) : SolanaM UInt64 := do
  let b ← stackAlloc 48
  requireA (maxB <= 10000 && minB <= 10000) errInvalidBasisPoints
  requireA (maxB >= minB) errInvalidPenaltyBps
  let dur ← subOrI64 mat start (aerr errMathOverflow)
  requireA (sGt dur 0) errInvalidConfig
  if dur == 1 then return maxB
  else
    let lo := if sLt cur start then start else cur
    let ms := if mat == 0x8000000000000000 then mat else mat - 1
    let clamped := if sLt ms lo then ms else lo
    let elapsed ← subOrI64 clamped start (aerr errMathOverflow)
    let window ← subOrI64 dur 1 (aerr errMathOverflow)
    let range := maxB - minB
    storeU64 b 0 range
    storeU64 b 8 0
    storeU64 b 16 elapsed
    storeU64 b 24 (if sNeg elapsed then 0xFFFFFFFFFFFFFFFF else 0)
    storeU64 b 32 window
    storeU64 b 40 (if sNeg window then 0xFFFFFFFFFFFFFFFF else 0)
    mul128Or b (b + 16) b (aerr errMathOverflow)
    div128Or b (b + 32) b (aerr errMathOverflow)
    let dLo ← loadU64 b 0
    let dHi ← loadU64 b 8
    requireA (dHi == 0 && dLo <= maxB) errMathOverflow
    let pen := maxB - dLo
    requireA (pen <= 0xFFFF) errMathOverflow
    return pen

/-! ### Epoch buckets (`instructions/mod.rs`) -/

/-- Seeds `[b"epoch-bucket", epoch.to_le_bytes()]` in `b` (128 bytes: seed bytes 0..24, bump 24,
    address 32..64, seeds array 64..112, signer 112..128); the PDA at `b + 32`, returns the bump. -/
@[noinline] def bucketSeeds (b progId epoch : UInt64) : SolanaM UInt8 := do
  storeU64 b 0 0x75622d68636f7065
  storeU64 b 8 0x0000000074656b63
  storeU64 b 16 epoch
  seedAt (b + 64) 0 b 12
  seedAt (b + 64) 1 (b + 16) 8
  findPda (b + 64) 2 progId (b + 32)

/-- `EpochBucket::try_deserialize` of the account into the record `bk`, then
    `require_eq!(bucket.epoch, epoch, EpochBucketMismatch)`. -/
@[noinline] def deserBucket (acc : AccountView) (bk epoch : UInt64) : SolanaM Unit := do
  let len ← AccountView.dataLen acc
  requireA (len >= 8) AErr.accountDiscriminatorNotFound
  let d ← AccountView.readDataU64 acc 0
  requireA (d == acctEpochBucket) AErr.accountDiscriminatorMismatch
  EpochBucket.loadAcc acc bk
  let e ← loadU64 bk EpochBucket.f_epoch
  requireA (e == epoch) errEpochBucketMismatch

/-- `load_or_create_epoch_bucket`: the record into `bk`. -/
@[noinline] def loadOrCreateBucket (bucket payer sys : AccountView) (progId epoch bk : UInt64) :
    SolanaM Unit := do
  let b ← stackAlloc 128
  let bump ← bucketSeeds b progId epoch
  let same ← pubkeyEq (AccountView.keyPtr bucket) (b + 32)
  requireA same errEpochBucketMismatch
  let len ← AccountView.dataLen bucket
  if len == 0 then
    let lamports ← rentMinBalance 66
    storeU8 b 24 bump
    seedAt (b + 64) 2 (b + 24) 1
    signerAt (b + 112) (b + 64) 3
    sysCreateAccount sys payer bucket lamports 66 progId (b + 112) 1
    let dp := AccountView.dataPtr bucket
    storeU64 dp 0 acctEpochBucket
    storeU64 dp 8 epoch
    memset (dp + 16) 0 48
    storeU8 dp 64 0
    storeU8 dp 65 bump
  else
    let own ← pubkeyEq (AccountView.ownerPtr bucket) progId
    requireA own errInvalidPda
  deserBucket bucket bk epoch

/-- `load_epoch_bucket`: the record into `bk`. -/
@[noinline] def loadBucket (bucket : AccountView) (progId epoch bk : UInt64) : SolanaM Unit := do
  let b ← stackAlloc 128
  let _ ← bucketSeeds b progId epoch
  let same ← pubkeyEq (AccountView.keyPtr bucket) (b + 32)
  requireA same errEpochBucketMismatch
  let len ← AccountView.dataLen bucket
  requireA (len != 0) errEpochBucketNotProcessed
  let own ← pubkeyEq (AccountView.ownerPtr bucket) progId
  requireA own errInvalidPda
  deserBucket bucket bk epoch

/-! ### Vault transfers and rewards -/

/-- Vault CPI context (40 bytes): [0] token program · [8] mint · [16] mint decimals ·
    [24] vault authority bump · [32] vault authority. -/
@[noinline] def vctxInit (v tok mint auth bump : UInt64) : SolanaM Unit := do
  storeU64 v 0 tok
  storeU64 v 8 mint
  let dec ← mintDecimals mint
  storeU64 v 16 dec.toUInt64
  storeU64 v 24 bump
  storeU64 v 32 auth

/-- `transfer_from_vault`: `transfer_checked` signed by `[b"vault-authority", [bump]]`, skipped
    for a zero amount. -/
@[noinline] def transferFromVault (v src dst amount : UInt64) : SolanaM Unit := do
  let b ← stackAlloc 80
  if amount == 0 then pure ()
  else
    let tok ← loadU64 v 0
    let mint ← loadU64 v 8
    let dec ← loadU64 v 16
    let bump ← loadU64 v 24
    let auth ← loadU64 v 32
    storeU64 b 0 0x75612d746c756176
    storeU64 b 8 0x00797469726f6874
    storeU64 b 16 0
    storeU8 b 16 bump.toUInt8
    seedAt (b + 24) 0 b 15
    seedAt (b + 24) 1 (b + 16) 1
    signerAt (b + 56) (b + 24) 2
    tokTransferChecked tok src mint dst auth amount dec.toUInt8 (b + 56) 1

/-- `mark_reward_eligible` on the bond record `bond`. -/
@[noinline] def markRewardEligible (bond : Ptr) (actBucket : AccountView) (progId prec : Ptr) :
    SolanaM Unit := do
  let bk ← stackAlloc 72
  let el ← loadU64 bond Bond.f_reward_eligible
  if el != 0 then pure ()
  else
    let actE ← loadU64 bond Bond.f_activation_epoch
    loadBucket actBucket progId actE bk
    let pr ← loadU64 bk EpochBucket.f_processed
    requireA (pr != 0) errEpochBucketNotProcessed
    accruedRewards (bond + Bond.f_initial_weight) (bk + EpochBucket.f_reward_per_weight_at_epoch)
      prec (bond + Bond.f_reward_debt)
    storeU64 bond Bond.f_reward_eligible 1

/-- `settle_rewards_at_accumulator` on the bond record `bond` (`acc`, `prec`: `u128` pointers). -/
@[noinline] def settleRewards (bond acc prec vaultAmt v vault dst : UInt64) : SolanaM Unit := do
  let t ← stackAlloc 32
  accruedRewards (bond + Bond.f_initial_weight) acc prec t
  sub128Or t (bond + Bond.f_reward_debt) (t + 16) (aerr errMathOverflow)
  let pHi ← loadU64 t 24
  requireA (pHi == 0) errPendingRewardsOverflow
  let pending ← loadU64 t 16
  if pending > 0 then
    requireA (vaultAmt >= pending) errRewardVaultInsufficient
    transferFromVault v vault dst pending
    let cl ← loadU64 bond Bond.f_claimed_rewards
    let cl' ← addOr cl pending (aerr errMathOverflow)
    storeU64 bond Bond.f_claimed_rewards cl'
  let nLo ← loadU64 t 0
  let nHi ← loadU64 t 8
  storeU64 bond Bond.f_reward_debt nLo
  storeU64 bond (Bond.f_reward_debt + 8) nHi

/-- `finalize_withdrawal` (and the tail of `settle_mature_bond`). -/
@[noinline] def finalizeWithdrawal (c us bd status : Ptr) : SolanaM Unit := do
  storeU64 bd Bond.f_status status
  let cnt ← loadU64 us UserState.f_active_bond_count
  let cnt' ← subOr cnt 1 (aerr errMathOverflow)
  storeU64 us UserState.f_active_bond_count cnt'
  let tab ← loadU64 c Config.f_total_active_bonds
  let tab' ← subOr tab 1 (aerr errMathOverflow)
  storeU64 c Config.f_total_active_bonds tab'
  let tpb ← loadU64 c Config.f_total_principal_bonded
  let amt ← loadU64 bd Bond.f_amount_base_units
  let tpb' ← subOr tpb amt (aerr errMathOverflow)
  storeU64 c Config.f_total_principal_bonded tpb'

/-! ### Handlers -/

@[noinline] def handleInitializeConfig (ctx progId : Ptr) : SolanaM Unit := do
  let auth ← loadU64 ctx CtxInitializeConfig.authority
  let mint ← loadU64 ctx CtxInitializeConfig.bootstrap_token_mint
  let pv ← loadU64 ctx CtxInitializeConfig.principal_vault
  let rv ← loadU64 ctx CtxInitializeConfig.reward_vault
  let tv ← loadU64 ctx CtxInitializeConfig.treasury_vault
  let tp ← loadU64 ctx CtxInitializeConfig.token_program
  let configBump ← loadU64 ctx CtxInitializeConfig.bump_config
  let vaBump ← loadU64 ctx CtxInitializeConfig.bump_vault_authority
  let dec ← mintDecimals mint
  let p ← pow10Loop 1 dec.toUInt64
  let minBond ← mulOr p 1000 (aerr errMathOverflow)
  let now ← currentEpoch
  let c := ctx + CtxInitializeConfig.configRec
  storeU64 c Config.f_authority (AccountView.keyPtr auth)
  storeU64 c Config.f_bootstrap_token_mint (AccountView.keyPtr mint)
  storeU64 c Config.f_bootstrap_token_program (AccountView.keyPtr tp)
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
  let v ← loadU64 ctx CtxSetPause.arg_paused
  storeU64 (ctx + CtxSetPause.configRec) Config.f_paused v

@[noinline] def handleMigrateTreasuryDripRate (ctx progId : Ptr) : SolanaM Unit := do
  let c := ctx + CtxMigrateTreasuryDripRate.configRec
  let bps ← loadU64 c Config.f_treasury_daily_reward_bps
  requireA (bps == 5) errTreasuryDripRateMigrationNotNeeded
  storeU64 c Config.f_treasury_daily_reward_bps 19

/-- The epoch-bucket part of `create_bond`. -/
@[noinline] def createBondBuckets (ctx progId actE matE w : UInt64) : SolanaM Unit := do
  let owner ← loadU64 ctx CtxCreateBond.owner
  let ab ← loadU64 ctx CtxCreateBond.activation_bucket
  let mb ← loadU64 ctx CtxCreateBond.maturity_bucket
  let sys ← loadU64 ctx CtxCreateBond.system_program
  let bk ← stackAlloc 72
  if actE == matE then
    loadOrCreateBucket ab owner sys progId actE bk
    let same ← pubkeyEq (AccountView.keyPtr ab) (AccountView.keyPtr mb)
    requireA same errEpochBucketMismatch
    let pr ← loadU64 bk EpochBucket.f_processed
    requireA (pr == 0) errEpochBucketAlreadyProcessed
    add128Or (bk + EpochBucket.f_weight_to_activate) w (bk + EpochBucket.f_weight_to_activate)
      (aerr errMathOverflow)
    add128Or (bk + EpochBucket.f_weight_to_expire) w (bk + EpochBucket.f_weight_to_expire)
      (aerr errMathOverflow)
    EpochBucket.exit ab bk
  else
    loadOrCreateBucket ab owner sys progId actE bk
    let pr ← loadU64 bk EpochBucket.f_processed
    requireA (pr == 0) errEpochBucketAlreadyProcessed
    add128Or (bk + EpochBucket.f_weight_to_activate) w (bk + EpochBucket.f_weight_to_activate)
      (aerr errMathOverflow)
    EpochBucket.exit ab bk
    loadOrCreateBucket mb owner sys progId matE bk
    let pr2 ← loadU64 bk EpochBucket.f_processed
    requireA (pr2 == 0) errEpochBucketAlreadyProcessed
    add128Or (bk + EpochBucket.f_weight_to_expire) w (bk + EpochBucket.f_weight_to_expire)
      (aerr errMathOverflow)
    EpochBucket.exit mb bk

@[noinline] def handleCreateBond (ctx progId : Ptr) : SolanaM Unit := do
  let owner ← loadU64 ctx CtxCreateBond.owner
  let mint ← loadU64 ctx CtxCreateBond.bootstrap_token_mint
  let uta ← loadU64 ctx CtxCreateBond.user_token_account
  let pv ← loadU64 ctx CtxCreateBond.principal_vault
  let tp ← loadU64 ctx CtxCreateBond.token_program
  let c := ctx + CtxCreateBond.configRec
  let us := ctx + CtxCreateBond.user_stateRec
  let bd := ctx + CtxCreateBond.bondRec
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
  let now ← currentEpoch
  let usOwner ← loadU64 us UserState.f_owner
  let fresh ← isSystemKey usOwner
  let usBump ← loadU64 ctx CtxCreateBond.bump_user_state
  if fresh then
    storeU64 us UserState.f_owner (AccountView.keyPtr owner)
    storeU64 us UserState.f_active_bond_count 0
    storeU64 us UserState.f_next_bond_id 0
    storeU64 us UserState.f_created_at_epoch now
    storeU64 us UserState.f_bump usBump
  let usOwner2 ← loadU64 us UserState.f_owner
  let sameOwner ← pubkeyEq usOwner2 (AccountView.keyPtr owner)
  requireA sameOwner errInvalidUserStateOwner
  let cnt ← loadU64 us UserState.f_active_bond_count
  let maxAct ← loadU64 c Config.f_max_active_bonds_per_wallet
  requireA (cnt < maxAct) errTooManyActiveBonds
  let bondId ← loadU64 us UserState.f_next_bond_id
  let delay ← loadU64 c Config.f_reward_activation_delay_epochs
  let actE ← addOrI64 now delay (aerr errMathOverflow)
  let matE ← addOrI64 now dur (aerr errMathOverflow)
  let s ← integerSqrt dur
  let w ← stackAlloc 16
  mul64x64 amount s w
  let dec ← mintDecimals mint
  tokTransferChecked tp uta mint pv owner amount dec 0 0
  let maxP ← loadU64 c Config.f_max_early_exit_penalty_bps
  let minP ← loadU64 c Config.f_min_early_exit_penalty_bps
  let bondBump ← loadU64 ctx CtxCreateBond.bump_bond
  let wLo ← loadU64 w 0
  let wHi ← loadU64 w 8
  storeU64 bd Bond.f_owner (AccountView.keyPtr owner)
  storeU64 bd Bond.f_bond_id bondId
  storeU64 bd Bond.f_amount_base_units amount
  storeU64 bd Bond.f_start_epoch now
  storeU64 bd Bond.f_activation_epoch actE
  storeU64 bd Bond.f_maturity_epoch matE
  storeU64 bd Bond.f_duration_days dur
  storeU64 bd Bond.f_max_early_exit_penalty_bps maxP
  storeU64 bd Bond.f_min_early_exit_penalty_bps minP
  storeU64 bd Bond.f_formula_version 1
  storeU64 bd Bond.f_initial_weight wLo
  storeU64 bd (Bond.f_initial_weight + 8) wHi
  storeU64 bd Bond.f_reward_debt 0
  storeU64 bd (Bond.f_reward_debt + 8) 0
  storeU64 bd Bond.f_claimed_rewards 0
  storeU64 bd Bond.f_reward_eligible 0
  storeU64 bd Bond.f_status 0
  storeU64 bd Bond.f_bump bondBump
  requireA (cnt < 0xFFFF) errMathOverflow
  storeU64 us UserState.f_active_bond_count (cnt + 1)
  let nid ← addOr bondId 1 (aerr errMathOverflow)
  storeU64 us UserState.f_next_bond_id nid
  let tpb ← loadU64 c Config.f_total_principal_bonded
  let tpb' ← addOr tpb amount (aerr errMathOverflow)
  storeU64 c Config.f_total_principal_bonded tpb'
  let tab ← loadU64 c Config.f_total_active_bonds
  let tab' ← addOr tab 1 (aerr errMathOverflow)
  storeU64 c Config.f_total_active_bonds tab'
  createBondBuckets ctx progId actE matE w

@[noinline] def handleActivateBond (ctx progId : Ptr) : SolanaM Unit := do
  let now ← currentEpoch
  let c := ctx + CtxActivateBond.configRec
  let bd := ctx + CtxActivateBond.bondRec
  let st ← loadU64 bd Bond.f_status
  requireA (st == 0) errInvalidBondStatus
  let actE ← loadU64 bd Bond.f_activation_epoch
  requireA (sGe now actE) errBondNotRewardEligible
  let matE ← loadU64 bd Bond.f_maturity_epoch
  requireA (sLt now matE) errBondNotRewardEligible
  let el ← loadU64 bd Bond.f_reward_eligible
  requireA (el == 0) errBondAlreadyRewardEligible
  let cae ← loadU64 c Config.f_current_accounting_epoch
  requireA (sGe cae actE) errAccountingNotCurrent
  let ab ← loadU64 ctx CtxActivateBond.activation_bucket
  markRewardEligible bd ab progId (c + Config.f_reward_precision)

@[noinline] def handleBootstrapTreasury (ctx progId : Ptr) : SolanaM Unit := do
  let amount ← loadU64 ctx CtxBootstrapTreasury.arg_amount_base_units
  requireA (amount > 0) errInvalidAmount
  let cta ← loadU64 ctx CtxBootstrapTreasury.contributor_token_account
  let bal ← tokAmount cta
  requireA (bal >= amount) errInsufficientTokenBalance
  let contributor ← loadU64 ctx CtxBootstrapTreasury.contributor
  let mint ← loadU64 ctx CtxBootstrapTreasury.bootstrap_token_mint
  let tv ← loadU64 ctx CtxBootstrapTreasury.treasury_vault
  let tp ← loadU64 ctx CtxBootstrapTreasury.token_program
  let dec ← mintDecimals mint
  tokTransferChecked tp cta mint tv contributor amount dec 0 0

/-- The accumulator update at the end of `flush_epoch`. -/
@[noinline] def flushDistribute (c : Ptr) : SolanaM Unit := do
  let d ← stackAlloc 16
  let u ← loadU64 c Config.f_undistributed_rewards
  let twLo ← loadU64 c Config.f_total_reward_weight
  let twHi ← loadU64 c (Config.f_total_reward_weight + 8)
  if u > 0 && (twLo != 0 || twHi != 0) then
    -- reward_accumulator_delta (total_reward_weight > 0 holds here)
    let pLo ← loadU64 c Config.f_reward_precision
    let pHi ← loadU64 c (Config.f_reward_precision + 8)
    let ok ← mul64x128Checked u pHi pLo d
    requireA ok errMathOverflow
    div128Or d (c + Config.f_total_reward_weight) d (aerr errMathOverflow)
    add128Or (c + Config.f_reward_per_weight_accumulator) d
      (c + Config.f_reward_per_weight_accumulator) (aerr errMathOverflow)
    storeU64 c Config.f_undistributed_rewards 0

@[noinline] def handleFlushEpoch (ctx progId : Ptr) : SolanaM Unit := do
  let now ← currentEpoch
  let c := ctx + CtxFlushEpoch.configRec
  let cae ← loadU64 c Config.f_current_accounting_epoch
  requireA (sLt cae now) errAccountingAlreadyCurrent
  let next ← addOrI64 cae 1 (aerr errMathOverflow)
  let payer ← loadU64 ctx CtxFlushEpoch.payer
  let eb ← loadU64 ctx CtxFlushEpoch.epoch_bucket
  let sys ← loadU64 ctx CtxFlushEpoch.system_program
  let bk ← stackAlloc 72
  loadOrCreateBucket eb payer sys progId next bk
  let pr ← loadU64 bk EpochBucket.f_processed
  requireA (pr == 0) errEpochBucketAlreadyProcessed
  let trw := c + Config.f_total_reward_weight
  add128Or trw (bk + EpochBucket.f_weight_to_activate) trw (aerr errMathOverflow)
  sub128Or trw (bk + EpochBucket.f_weight_to_expire) trw (aerr errInvalidWeightState)
  let accLo ← loadU64 c Config.f_reward_per_weight_accumulator
  let accHi ← loadU64 c (Config.f_reward_per_weight_accumulator + 8)
  storeU64 bk EpochBucket.f_reward_per_weight_at_epoch accLo
  storeU64 bk (EpochBucket.f_reward_per_weight_at_epoch + 8) accHi
  storeU64 bk EpochBucket.f_processed 1
  storeU64 c Config.f_current_accounting_epoch next
  let tv ← loadU64 ctx CtxFlushEpoch.treasury_vault
  let rv ← loadU64 ctx CtxFlushEpoch.reward_vault
  let tAmt ← tokAmount tv
  let bps ← loadU64 c Config.f_treasury_daily_reward_bps
  let drip ← bpsAmount tAmt bps
  let v ← stackAlloc 40
  let tp ← loadU64 ctx CtxFlushEpoch.token_program
  let mint ← loadU64 ctx CtxFlushEpoch.bootstrap_token_mint
  let va ← loadU64 ctx CtxFlushEpoch.vault_authority
  let vab ← loadU64 c Config.f_vault_authority_bump
  vctxInit v tp mint va vab
  if drip > 0 then
    transferFromVault v tv rv drip
    let u ← loadU64 c Config.f_undistributed_rewards
    let u' ← addOr u drip (aerr errMathOverflow)
    storeU64 c Config.f_undistributed_rewards u'
  flushDistribute c
  EpochBucket.exit eb bk

@[noinline] def handleClaimRewards (ctx progId : Ptr) : SolanaM Unit := do
  let now ← currentEpoch
  let c := ctx + CtxClaimRewards.configRec
  let bd := ctx + CtxClaimRewards.bondRec
  let st ← loadU64 bd Bond.f_status
  requireA (st == 0) errInvalidBondStatus
  let actE ← loadU64 bd Bond.f_activation_epoch
  requireA (sGe now actE) errBondNotRewardEligible
  let ab ← loadU64 ctx CtxClaimRewards.activation_bucket
  markRewardEligible bd ab progId (c + Config.f_reward_precision)
  let acc ← stackAlloc 16
  let bk ← stackAlloc 72
  let matE ← loadU64 bd Bond.f_maturity_epoch
  if sGe now matE then
    let cae ← loadU64 c Config.f_current_accounting_epoch
    requireA (sGe cae matE) errAccountingNotCurrent
    let mb ← loadU64 ctx CtxClaimRewards.maturity_bucket
    loadBucket mb progId matE bk
    let pr ← loadU64 bk EpochBucket.f_processed
    requireA (pr != 0) errEpochBucketNotProcessed
    let lo ← loadU64 bk EpochBucket.f_reward_per_weight_at_epoch
    let hi ← loadU64 bk (EpochBucket.f_reward_per_weight_at_epoch + 8)
    storeU64 acc 0 lo
    storeU64 acc 8 hi
  else
    let lo ← loadU64 c Config.f_reward_per_weight_accumulator
    let hi ← loadU64 c (Config.f_reward_per_weight_accumulator + 8)
    storeU64 acc 0 lo
    storeU64 acc 8 hi
  let v ← stackAlloc 40
  let tp ← loadU64 ctx CtxClaimRewards.token_program
  let mint ← loadU64 ctx CtxClaimRewards.bootstrap_token_mint
  let va ← loadU64 ctx CtxClaimRewards.vault_authority
  let vab ← loadU64 c Config.f_vault_authority_bump
  vctxInit v tp mint va vab
  let rv ← loadU64 ctx CtxClaimRewards.reward_vault
  let dst ← loadU64 ctx CtxClaimRewards.destination
  let rvAmt ← tokAmount rv
  settleRewards bd acc (c + Config.f_reward_precision) rvAmt v rv dst

@[noinline] def handleSettleMatureBond (ctx progId : Ptr) : SolanaM Unit := do
  let now ← currentEpoch
  let c := ctx + CtxSettleMatureBond.configRec
  let us := ctx + CtxSettleMatureBond.user_stateRec
  let bd := ctx + CtxSettleMatureBond.bondRec
  let st ← loadU64 bd Bond.f_status
  requireA (st == 0) errInvalidBondStatus
  let matE ← loadU64 bd Bond.f_maturity_epoch
  requireA (sGe now matE) errBondNotMature
  let cae ← loadU64 c Config.f_current_accounting_epoch
  requireA (sGe cae matE) errAccountingNotCurrent
  let bk ← stackAlloc 72
  let mb ← loadU64 ctx CtxSettleMatureBond.maturity_bucket
  loadBucket mb progId matE bk
  let pr ← loadU64 bk EpochBucket.f_processed
  requireA (pr != 0) errEpochBucketNotProcessed
  let ab ← loadU64 ctx CtxSettleMatureBond.activation_bucket
  markRewardEligible bd ab progId (c + Config.f_reward_precision)
  let v ← stackAlloc 40
  let tp ← loadU64 ctx CtxSettleMatureBond.token_program
  let mint ← loadU64 ctx CtxSettleMatureBond.bootstrap_token_mint
  let va ← loadU64 ctx CtxSettleMatureBond.vault_authority
  let vab ← loadU64 c Config.f_vault_authority_bump
  vctxInit v tp mint va vab
  let rv ← loadU64 ctx CtxSettleMatureBond.reward_vault
  let dst ← loadU64 ctx CtxSettleMatureBond.destination
  let rvAmt ← tokAmount rv
  settleRewards bd (bk + EpochBucket.f_reward_per_weight_at_epoch) (c + Config.f_reward_precision)
    rvAmt v rv dst
  let pv ← loadU64 ctx CtxSettleMatureBond.principal_vault
  let amt ← loadU64 bd Bond.f_amount_base_units
  transferFromVault v pv dst amt
  finalizeWithdrawal c us bd 2

/-- `withdraw_mature`. -/
@[noinline] def withdrawMature (ctx progId : Ptr) : SolanaM Unit := do
  let c := ctx + CtxWithdrawBond.configRec
  let us := ctx + CtxWithdrawBond.user_stateRec
  let bd := ctx + CtxWithdrawBond.bondRec
  let matE ← loadU64 bd Bond.f_maturity_epoch
  let cae ← loadU64 c Config.f_current_accounting_epoch
  requireA (sGe cae matE) errAccountingNotCurrent
  let bk ← stackAlloc 72
  let mb ← loadU64 ctx CtxWithdrawBond.maturity_bucket
  loadBucket mb progId matE bk
  let pr ← loadU64 bk EpochBucket.f_processed
  requireA (pr != 0) errEpochBucketNotProcessed
  let ab ← loadU64 ctx CtxWithdrawBond.activation_bucket
  markRewardEligible bd ab progId (c + Config.f_reward_precision)
  let v ← stackAlloc 40
  let tp ← loadU64 ctx CtxWithdrawBond.token_program
  let mint ← loadU64 ctx CtxWithdrawBond.bootstrap_token_mint
  let va ← loadU64 ctx CtxWithdrawBond.vault_authority
  let vab ← loadU64 c Config.f_vault_authority_bump
  vctxInit v tp mint va vab
  let rv ← loadU64 ctx CtxWithdrawBond.reward_vault
  let dst ← loadU64 ctx CtxWithdrawBond.destination
  let rvAmt ← tokAmount rv
  settleRewards bd (bk + EpochBucket.f_reward_per_weight_at_epoch) (c + Config.f_reward_precision)
    rvAmt v rv dst
  let pv ← loadU64 ctx CtxWithdrawBond.principal_vault
  let amt ← loadU64 bd Bond.f_amount_base_units
  transferFromVault v pv dst amt
  finalizeWithdrawal c us bd 2

/-- `remove_early_exit_weight`. -/
@[noinline] def removeEarlyExitWeight (ctx progId now : UInt64) : SolanaM Unit := do
  let c := ctx + CtxWithdrawBond.configRec
  let bd := ctx + CtxWithdrawBond.bondRec
  let w := bd + Bond.f_initial_weight
  let actE ← loadU64 bd Bond.f_activation_epoch
  let matE ← loadU64 bd Bond.f_maturity_epoch
  let ab ← loadU64 ctx CtxWithdrawBond.activation_bucket
  let mb ← loadU64 ctx CtxWithdrawBond.maturity_bucket
  let bk ← stackAlloc 72
  let err := aerr errInvalidWeightState
  let wta := bk + EpochBucket.f_weight_to_activate
  let wte := bk + EpochBucket.f_weight_to_expire
  if sLt now actE then
    if actE == matE then
      loadBucket ab progId actE bk
      let pr ← loadU64 bk EpochBucket.f_processed
      requireA (pr == 0) errEpochBucketAlreadyProcessed
      sub128Or wta w wta err
      sub128Or wte w wte err
      EpochBucket.exit ab bk
    else
      loadBucket ab progId actE bk
      let pr ← loadU64 bk EpochBucket.f_processed
      requireA (pr == 0) errEpochBucketAlreadyProcessed
      sub128Or wta w wta err
      EpochBucket.exit ab bk
      loadBucket mb progId matE bk
      let pr2 ← loadU64 bk EpochBucket.f_processed
      requireA (pr2 == 0) errEpochBucketAlreadyProcessed
      sub128Or wte w wte err
      EpochBucket.exit mb bk
  else
    let trw := c + Config.f_total_reward_weight
    sub128Or trw w trw err
    loadBucket mb progId matE bk
    let pr ← loadU64 bk EpochBucket.f_processed
    requireA (pr == 0) errEpochBucketAlreadyProcessed
    sub128Or wte w wte err
    EpochBucket.exit mb bk

/-- `withdraw_early`. -/
@[noinline] def withdrawEarly (ctx progId now : UInt64) : SolanaM Unit := do
  let c := ctx + CtxWithdrawBond.configRec
  let us := ctx + CtxWithdrawBond.user_stateRec
  let bd := ctx + CtxWithdrawBond.bondRec
  let cae ← loadU64 c Config.f_current_accounting_epoch
  requireA (sGe cae now) errAccountingNotCurrent
  let v ← stackAlloc 40
  let tp ← loadU64 ctx CtxWithdrawBond.token_program
  let mint ← loadU64 ctx CtxWithdrawBond.bootstrap_token_mint
  let va ← loadU64 ctx CtxWithdrawBond.vault_authority
  let vab ← loadU64 c Config.f_vault_authority_bump
  vctxInit v tp mint va vab
  let dst ← loadU64 ctx CtxWithdrawBond.destination
  let actE ← loadU64 bd Bond.f_activation_epoch
  if sGe now actE then
    let ab ← loadU64 ctx CtxWithdrawBond.activation_bucket
    markRewardEligible bd ab progId (c + Config.f_reward_precision)
    let rv ← loadU64 ctx CtxWithdrawBond.reward_vault
    let rvAmt ← tokAmount rv
    settleRewards bd (c + Config.f_reward_per_weight_accumulator) (c + Config.f_reward_precision)
      rvAmt v rv dst
  removeEarlyExitWeight ctx progId now
  let start ← loadU64 bd Bond.f_start_epoch
  let matE ← loadU64 bd Bond.f_maturity_epoch
  let maxB ← loadU64 bd Bond.f_max_early_exit_penalty_bps
  let minB ← loadU64 bd Bond.f_min_early_exit_penalty_bps
  let pen ← decayedPenalty start matE now maxB minB
  let amt ← loadU64 bd Bond.f_amount_base_units
  let slashed ← bpsAmount amt pen
  let ret ← subOr amt slashed (aerr errMathOverflow)
  let pv ← loadU64 ctx CtxWithdrawBond.principal_vault
  let tv ← loadU64 ctx CtxWithdrawBond.treasury_vault
  transferFromVault v pv dst ret
  transferFromVault v pv tv slashed
  finalizeWithdrawal c us bd 3

@[noinline] def handleWithdrawBond (ctx progId : Ptr) : SolanaM Unit := do
  let now ← currentEpoch
  let bd := ctx + CtxWithdrawBond.bondRec
  let st ← loadU64 bd Bond.f_status
  requireA (st == 0) errInvalidBondStatus
  let matE ← loadU64 bd Bond.f_maturity_epoch
  if sGe now matE then withdrawMature ctx progId
  else withdrawEarly ctx progId now

end Gen.BootstrapBond
