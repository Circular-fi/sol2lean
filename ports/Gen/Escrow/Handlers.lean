/- Handlers of escrow (solana-developers/program-examples tokens/escrow/anchor, Anchor 1.2.1) over
   the context cells of Gen.Escrow.Types. Validation (Token-2022 interface checks, ATA creation,
   the offer PDA) and `exit` (the `Offer` record written back, or closed into the maker) are
   generated. -/
import Gen.Escrow.Types

open LeanSVM
open Sol2Lean

namespace Gen.Escrow

/-- The offer's signer seeds `[b"offer", maker, id.to_le_bytes(), [bump]]` at `sb` (96 bytes):
    `[0..5] "offer" · [8] id · [16] bump · [24..88] seeds · [88] signer`. Returns the signer. -/
@[noinline] def offerSigner (sb : Ptr) (maker : AccountView) (offer : Ptr) : SolanaM Ptr := do
  storeU32 sb 0 0x6566666f   -- "offe"
  storeU8 sb 4 0x72          -- "r"
  storeU64 sb 8 (← loadU64 offer Offer.f_id)
  storeU8 sb 16 (← loadU64 offer Offer.f_bump).toUInt8
  seedAt (sb + 24) 0 sb 5
  seedAt (sb + 24) 1 (AccountView.keyPtr maker) 32
  seedAt (sb + 24) 2 (sb + 8) 8
  seedAt (sb + 24) 3 (sb + 16) 1
  signerAt (sb + 88) (sb + 24) 4
  return sb + 88

/-- `transfer_checked(maker_a → vault, offered, mint_a.decimals)`, then
    `offer.set_inner(Offer { id, maker, token_mint_a, token_mint_b, token_b_wanted_amount, bump })`. -/
@[noinline] def handleMakeOffer (ctx _progId : Ptr) : SolanaM Unit := do
  let maker ← loadU64 ctx CtxMakeOffer.maker
  let mintA ← loadU64 ctx CtxMakeOffer.token_mint_a
  tokTransferChecked (← loadU64 ctx CtxMakeOffer.token_program) (← loadU64 ctx CtxMakeOffer.maker_token_account_a)
    mintA (← loadU64 ctx CtxMakeOffer.vault) maker (← loadU64 ctx CtxMakeOffer.arg_token_a_offered_amount)
    (← mintDecimals mintA) 0 0
  let o := ctx + CtxMakeOffer.offerRec
  storeU64 o Offer.f_id (← loadU64 ctx CtxMakeOffer.arg_id)
  storeU64 o Offer.f_maker (AccountView.keyPtr maker)
  storeU64 o Offer.f_token_mint_a (AccountView.keyPtr mintA)
  storeU64 o Offer.f_token_mint_b (AccountView.keyPtr (← loadU64 ctx CtxMakeOffer.token_mint_b))
  storeU64 o Offer.f_token_b_wanted_amount (← loadU64 ctx CtxMakeOffer.arg_token_b_wanted_amount)
  storeU64 o Offer.f_bump (← loadU64 ctx CtxMakeOffer.bump_offer)

/-- The wanted tokens to the maker, then the vault's tokens to the taker and the vault closed
    into the maker, both signed by the offer (the offer itself is closed by `exit`). -/
@[noinline] def handleTakeOffer (ctx _progId : Ptr) : SolanaM Unit := do
  let tok ← loadU64 ctx CtxTakeOffer.token_program
  let taker ← loadU64 ctx CtxTakeOffer.taker
  let maker ← loadU64 ctx CtxTakeOffer.maker
  let mintA ← loadU64 ctx CtxTakeOffer.token_mint_a
  let mintB ← loadU64 ctx CtxTakeOffer.token_mint_b
  let vault ← loadU64 ctx CtxTakeOffer.vault
  let offer ← loadU64 ctx CtxTakeOffer.offer
  let o := ctx + CtxTakeOffer.offerRec
  tokTransferChecked tok (← loadU64 ctx CtxTakeOffer.taker_token_account_b) mintB
    (← loadU64 ctx CtxTakeOffer.maker_token_account_b) taker (← loadU64 o Offer.f_token_b_wanted_amount)
    (← mintDecimals mintB) 0 0
  let sb ← stackAlloc 104
  let signer ← offerSigner sb maker o
  tokTransferChecked tok vault mintA (← loadU64 ctx CtxTakeOffer.taker_token_account_a) offer
    (← tokAmount vault) (← mintDecimals mintA) signer 1
  tokCloseAccount tok vault maker offer signer 1

/-- The vault's tokens back to the maker and the vault closed, signed by the offer. -/
@[noinline] def handleRefundOffer (ctx _progId : Ptr) : SolanaM Unit := do
  let tok ← loadU64 ctx CtxRefundOffer.token_program
  let maker ← loadU64 ctx CtxRefundOffer.maker
  let mintA ← loadU64 ctx CtxRefundOffer.token_mint_a
  let vault ← loadU64 ctx CtxRefundOffer.vault
  let offer ← loadU64 ctx CtxRefundOffer.offer
  let sb ← stackAlloc 104
  let signer ← offerSigner sb maker (ctx + CtxRefundOffer.offerRec)
  tokTransferChecked tok vault mintA (← loadU64 ctx CtxRefundOffer.maker_token_account_a) offer
    (← tokAmount vault) (← mintDecimals mintA) signer 1
  tokCloseAccount tok vault maker offer signer 1

end Gen.Escrow
