/- Handlers of `holderscan_dca`: the instruction bodies, over the context cells of
   Gen.HolderScanDca.Types (accounts, decoded records, arguments). Template generated once. -/
import Gen.HolderScanDca.Types

open LeanSVM
open Sol2Lean

set_option linter.unusedVariables false  -- generated code: contexts and records are passed whole
namespace Gen.HolderScanDca

/-! ### Shared helpers (`initialize_config.rs`, `dca_config.rs`) -/

/-- `validate_fee_params`: `fee_bps <= MAX_FEE_BPS (300)`, `min_fee_lamports <= 1_000_000_000`. -/
@[noinline] def validateFeeParams (feeBps minFee : UInt64) : SolanaM Unit := do
  requireA (feeBps <= 300) errFeeTooHigh
  requireA (minFee <= 1000000000) errFeeTooHigh

/-- `validate_cycle_frequency` (i64): `>= 60`, `<= 30 days`. -/
@[noinline] def validateCycleFrequency (freq : UInt64) : SolanaM Unit := do
  requireA (sGe freq 60) errFrequencyTooLow
  requireA (sLe freq 2592000) errFrequencyTooHigh

/-- `validate_num_cycles`: `> 0`, `<= MAX_NUM_CYCLES (1000)`. -/
@[noinline] def validateNumCycles (n : UInt64) : SolanaM Unit := do
  requireA (n > 0) errInvalidAmount
  requireA (n <= 1000) errNumCyclesTooHigh

/-- `DcaConfig::compute_fee`: `max(((total as u128) * fee_bps / 10_000) as u64, min_fee)`.
    The `u128` product of a `u64` and a `u16` never overflows; `as u64` keeps the low word. -/
@[noinline] def computeFee (total feeBps minFee : UInt64) : SolanaM UInt64 := do
  let p ← stackAlloc 16
  mul64x64 total feeBps p
  let hi ← loadU64 p 8
  let lo ← loadU64 p 0
  let q ← stackAlloc 16
  div128 hi lo 0 10000 q
  let pct ← loadU64 q 0
  return maxU pct minFee

/-- Seeds `[b"escrow_auth", order_key, &[bump]]` into `sd` (48 bytes), the literal in `lit`
    (16 bytes), the bump byte in `bumpB`; one signer at `signer`. -/
@[noinline] def escrowAuthSigner (sd lit bumpB signer orderKey bump : UInt64) : SolanaM Unit := do
  storeU64 lit 0 0x615f776f72637365
  storeU64 lit 8 0x0000000000687475
  storeU8 bumpB 0 bump.toUInt8
  seedAt sd 0 lit 11
  seedAt sd 1 orderKey 32
  seedAt sd 2 bumpB 1
  signerAt signer sd 3

/-! ### `initialize_config` -/

@[noinline] def handleInitializeConfig (ctx progId : Ptr) : SolanaM Unit := do
  let feeBps ← loadU64 ctx CtxInitializeConfig.arg_fee_bps
  let minFee ← loadU64 ctx CtxInitializeConfig.arg_min_fee_lamports
  let freq ← loadU64 ctx CtxInitializeConfig.arg_default_cycle_frequency
  let nCycles ← loadU64 ctx CtxInitializeConfig.arg_default_num_cycles
  let minTotal ← loadU64 ctx CtxInitializeConfig.arg_min_total_in_amount
  validateFeeParams feeBps minFee
  validateCycleFrequency freq
  validateNumCycles nCycles
  requireA (minTotal >= nCycles) errMinTotalBelowNumCycles
  let cfg := ctx + CtxInitializeConfig.configRec
  let admin ← loadU64 ctx CtxInitializeConfig.admin
  let feeVault ← loadU64 ctx CtxInitializeConfig.arg_fee_vault
  let keeper ← loadU64 ctx CtxInitializeConfig.arg_keeper
  let bump ← loadU64 ctx CtxInitializeConfig.bump_config
  storeU64 cfg DcaConfig.f_admin (AccountView.keyPtr admin)
  storeU64 cfg DcaConfig.f_pending_admin 0
  storeU64 cfg DcaConfig.f_fee_vault feeVault
  storeU64 cfg DcaConfig.f_keeper keeper
  storeU64 cfg DcaConfig.f_fee_bps feeBps
  storeU64 cfg DcaConfig.f_min_fee_lamports minFee
  storeU64 cfg DcaConfig.f_default_cycle_frequency freq
  storeU64 cfg DcaConfig.f_default_num_cycles nCycles
  storeU64 cfg DcaConfig.f_min_total_in_amount minTotal
  storeU64 cfg DcaConfig.f_paused 0
  storeU64 cfg DcaConfig.f_bump bump

/-! ### `update_config` -/

/-- The fee block of `update_config`, run when `new_fee_bps` or `new_min_fee_lamports` is set. -/
@[noinline] def updateFees (ctx cfg tBps tMin : UInt64) : SolanaM Unit := do
  let bpsPtr := if tBps == 1 then ctx + CtxUpdateConfig.arg_new_fee_bps + 8 else cfg + DcaConfig.f_fee_bps
  let minPtr := if tMin == 1 then ctx + CtxUpdateConfig.arg_new_min_fee_lamports + 8
    else cfg + DcaConfig.f_min_fee_lamports
  let feeBps ← loadU64 bpsPtr 0
  let minFee ← loadU64 minPtr 0
  validateFeeParams feeBps minFee
  storeU64 cfg DcaConfig.f_fee_bps feeBps
  storeU64 cfg DcaConfig.f_min_fee_lamports minFee

@[noinline] def updateFrequency (ctx cfg : UInt64) : SolanaM Unit := do
  let f ← loadU64 ctx (CtxUpdateConfig.arg_new_default_cycle_frequency + 8)
  validateCycleFrequency f
  storeU64 cfg DcaConfig.f_default_cycle_frequency f

@[noinline] def updateNumCycles (ctx cfg : UInt64) : SolanaM Unit := do
  let n ← loadU64 ctx (CtxUpdateConfig.arg_new_default_num_cycles + 8)
  validateNumCycles n
  storeU64 cfg DcaConfig.f_default_num_cycles n

@[noinline] def handleUpdateConfig (ctx progId : Ptr) : SolanaM Unit := do
  let cfg := ctx + CtxUpdateConfig.configRec
  let tKeeper ← loadU64 ctx CtxUpdateConfig.arg_new_keeper
  if tKeeper == 1 then
    let k ← loadU64 ctx (CtxUpdateConfig.arg_new_keeper + 8)
    storeU64 cfg DcaConfig.f_keeper k
  let tVault ← loadU64 ctx CtxUpdateConfig.arg_new_fee_vault
  if tVault == 1 then
    let v ← loadU64 ctx (CtxUpdateConfig.arg_new_fee_vault + 8)
    storeU64 cfg DcaConfig.f_fee_vault v
  let tBps ← loadU64 ctx CtxUpdateConfig.arg_new_fee_bps
  let tMin ← loadU64 ctx CtxUpdateConfig.arg_new_min_fee_lamports
  if tBps == 1 || tMin == 1 then
    updateFees ctx cfg tBps tMin
  let tFreq ← loadU64 ctx CtxUpdateConfig.arg_new_default_cycle_frequency
  if tFreq == 1 then
    updateFrequency ctx cfg
  let tNum ← loadU64 ctx CtxUpdateConfig.arg_new_default_num_cycles
  if tNum == 1 then
    updateNumCycles ctx cfg
  let tTotal ← loadU64 ctx CtxUpdateConfig.arg_new_min_total_in_amount
  if tTotal == 1 then
    let m ← loadU64 ctx (CtxUpdateConfig.arg_new_min_total_in_amount + 8)
    storeU64 cfg DcaConfig.f_min_total_in_amount m
  let tPaused ← loadU64 ctx CtxUpdateConfig.arg_paused
  if tPaused == 1 then
    let p ← loadU64 ctx (CtxUpdateConfig.arg_paused + 8)
    storeU64 cfg DcaConfig.f_paused p
  let minTotal ← loadU64 cfg DcaConfig.f_min_total_in_amount
  let nCycles ← loadU64 cfg DcaConfig.f_default_num_cycles
  requireA (minTotal >= nCycles) errMinTotalBelowNumCycles

/-! ### `propose_admin`, `accept_admin` -/

@[noinline] def handleProposeAdmin (ctx progId : Ptr) : SolanaM Unit := do
  let cfg := ctx + CtxProposeAdmin.configRec
  let newAdmin ← loadU64 ctx CtxProposeAdmin.arg_new_admin
  storeU64 cfg DcaConfig.f_pending_admin 1
  storeU64 cfg (DcaConfig.f_pending_admin + 8) newAdmin

@[noinline] def handleAcceptAdmin (ctx progId : Ptr) : SolanaM Unit := do
  let cfg := ctx + CtxAcceptAdmin.configRec
  let na ← loadU64 ctx CtxAcceptAdmin.new_admin
  storeU64 cfg DcaConfig.f_admin (AccountView.keyPtr na)
  storeU64 cfg DcaConfig.f_pending_admin 0

/-! ### `create_order` -/

/-- `require!((created_at - now).abs() <= CREATED_AT_TOLERANCE_SECS)`: the subtraction and
    `abs` (of `i64::MIN`) panic with overflow checks. -/
@[noinline] def checkCreatedAt (createdAt ts : UInt64) : SolanaM Unit := do
  let d ← subChkI64 createdAt ts
  if d == i64Min then rustPanic
  requireA (absI64 d <= 60) errInvalidCreatedAt

/-- Fill the order record and emit `OrderCreated`. -/
@[noinline] def createOrderFinish (ctx total fee per cycles frequency ts : UInt64) : SolanaM Unit := do
  let ord := ctx + CtxCreateOrder.orderRec
  let owner ← loadU64 ctx CtxCreateOrder.owner
  let inputMint ← loadU64 ctx CtxCreateOrder.input_mint
  let outputMint ← loadU64 ctx CtxCreateOrder.output_mint
  let orderAcc ← loadU64 ctx CtxCreateOrder.order
  let bumpOrder ← loadU64 ctx CtxCreateOrder.bump_order
  let bumpEscrow ← loadU64 ctx CtxCreateOrder.bump_escrow_token_account
  storeU64 ord DcaOrder.f_owner (AccountView.keyPtr owner)
  storeU64 ord DcaOrder.f_input_mint (AccountView.keyPtr inputMint)
  storeU64 ord DcaOrder.f_output_mint (AccountView.keyPtr outputMint)
  storeU64 ord DcaOrder.f_in_amount_per_cycle per
  storeU64 ord DcaOrder.f_cycles_remaining cycles
  storeU64 ord DcaOrder.f_initial_num_cycles cycles
  storeU64 ord DcaOrder.f_cycle_frequency frequency
  storeU64 ord DcaOrder.f_next_cycle_at ts
  storeU64 ord DcaOrder.f_is_active 1
  storeU64 ord DcaOrder.f_bump bumpOrder
  storeU64 ord DcaOrder.f_escrow_bump bumpEscrow
  let ev ← stackAlloc OrderCreated.cells
  storeU64 ev OrderCreated.f_order (AccountView.keyPtr orderAcc)
  storeU64 ev OrderCreated.f_owner (AccountView.keyPtr owner)
  storeU64 ev OrderCreated.f_input_mint (AccountView.keyPtr inputMint)
  storeU64 ev OrderCreated.f_output_mint (AccountView.keyPtr outputMint)
  storeU64 ev OrderCreated.f_total_amount total
  storeU64 ev OrderCreated.f_per_cycle per
  storeU64 ev OrderCreated.f_cycles cycles
  storeU64 ev OrderCreated.f_frequency frequency
  storeU64 ev OrderCreated.f_fee_paid fee
  OrderCreated.emit ev

@[noinline] def handleCreateOrder (ctx progId : Ptr) : SolanaM Unit := do
  let cfg := ctx + CtxCreateOrder.configRec
  let frequency ← loadU64 cfg DcaConfig.f_default_cycle_frequency
  let cycles ← loadU64 cfg DcaConfig.f_default_num_cycles
  let ts ← clockUnixTimestamp
  let createdAt ← loadU64 ctx CtxCreateOrder.arg_created_at
  checkCreatedAt createdAt ts
  let total ← loadU64 ctx CtxCreateOrder.arg_total_in_amount
  let minTotal ← loadU64 cfg DcaConfig.f_min_total_in_amount
  requireA (total >= minTotal) errTotalAmountBelowMinimum
  let feeBps ← loadU64 cfg DcaConfig.f_fee_bps
  let minFee ← loadU64 cfg DcaConfig.f_min_fee_lamports
  let fee ← computeFee total feeBps minFee
  let net ← subOr total fee (aerr errInvalidAmount)
  let per ← divChk net cycles
  requireA (per > 0) errInvalidAmount
  let owner ← loadU64 ctx CtxCreateOrder.owner
  let tok ← loadU64 ctx CtxCreateOrder.token_program
  let userAta ← loadU64 ctx CtxCreateOrder.user_input_ata
  let escrow ← loadU64 ctx CtxCreateOrder.escrow_token_account
  tokTransfer tok userAta escrow owner net 0 0
  if fee > 0 then
    let feeVault ← loadU64 ctx CtxCreateOrder.fee_vault
    tokTransfer tok userAta feeVault owner fee 0 0
  createOrderFinish ctx total fee per cycles frequency ts

/-! ### `execute_cycle` -/

/-- Final cycle: drain the residual escrow balance (re-read after the CPI: `reload()`) to the
    owner's ATA, close the escrow to the owner, then `order.close(owner)`. -/
@[noinline] def executeFinal (ctx signer : Ptr) : SolanaM Unit := do
  let tok ← loadU64 ctx CtxExecuteCycle.token_program
  let escrow ← loadU64 ctx CtxExecuteCycle.escrow_token_account
  let auth ← loadU64 ctx CtxExecuteCycle.escrow_authority
  let userAta ← loadU64 ctx CtxExecuteCycle.user_input_ata
  let owner ← loadU64 ctx CtxExecuteCycle.owner
  let orderAcc ← loadU64 ctx CtxExecuteCycle.order
  let residual ← tokAmount escrow
  if residual > 0 then
    tokTransfer tok escrow userAta auth residual signer 1
  tokCloseAccount tok escrow owner auth signer 1
  anchorClosePanic orderAcc owner

@[noinline] def handleExecuteCycle (ctx progId : Ptr) : SolanaM Unit := do
  let ord := ctx + CtxExecuteCycle.orderRec
  let ts ← clockUnixTimestamp
  let nextAt ← loadU64 ord DcaOrder.f_next_cycle_at
  requireA (sGe ts nextAt) errCycleTooEarly
  let cyc ← loadU64 ord DcaOrder.f_cycles_remaining
  requireA (cyc > 0) errOrderComplete
  let swap ← loadU64 ord DcaOrder.f_in_amount_per_cycle
  let orderAcc ← loadU64 ctx CtxExecuteCycle.order
  let bump ← loadU64 ctx CtxExecuteCycle.bump_escrow_authority
  let sd ← stackAlloc 48
  let lit ← stackAlloc 16
  let bumpB ← stackAlloc 8
  let signer ← stackAlloc 16
  escrowAuthSigner sd lit bumpB signer (AccountView.keyPtr orderAcc) bump
  let tok ← loadU64 ctx CtxExecuteCycle.token_program
  let escrow ← loadU64 ctx CtxExecuteCycle.escrow_token_account
  let auth ← loadU64 ctx CtxExecuteCycle.escrow_authority
  let keeperAta ← loadU64 ctx CtxExecuteCycle.keeper_input_ata
  tokTransfer tok escrow keeperAta auth swap signer 1
  let cycNew ← subOr cyc 1 (aerr errMathOverflow)
  storeU64 ord DcaOrder.f_cycles_remaining cycNew
  let nextAt2 ← loadU64 ord DcaOrder.f_next_cycle_at
  let freq ← loadU64 ord DcaOrder.f_cycle_frequency
  let next ← addOrI64 nextAt2 freq (aerr errMathOverflow)
  storeU64 ord DcaOrder.f_next_cycle_at next
  if cycNew == 0 then
    storeU64 ord DcaOrder.f_is_active 0
  let ev ← stackAlloc CycleExecuted.cells
  storeU64 ev CycleExecuted.f_order (AccountView.keyPtr orderAcc)
  storeU64 ev CycleExecuted.f_cycles_remaining cycNew
  storeU64 ev CycleExecuted.f_swap_amount swap
  storeU64 ev CycleExecuted.f_timestamp ts
  CycleExecuted.emit ev
  if cycNew == 0 then
    executeFinal ctx signer

/-! ### `refund_cycle` -/

@[noinline] def handleRefundCycle (ctx progId : Ptr) : SolanaM Unit := do
  let ord := ctx + CtxRefundCycle.orderRec
  let refund ← loadU64 ord DcaOrder.f_in_amount_per_cycle
  let tok ← loadU64 ctx CtxRefundCycle.token_program
  let keeper ← loadU64 ctx CtxRefundCycle.keeper
  let keeperAta ← loadU64 ctx CtxRefundCycle.keeper_input_ata
  let escrow ← loadU64 ctx CtxRefundCycle.escrow_token_account
  tokTransfer tok keeperAta escrow keeper refund 0 0
  let cyc ← loadU64 ord DcaOrder.f_cycles_remaining
  let initial ← loadU64 ord DcaOrder.f_initial_num_cycles
  requireA (cyc < initial) errCycleOverRefund
  let cycNew ← addOr cyc 1 (aerr errMathOverflow)
  storeU64 ord DcaOrder.f_cycles_remaining cycNew
  let nextAt ← loadU64 ord DcaOrder.f_next_cycle_at
  let freq ← loadU64 ord DcaOrder.f_cycle_frequency
  let next ← subOrI64 nextAt freq (aerr errMathOverflow)
  storeU64 ord DcaOrder.f_next_cycle_at next
  let orderAcc ← loadU64 ctx CtxRefundCycle.order
  let ts ← clockUnixTimestamp
  let ev ← stackAlloc CycleRefunded.cells
  storeU64 ev CycleRefunded.f_order (AccountView.keyPtr orderAcc)
  storeU64 ev CycleRefunded.f_cycles_remaining cycNew
  storeU64 ev CycleRefunded.f_refund_amount refund
  storeU64 ev CycleRefunded.f_timestamp ts
  CycleRefunded.emit ev

/-! ### `cancel_order` (the `close = owner` runs in `exit`) -/

@[noinline] def handleCancelOrder (ctx progId : Ptr) : SolanaM Unit := do
  let escrow ← loadU64 ctx CtxCancelOrder.escrow_token_account
  let remaining ← tokAmount escrow
  let orderAcc ← loadU64 ctx CtxCancelOrder.order
  let bump ← loadU64 ctx CtxCancelOrder.bump_escrow_authority
  let sd ← stackAlloc 48
  let lit ← stackAlloc 16
  let bumpB ← stackAlloc 8
  let signer ← stackAlloc 16
  escrowAuthSigner sd lit bumpB signer (AccountView.keyPtr orderAcc) bump
  let tok ← loadU64 ctx CtxCancelOrder.token_program
  let auth ← loadU64 ctx CtxCancelOrder.escrow_authority
  let userAta ← loadU64 ctx CtxCancelOrder.user_input_ata
  let owner ← loadU64 ctx CtxCancelOrder.owner
  if remaining > 0 then
    tokTransfer tok escrow userAta auth remaining signer 1
  tokCloseAccount tok escrow owner auth signer 1
  let ev ← stackAlloc OrderCancelled.cells
  storeU64 ev OrderCancelled.f_order (AccountView.keyPtr orderAcc)
  storeU64 ev OrderCancelled.f_owner (AccountView.keyPtr owner)
  storeU64 ev OrderCancelled.f_refunded_amount remaining
  OrderCancelled.emit ev

end Gen.HolderScanDca
