/- Handlers of `holderscan_dca`: the instruction bodies, over the context cells of
   Gen.HolderScanDca.Types (accounts, decoded records, arguments). Template generated once. -/
import Gen.HolderScanDca.Types

open LeanSVM
open Sol2Lean

set_option linter.unusedVariables false  -- generated code: contexts and records are passed whole
namespace Gen.HolderScanDca

/-! ### Constants of `state/dca_config.rs` -/

abbrev maxFeeBps : UInt64 := 300
abbrev maxMinFeeLamports : UInt64 := 1000000000
abbrev minCycleFrequency : UInt64 := 60
abbrev maxCycleFrequency : UInt64 := 2592000   -- 30 * 24 * 60 * 60
abbrev maxNumCycles : UInt64 := 1000
abbrev createdAtToleranceSecs : UInt64 := 60

/-! ### Helpers of `instructions/initialize_config.rs` -/

/-- `validate_fee_params(fee_bps, min_fee_lamports)`. -/
@[noinline] def validateFeeParams (feeBps minFee : UInt64) : SolanaM Unit := do
  requireA (feeBps <= maxFeeBps) errFeeTooHigh
  requireA (minFee <= maxMinFeeLamports) errFeeTooHigh

/-- `validate_cycle_frequency(frequency)` (an `i64`). -/
@[noinline] def validateCycleFrequency (f : UInt64) : SolanaM Unit := do
  requireA (sGe f minCycleFrequency) errFrequencyTooLow
  requireA (sLe f maxCycleFrequency) errFrequencyTooHigh

/-- `validate_num_cycles(num_cycles)`. -/
@[noinline] def validateNumCycles (n : UInt64) : SolanaM Unit := do
  requireA (n > 0) errInvalidAmount
  requireA (n <= maxNumCycles) errNumCyclesTooHigh

/-- `DcaConfig::compute_fee(total)`: `((total as u128) * (fee_bps as u128) / 10_000) as u64`,
    then `.max(min_fee_lamports)`. The `u128` product of a `u64` and a `u16` never overflows; the
    `as u64` keeps the low word. -/
@[noinline] def computeFee (total feeBps minFee : UInt64) : SolanaM UInt64 := do
  let p ← stackAlloc 16
  mul64x64 total feeBps p
  let q ← stackAlloc 16
  div128 (← loadU64 p 8) (← loadU64 p 0) 0 10000 q
  let pct ← loadU64 q 0
  return maxU pct minFee

/-- Signer seeds `[b"escrow_auth", order_key, &[bump]]` in `buf` (88 bytes): literal at 0,
    bump at 16, the seed array at 24, the signer at 72. -/
@[noinline] def escrowAuthSigner (buf orderKey bump : UInt64) : SolanaM Unit := do
  storeU64 buf 0 0x615f776f72637365
  storeU64 buf 8 0x0000000000687475
  storeU64 buf 16 0
  storeU8 buf 16 bump.toUInt8
  seedAt (buf + 24) 0 buf 11
  seedAt (buf + 24) 1 orderKey 32
  seedAt (buf + 24) 2 (buf + 16) 1
  signerAt (buf + 72) (buf + 24) 3

/-! ### Handlers -/

@[noinline] def handleInitializeConfig (ctx progId : Ptr) : SolanaM Unit := do
  let admin ← loadU64 ctx CtxInitializeConfig.admin
  let cfg := ctx + CtxInitializeConfig.configRec
  let feeVault ← loadU64 ctx CtxInitializeConfig.arg_fee_vault
  let keeper ← loadU64 ctx CtxInitializeConfig.arg_keeper
  let feeBps ← loadU64 ctx CtxInitializeConfig.arg_fee_bps
  let minFee ← loadU64 ctx CtxInitializeConfig.arg_min_fee_lamports
  let freq ← loadU64 ctx CtxInitializeConfig.arg_default_cycle_frequency
  let numCycles ← loadU64 ctx CtxInitializeConfig.arg_default_num_cycles
  let minTotal ← loadU64 ctx CtxInitializeConfig.arg_min_total_in_amount
  validateFeeParams feeBps minFee
  validateCycleFrequency freq
  validateNumCycles numCycles
  requireA (minTotal >= numCycles) errMinTotalBelowNumCycles
  storeU64 cfg DcaConfig.f_admin (AccountView.keyPtr admin)
  storeU64 cfg DcaConfig.f_pending_admin 0
  storeU64 cfg DcaConfig.f_fee_vault feeVault
  storeU64 cfg DcaConfig.f_keeper keeper
  storeU64 cfg DcaConfig.f_fee_bps feeBps
  storeU64 cfg DcaConfig.f_min_fee_lamports minFee
  storeU64 cfg DcaConfig.f_default_cycle_frequency freq
  storeU64 cfg DcaConfig.f_default_num_cycles numCycles
  storeU64 cfg DcaConfig.f_min_total_in_amount minTotal
  storeU64 cfg DcaConfig.f_paused 0
  let bump ← loadU64 ctx CtxInitializeConfig.bump_config
  storeU64 cfg DcaConfig.f_bump bump

/-- The fee block of `update_config`: `new_fee_bps.unwrap_or(config.fee_bps)`,
    `new_min_fee_lamports.unwrap_or(config.min_fee_lamports)`, validated, then both stored. -/
@[noinline] def updateFees (ctx cfg : Ptr) : SolanaM Unit := do
  let tb ← loadU64 ctx CtxUpdateConfig.arg_new_fee_bps
  let nb ← loadU64 ctx (CtxUpdateConfig.arg_new_fee_bps + 8)
  let ob ← loadU64 cfg DcaConfig.f_fee_bps
  let tm ← loadU64 ctx CtxUpdateConfig.arg_new_min_fee_lamports
  let nm ← loadU64 ctx (CtxUpdateConfig.arg_new_min_fee_lamports + 8)
  let om ← loadU64 cfg DcaConfig.f_min_fee_lamports
  let feeBps := if tb == 1 then nb else ob
  let minFee := if tm == 1 then nm else om
  validateFeeParams feeBps minFee
  storeU64 cfg DcaConfig.f_fee_bps feeBps
  storeU64 cfg DcaConfig.f_min_fee_lamports minFee

@[noinline] def updateFrequency (ctx cfg : Ptr) : SolanaM Unit := do
  let f ← loadU64 ctx (CtxUpdateConfig.arg_new_default_cycle_frequency + 8)
  validateCycleFrequency f
  storeU64 cfg DcaConfig.f_default_cycle_frequency f

@[noinline] def updateNumCycles (ctx cfg : Ptr) : SolanaM Unit := do
  let n ← loadU64 ctx (CtxUpdateConfig.arg_new_default_num_cycles + 8)
  validateNumCycles n
  storeU64 cfg DcaConfig.f_default_num_cycles n

@[noinline] def handleUpdateConfig (ctx progId : Ptr) : SolanaM Unit := do
  let cfg := ctx + CtxUpdateConfig.configRec
  let tKeeper ← loadU64 ctx CtxUpdateConfig.arg_new_keeper
  if tKeeper == 1 then
    let p ← loadU64 ctx (CtxUpdateConfig.arg_new_keeper + 8)
    storeU64 cfg DcaConfig.f_keeper p
  let tVault ← loadU64 ctx CtxUpdateConfig.arg_new_fee_vault
  if tVault == 1 then
    let p ← loadU64 ctx (CtxUpdateConfig.arg_new_fee_vault + 8)
    storeU64 cfg DcaConfig.f_fee_vault p
  let tb ← loadU64 ctx CtxUpdateConfig.arg_new_fee_bps
  let tm ← loadU64 ctx CtxUpdateConfig.arg_new_min_fee_lamports
  if tb == 1 || tm == 1 then
    updateFees ctx cfg
  let tf ← loadU64 ctx CtxUpdateConfig.arg_new_default_cycle_frequency
  if tf == 1 then
    updateFrequency ctx cfg
  let tn ← loadU64 ctx CtxUpdateConfig.arg_new_default_num_cycles
  if tn == 1 then
    updateNumCycles ctx cfg
  let tt ← loadU64 ctx CtxUpdateConfig.arg_new_min_total_in_amount
  if tt == 1 then
    let v ← loadU64 ctx (CtxUpdateConfig.arg_new_min_total_in_amount + 8)
    storeU64 cfg DcaConfig.f_min_total_in_amount v
  let tp ← loadU64 ctx CtxUpdateConfig.arg_paused
  if tp == 1 then
    let v ← loadU64 ctx (CtxUpdateConfig.arg_paused + 8)
    storeU64 cfg DcaConfig.f_paused v
  let minTotal ← loadU64 cfg DcaConfig.f_min_total_in_amount
  let numCycles ← loadU64 cfg DcaConfig.f_default_num_cycles
  requireA (minTotal >= numCycles) errMinTotalBelowNumCycles

@[noinline] def handleProposeAdmin (ctx progId : Ptr) : SolanaM Unit := do
  let cfg := ctx + CtxProposeAdmin.configRec
  let p ← loadU64 ctx CtxProposeAdmin.arg_new_admin
  storeU64 cfg DcaConfig.f_pending_admin 1
  storeU64 cfg (DcaConfig.f_pending_admin + 8) p

@[noinline] def handleAcceptAdmin (ctx progId : Ptr) : SolanaM Unit := do
  let newAdmin ← loadU64 ctx CtxAcceptAdmin.new_admin
  let cfg := ctx + CtxAcceptAdmin.configRec
  storeU64 cfg DcaConfig.f_admin (AccountView.keyPtr newAdmin)
  storeU64 cfg DcaConfig.f_pending_admin 0

/-- `(created_at - clock.unix_timestamp).abs() <= CREATED_AT_TOLERANCE_SECS` (overflow checks:
    the subtraction and `abs` of `i64::MIN` panic). -/
@[noinline] def checkCreatedAt (createdAt now : UInt64) : SolanaM Unit := do
  let d ← subChkI64 createdAt now
  if d == i64Min then rustPanic
  requireA (absI64 d <= createdAtToleranceSecs) errInvalidCreatedAt

@[noinline] def handleCreateOrder (ctx progId : Ptr) : SolanaM Unit := do
  let owner ← loadU64 ctx CtxCreateOrder.owner
  let inMint ← loadU64 ctx CtxCreateOrder.input_mint
  let outMint ← loadU64 ctx CtxCreateOrder.output_mint
  let order ← loadU64 ctx CtxCreateOrder.order
  let escrow ← loadU64 ctx CtxCreateOrder.escrow_token_account
  let userAta ← loadU64 ctx CtxCreateOrder.user_input_ata
  let feeVault ← loadU64 ctx CtxCreateOrder.fee_vault
  let tok ← loadU64 ctx CtxCreateOrder.token_program
  let cfg := ctx + CtxCreateOrder.configRec
  let ord := ctx + CtxCreateOrder.orderRec
  let total ← loadU64 ctx CtxCreateOrder.arg_total_in_amount
  let createdAt ← loadU64 ctx CtxCreateOrder.arg_created_at
  let frequency ← loadU64 cfg DcaConfig.f_default_cycle_frequency
  let cycles ← loadU64 cfg DcaConfig.f_default_num_cycles
  let now ← clockUnixTimestamp
  checkCreatedAt createdAt now
  let minTotal ← loadU64 cfg DcaConfig.f_min_total_in_amount
  requireA (total >= minTotal) errTotalAmountBelowMinimum
  let feeBps ← loadU64 cfg DcaConfig.f_fee_bps
  let minFee ← loadU64 cfg DcaConfig.f_min_fee_lamports
  let fee ← computeFee total feeBps minFee
  let net ← subOr total fee (aerr errInvalidAmount)
  let perCycle ← divChk net cycles
  requireA (perCycle > 0) errInvalidAmount
  tokTransfer tok userAta escrow owner net 0 0
  if fee > 0 then
    tokTransfer tok userAta feeVault owner fee 0 0
  storeU64 ord DcaOrder.f_owner (AccountView.keyPtr owner)
  storeU64 ord DcaOrder.f_input_mint (AccountView.keyPtr inMint)
  storeU64 ord DcaOrder.f_output_mint (AccountView.keyPtr outMint)
  storeU64 ord DcaOrder.f_in_amount_per_cycle perCycle
  storeU64 ord DcaOrder.f_cycles_remaining cycles
  storeU64 ord DcaOrder.f_initial_num_cycles cycles
  storeU64 ord DcaOrder.f_cycle_frequency frequency
  storeU64 ord DcaOrder.f_next_cycle_at now
  storeU64 ord DcaOrder.f_is_active 1
  let bOrder ← loadU64 ctx CtxCreateOrder.bump_order
  storeU64 ord DcaOrder.f_bump bOrder
  let bEscrow ← loadU64 ctx CtxCreateOrder.bump_escrow_token_account
  storeU64 ord DcaOrder.f_escrow_bump bEscrow
  let ev ← stackAlloc OrderCreated.cells
  storeU64 ev OrderCreated.f_order (AccountView.keyPtr order)
  storeU64 ev OrderCreated.f_owner (AccountView.keyPtr owner)
  storeU64 ev OrderCreated.f_input_mint (AccountView.keyPtr inMint)
  storeU64 ev OrderCreated.f_output_mint (AccountView.keyPtr outMint)
  storeU64 ev OrderCreated.f_total_amount total
  storeU64 ev OrderCreated.f_per_cycle perCycle
  storeU64 ev OrderCreated.f_cycles cycles
  storeU64 ev OrderCreated.f_frequency frequency
  storeU64 ev OrderCreated.f_fee_paid fee
  OrderCreated.emit ev

/-- The final cycle of `execute_cycle`: reload the escrow, drain its residual to the owner's
    input ATA, close it to the owner, then `order.close(owner)`. -/
@[noinline] def executeFinal (ctx signer : Ptr) : SolanaM Unit := do
  let order ← loadU64 ctx CtxExecuteCycle.order
  let owner ← loadU64 ctx CtxExecuteCycle.owner
  let escrow ← loadU64 ctx CtxExecuteCycle.escrow_token_account
  let escAuth ← loadU64 ctx CtxExecuteCycle.escrow_authority
  let userAta ← loadU64 ctx CtxExecuteCycle.user_input_ata
  let tok ← loadU64 ctx CtxExecuteCycle.token_program
  let residual ← tokAmount escrow
  if residual > 0 then
    tokTransfer tok escrow userAta escAuth residual signer 1
  tokCloseAccount tok escrow owner escAuth signer 1
  anchorClosePanic order owner

@[noinline] def handleExecuteCycle (ctx progId : Ptr) : SolanaM Unit := do
  let order ← loadU64 ctx CtxExecuteCycle.order
  let escrow ← loadU64 ctx CtxExecuteCycle.escrow_token_account
  let escAuth ← loadU64 ctx CtxExecuteCycle.escrow_authority
  let keeperAta ← loadU64 ctx CtxExecuteCycle.keeper_input_ata
  let tok ← loadU64 ctx CtxExecuteCycle.token_program
  let ord := ctx + CtxExecuteCycle.orderRec
  let now ← clockUnixTimestamp
  let nextAt ← loadU64 ord DcaOrder.f_next_cycle_at
  requireA (sGe now nextAt) errCycleTooEarly
  let remaining ← loadU64 ord DcaOrder.f_cycles_remaining
  requireA (remaining > 0) errOrderComplete
  let swap ← loadU64 ord DcaOrder.f_in_amount_per_cycle
  let sb ← stackAlloc 88
  let bump ← loadU64 ctx CtxExecuteCycle.bump_escrow_authority
  escrowAuthSigner sb (AccountView.keyPtr order) bump
  tokTransfer tok escrow keeperAta escAuth swap (sb + 72) 1
  let rem2 ← subOr remaining 1 (aerr errMathOverflow)
  storeU64 ord DcaOrder.f_cycles_remaining rem2
  let freq ← loadU64 ord DcaOrder.f_cycle_frequency
  let next2 ← addOrI64 nextAt freq (aerr errMathOverflow)
  storeU64 ord DcaOrder.f_next_cycle_at next2
  if rem2 == 0 then
    storeU64 ord DcaOrder.f_is_active 0
  let ev ← stackAlloc CycleExecuted.cells
  storeU64 ev CycleExecuted.f_order (AccountView.keyPtr order)
  storeU64 ev CycleExecuted.f_cycles_remaining rem2
  storeU64 ev CycleExecuted.f_swap_amount swap
  storeU64 ev CycleExecuted.f_timestamp now
  CycleExecuted.emit ev
  if rem2 == 0 then
    executeFinal ctx (sb + 72)

@[noinline] def handleRefundCycle (ctx progId : Ptr) : SolanaM Unit := do
  let keeper ← loadU64 ctx CtxRefundCycle.keeper
  let order ← loadU64 ctx CtxRefundCycle.order
  let keeperAta ← loadU64 ctx CtxRefundCycle.keeper_input_ata
  let escrow ← loadU64 ctx CtxRefundCycle.escrow_token_account
  let tok ← loadU64 ctx CtxRefundCycle.token_program
  let ord := ctx + CtxRefundCycle.orderRec
  let amount ← loadU64 ord DcaOrder.f_in_amount_per_cycle
  tokTransfer tok keeperAta escrow keeper amount 0 0
  let remaining ← loadU64 ord DcaOrder.f_cycles_remaining
  let initial ← loadU64 ord DcaOrder.f_initial_num_cycles
  requireA (remaining < initial) errCycleOverRefund
  let rem2 ← addOr remaining 1 (aerr errMathOverflow)
  storeU64 ord DcaOrder.f_cycles_remaining rem2
  let nextAt ← loadU64 ord DcaOrder.f_next_cycle_at
  let freq ← loadU64 ord DcaOrder.f_cycle_frequency
  let next2 ← subOrI64 nextAt freq (aerr errMathOverflow)
  storeU64 ord DcaOrder.f_next_cycle_at next2
  let now ← clockUnixTimestamp
  let ev ← stackAlloc CycleRefunded.cells
  storeU64 ev CycleRefunded.f_order (AccountView.keyPtr order)
  storeU64 ev CycleRefunded.f_cycles_remaining rem2
  storeU64 ev CycleRefunded.f_refund_amount amount
  storeU64 ev CycleRefunded.f_timestamp now
  CycleRefunded.emit ev

@[noinline] def handleCancelOrder (ctx progId : Ptr) : SolanaM Unit := do
  let owner ← loadU64 ctx CtxCancelOrder.owner
  let order ← loadU64 ctx CtxCancelOrder.order
  let escrow ← loadU64 ctx CtxCancelOrder.escrow_token_account
  let escAuth ← loadU64 ctx CtxCancelOrder.escrow_authority
  let userAta ← loadU64 ctx CtxCancelOrder.user_input_ata
  let tok ← loadU64 ctx CtxCancelOrder.token_program
  let remaining ← tokAmount escrow
  let sb ← stackAlloc 88
  let bump ← loadU64 ctx CtxCancelOrder.bump_escrow_authority
  escrowAuthSigner sb (AccountView.keyPtr order) bump
  if remaining > 0 then
    tokTransfer tok escrow userAta escAuth remaining (sb + 72) 1
  tokCloseAccount tok escrow owner escAuth (sb + 72) 1
  let ev ← stackAlloc OrderCancelled.cells
  storeU64 ev OrderCancelled.f_order (AccountView.keyPtr order)
  storeU64 ev OrderCancelled.f_owner (AccountView.keyPtr owner)
  storeU64 ev OrderCancelled.f_refunded_amount remaining
  OrderCancelled.emit ev

end Gen.HolderScanDca
