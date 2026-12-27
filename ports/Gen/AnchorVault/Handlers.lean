/- Handlers of anchor-vault (MidTermDev/lean-Solana-client tests/programs/anchor-vault, Anchor
   0.32.1) over the context cells of Gen.AnchorVault.Types. Validation, `exit` (the `Vault`
   record written back) and the `Moved` event encoding are generated. -/
import Gen.AnchorVault.Types

open LeanSVM
open Sol2Lean

namespace Gen.AnchorVault

/-- `vault.owner = owner.key(); vault.mint = mint.key(); vault.deposited = 0; vault.bump = bumps.vault`. -/
@[noinline] def handleInitialize (ctx _progId : Ptr) : SolanaM Unit := do
  let v := ctx + CtxInitialize.vaultRec
  storeU64 v Vault.f_owner (AccountView.keyPtr (← loadU64 ctx CtxInitialize.owner))
  storeU64 v Vault.f_mint (AccountView.keyPtr (← loadU64 ctx CtxInitialize.mint))
  storeU64 v Vault.f_deposited 0
  storeU64 v Vault.f_bump (← loadU64 ctx CtxInitialize.bump_vault)

/-- `emit!(Moved { vault: vault.key(), amount, deposited })`. -/
@[noinline] def emitMoved (vault : AccountView) (amount deposited : UInt64) : SolanaM Unit := do
  let ev ← stackAlloc 24
  storeU64 ev Moved.f_vault (AccountView.keyPtr vault)
  storeU64 ev Moved.f_amount amount
  storeU64 ev Moved.f_deposited deposited
  Moved.emit ev

/-- `token::transfer(owner_tokens → vault_tokens, owner signs)`, then `deposited += amount`
    (`VaultError::Overflow`), then the event. -/
@[noinline] def handleDeposit (ctx _progId : Ptr) : SolanaM Unit := do
  let amount ← loadU64 ctx CtxDeposit.arg_amount
  let v := ctx + CtxDeposit.vaultRec
  tokTransfer (← loadU64 ctx CtxDeposit.token_program) (← loadU64 ctx CtxDeposit.owner_tokens)
    (← loadU64 ctx CtxDeposit.vault_tokens) (← loadU64 ctx CtxDeposit.owner) amount 0 0
  let cur ← loadU64 v Vault.f_deposited
  let next := cur + amount
  SolanaM.require (next >= cur) (aerr errOverflow)
  storeU64 v Vault.f_deposited next
  emitMoved (← loadU64 ctx CtxDeposit.vault) amount next

/-- `require!(amount <= vault.deposited)` (`VaultError::TooMuch`), the transfer back signed by the
    vault (`[b"vault", mint, owner, [bump]]`), `deposited -= amount`, the event. -/
@[noinline] def handleWithdraw (ctx _progId : Ptr) : SolanaM Unit := do
  let amount ← loadU64 ctx CtxWithdraw.arg_amount
  let v := ctx + CtxWithdraw.vaultRec
  let cur ← loadU64 v Vault.f_deposited
  SolanaM.require (amount <= cur) (errAt errTooMuch Src.lib 50)
  let sb ← stackAlloc 96
  storeU32 sb 0 0x6c756176   -- "vaul"
  storeU8 sb 4 0x74          -- "t"
  storeU8 sb 8 (← loadU64 v Vault.f_bump).toUInt8
  seedAt (sb + 16) 0 sb 5
  seedAt (sb + 16) 1 (AccountView.keyPtr (← loadU64 ctx CtxWithdraw.mint)) 32
  seedAt (sb + 16) 2 (AccountView.keyPtr (← loadU64 ctx CtxWithdraw.owner)) 32
  seedAt (sb + 16) 3 (sb + 8) 1
  signerAt (sb + 80) (sb + 16) 4
  let vault ← loadU64 ctx CtxWithdraw.vault
  tokTransfer (← loadU64 ctx CtxWithdraw.token_program) (← loadU64 ctx CtxWithdraw.vault_tokens)
    (← loadU64 ctx CtxWithdraw.owner_tokens) vault amount (sb + 80) 1
  storeU64 v Vault.f_deposited (cur - amount)
  emitMoved vault amount (cur - amount)

end Gen.AnchorVault
