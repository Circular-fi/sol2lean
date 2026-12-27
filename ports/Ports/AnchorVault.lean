/-
  Ports.AnchorVault — hand port of `programs/anchor-vault` (Anchor 0.32.1, from
  MidTermDev/lean-Solana-client tests/programs/anchor-vault) to lean-svm.

  Same ABI as the Anchor program: program id, instruction discriminators and arguments, account
  order, `Vault` account layout and discriminator, `Moved` event, error codes. Each step follows
  the macro expansion in docs/phase0/expanded/anchor-vault.rs (try_accounts order, init codegen).

  Not ported: Anchor's IDL management instructions (`IDL_IX_TAG`) answer `IdlInstructionStub`;
  error log lines (`AnchorError …`) are not reproduced.
-/
import Sol2Lean

open LeanSVM
open Sol2Lean

namespace Ports.AnchorVault

/-! ### Constants (tools/anchor_consts.py) -/
/-- `7Ygt9ghxooFNu4aH8TbsNpvXVTZUxQx45Dm6dvYQHKYJ` -/
abbrev programW0 : UInt64 := 0x7c685d15a3384461
abbrev programW1 : UInt64 := 0x3e67a12aa1adf1f1
abbrev programW2 : UInt64 := 0x617969dbb581b234
abbrev programW3 : UInt64 := 0x2fc3eef6542f9b7e
abbrev discIxInitialize : UInt64 := 0xed9b980d1f6dafaf
abbrev discIxDeposit    : UInt64 := 0xb6f2e15289c623f2
abbrev discIxWithdraw   : UInt64 := 0x22a16d949c4612b7
abbrev discAcctVault    : UInt64 := 0x777598022be808d3
abbrev discEventMoved   : UInt64 := 0x80307351a4473272

/-- `VaultError` (`#[error_code]`, from 6000). -/
abbrev errOverflow : UInt32 := 6000
abbrev errTooMuch  : UInt32 := 6001

/-! ### `Vault` account: `disc(8) · owner(32) · mint(32) · deposited u64 · bump u8` = 81 bytes -/
abbrev vOwner     : UInt64 := 8
abbrev vMint      : UInt64 := 40
abbrev vDeposited : UInt64 := 72
abbrev vBump      : UInt64 := 80
abbrev vBody      : UInt64 := 73
abbrev vSpace     : UInt64 := 81

/-- Seeds `["vault", mint, owner, [bump]]` in a 96-byte buffer `sb`:
    `[0..5] "vault" · [8] bump · [16..80] SolSignerSeedC×4 · [80..96] SolSignerSeedsC`.
    `find_program_address` uses the first 3 seeds; signing uses all 4. -/
@[noinline] def writeVaultSeeds (sb : Ptr) (mint owner : AccountView) (bump : UInt8) : SolanaM Unit := do
  storeU32 sb 0 0x6c756176   -- "vaul"
  storeU8 sb 4 0x74          -- "t"
  storeU8 sb 8 bump
  seedAt (sb + 16) 0 sb 5
  seedAt (sb + 16) 1 (AccountView.keyPtr mint) 32
  seedAt (sb + 16) 2 (AccountView.keyPtr owner) 32
  seedAt (sb + 16) 3 (sb + 8) 1
  signerAt (sb + 80) (sb + 16) 4

/-- `emit!(Moved { vault, amount, deposited })`. -/
@[noinline] def emitMoved (vault : AccountView) (amount deposited : UInt64) : SolanaM Unit := do
  let b ← stackAlloc 56
  storeU64 b 0 discEventMoved
  pubkeyCopy (b + 8) (AccountView.keyPtr vault)
  storeU64 b 40 amount
  storeU64 b 48 deposited
  emitEvent b 56

/-! ### `initialize` -/

@[noinline] def handleInitialize (input progId : Ptr) : SolanaM Unit := do
  LeanSVM.log "Instruction: Initialize"
  -- Initialize::try_accounts
  let w ← stackAlloc walkBytes
  walkInit w input
  let owner ← nextAcc w
  chkSigner owner
  let mint ← nextAcc w
  chkSplMint mint
  let vault ← nextAcc w
  let vaultTokens ← nextAcc w
  let tokProg ← nextAcc w
  chkProgram tokProg Ids.tokenW0 Ids.tokenW1 Ids.tokenW2 Ids.tokenW3
  let ataProg ← nextAcc w
  chkProgram ataProg Ids.ataW0 Ids.ataW1 Ids.ataW2 Ids.ataW3
  let sysProg ← nextAcc w
  chkProgram sysProg Ids.systemW0 Ids.systemW1 Ids.systemW2 Ids.systemW3
  -- vault: seeds + bump (find_program_address), then init
  let sb ← stackAlloc 96
  let pda ← stackAlloc 32
  writeVaultSeeds sb mint owner 0
  let bump ← findPda (sb + 16) 3 progId pda
  storeU8 sb 8 bump
  requireA (← pubkeyEq (AccountView.keyPtr vault) pda) AErr.constraintSeeds
  anchorInitAccount sysProg owner vault vSpace progId (sb + 80)
  chkProgramAccount vault progId discAcctVault vBody false
  chkMut vault
  chkRentExempt vault
  -- vault_tokens: associated_token init (Create), then Account<TokenAccount>::try_from_unchecked
  ataCreate ataProg owner vaultTokens vault mint sysProg tokProg 0 0 0
  chkSplTokenAccount vaultTokens
  chkMut vaultTokens
  chkRentExempt vaultTokens
  chkMut owner
  -- handler + exit (serialize Vault: discriminator and every field)
  let dp := AccountView.dataPtr vault
  storeU64 dp 0 discAcctVault
  pubkeyCopy (dp + vOwner) (AccountView.keyPtr owner)
  pubkeyCopy (dp + vMint) (AccountView.keyPtr mint)
  storeU64 dp vDeposited 0
  storeU8 dp vBump bump

/-! ### `deposit` / `withdraw` (accounts struct `Move`) -/

/-- `Move::try_accounts`; returns the six accounts through a 48-byte buffer `out`. -/
@[noinline] def moveAccounts (input progId out : Ptr) : SolanaM Unit := do
  let w ← stackAlloc walkBytes
  walkInit w input
  let owner ← nextAcc w
  chkSigner owner
  let mint ← nextAcc w
  chkSplMint mint
  let vault ← nextAcc w
  chkProgramAccount vault progId discAcctVault vBody true
  let vaultTokens ← nextAcc w
  chkSplTokenAccount vaultTokens
  let ownerTokens ← nextAcc w
  chkSplTokenAccount ownerTokens
  let tokProg ← nextAcc w
  chkProgram tokProg Ids.tokenW0 Ids.tokenW1 Ids.tokenW2 Ids.tokenW3
  -- vault: seeds with the stored bump (create_program_address)
  let sb ← stackAlloc 96
  let pda ← stackAlloc 32
  let bump ← AccountView.readDataU8 vault vBump
  writeVaultSeeds sb mint owner bump
  requireA (← createPda (sb + 16) 4 progId pda) AErr.constraintSeeds
  requireA (← pubkeyEq (AccountView.keyPtr vault) pda) AErr.constraintSeeds
  chkMut vault
  chkHasOne (AccountView.dataPtr vault + vOwner) owner
  chkHasOne (AccountView.dataPtr vault + vMint) mint
  chkMut vaultTokens
  chkTokenMintAuthority vaultTokens mint vault
  chkMut ownerTokens
  chkTokenMintAuthority ownerTokens mint owner
  storeU64 out 0 owner
  storeU64 out 8 mint
  storeU64 out 16 vault
  storeU64 out 24 vaultTokens
  storeU64 out 32 ownerTokens
  storeU64 out 40 tokProg

@[noinline] def handleDeposit (input progId ixPtr ixLen : Ptr) : SolanaM Unit := do
  LeanSVM.log "Instruction: Deposit"
  requireA (ixLen >= 16) AErr.instructionDidNotDeserialize
  let amount ← loadU64 ixPtr 8
  let a ← stackAlloc 48
  moveAccounts input progId a
  let owner ← loadU64 a 0
  let vault ← loadU64 a 16
  let vaultTokens ← loadU64 a 24
  let ownerTokens ← loadU64 a 32
  let tokProg ← loadU64 a 40
  tokTransfer tokProg ownerTokens vaultTokens owner amount 0 0
  let cur ← AccountView.readDataU64 vault vDeposited
  let next := cur + amount
  requireA (next >= cur) errOverflow
  AccountView.writeDataU64 vault vDeposited next
  emitMoved vault amount next

@[noinline] def handleWithdraw (input progId ixPtr ixLen : Ptr) : SolanaM Unit := do
  LeanSVM.log "Instruction: Withdraw"
  requireA (ixLen >= 16) AErr.instructionDidNotDeserialize
  let amount ← loadU64 ixPtr 8
  let a ← stackAlloc 48
  moveAccounts input progId a
  let owner ← loadU64 a 0
  let mint ← loadU64 a 8
  let vault ← loadU64 a 16
  let vaultTokens ← loadU64 a 24
  let ownerTokens ← loadU64 a 32
  let tokProg ← loadU64 a 40
  let cur ← AccountView.readDataU64 vault vDeposited
  requireA (amount <= cur) errTooMuch
  let sb ← stackAlloc 96
  let bump ← AccountView.readDataU8 vault vBump
  writeVaultSeeds sb mint owner bump
  tokTransfer tokProg vaultTokens ownerTokens vault amount (sb + 80) 1
  let next := cur - amount
  AccountView.writeDataU64 vault vDeposited next
  emitMoved vault amount next

/-! ### Entrypoint: `try_entry` + `dispatch` -/

@[inline] def dispatch (input : Ptr) : SolanaM Unit := do
  let (ix, progId) ← Input.parse0 input
  requireA (← keyIs progId programW0 programW1 programW2 programW3) AErr.declaredProgramIdMismatch
  requireA (ix.len >= 8) AErr.instructionFallbackNotFound
  let d ← ixDisc ix
  if d == discIxInitialize then
    handleInitialize input progId
  else if d == discIxDeposit then
    handleDeposit input progId ix.ptr ix.len
  else if d == discIxWithdraw then
    handleWithdraw input progId ix.ptr ix.len
  else if d == idlIxTag then
    SolanaM.fail (aerr AErr.idlInstructionStub)
  else if d == eventIxTag then
    SolanaM.fail (aerr AErr.eventInstructionStub)
  else
    SolanaM.fail (aerr AErr.instructionFallbackNotFound)

def entrypoint (input : Ptr) : SolanaM Unit := unreported (dispatch input)

end Ports.AnchorVault
