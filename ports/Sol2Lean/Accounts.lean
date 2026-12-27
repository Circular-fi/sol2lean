/-
  Sol2Lean.Accounts
  Anchor account types as checks, in the exact order and with the exact errors of
  anchor-lang 0.32 / 1.2 (`accounts/*.rs`) and anchor-spl (`token.rs`, `token_interface.rs`,
  through `spl_token::state::{Mint,Account}::unpack` and token-2022 `StateWithExtensions::unpack`).
  A check keeps the keys or numbers its error compares, where Anchor's error has them; who calls it
  gives the account's name (`onAccount`).
-/
import Sol2Lean.Errors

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
  requireKeyConst (AccountView.keyPtr acc) w0 w1 w2 w3 (aerr AErr.invalidProgramId)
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

/-- `anchor_lang::common::is_closed` (Anchor 0.27+): owned by the System program, no data.
    `Account::exit` and `AccountLoader::exit` skip such an account: the handler closed it. -/
@[noinline] def anchorIsClosed (acc : AccountView) : SolanaM Bool := do
  let sys ← isSystemKey (AccountView.ownerPtr acc)
  let n ← AccountView.dataLen acc
  return sys && n == 0

/-- `Sysvar<'info, Rent>`: key `SysvarRent111111111111111111111111111111111` and a
    bincode-decodable `Rent` (17 bytes), else `AccountSysvarMismatch` (`Sysvar::from_account_info`
    maps the sysvar's `InvalidArgument`). -/
@[noinline] def chkSysvarRent (acc : AccountView) : SolanaM Unit := do
  let ok ← keyIs (AccountView.keyPtr acc) 0x515c2c1917d5a706 0x7ff14a3d4cc98c21 0x44fda19b08eeda58 0x000000008ad9dbe3
  requireA ok AErr.accountSysvarMismatch
  requireA ((← AccountView.dataLen acc) >= 17) AErr.accountSysvarMismatch

/-- `Sysvar<'info, T>`, for a `T` whose bincode form has `size` bytes: its key `w0..w3` and as many
    bytes, else `AccountSysvarMismatch`. -/
@[noinline] def chkSysvar (acc : AccountView) (w0 w1 w2 w3 size : UInt64) : SolanaM Unit := do
  requireA (← keyIs (AccountView.keyPtr acc) w0 w1 w2 w3) AErr.accountSysvarMismatch
  requireA ((← AccountView.dataLen acc) >= size) AErr.accountSysvarMismatch

/-- The `bool` at `off` of a sysvar just checked: bincode takes the bytes 0 and 1 only. -/
@[noinline] def chkSysvarBool (acc : AccountView) (off : UInt64) : SolanaM Unit := do
  requireA ((← AccountView.readDataU8 acc off) <= 1) AErr.accountSysvarMismatch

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
  requireSameKey (AccountView.ownerPtr acc) progId (aerr AErr.accountOwnedByWrongProgram)
  let dlen ← AccountView.dataLen acc
  if checked then
    requireA (dlen >= 8) AErr.accountDiscriminatorNotFound
    requireA ((← AccountView.readDataU64 acc 0) == disc) AErr.accountDiscriminatorMismatch
  requireA (dlen >= 8 + bodyLen) AErr.accountDidNotDeserialize

/-- `AccountLoader<'info, T>` (`checked = true`) or its `try_from_unchecked`: the owner `own`
    (`AccountOwnedByWrongProgram`), then the discriminator (`AccountDiscriminatorNotFound` / `…Mismatch`,
    checked only). The value is checked where it is loaded. -/
@[noinline] def chkLoader (acc : AccountView) (own : Ptr) (disc : UInt64) (checked : Bool) : SolanaM Unit := do
  requireSameKey (AccountView.ownerPtr acc) own (aerr AErr.accountOwnedByWrongProgram)
  if checked then
    requireA ((← AccountView.dataLen acc) >= 8) AErr.accountDiscriminatorNotFound
    requireA ((← AccountView.readDataU64 acc 0) == disc) AErr.accountDiscriminatorMismatch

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

/-- `T::owner()` of an SPL Token account, else `AccountOwnedByWrongProgram`. -/
@[inline] def chkTokenOwned (acc : AccountView) : SolanaM Unit := do
  requireKeyConst (AccountView.ownerPtr acc) Ids.tokenW0 Ids.tokenW1 Ids.tokenW2 Ids.tokenW3
    (aerr AErr.accountOwnedByWrongProgram)

/-- `Account<'info, anchor_spl::token::Mint>`: owner must be SPL Token, `len == 82`. -/
@[noinline] def chkSplMint (acc : AccountView) : SolanaM Unit := do
  chkInitialized acc
  chkTokenOwned acc
  SolanaM.require ((← AccountView.dataLen acc) == 82) Err.invalidAccountData
  let ok ← unpackMintBase (AccountView.dataPtr acc)
  SolanaM.require ok Err.uninitializedAccount

/-- `Account<'info, anchor_spl::token::TokenAccount>`: owner SPL Token, `len == 165`. -/
@[noinline] def chkSplTokenAccount (acc : AccountView) : SolanaM Unit := do
  chkInitialized acc
  chkTokenOwned acc
  SolanaM.require ((← AccountView.dataLen acc) == 165) Err.invalidAccountData
  let ok ← unpackTokenAccountBase (AccountView.dataPtr acc)
  SolanaM.require ok Err.uninitializedAccount

/-- Token-2022 `StateWithExtensions::unpack`, before the base (`check_min_len_and_not_multisig`):
    `len < baseLen` or `len == 355` (multisig) is `InvalidAccountData`. -/
@[inline] def chkExtLen (acc : AccountView) (baseLen : UInt64) : SolanaM Unit := do
  let dlen ← AccountView.dataLen acc
  SolanaM.require (dlen >= baseLen && dlen != 355) Err.invalidAccountData

/-- The 83 bytes between a mint's base and its account type are zeroes (`type_and_tlv_indices`). -/
@[inline] def tok22PadZero (d : Ptr) : SolanaM Bool := do
  let x := (← loadU64 d 82) ||| (← loadU64 d 90)
  let x := x ||| (← loadU64 d 98) ||| (← loadU64 d 106)
  let x := x ||| (← loadU64 d 114) ||| (← loadU64 d 122)
  let x := x ||| (← loadU64 d 130) ||| (← loadU64 d 138)
  let x := x ||| (← loadU64 d 146) ||| (← loadU64 d 154) ||| (← loadU64 d 157)
  return x == 0

/-- `StateWithExtensions::unpack`, after the base (`unpack_tlv_data`): an account longer than its
    base of `baseLen` bytes needs the account type `acctType` (1 = Mint, 2 = Account) at offset
    165, else `InvalidAccountData`. The base comes first: a zeroed account is
    `UninitializedAccount`, whatever its length. Before spl-token-2022 9.0, 166 bytes are one too
    few. `v`: the version of Token-2022's crate, as in `tok22Last`. The TLV entries are not walked. -/
@[inline] def chkExtType (acc : AccountView) (baseLen acctType v : UInt64) : SolanaM Unit := do
  let dlen ← AccountView.dataLen acc
  if dlen > baseLen then
    SolanaM.require (dlen > 166 || dlen == 166 && v >= 900) Err.invalidAccountData
    let t ← AccountView.readDataU8 acc 165
    SolanaM.require (t.toUInt64 == acctType) Err.invalidAccountData

/-- `InterfaceAccount<'info, token_interface::Mint>`: owner ∈ {Token, Token-2022}. -/
@[noinline] def chkIfaceMint (acc : AccountView) (v : UInt64) : SolanaM Unit := do
  chkInitialized acc
  let o := AccountView.ownerPtr acc
  requireA ((← isTokenKey o) || (← isToken2022Key o)) AErr.accountOwnedByWrongProgram
  chkExtLen acc 82
  let ok ← unpackMintBase (AccountView.dataPtr acc)
  SolanaM.require ok Err.uninitializedAccount
  chkExtType acc 82 1 v
  if (← AccountView.dataLen acc) > 82 then
    SolanaM.require (← tok22PadZero (AccountView.dataPtr acc)) Err.invalidAccountData

/-- `InterfaceAccount<'info, token_interface::TokenAccount>`. -/
@[noinline] def chkIfaceTokenAccount (acc : AccountView) (v : UInt64) : SolanaM Unit := do
  chkInitialized acc
  let o := AccountView.ownerPtr acc
  requireA ((← isTokenKey o) || (← isToken2022Key o)) AErr.accountOwnedByWrongProgram
  chkExtLen acc 165
  let ok ← unpackTokenAccountBase (AccountView.dataPtr acc)
  SolanaM.require ok Err.uninitializedAccount
  chkExtType acc 165 2 v

/-! ### Field accessors of SPL state -/

@[inline] def tokMintPtr (acc : AccountView) : Ptr := AccountView.dataPtr acc
@[inline] def tokOwnerPtr (acc : AccountView) : Ptr := AccountView.dataPtr acc + 32
@[inline] def tokAmount (acc : AccountView) : SolanaM UInt64 := AccountView.readDataU64 acc 64
@[inline] def mintSupply (acc : AccountView) : SolanaM UInt64 := AccountView.readDataU64 acc 36
@[inline] def mintDecimals (acc : AccountView) : SolanaM UInt8 := AccountView.readDataU8 acc 44

/-- `#[account(token::mint = m, token::authority = a)]` on an already-deserialized token account:
    `ConstraintTokenOwner` first, then `ConstraintTokenMint` (anchor-lang codegen order). -/
@[noinline] def chkTokenMintAuthority (tok mint authority : AccountView) : SolanaM Unit := do
  requireSameKey (tokOwnerPtr tok) (AccountView.keyPtr authority) (aerr AErr.constraintTokenOwner)
  requireSameKey (tokMintPtr tok) (AccountView.keyPtr mint) (aerr AErr.constraintTokenMint)

/-- A bincode `Option<Pubkey>` at offset `at_` of `len` bytes at `dp` decodes: a tag 0, or a tag 1
    followed by 32 bytes. -/
@[inline] def bincodeOptKeyOk (dp len at_ : UInt64) : SolanaM Bool := do
  if len < at_ + 1 then return false
  let o := (← loadU8 dp at_).toUInt64
  return o == 0 || (o == 1 && len >= at_ + 33)

/-- The variant of the bincode `UpgradeableLoaderState` in `len` bytes at `dp`: 0 `Uninitialized`,
    1 `Buffer`, 2 `Program`, 3 `ProgramData`; 4 when the bytes do not decode (a short record, an
    unknown variant, an option tag other than 0 / 1). bincode reads only the prefix it needs. -/
@[noinline] def loaderStateTag (dp len : Ptr) : SolanaM UInt64 := do
  if len < 4 then return 4
  let t := (← loadU32 dp 0).toUInt64
  if t == 0 then return 0
  if t == 1 then return (if ← bincodeOptKeyOk dp len 4 then 1 else 4)
  if t == 2 then return (if len >= 36 then 2 else 4)
  if t == 3 then return (if len >= 12 && (← bincodeOptKeyOk dp len 12) then 3 else 4)
  return 4

/-- `Account<'info, ProgramData>` (anchor-lang `bpf_upgradeable_state.rs`): initialized, owned by
    the upgradeable loader (`AccountOwnedByWrongProgram`); bytes that do not decode are
    `InvalidAccountData`, another variant `AccountNotProgramData`. Fills the record at `rec`:
    `slot`, then `upgrade_authority_address` as an option (tag cell, key pointer cell). -/
@[noinline] def chkProgramDataAcc (acc : AccountView) (rec : Ptr) : SolanaM Unit := do
  chkInitialized acc
  requireKeyConst (AccountView.ownerPtr acc) Ids.upgradeableLoaderW0 Ids.upgradeableLoaderW1
    Ids.upgradeableLoaderW2 Ids.upgradeableLoaderW3 (aerr AErr.accountOwnedByWrongProgram)
  let dp := AccountView.dataPtr acc
  let t ← loaderStateTag dp (← AccountView.dataLen acc)
  SolanaM.require (t != 4) Err.invalidAccountData
  requireA (t == 3) AErr.accountNotProgramData
  storeU64 rec 0 (← loadU64 dp 4)
  storeU64 rec 8 (← loadU8 dp 12).toUInt64
  storeU64 rec 16 (dp + 13)

/-- `Program::programdata_address()` (on a checked, hence executable, `Program<'info, T>`): with
    the upgradeable loader as owner, `Some(programdata_address)` of its bincode `Program` record
    (another variant is `unreachable!()`, a panic; undecodable bytes `InvalidAccountData`);
    `None` otherwise. Writes the option's cells (tag, key pointer) at `out`. -/
@[noinline] def programDataAddress (acc : AccountView) (out : Ptr) : SolanaM Unit := do
  if ← isUpgradeableLoaderKey (AccountView.ownerPtr acc) then
    let dp := AccountView.dataPtr acc
    let t ← loaderStateTag dp (← AccountView.dataLen acc)
    SolanaM.require (t != 4) Err.invalidAccountData
    if t != 2 then rustPanic
    storeU64 out 0 1
    storeU64 out 8 (dp + 4)
  else
    storeU64 out 0 0
    storeU64 out 8 0

/-- `token::authority = authority` alone (`ConstraintTokenOwner`). -/
@[noinline] def chkTokenAuthority (tok authority : AccountView) : SolanaM Unit := do
  requireSameKey (tokOwnerPtr tok) (AccountView.keyPtr authority) (aerr AErr.constraintTokenOwner)

/-- `token::mint = mint` alone (`ConstraintTokenMint`). -/
@[noinline] def chkTokenMint (tok mint : AccountView) : SolanaM Unit := do
  requireSameKey (tokMintPtr tok) (AccountView.keyPtr mint) (aerr AErr.constraintTokenMint)

/-- `token::token_program = tp`: the token account is owned by `tp` (`ConstraintTokenTokenProgram`),
    checked after `token::authority` and `token::mint`. -/
@[noinline] def chkTokenTokenProgram (tok tp : AccountView) : SolanaM Unit := do
  requireSameKey (AccountView.ownerPtr tok) (AccountView.keyPtr tp) (aerr AErr.constraintTokenTokenProgram)

/-- `has_one = target`: the 32-byte field at `fieldPtr` equals `target`'s key. -/
@[noinline] def chkHasOne (fieldPtr : Ptr) (target : AccountView) : SolanaM Unit := do
  requireSameKey fieldPtr (AccountView.keyPtr target) (aerr AErr.constraintHasOne)

end Sol2Lean
