/- Handlers of token-swap (solana-developers/program-examples tokens/token-swap/anchor, Anchor
   1.2.1) over the context cells of Gen.TokenSwap.Types. Validation (PDAs, mint and ATA creation,
   associated-token checks) and `exit` are generated. The AMM arithmetic (`depositMath`, the
   128-bit helpers of Sol2Lean.U128) and the `msg!` formatter are the hand port's (Ports.TokenSwap). -/
import Gen.TokenSwap.Types
import Ports.TokenSwap

open LeanSVM
open Sol2Lean

namespace Gen.TokenSwap

/-- The pool authority's signer seeds `[pool.amm, mint_a, mint_b, b"authority", [bump]]` at `sb`
    (128 bytes): `[0..9] "authority" · [16] bump · [24..104] seeds · [104] signer`. -/
@[noinline] def authoritySigner (sb ammPtr mintA mintB : Ptr) (bump : UInt64) : SolanaM Ptr := do
  storeU64 sb 0 0x7469726f68747561   -- "authorit"
  storeU8 sb 8 0x79                   -- "y"
  storeU8 sb 16 bump.toUInt8
  seedAt (sb + 24) 0 ammPtr 32
  seedAt (sb + 24) 1 mintA 32
  seedAt (sb + 24) 2 mintB 32
  seedAt (sb + 24) 3 sb 9
  seedAt (sb + 24) 4 (sb + 16) 1
  signerAt (sb + 104) (sb + 24) 5
  return sb + 104

/-- `amm.id = id; amm.admin = admin.key(); amm.fee = fee`. -/
@[noinline] def handleCreateAmm (ctx _progId : Ptr) : SolanaM Unit := do
  let r := ctx + CtxCreateAmm.ammRec
  storeU64 r Amm.f_id (← loadU64 ctx CtxCreateAmm.arg_id)
  storeU64 r Amm.f_admin (AccountView.keyPtr (← loadU64 ctx CtxCreateAmm.admin))
  storeU64 r Amm.f_fee (← loadU64 ctx CtxCreateAmm.arg_fee)

/-- `pool.amm = amm.key(); pool.mint_a = mint_a.key(); pool.mint_b = mint_b.key()`. -/
@[noinline] def handleCreatePool (ctx _progId : Ptr) : SolanaM Unit := do
  let r := ctx + CtxCreatePool.poolRec
  storeU64 r Pool.f_amm (AccountView.keyPtr (← loadU64 ctx CtxCreatePool.amm))
  storeU64 r Pool.f_mint_a (AccountView.keyPtr (← loadU64 ctx CtxCreatePool.mint_a))
  storeU64 r Pool.f_mint_b (AccountView.keyPtr (← loadU64 ctx CtxCreatePool.mint_b))

@[noinline] def handleDepositLiquidity (ctx _progId : Ptr) : SolanaM Unit := do
  let depositor ← loadU64 ctx CtxDepositLiquidity.depositor
  let lpMint ← loadU64 ctx CtxDepositLiquidity.mint_liquidity
  let poolA ← loadU64 ctx CtxDepositLiquidity.pool_account_a
  let poolB ← loadU64 ctx CtxDepositLiquidity.pool_account_b
  let depA ← loadU64 ctx CtxDepositLiquidity.depositor_account_a
  let depB ← loadU64 ctx CtxDepositLiquidity.depositor_account_b
  let tok ← loadU64 ctx CtxDepositLiquidity.token_program
  let c ← stackAlloc 24
  Ports.TokenSwap.depositMath (← loadU64 ctx CtxDepositLiquidity.arg_amount_a) (← loadU64 ctx CtxDepositLiquidity.arg_amount_b)
    (← tokAmount depA) (← tokAmount depB) (← tokAmount poolA) (← tokAmount poolB) (← mintSupply lpMint) c
    Src.instructions_deposit_liquidity
  tokTransfer tok depA poolA depositor (← loadU64 c 0) 0 0
  tokTransfer tok depB poolB depositor (← loadU64 c 8) 0 0
  let sb ← stackAlloc 128
  let signer ← authoritySigner sb (← loadU64 (ctx + CtxDepositLiquidity.poolRec) Pool.f_amm)
    (AccountView.keyPtr (← loadU64 ctx CtxDepositLiquidity.mint_a)) (AccountView.keyPtr (← loadU64 ctx CtxDepositLiquidity.mint_b))
    (← loadU64 ctx CtxDepositLiquidity.bump_pool_authority)
  tokMintTo tok lpMint (← loadU64 ctx CtxDepositLiquidity.depositor_account_liquidity)
    (← loadU64 ctx CtxDepositLiquidity.pool_authority) (← loadU64 c 16) signer 1

@[noinline] def handleWithdrawLiquidity (ctx _progId : Ptr) : SolanaM Unit := do
  let amount ← loadU64 ctx CtxWithdrawLiquidity.arg_amount
  let lpMint ← loadU64 ctx CtxWithdrawLiquidity.mint_liquidity
  let poolA ← loadU64 ctx CtxWithdrawLiquidity.pool_account_a
  let poolB ← loadU64 ctx CtxWithdrawLiquidity.pool_account_b
  let tok ← loadU64 ctx CtxWithdrawLiquidity.token_program
  let auth ← loadU64 ctx CtxWithdrawLiquidity.pool_authority
  let sb ← stackAlloc 128
  let signer ← authoritySigner sb (← loadU64 (ctx + CtxWithdrawLiquidity.poolRec) Pool.f_amm)
    (AccountView.keyPtr (← loadU64 ctx CtxWithdrawLiquidity.mint_a)) (AccountView.keyPtr (← loadU64 ctx CtxWithdrawLiquidity.mint_b))
    (← loadU64 ctx CtxWithdrawLiquidity.bump_pool_authority)
  let supply ← mintSupply lpMint
  let sLo := supply + Ports.TokenSwap.minimumLiquidity
  let sHi : UInt64 := if sLo < supply then 1 else 0
  let t ← stackAlloc 16
  mulDiv128 amount (← tokAmount poolA) sHi sLo t
  tokTransfer tok poolA (← loadU64 ctx CtxWithdrawLiquidity.depositor_account_a) auth (← loadU64 t 0) signer 1
  mulDiv128 amount (← tokAmount poolB) sHi sLo t
  tokTransfer tok poolB (← loadU64 ctx CtxWithdrawLiquidity.depositor_account_b) auth (← loadU64 t 0) signer 1
  tokBurn tok (← loadU64 ctx CtxWithdrawLiquidity.depositor_account_liquidity) lpMint
    (← loadU64 ctx CtxWithdrawLiquidity.depositor) amount 0 0

@[noinline] def handleSwapExactTokensForTokens (ctx _progId : Ptr) : SolanaM Unit := do
  let swapA := (← loadU64 ctx CtxSwapExactTokensForTokens.arg_swap_a) == 1
  let inAmt ← loadU64 ctx CtxSwapExactTokensForTokens.arg_input_amount
  let minOut ← loadU64 ctx CtxSwapExactTokensForTokens.arg_min_output_amount
  let trader ← loadU64 ctx CtxSwapExactTokensForTokens.trader
  let poolA ← loadU64 ctx CtxSwapExactTokensForTokens.pool_account_a
  let poolB ← loadU64 ctx CtxSwapExactTokensForTokens.pool_account_b
  let trA ← loadU64 ctx CtxSwapExactTokensForTokens.trader_account_a
  let trB ← loadU64 ctx CtxSwapExactTokensForTokens.trader_account_b
  let tok ← loadU64 ctx CtxSwapExactTokensForTokens.token_program
  let auth ← loadU64 ctx CtxSwapExactTokensForTokens.pool_authority
  let balA ← tokAmount trA
  let balB ← tokAmount trB
  let inp :=
    if swapA && inAmt > balA then balA
    else if !swapA && inAmt > balB then balB
    else inAmt
  let fee ← loadU64 (ctx + CtxSwapExactTokensForTokens.ammRec) Amm.f_fee
  let t ← stackAlloc 32
  mulDiv128 inp fee 0 10000 t
  let feeAmt ← loadU64 t 0
  SolanaM.require (feeAmt <= inp) (aerr errMathOverflow)
  let taxed := inp - feeAmt
  let pa ← tokAmount poolA
  let pb ← tokAmount poolB
  let resIn := if swapA then pa else pb
  let resOut := if swapA then pb else pa
  let dLo := resIn + taxed
  let dHi : UInt64 := if dLo < resIn then 1 else 0
  SolanaM.require (dHi != 0 || dLo != 0) (aerr errMathOverflow)
  mulDiv128 taxed resOut dHi dLo t
  let output ← loadU64 t 0
  SolanaM.require (output >= minOut) (errAt errOutputTooSmall Src.instructions_swap_exact_tokens_for_tokens 57)
  mul64x64 pa pb (t + 16)   -- invariant before the trade
  let sb ← stackAlloc 128
  let signer ← authoritySigner sb (← loadU64 (ctx + CtxSwapExactTokensForTokens.poolRec) Pool.f_amm)
    (AccountView.keyPtr (← loadU64 ctx CtxSwapExactTokensForTokens.mint_a))
    (AccountView.keyPtr (← loadU64 ctx CtxSwapExactTokensForTokens.mint_b))
    (← loadU64 ctx CtxSwapExactTokensForTokens.bump_pool_authority)
  if swapA then
    tokTransfer tok trA poolA trader inp 0 0
    tokTransfer tok poolB trB auth output signer 1
  else
    tokTransfer tok poolA trA auth output signer 1
    tokTransfer tok trB poolB trader inp 0 0
  Ports.TokenSwap.logTraded inp taxed output
  mul64x64 (← tokAmount poolA) (← tokAmount poolB) t
  let invHi ← loadU64 t 24
  let invLo ← loadU64 t 16
  SolanaM.require (!(lt128 (← loadU64 t 8) (← loadU64 t 0) invHi invLo))
    (errAt errInvariantViolated Src.instructions_swap_exact_tokens_for_tokens 137)

end Gen.TokenSwap
