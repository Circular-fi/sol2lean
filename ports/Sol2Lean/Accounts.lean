/-
  Sol2Lean.Accounts
  Anchor account types as checks, in the exact order and with the exact errors of
  anchor-lang 0.32 / 1.2 (`accounts/*.rs`) and anchor-spl (`token.rs`, `token_interface.rs`,
  through `spl_token::state::{Mint,Account}::unpack` and token-2022 `StateWithExtensions::unpack`).
-/
import Sol2Lean.Core

open LeanSVM

namespace Sol2Lean

/-- `Signer<'info>`: `AccountNotSigner` unless the account signed. -/
@[noinline] def chkSigner (acc : AccountView) : SolanaM Unit := do
  requireA (← AccountView.isSigner acc) AErr.accountNotSigner

/-- `#[account(signer)]` / the signer requirement of `init` on a keypair account
    (`ConstraintSigner`). -/
@[noinline] def chkSignerConstraint (acc : AccountView) : SolanaM Unit := do
  requireA (← AccountView.isSigner acc) AErr.constraintSigner

/-- `#[account(mut)]`: `ConstraintMut` unless writable. -/
@[noinline] def chkMut (acc : AccountView) : SolanaM Unit := do
  requireA (← AccountView.isWritable acc) AErr.constraintMut

/-- `Program<'info, T>`: key must be `T::id()` (`InvalidProgramId`), then executable
    (`InvalidProgramExecutable`). -/
@[noinline] def chkProgram (acc : AccountView) (w0 w1 w2 w3 : UInt64) : SolanaM Unit := do
  requireA (← keyIs (AccountView.keyPtr acc) w0 w1 w2 w3) AErr.invalidProgramId
  requireA (← AccountView.isExecutable acc) AErr.invalidProgramExecutable

/-- `Interface<'info, TokenInterface>`: key ∈ {Token, Token-2022}, then executable. -/
@[noinline] def chkTokenInterface (acc : AccountView) : SolanaM Unit := do
  let k := AccountView.keyPtr acc
  let ok := (← isTokenKey k) || (← isToken2022Key k)
  requireA ok AErr.invalidProgramId
  requireA (← AccountView.isExecutable acc) AErr.invalidProgramExecutable

/-- `SystemAccount<'info>`: owner must be the System program (`AccountNotSystemOwned`). -/
@[noinline] def chkSystemAccount (acc : AccountView) : SolanaM Unit := do
  requireA (← isSystemKey (AccountView.ownerPtr acc)) AErr.accountNotSystemOwned

/-- Shared prefix of `Account::try_from` / `InterfaceAccount::try_from`:
    a System-owned account with 0 lamports is `AccountNotInitialized`. -/
@[inline] def chkInitialized (acc : AccountView) : SolanaM Unit := do
  let sysOwned ← isSystemKey (AccountView.ownerPtr acc)
  let lam ← AccountView.lamports acc
  requireA (!(sysOwned && lam == 0)) AErr.accountNotInitialized

/-- `Account<'info, T>` for a `#[account]` of this program (`checked = true`) or its
    `try_from_unchecked` variant (`checked = false`, used right after `init`).
    Order: not-initialized, owner (`AccountOwnedByWrongProgram`), discriminator
    (`AccountDiscriminatorNotFound` / `…Mismatch`, checked only), Borsh length
    (`AccountDidNotDeserialize`: fewer than `8 + bodyLen` bytes). -/
@[noinline] def chkProgramAccount (acc : AccountView) (progId : Ptr) (disc bodyLen : UInt64)
    (checked : Bool) : SolanaM Unit := do
  chkInitialized acc
  requireA (← pubkeyEq (AccountView.ownerPtr acc) progId) AErr.accountOwnedByWrongProgram
  let dlen ← AccountView.dataLen acc
  if checked then
    requireA (dlen >= 8) AErr.accountDiscriminatorNotFound
    requireA ((← AccountView.readDataU64 acc 0) == disc) AErr.accountDiscriminatorMismatch
  requireA (dlen >= 8 + bodyLen) AErr.accountDidNotDeserialize

/-- `#[account(zero)]`, before `try_from_unchecked`: fewer than 8 bytes is
    `AccountDidNotDeserialize`, a non-zero discriminator is `ConstraintZero`. -/
@[noinline] def chkZeroDisc (acc : AccountView) : SolanaM Unit := do
  requireA ((← AccountView.dataLen acc) >= 8) AErr.accountDidNotDeserialize
  requireA ((← AccountView.readDataU64 acc 0) == 0) AErr.constraintZero

/-- `#[account(zero)]` in Anchor 0.27–0.32, before `try_from_unchecked`: `&data[..8]` panics
    under 8 bytes; a non-zero discriminator is `ConstraintZero`. -/
@[noinline] def chkZeroDiscPanic (acc : AccountView) : SolanaM Unit := do
  if (← AccountView.dataLen acc) < 8 then rustPanic
  requireA ((← AccountView.readDataU64 acc 0) == 0) AErr.constraintZero

/-! ### SPL state unpacking (`Pack::unpack_from_slice`) -/

/-- `COption` tag (`u32` LE) must be 0 or 1, else `InvalidAccountData`. -/
@[inline] def chkCOptionTag (data : Ptr) (off : UInt64) : SolanaM Unit := do
  let t ← loadU32 data off
  SolanaM.require (t <= 1) Err.invalidAccountData

/-- Base `Mint` (82 bytes) field checks; returns `is_initialized`. -/
@[noinline] def unpackMintBase (data : Ptr) : SolanaM Bool := do
  chkCOptionTag data 0
  let init ← loadU8 data 45
  SolanaM.require (init <= 1) Err.invalidAccountData
  chkCOptionTag data 46
  return init == 1

/-- Base token `Account` (165 bytes) field checks; returns `state != Uninitialized`. -/
@[noinline] def unpackTokenAccountBase (data : Ptr) : SolanaM Bool := do
  chkCOptionTag data 72
  let st ← loadU8 data 108
  SolanaM.require (st <= 2) Err.invalidAccountData
  chkCOptionTag data 109
  chkCOptionTag data 129
  return st != 0

/-- `Account<'info, anchor_spl::token::Mint>`: owner must be SPL Token, `len == 82`. -/
@[noinline] def chkSplMint (acc : AccountView) : SolanaM Unit := do
  chkInitialized acc
  requireA (← isTokenKey (AccountView.ownerPtr acc)) AErr.accountOwnedByWrongProgram
  SolanaM.require ((← AccountView.dataLen acc) == 82) Err.invalidAccountData
  let ok ← unpackMintBase (AccountView.dataPtr acc)
  SolanaM.require ok Err.uninitializedAccount

/-- `Account<'info, anchor_spl::token::TokenAccount>`: owner SPL Token, `len == 165`. -/
@[noinline] def chkSplTokenAccount (acc : AccountView) : SolanaM Unit := do
  chkInitialized acc
  requireA (← isTokenKey (AccountView.ownerPtr acc)) AErr.accountOwnedByWrongProgram
  SolanaM.require ((← AccountView.dataLen acc) == 165) Err.invalidAccountData
  let ok ← unpackTokenAccountBase (AccountView.dataPtr acc)
  SolanaM.require ok Err.uninitializedAccount

/-- Token-2022 `StateWithExtensions::unpack` length rules for a base of `baseLen` bytes and
    account type `acctType` (1 = Mint, 2 = Account): `len < baseLen` or `len == 355` (multisig)
    is `InvalidAccountData`; a longer account needs its type byte at offset 165.
    APPROXIMATION: TLV entries are not walked (see docs/phase0/CATALOG.md). -/
@[inline] def chkExtLen (acc : AccountView) (baseLen acctType : UInt64) : SolanaM Unit := do
  let dlen ← AccountView.dataLen acc
  SolanaM.require (dlen >= baseLen && dlen != 355) Err.invalidAccountData
  if dlen > baseLen then
    SolanaM.require (dlen > 165) Err.invalidAccountData
    let t ← AccountView.readDataU8 acc 165
    SolanaM.require (t.toUInt64 == acctType) Err.invalidAccountData

/-- `InterfaceAccount<'info, token_interface::Mint>`: owner ∈ {Token, Token-2022}. -/
@[noinline] def chkIfaceMint (acc : AccountView) : SolanaM Unit := do
  chkInitialized acc
  let o := AccountView.ownerPtr acc
  requireA ((← isTokenKey o) || (← isToken2022Key o)) AErr.accountOwnedByWrongProgram
  chkExtLen acc 82 1
  let ok ← unpackMintBase (AccountView.dataPtr acc)
  SolanaM.require ok Err.uninitializedAccount

/-- `InterfaceAccount<'info, token_interface::TokenAccount>`. -/
@[noinline] def chkIfaceTokenAccount (acc : AccountView) : SolanaM Unit := do
  chkInitialized acc
  let o := AccountView.ownerPtr acc
  requireA ((← isTokenKey o) || (← isToken2022Key o)) AErr.accountOwnedByWrongProgram
  chkExtLen acc 165 2
  let ok ← unpackTokenAccountBase (AccountView.dataPtr acc)
  SolanaM.require ok Err.uninitializedAccount

/-! ### Field accessors of SPL state -/

@[inline] def tokMintPtr (acc : AccountView) : Ptr := AccountView.dataPtr acc
@[inline] def tokOwnerPtr (acc : AccountView) : Ptr := AccountView.dataPtr acc + 32
@[inline] def tokAmount (acc : AccountView) : SolanaM UInt64 := AccountView.readDataU64 acc 64
@[inline] def mintSupply (acc : AccountView) : SolanaM UInt64 := AccountView.readDataU64 acc 36
@[inline] def mintDecimals (acc : AccountView) : SolanaM UInt8 := AccountView.readDataU8 acc 44

/-- `#[account(token::mint = m, token::authority = a)]` on an already-deserialized token account:
    `ConstraintTokenOwner` first, then `ConstraintTokenMint` (anchor-lang codegen order). -/
@[noinline] def chkTokenMintAuthority (tok mint authority : AccountView) : SolanaM Unit := do
  requireA (← pubkeyEq (tokOwnerPtr tok) (AccountView.keyPtr authority)) AErr.constraintTokenOwner
  requireA (← pubkeyEq (tokMintPtr tok) (AccountView.keyPtr mint)) AErr.constraintTokenMint

/-- `has_one = target`: the 32-byte field at `fieldPtr` equals `target`'s key. -/
@[noinline] def chkHasOne (fieldPtr : Ptr) (target : AccountView) : SolanaM Unit := do
  requireA (← pubkeyEq fieldPtr (AccountView.keyPtr target)) AErr.constraintHasOne

end Sol2Lean
