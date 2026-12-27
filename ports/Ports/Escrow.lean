/-
  Ports.Escrow — hand port of solana-developers/program-examples tokens/escrow/anchor
  (Anchor 1.2.1, Token-2022 through `token_interface`) to lean-svm.

  Same ABI: program id, instruction discriminators and arguments, account order, `Offer` layout
  and discriminator, error codes. Check order follows docs/phase0/expanded/escrow.rs.
  Not reproduced: `AnchorError …` log lines.
-/
import Sol2Lean

open LeanSVM
open Sol2Lean

namespace Ports.Escrow

/-- `3o3jk7aj2aGCGsbChkgeNdHcBmeEmGA7BtpnTXdVSgtr` -/
abbrev programW0 : UInt64 := 0x875db4928d2f8329
abbrev programW1 : UInt64 := 0x82603ecc947b30ab
abbrev programW2 : UInt64 := 0x1c1dd7df0c0321ca
abbrev programW3 : UInt64 := 0xe36d1a3e9ac37565
abbrev discIxMakeOffer   : UInt64 := 0xb22c0c3b236162d6
abbrev discIxTakeOffer   : UInt64 := 0xf067c0edcff29c80
abbrev discIxRefundOffer : UInt64 := 0x4b3c79f4204612ab
abbrev discAcctOffer     : UInt64 := 0xe549a2aa473c58d7

/-! ### `Offer`: `disc · id u64 · maker · token_mint_a · token_mint_b · token_b_wanted_amount u64 · bump` -/
abbrev oId     : UInt64 := 8
abbrev oMaker  : UInt64 := 16
abbrev oMintA  : UInt64 := 48
abbrev oMintB  : UInt64 := 80
abbrev oWanted : UInt64 := 112
abbrev oBump   : UInt64 := 120
abbrev oBody   : UInt64 := 113
abbrev oSpace  : UInt64 := 121

/-- Seeds `["offer", maker, id.to_le_bytes(), [bump]]` in a 104-byte buffer:
    `[0..5] "offer" · [8..16] id · [16] bump · [24..88] seeds×4 · [88..104] signer`. -/
@[noinline] def writeOfferSeeds (sb : Ptr) (maker : AccountView) (id : UInt64) (bump : UInt8) : SolanaM Unit := do
  storeU32 sb 0 0x6566666f   -- "offe"
  storeU8 sb 4 0x72          -- "r"
  storeU64 sb 8 id
  storeU8 sb 16 bump
  seedAt (sb + 24) 0 sb 5
  seedAt (sb + 24) 1 (AccountView.keyPtr maker) 32
  seedAt (sb + 24) 2 (sb + 8) 8
  seedAt (sb + 24) 3 (sb + 16) 1
  signerAt (sb + 88) (sb + 24) 4

/-- Seeds check of an existing offer: `create_program_address` with the stored id and bump. -/
@[noinline] def chkOfferSeeds (offer maker : AccountView) (progId sb : Ptr) : SolanaM Unit := do
  let id ← AccountView.readDataU64 offer oId
  let bump ← AccountView.readDataU8 offer oBump
  writeOfferSeeds sb maker id bump
  let pda ← stackAlloc 32
  requireA (← createPda (sb + 24) 4 progId pda) AErr.constraintSeeds
  requireA (← pubkeyEq (AccountView.keyPtr offer) pda) AErr.constraintSeeds

/-! ### `make_offer(id, token_a_offered_amount, token_b_wanted_amount)` -/

@[noinline] def handleMakeOffer (input progId ixPtr ixLen : Ptr) : SolanaM Unit := do
  LeanSVM.log "Instruction: MakeOffer"
  requireA (ixLen >= 32) AErr.instructionDidNotDeserialize
  let id ← loadU64 ixPtr 8
  let offered ← loadU64 ixPtr 16
  let wanted ← loadU64 ixPtr 24
  let w ← stackAlloc walkBytes
  walkInit w input
  let maker ← nextAcc w
  chkSigner maker
  let mintA ← nextAcc w
  chkIfaceMint mintA 1201
  let mintB ← nextAcc w
  chkIfaceMint mintB 1201
  let makerA ← nextAcc w
  chkIfaceTokenAccount makerA 1201
  let offer ← nextAcc w
  let vault ← nextAcc w
  let ataProg ← nextAcc w
  chkProgram ataProg Ids.ataW0 Ids.ataW1 Ids.ataW2 Ids.ataW3
  let tok ← nextAcc w
  chkTokenInterface tok
  let sys ← nextAcc w
  chkProgram sys Ids.systemW0 Ids.systemW1 Ids.systemW2 Ids.systemW3
  -- offer: seeds + find bump, init (Anchor 1.x), try_from_unchecked, mut, rent
  let sb ← stackAlloc 104
  let pda ← stackAlloc 32
  writeOfferSeeds sb maker id 0
  let bump ← findPda (sb + 24) 3 progId pda
  storeU8 sb 16 bump
  requireA (← pubkeyEq (AccountView.keyPtr offer) pda) AErr.constraintSeeds
  anchorInitAccountV1 sys maker offer oSpace progId (sb + 88)
  chkProgramAccount offer progId discAcctOffer oBody false
  chkMut offer
  chkRentExempt offer
  -- vault: init associated token account (Create), try_from_unchecked, mut, rent
  ataCreate ataProg maker vault offer mintA sys tok 0 0 0
  chkIfaceTokenAccount vault 1201
  chkMut vault
  chkRentExempt vault
  -- remaining constraints, in codegen order
  chkMut maker
  chkMintTokenProgram mintA tok
  chkMintTokenProgram mintB tok
  chkAssociated makerA maker mintA tok
  chkMut makerA
  -- handler: transfer offered tokens, then save the offer (exit serializes it)
  let decA ← mintDecimals mintA
  tokTransferChecked tok makerA mintA vault maker offered decA 0 0
  let dp := AccountView.dataPtr offer
  storeU64 dp 0 discAcctOffer
  storeU64 dp oId id
  pubkeyCopy (dp + oMaker) (AccountView.keyPtr maker)
  pubkeyCopy (dp + oMintA) (AccountView.keyPtr mintA)
  pubkeyCopy (dp + oMintB) (AccountView.keyPtr mintB)
  storeU64 dp oWanted wanted
  storeU8 dp oBump bump

/-! ### `take_offer` -/

@[noinline] def handleTakeOffer (input progId : Ptr) : SolanaM Unit := do
  LeanSVM.log "Instruction: TakeOffer"
  let w ← stackAlloc walkBytes
  walkInit w input
  let taker ← nextAcc w
  chkSigner taker
  let maker ← nextAcc w
  chkSystemAccount maker
  let mintA ← nextAcc w
  chkIfaceMint mintA 1201
  let mintB ← nextAcc w
  chkIfaceMint mintB 1201
  let takerA ← nextAcc w
  let takerB ← nextAcc w
  chkIfaceTokenAccount takerB 1201
  let makerB ← nextAcc w
  let offer ← nextAcc w
  chkProgramAccount offer progId discAcctOffer oBody true
  let vault ← nextAcc w
  chkIfaceTokenAccount vault 1201
  let ataProg ← nextAcc w
  chkProgram ataProg Ids.ataW0 Ids.ataW1 Ids.ataW2 Ids.ataW3
  let tok ← nextAcc w
  chkTokenInterface tok
  let sys ← nextAcc w
  chkProgram sys Ids.systemW0 Ids.systemW1 Ids.systemW2 Ids.systemW3
  -- init_if_needed associated token accounts (payer: taker)
  initIfNeededAta ataProg taker takerA taker mintA sys tok 1201
  initIfNeededAta ataProg taker makerB maker mintB sys tok 1201
  chkNoDupMut5 takerA takerB makerB offer vault
  chkMut taker
  chkMut maker
  chkAssociated takerB taker mintB tok
  chkMut takerB
  let sb ← stackAlloc 104
  chkOfferSeeds offer maker progId sb
  chkMut offer
  chkHasOne (AccountView.dataPtr offer + oMaker) maker
  chkHasOne (AccountView.dataPtr offer + oMintA) mintA
  chkHasOne (AccountView.dataPtr offer + oMintB) mintB
  requireA (!(← pubkeyEq (AccountView.keyPtr offer) (AccountView.keyPtr maker))) AErr.constraintClose
  chkAssociated vault offer mintA tok
  chkMut vault
  -- handler
  let wanted ← AccountView.readDataU64 offer oWanted
  let decB ← mintDecimals mintB
  tokTransferChecked tok takerB mintB makerB taker wanted decB 0 0
  let amount ← tokAmount vault
  let decA ← mintDecimals mintA
  tokTransferChecked tok vault mintA takerA offer amount decA (sb + 88) 1
  tokCloseAccount tok vault maker offer (sb + 88) 1
  -- exit: close the offer into the maker
  anchorClose offer maker

/-! ### `refund_offer` -/

@[noinline] def handleRefundOffer (input progId : Ptr) : SolanaM Unit := do
  LeanSVM.log "Instruction: RefundOffer"
  let w ← stackAlloc walkBytes
  walkInit w input
  let maker ← nextAcc w
  chkSigner maker
  let mintA ← nextAcc w
  chkIfaceMint mintA 1201
  let makerA ← nextAcc w
  chkIfaceTokenAccount makerA 1201
  let offer ← nextAcc w
  chkProgramAccount offer progId discAcctOffer oBody true
  let vault ← nextAcc w
  chkIfaceTokenAccount vault 1201
  let tok ← nextAcc w
  chkTokenInterface tok
  chkNoDupMut3 makerA offer vault
  chkMut maker
  chkAssociated makerA maker mintA tok
  chkMut makerA
  let sb ← stackAlloc 104
  chkOfferSeeds offer maker progId sb
  chkMut offer
  chkHasOne (AccountView.dataPtr offer + oMaker) maker
  chkHasOne (AccountView.dataPtr offer + oMintA) mintA
  requireA (!(← pubkeyEq (AccountView.keyPtr offer) (AccountView.keyPtr maker))) AErr.constraintClose
  chkAssociated vault offer mintA tok
  chkMut vault
  -- handler
  let amount ← tokAmount vault
  let decA ← mintDecimals mintA
  tokTransferChecked tok vault mintA makerA offer amount decA (sb + 88) 1
  tokCloseAccount tok vault maker offer (sb + 88) 1
  anchorClose offer maker

/-! ### Entrypoint -/

@[inline] def dispatch (input : Ptr) : SolanaM Unit := do
  let (ix, progId) ← Input.parse0 input
  requireA (← keyIs progId programW0 programW1 programW2 programW3) AErr.declaredProgramIdMismatch
  requireA (ix.len >= 8) AErr.instructionFallbackNotFound
  let d ← ixDisc ix
  if d == discIxMakeOffer then
    handleMakeOffer input progId ix.ptr ix.len
  else if d == discIxTakeOffer then
    handleTakeOffer input progId
  else if d == discIxRefundOffer then
    handleRefundOffer input progId
  else if d == eventIxTag then
    SolanaM.fail (aerr AErr.eventInstructionStub)
  else
    SolanaM.fail (aerr AErr.instructionFallbackNotFound)

def entrypoint (input : Ptr) : SolanaM Unit := unreported (dispatch input)

end Ports.Escrow
