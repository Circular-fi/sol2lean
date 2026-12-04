/- Handlers of `holderscan_dca`: the instruction bodies, over the context cells of
   Gen.HolderScanDca.Types (accounts, decoded records, arguments). Template generated once. -/
import Gen.HolderScanDca.Types

open LeanSVM
open Sol2Lean

set_option linter.unusedVariables false  -- generated code: contexts and records are passed whole
namespace Gen.HolderScanDca

/-! ### Shared validation helpers (`initialize_config.rs`) -/

/-- `validate_fee_params`: `fee_bps <= MAX_FEE_BPS (300)`, `min_fee_lamports <= 1_000_000_000`. -/
@[noinline] def validateFeeParams (feeBps minFee : UInt64) : SolanaM Unit := do
  requireA (feeBps <= 300) errFeeTooHigh
  requireA (minFee <= 1000000000) errFeeTooHigh

/-- `validate_cycle_frequency` (i64): `>= 60` else `FrequencyTooLow`, `<= 30 days` else
    `FrequencyTooHigh`. -/
@[noinline] def validateCycleFrequency (freq : UInt64) : SolanaM Unit := do
  requireA (sGe freq 60) errFrequencyTooLow
  requireA (sLe freq 2592000) errFrequencyTooHigh

/-- `validate_num_cycles`: `> 0` else `InvalidAmount`, `<= 1000` else `NumCyclesTooHigh`. -/
@[noinline] def validateNumCycles (n : UInt64) : SolanaM Unit := do
  requireA (n > 0) errInvalidAmount
  requireA (n <= 1000) errNumCyclesTooHigh

/-- `opt.unwrap_or(fallback)`: the option's value when its tag cell is 1, else the cell at
    `fallback`. -/
@[noinline] def optOr (opt fallback : Ptr) : SolanaM UInt64 := do
  let t ← loadU64 opt 0
  if t == 1 then loadU64 opt 8 else loadU64 fallback 0

/-! ### initialize_config -/

@[noinline] def handleInitializeConfig (ctx progId : Ptr) : SolanaM Unit := do
  let feeBps ← loadU64 ctx CtxInitializeConfig.arg_fee_bps
  let minFee ← loadU64 ctx CtxInitializeConfig.arg_min_fee_lamports
  validateFeeParams feeBps minFee
  let freq ← loadU64 ctx CtxInitializeConfig.arg_default_cycle_frequency
  validateCycleFrequency freq
  let n ← loadU64 ctx CtxInitializeConfig.arg_default_num_cycles
  validateNumCycles n
  let minTotal ← loadU64 ctx CtxInitializeConfig.arg_min_total_in_amount
  requireA (minTotal >= n) errMinTotalBelowNumCycles
  let admin ← loadU64 ctx CtxInitializeConfig.admin
  let r := ctx + CtxInitializeConfig.configRec
  storeU64 r DcaConfig.f_admin (AccountView.keyPtr admin)
  storeU64 r DcaConfig.f_pending_admin 0
  let feeVault ← loadU64 ctx CtxInitializeConfig.arg_fee_vault
  storeU64 r DcaConfig.f_fee_vault feeVault
  let keeper ← loadU64 ctx CtxInitializeConfig.arg_keeper
  storeU64 r DcaConfig.f_keeper keeper
  storeU64 r DcaConfig.f_fee_bps feeBps
  storeU64 r DcaConfig.f_min_fee_lamports minFee
  storeU64 r DcaConfig.f_default_cycle_frequency freq
  storeU64 r DcaConfig.f_default_num_cycles n
  storeU64 r DcaConfig.f_min_total_in_amount minTotal
  storeU64 r DcaConfig.f_paused 0
  let bump ← loadU64 ctx CtxInitializeConfig.bump_config
  storeU64 r DcaConfig.f_bump bump

/-! ### update_config -/

/-- The fee block of `update_config`, run when either fee option is `Some`. -/
@[noinline] def updateFees (ctx r : Ptr) : SolanaM Unit := do
  let fb ← optOr (ctx + CtxUpdateConfig.arg_new_fee_bps) (r + DcaConfig.f_fee_bps)
  let mf ← optOr (ctx + CtxUpdateConfig.arg_new_min_fee_lamports) (r + DcaConfig.f_min_fee_lamports)
  validateFeeParams fb mf
  storeU64 r DcaConfig.f_fee_bps fb
  storeU64 r DcaConfig.f_min_fee_lamports mf

@[noinline] def updateFreq (ctx r : Ptr) : SolanaM Unit := do
  let v ← loadU64 ctx (CtxUpdateConfig.arg_new_default_cycle_frequency + 8)
  validateCycleFrequency v
  storeU64 r DcaConfig.f_default_cycle_frequency v

@[noinline] def updateNumCycles (ctx r : Ptr) : SolanaM Unit := do
  let v ← loadU64 ctx (CtxUpdateConfig.arg_new_default_num_cycles + 8)
  validateNumCycles v
  storeU64 r DcaConfig.f_default_num_cycles v

/-- `if let Some(v) = opt { field = v }` for a one-cell value (or a `Pubkey` pointer cell). -/
@[noinline] def setIfSome (opt dst : Ptr) : SolanaM Unit := do
  let t ← loadU64 opt 0
  if t == 1 then
    let v ← loadU64 opt 8
    storeU64 dst 0 v

@[noinline] def handleUpdateConfig (ctx progId : Ptr) : SolanaM Unit := do
  let r := ctx + CtxUpdateConfig.configRec
  setIfSome (ctx + CtxUpdateConfig.arg_new_keeper) (r + DcaConfig.f_keeper)
  setIfSome (ctx + CtxUpdateConfig.arg_new_fee_vault) (r + DcaConfig.f_fee_vault)
  let tb ← loadU64 ctx CtxUpdateConfig.arg_new_fee_bps
  let tm ← loadU64 ctx CtxUpdateConfig.arg_new_min_fee_lamports
  if tb == 1 || tm == 1 then
    updateFees ctx r
  let tf ← loadU64 ctx CtxUpdateConfig.arg_new_default_cycle_frequency
  if tf == 1 then
    updateFreq ctx r
  let tn ← loadU64 ctx CtxUpdateConfig.arg_new_default_num_cycles
  if tn == 1 then
    updateNumCycles ctx r
  setIfSome (ctx + CtxUpdateConfig.arg_new_min_total_in_amount) (r + DcaConfig.f_min_total_in_amount)
  setIfSome (ctx + CtxUpdateConfig.arg_paused) (r + DcaConfig.f_paused)
  let minTotal ← loadU64 r DcaConfig.f_min_total_in_amount
  let nCycles ← loadU64 r DcaConfig.f_default_num_cycles
  requireA (minTotal >= nCycles) errMinTotalBelowNumCycles

/-! ### propose_admin / accept_admin -/

@[noinline] def handleProposeAdmin (ctx progId : Ptr) : SolanaM Unit := do
  let r := ctx + CtxProposeAdmin.configRec
  let p ← loadU64 ctx CtxProposeAdmin.arg_new_admin
  storeU64 r DcaConfig.f_pending_admin 1
  storeU64 r (DcaConfig.f_pending_admin + 8) p

@[noinline] def handleAcceptAdmin (ctx progId : Ptr) : SolanaM Unit := do
  let r := ctx + CtxAcceptAdmin.configRec
  let newAdmin ← loadU64 ctx CtxAcceptAdmin.new_admin
  storeU64 r DcaConfig.f_admin (AccountView.keyPtr newAdmin)
  storeU64 r DcaConfig.f_pending_admin 0

/-! ### create_order -/

/-- `config.compute_fee(total)`: `max(((total as u128) * fee_bps / 10_000) as u64, min_fee)`
    (never `None`: a `u64 × u16` product fits in `u128`). -/
@[noinline] def computeFee (total feeBps minFee : UInt64) : SolanaM UInt64 := do
  let q ← stackAlloc 16
  mulDiv128 total feeBps 0 10000 q
  let pct ← loadU64 q 0
  return maxU pct minFee

@[noinline] def handleCreateOrder (ctx progId : Ptr) : SolanaM Unit := do
  let cfg := ctx + CtxCreateOrder.configRec
  let frequency ← loadU64 cfg DcaConfig.f_default_cycle_frequency
  let cycles ← loadU64 cfg DcaConfig.f_default_num_cycles
  let ts ← clockUnixTimestamp
  let createdAt ← loadU64 ctx CtxCreateOrder.arg_created_at
  -- `(created_at - clock.unix_timestamp).abs()`: both panic on overflow
  let d ← subChkI64 createdAt ts
  if d == i64Min then rustPanic
  requireA (absI64 d <= 60) errInvalidCreatedAt
  let total ← loadU64 ctx CtxCreateOrder.arg_total_in_amount
  let minTotal ← loadU64 cfg DcaConfig.f_min_total_in_amount
  requireA (total >= minTotal) errTotalAmountBelowMinimum
  let feeBps ← loadU64 cfg DcaConfig.f_fee_bps
  let minFee ← loadU64 cfg DcaConfig.f_min_fee_lamports
  let fee ← computeFee total feeBps minFee
  let net ← subOr total fee (aerr errInvalidAmount)
  let perCycle ← divChk net cycles
  requireA (perCycle > 0) errInvalidAmount
  let owner ← loadU64 ctx CtxCreateOrder.owner
  let inputMint ← loadU64 ctx CtxCreateOrder.input_mint
  let outputMint ← loadU64 ctx CtxCreateOrder.output_mint
  let order ← loadU64 ctx CtxCreateOrder.order
  let escrow ← loadU64 ctx CtxCreateOrder.escrow_token_account
  let userAta ← loadU64 ctx CtxCreateOrder.user_input_ata
  let feeVault ← loadU64 ctx CtxCreateOrder.fee_vault
  let tok ← loadU64 ctx CtxCreateOrder.token_program
  tokTransfer tok userAta escrow owner net 0 0
  if fee > 0 then
    tokTransfer tok userAta feeVault owner fee 0 0
  let r := ctx + CtxCreateOrder.orderRec
  storeU64 r DcaOrder.f_owner (AccountView.keyPtr owner)
  storeU64 r DcaOrder.f_input_mint (AccountView.keyPtr inputMint)
  storeU64 r DcaOrder.f_output_mint (AccountView.keyPtr outputMint)
  storeU64 r DcaOrder.f_in_amount_per_cycle perCycle
  storeU64 r DcaOrder.f_cycles_remaining cycles
  storeU64 r DcaOrder.f_initial_num_cycles cycles
  storeU64 r DcaOrder.f_cycle_frequency frequency
  storeU64 r DcaOrder.f_next_cycle_at ts
  storeU64 r DcaOrder.f_is_active 1
  let bumpOrder ← loadU64 ctx CtxCreateOrder.bump_order
  storeU64 r DcaOrder.f_bump bumpOrder
  let bumpEscrow ← loadU64 ctx CtxCreateOrder.bump_escrow_token_account
  storeU64 r DcaOrder.f_escrow_bump bumpEscrow
  let ev ← stackAlloc OrderCreated.cells
  storeU64 ev OrderCreated.f_order (AccountView.keyPtr order)
  storeU64 ev OrderCreated.f_owner (AccountView.keyPtr owner)
  storeU64 ev OrderCreated.f_input_mint (AccountView.keyPtr inputMint)
  storeU64 ev OrderCreated.f_output_mint (AccountView.keyPtr outputMint)
  storeU64 ev OrderCreated.f_total_amount total
  storeU64 ev OrderCreated.f_per_cycle perCycle
  storeU64 ev OrderCreated.f_cycles cycles
  storeU64 ev OrderCreated.f_frequency frequency
  storeU64 ev OrderCreated.f_fee_paid fee
  OrderCreated.emit ev

/-! ### escrow authority signer -/

/-- Seeds `[b"escrow_auth", order_key, &[bump]]` in `sd` (48 bytes), the literal in `lit`
    (16 bytes) and the bump byte at `bumpB`; one signer at `signer` (16 bytes). -/
@[noinline] def escrowAuthSigner (orderKey bump lit bumpB sd signer : Ptr) : SolanaM Unit := do
  storeU64 lit 0 0x615f776f72637365   -- "escrow_a"
  storeU64 lit 8 0x0000000000687475   -- "uth"
  storeU8 bumpB 0 bump.toUInt8
  seedAt sd 0 lit 11
  seedAt sd 1 orderKey 32
  seedAt sd 2 bumpB 1
  signerAt signer sd 3

/-! ### execute_cycle -/

/-- The final cycle: drain the residual escrow balance to the owner's ATA, close the escrow to
    the owner, then `order.close(owner)`. -/
@[noinline] def executeFinal (ctx signer : Ptr) : SolanaM Unit := do
  let escrow ← loadU64 ctx CtxExecuteCycle.escrow_token_account
  let escrowAuth ← loadU64 ctx CtxExecuteCycle.escrow_authority
  let userAta ← loadU64 ctx CtxExecuteCycle.user_input_ata
  let owner ← loadU64 ctx CtxExecuteCycle.owner
  let tok ← loadU64 ctx CtxExecuteCycle.token_program
  let order ← loadU64 ctx CtxExecuteCycle.order
  -- `escrow_token_account.reload()?` then `.amount`
  let residual ← tokAmount escrow
  if residual > 0 then
    tokTransfer tok escrow userAta escrowAuth residual signer 1
  tokCloseAccount tok escrow owner escrowAuth signer 1
  anchorClosePanic order owner

@[noinline] def handleExecuteCycle (ctx progId : Ptr) : SolanaM Unit := do
  let r := ctx + CtxExecuteCycle.orderRec
  let ts ← clockUnixTimestamp
  let nextAt ← loadU64 r DcaOrder.f_next_cycle_at
  requireA (sGe ts nextAt) errCycleTooEarly
  let cyc ← loadU64 r DcaOrder.f_cycles_remaining
  requireA (cyc > 0) errOrderComplete
  let swap ← loadU64 r DcaOrder.f_in_amount_per_cycle
  let order ← loadU64 ctx CtxExecuteCycle.order
  let escrow ← loadU64 ctx CtxExecuteCycle.escrow_token_account
  let escrowAuth ← loadU64 ctx CtxExecuteCycle.escrow_authority
  let keeperAta ← loadU64 ctx CtxExecuteCycle.keeper_input_ata
  let tok ← loadU64 ctx CtxExecuteCycle.token_program
  let bump ← loadU64 ctx CtxExecuteCycle.bump_escrow_authority
  let lit ← stackAlloc 16
  let bumpB ← stackAlloc 8
  let sd ← stackAlloc 48
  let signer ← stackAlloc 16
  escrowAuthSigner (AccountView.keyPtr order) bump lit bumpB sd signer
  tokTransfer tok escrow keeperAta escrowAuth swap signer 1
  let cyc2 ← subOr cyc 1 (aerr errMathOverflow)
  storeU64 r DcaOrder.f_cycles_remaining cyc2
  let freq ← loadU64 r DcaOrder.f_cycle_frequency
  let next2 ← addOrI64 nextAt freq (aerr errMathOverflow)
  storeU64 r DcaOrder.f_next_cycle_at next2
  if cyc2 == 0 then
    storeU64 r DcaOrder.f_is_active 0
  let ev ← stackAlloc CycleExecuted.cells
  storeU64 ev CycleExecuted.f_order (AccountView.keyPtr order)
  storeU64 ev CycleExecuted.f_cycles_remaining cyc2
  storeU64 ev CycleExecuted.f_swap_amount swap
  storeU64 ev CycleExecuted.f_timestamp ts
  CycleExecuted.emit ev
  if cyc2 == 0 then
    executeFinal ctx signer

/-! ### refund_cycle -/

@[noinline] def handleRefundCycle (ctx progId : Ptr) : SolanaM Unit := do
  let r := ctx + CtxRefundCycle.orderRec
  let refund ← loadU64 r DcaOrder.f_in_amount_per_cycle
  let keeper ← loadU64 ctx CtxRefundCycle.keeper
  let keeperAta ← loadU64 ctx CtxRefundCycle.keeper_input_ata
  let escrow ← loadU64 ctx CtxRefundCycle.escrow_token_account
  let tok ← loadU64 ctx CtxRefundCycle.token_program
  let order ← loadU64 ctx CtxRefundCycle.order
  tokTransfer tok keeperAta escrow keeper refund 0 0
  let cyc ← loadU64 r DcaOrder.f_cycles_remaining
  let initN ← loadU64 r DcaOrder.f_initial_num_cycles
  requireA (cyc < initN) errCycleOverRefund
  let cyc2 ← addOr cyc 1 (aerr errMathOverflow)
  storeU64 r DcaOrder.f_cycles_remaining cyc2
  let nextAt ← loadU64 r DcaOrder.f_next_cycle_at
  let freq ← loadU64 r DcaOrder.f_cycle_frequency
  let next2 ← subOrI64 nextAt freq (aerr errMathOverflow)
  storeU64 r DcaOrder.f_next_cycle_at next2
  let ts ← clockUnixTimestamp
  let ev ← stackAlloc CycleRefunded.cells
  storeU64 ev CycleRefunded.f_order (AccountView.keyPtr order)
  storeU64 ev CycleRefunded.f_cycles_remaining cyc2
  storeU64 ev CycleRefunded.f_refund_amount refund
  storeU64 ev CycleRefunded.f_timestamp ts
  CycleRefunded.emit ev

/-! ### cancel_order -/

@[noinline] def handleCancelOrder (ctx progId : Ptr) : SolanaM Unit := do
  let owner ← loadU64 ctx CtxCancelOrder.owner
  let order ← loadU64 ctx CtxCancelOrder.order
  let escrow ← loadU64 ctx CtxCancelOrder.escrow_token_account
  let escrowAuth ← loadU64 ctx CtxCancelOrder.escrow_authority
  let userAta ← loadU64 ctx CtxCancelOrder.user_input_ata
  let tok ← loadU64 ctx CtxCancelOrder.token_program
  let remaining ← tokAmount escrow
  let bump ← loadU64 ctx CtxCancelOrder.bump_escrow_authority
  let lit ← stackAlloc 16
  let bumpB ← stackAlloc 8
  let sd ← stackAlloc 48
  let signer ← stackAlloc 16
  escrowAuthSigner (AccountView.keyPtr order) bump lit bumpB sd signer
  if remaining > 0 then
    tokTransfer tok escrow userAta escrowAuth remaining signer 1
  tokCloseAccount tok escrow owner escrowAuth signer 1
  let ev ← stackAlloc OrderCancelled.cells
  storeU64 ev OrderCancelled.f_order (AccountView.keyPtr order)
  storeU64 ev OrderCancelled.f_owner (AccountView.keyPtr owner)
  storeU64 ev OrderCancelled.f_refunded_amount remaining
  OrderCancelled.emit ev

end Gen.HolderScanDca
