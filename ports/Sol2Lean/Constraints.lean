/-
  Sol2Lean.Constraints
  Anchor constraints beyond the basic account types: associated token accounts, mint token
  program, duplicate mutable accounts (Anchor ≥ 1.0), `close`, and the Anchor 1.2.2 `init`
  (which tops up a pre-funded account with `CreateAccountAllowPrefund`).
-/
import Sol2Lean.Accounts
import Sol2Lean.Svm
import Sol2Lean.Borsh

open LeanSVM

namespace Sol2Lean

/-- `associated_token::mint = mint, associated_token::authority = wallet,
    [associated_token::token_program = tok]` on an existing account (no `init`):
    owner program (`ConstraintAssociatedTokenTokenProgram`), token owner (`ConstraintTokenOwner`),
    address (`ConstraintAssociated`). Anchor's error for the first names no account. -/
@[noinline] def chkAssociated (acc wallet mint tok : AccountView) : SolanaM Unit := do
  requireBare (← pubkeyEq (AccountView.ownerPtr acc) (AccountView.keyPtr tok))
    AErr.constraintAssociatedTokenTokenProgram
  requireSameKey (tokOwnerPtr acc) (AccountView.keyPtr wallet) (aerr AErr.constraintTokenOwner)
  let a ← stackAlloc 32
  ataAddress (AccountView.keyPtr wallet) (AccountView.keyPtr mint) (AccountView.keyPtr tok) a
  requireSameKey (AccountView.keyPtr acc) a (aerr AErr.constraintAssociated)

/-- The same constraint after `init_if_needed` (live checks): mint (`ConstraintTokenMint`),
    token owner (`ConstraintTokenOwner`), owner program (`ConstraintAssociatedTokenTokenProgram`),
    address (`AccountNotAssociatedTokenAccount`). -/
@[noinline] def chkAssociatedInit (acc wallet mint tok : AccountView) : SolanaM Unit := do
  requireSameKey (tokMintPtr acc) (AccountView.keyPtr mint) (aerr AErr.constraintTokenMint)
  requireSameKey (tokOwnerPtr acc) (AccountView.keyPtr wallet) (aerr AErr.constraintTokenOwner)
  requireSameKey (AccountView.ownerPtr acc) (AccountView.keyPtr tok) (aerr AErr.constraintAssociatedTokenTokenProgram)
  let a ← stackAlloc 32
  ataAddress (AccountView.keyPtr wallet) (AccountView.keyPtr mint) (AccountView.keyPtr tok) a
  requireA (← pubkeyEq (AccountView.keyPtr acc) a) AErr.accountNotAssociatedTokenAccount

/-- `#[account(init_if_needed, payer, associated_token::…)]` on an `InterfaceAccount<TokenAccount>`:
    create through the ATA program when the account is System-owned, then
    `try_from_unchecked`, the live constraint checks, `mut` and rent exemption. -/
@[noinline] def initIfNeededAta (ataProg payer acc wallet mint sys tok : AccountView) (v : UInt64) : SolanaM Unit := do
  if ← isSystemKey (AccountView.ownerPtr acc) then
    ataCreate ataProg payer acc wallet mint sys tok 0 0 0
  chkIfaceTokenAccount acc v
  chkAssociatedInit acc wallet mint tok
  chkMut acc
  chkRentExempt acc

/-- What a constraint reads of `x.key()` when `x` is a stored `Pubkey`, not an account: a view of
    which only the key may be read. -/
@[inline] def keyView (key : Ptr) : AccountView := key - ABI.accKeyOffset

theorem keyPtr_keyView (key : Ptr) : AccountView.keyPtr (keyView key) = key := by
  simp [AccountView.keyPtr, keyView]

/-- `associated_token::token_program = tok` (`ConstraintAssociatedTokenTokenProgram`): the first check of
    `chkAssociated`, alone for when an operand after it can fail. -/
@[noinline] def chkAssociatedProgram (acc tok : AccountView) : SolanaM Unit := do
  requireBare (← pubkeyEq (AccountView.ownerPtr acc) (AccountView.keyPtr tok))
    AErr.constraintAssociatedTokenTokenProgram

/-- `mint::decimals = d` (`ConstraintMintDecimals`). -/
@[noinline] def chkMintDecimals (mint : AccountView) (d : UInt64) : SolanaM Unit := do
  let m := (← mintDecimals mint).toUInt64
  requireValues (m == d) m d (aerr AErr.constraintMintDecimals)

/-- The `COption<Pubkey>` at `off` of a mint's data is `Some(key)`. -/
@[noinline] def mintKeyIs (mint : AccountView) (off : UInt64) (key : Ptr) : SolanaM Bool := do
  if (← AccountView.readDataU32 mint off) != 1 then return false
  pubkeyEq (AccountView.dataPtr mint + (off + 4)) key

/-- `mint::authority = authority` (`ConstraintMintMintAuthority`). -/
@[noinline] def chkMintAuthority (mint authority : AccountView) : SolanaM Unit := do
  requireA (← mintKeyIs mint 0 (AccountView.keyPtr authority)) AErr.constraintMintMintAuthority

/-- `mint::freeze_authority = authority` (`ConstraintMintFreezeAuthority`). -/
@[noinline] def chkMintFreezeAuthority (mint authority : AccountView) : SolanaM Unit := do
  requireA (← mintKeyIs mint 46 (AccountView.keyPtr authority)) AErr.constraintMintFreezeAuthority

/-- `init_if_needed` of a mint without `mint::freeze_authority`: it has none
    (`ConstraintMintFreezeAuthority`). -/
@[noinline] def chkMintNoFreezeAuthority (mint : AccountView) : SolanaM Unit := do
  requireA ((← AccountView.readDataU32 mint 46) == 0) AErr.constraintMintFreezeAuthority

/-- `mint::token_program = tok`: the mint's owner is `tok` (`ConstraintMintTokenProgram`). -/
@[noinline] def chkMintTokenProgram (mint tok : AccountView) : SolanaM Unit := do
  requireSameKey (AccountView.ownerPtr mint) (AccountView.keyPtr tok) (aerr AErr.constraintMintTokenProgram)

/-- Anchor ≥ 1.0 duplicate-mutable-account check over the listed keys, in insertion order
    (`ConstraintDuplicateMutableAccount` on the first key already seen). The failure holds `j`, the
    place of `b` in the list (see `onDuplicate`). -/
@[inline] def dupPair (a b : AccountView) (j : UInt64 := 0) : SolanaM Unit := do
  SolanaM.require (!(← pubkeyEq (AccountView.keyPtr a) (AccountView.keyPtr b)))
    (aerr AErr.constraintDuplicateMutableAccount ||| (j <<< 38))

/-- Around the check of duplicates: `account j`, the index of the account at place `j`, is its origin. -/
@[inline] def onDuplicate (account : UInt64 → UInt64) (m : SolanaM Unit) : SolanaM Unit := fun s =>
  match m s with
  | .ok v s' => .ok v s'
  | .err e s' => .err ((e &&& resultMask) ||| originAccount ||| (account ((e >>> 38) &&& 0x3FFFFF) <<< 38)) s'

/-- `onDuplicate`, where some are the accounts of a struct in the struct (`account` gives `byKey`):
    Anchor names such a one by its key. `arr`: the list. -/
@[inline] def onDuplicateIn (arr : Ptr) (account : UInt64 → UInt64) (m : SolanaM Unit) : SolanaM Unit := fun s =>
  match m s with
  | .ok v s' => .ok v s'
  | .err e s' =>
    let j := (e >>> 38) &&& 0x3FFFFF
    let e := (e &&& resultMask) ||| originAccount ||| (account j <<< 38)
    match keepKey arr j s' with
    | .ok _ s'' => .err e s''
    | .err _ s'' => .err e s''

@[noinline] def chkNoDupMut3 (a b c : AccountView) : SolanaM Unit := do
  dupPair a b
  dupPair a c
  dupPair b c

@[noinline] def chkNoDupMut5 (a b c d e : AccountView) : SolanaM Unit := do
  dupPair a b
  dupPair a c
  dupPair b c
  dupPair a d
  dupPair b d
  dupPair c d
  dupPair a e
  dupPair b e
  dupPair c e
  dupPair d e

/-- `CreateAccountAllowPrefund { lamports, space, owner }` (System 13): metas `to (w,s)` and,
    when `lamports > 0`, `from (w,s)`; infos `[to, from]` (anchor-lang 1.2 `system_program`). -/
@[noinline] def sysCreateAccountAllowPrefund (sys fromA toA : AccountView) (lamports space ownerPtr : UInt64)
    (signers nSigners : UInt64) : SolanaM Unit := do
  let b ← stackAlloc 240
  let metas := b + 40
  let infos := b + 72
  let d := b + 184
  storeU32 d 0 13
  storeU64 d 4 lamports
  storeU64 d 12 space
  memcpy (d + 20) ownerPtr 32
  cpiAcc metas infos 0 toA 1 1
  cpiAcc metas infos 1 fromA 1 1
  let nMetas : UInt64 := if lamports > 0 then 2 else 1
  LeanSVM.CPI.writeInstruction b (AccountView.keyPtr sys) metas nMetas d 52
  let rc ← sysInvokeSignedC b infos 2 signers nSigners
  SolanaM.require (rc == 0) rc

/-- Anchor 1.2.2 `init` of an account owned by this program: `CreateAccount` at 0 lamports, else
    `TryingToInitPayerAsProgramAccount` if `payer == acc`, then `CreateAccountAllowPrefund` with
    `max(minimum_balance, 1) - current` (saturating). -/
@[noinline] def anchorInitAccountV1 (sys payer acc : AccountView) (space : UInt64) (progId : Ptr)
    (signers : UInt64) : SolanaM Unit := do
  let nSig : UInt64 := if signers == 0 then 0 else 1
  let cur ← AccountView.lamports acc
  let minBal ← rentMinBalance space
  if cur == 0 then
    sysCreateAccount sys payer acc minBal space progId signers nSig
  else
    chkNotPayer payer acc
    let want := if minBal == 0 then 1 else minBal
    let req := if want > cur then want - cur else 0
    sysCreateAccountAllowPrefund sys payer acc req space progId signers nSig

/-- The last extension type Token-2022's crate knows. `v`: its version, `100 * major + minor`, and
    1000 more for `spl-token-2022-interface` (which anchor-spl uses from 1.0 on). -/
@[inline] def tok22Last (v : UInt64) : UInt64 :=
  if v < 6 then 12 else if v < 7 then 13 else if v < 8 then 18 else if v < 100 then 19
  else if v < 600 then 23 else if v < 700 then 24 else if v < 1300 then 27 else 28

/-- The account extensions that the mint extension `t` requires
    (`get_required_init_account_extensions`), as bits: 1 TransferFeeAmount, 2 NonTransferableAccount,
    4 ImmutableOwner, 8 TransferHookAccount, 16 PausableAccount. -/
@[inline] def tok22Required (t v : UInt64) : UInt64 :=
  if t == 1 then 1
  else if t == 9 then (if v < 6 then 0 else if v < 300 then 2 else 6)
  else if t == 14 then 8 else if t == 26 then 16 else 0

/-- A Token-2022 mint's TLV entries from offset `i` of its `n` bytes at `d` (`get_tlv_data_info`:
    stop at fewer than 2 bytes, an error before 0.8, or at type 0; an unknown type, a cut length or
    a value past the end is `InvalidAccountData`). Returns the account extensions they require. -/
def tok22MintRequired (d n i acc v : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return acc
  else if n < i + 2 then
    SolanaM.require (n <= i || v >= 8) Err.invalidAccountData
    return acc
  else
    let t := (← loadU16 d i).toUInt64
    SolanaM.require (t <= tok22Last v) Err.invalidAccountData
    if t == 0 then return acc
    else
      SolanaM.require (n >= i + 4) Err.invalidAccountData
      let l := (← loadU16 d (i + 2)).toUInt64
      SolanaM.require (i + 4 + l <= n) Err.invalidAccountData
      tok22MintRequired d n (i + 4 + l) (acc ||| tok22Required t v) v (fuel - 1)
termination_by fuel.toNat
decreasing_by all_goals exact fuel_dec h

/-- The space Anchor gives a token account it creates for `mint`
    (`generate_get_token_account_space`): `TokenAccount::LEN` (165) unless the mint is owned by
    Token-2022; then `StateWithExtensions::<Mint>::unpack` (length, base state, padding, account
    type), the TLV entries, the account extensions they require, and
    `try_calculate_account_len::<Account>`: 165 with none, else 166 + 4 per extension + their
    values (TransferFeeAmount 8, TransferHookAccount 1), 357 in place of a multisig's 355.
    `v`: the version of Token-2022's crate, as in `tok22Last` (0.5–9.0, interface 1.0–4.0 read). -/
@[noinline] def tokAccountSpace (mint : AccountView) (v : UInt64) : SolanaM UInt64 := do
  if !(← isToken2022Key (AccountView.ownerPtr mint)) then return 165
  let n ← AccountView.dataLen mint
  SolanaM.require (n >= 82 && n != 355) Err.invalidAccountData
  let d := AccountView.dataPtr mint
  let ok ← unpackMintBase d
  SolanaM.require ok Err.uninitializedAccount
  if n == 82 then return 165
  SolanaM.require (n > 166 || n == 166 && v >= 900) Err.invalidAccountData
  SolanaM.require (← tok22PadZero d) Err.invalidAccountData
  SolanaM.require ((← loadU8 d 165) == 1) Err.invalidAccountData
  let req ← tok22MintRequired d n 166 0 v n
  if req == 0 then return 165
  let bit (k : UInt64) : UInt64 := (req >>> k) &&& (1 : UInt64)
  let cnt : UInt64 := bit 0 + bit 1 + bit 2 + bit 3 + bit 4
  let vals : UInt64 := 8 * bit 0 + bit 3
  let total : UInt64 := 166 + 4 * cnt + vals
  return (if total == 355 then 357 else total)

/-- `tokAccountSpace mint` as the `init` of a token account evaluates it: after
    `TryingToInitPayerAsProgramAccount`, which `init` tests on an account that has lamports. -/
@[inline] def newTokenSpace (payer acc mint : AccountView) (v : UInt64) : SolanaM UInt64 := do
  if (← AccountView.lamports acc) != 0 then chkNotPayer payer acc
  unnamed (tokAccountSpace mint v)

/-- `#[account(init, token::mint, token::authority)]` (Anchor 0.27–1.2.1): the account is created
    owned by the token program `tok` (`anchorInitAccount`), then `InitializeAccount3`. -/
@[noinline] def anchorInitTokenAccount (sys payer acc mint tok : AccountView) (ownerPtr : UInt64)
    (signers v : UInt64) : SolanaM Unit := do
  anchorInitAccount sys payer acc (← newTokenSpace payer acc mint v) (AccountView.keyPtr tok) signers
  tokInitializeAccount3 tok acc mint ownerPtr

/-- `anchorInitTokenAccount` as Anchor 1.2.2 creates the account (`anchorInitAccountV1`). -/
@[noinline] def anchorInitTokenAccountV1 (sys payer acc mint tok : AccountView) (ownerPtr : UInt64)
    (signers v : UInt64) : SolanaM Unit := do
  anchorInitAccountV1 sys payer acc (← newTokenSpace payer acc mint v) (AccountView.keyPtr tok) signers
  tokInitializeAccount3 tok acc mint ownerPtr

/-- `#[account(close = dest)]` at exit (anchor-lang `common::close`): move all lamports to `dest`
    (`ArithmeticOverflow` on overflow), then assign to the System program and resize to 0. -/
@[noinline] def anchorClose (acc dest : AccountView) : SolanaM Unit := do
  let l ← AccountView.lamports acc
  let d ← AccountView.lamports dest
  let s := d + l
  SolanaM.require (s >= d) Err.arithmeticOverflow
  AccountView.setLamports dest s
  AccountView.setLamports acc 0
  storeKey (AccountView.ownerPtr acc) 0 0 0 0
  storeU64 acc ABI.accDataLenOffset 0

/-- `anchorClose` as anchor-lang 0.27–1.0 `common::close` does it: the lamport sum is
    `checked_add(..).unwrap()`, a panic on overflow. -/
@[noinline] def anchorClosePanic (acc dest : AccountView) : SolanaM Unit := do
  let l ← AccountView.lamports acc
  let d ← AccountView.lamports dest
  if d + l < d then rustPanic
  AccountView.setLamports dest (d + l)
  AccountView.setLamports acc 0
  storeKey (AccountView.ownerPtr acc) 0 0 0 0
  storeU64 acc ABI.accDataLenOffset 0

end Sol2Lean

namespace Sol2Lean

/-- `associated_token::mint = mint, associated_token::authority = wallet` WITHOUT
    `associated_token::token_program` on an existing `Account<TokenAccount>`: token owner
    (`ConstraintTokenOwner`), then the address against `get_associated_token_address(wallet, mint)`
    — derived with the classic Token program — (`ConstraintAssociated`). -/
@[noinline] def chkAssociatedClassic (acc wallet mint : AccountView) : SolanaM Unit := do
  requireSameKey (tokOwnerPtr acc) (AccountView.keyPtr wallet) (aerr AErr.constraintTokenOwner)
  let b ← stackAlloc 64   -- Token program id 32 · derived 32
  storeKey b Ids.tokenW0 Ids.tokenW1 Ids.tokenW2 Ids.tokenW3
  ataAddress (AccountView.keyPtr wallet) (AccountView.keyPtr mint) b (b + 32)
  requireSameKey (AccountView.keyPtr acc) (b + 32) (aerr AErr.constraintAssociated)

/-- `init_if_needed` associated token account typed `Account<TokenAccount>` (classic SPL Token). -/
@[noinline] def initIfNeededAtaSpl (ataProg payer acc wallet mint sys tok : AccountView) : SolanaM Unit := do
  if ← isSystemKey (AccountView.ownerPtr acc) then
    ataCreate ataProg payer acc wallet mint sys tok 0 0 0
  chkSplTokenAccount acc
  chkAssociatedInit acc wallet mint tok
  chkMut acc
  chkRentExempt acc

/-- Duplicate-mutable check over `n` account views stored at `arr` (8 bytes each), in Anchor's
    insertion order: key `j` against every earlier key `i`. -/
def dupLoop (arr n i j : UInt64) (fuel : UInt64) : SolanaM Unit := do
  if h : fuel = 0 then return ()
  else if j >= n then return ()
  else if i >= j then dupLoop arr n 0 (j + 1) (fuel - 1)
  else
    let a ← loadU64 arr (8 * i)
    let b ← loadU64 arr (8 * j)
    dupPair a b j
    dupLoop arr n (i + 1) j (fuel - 1)
termination_by fuel.toNat
decreasing_by
  all_goals
    have h1 : (1 : UInt64).toNat = 1 := rfl
    have hpos : 0 < fuel.toNat := by
      have hne : fuel.toNat ≠ 0 := fun hz => h (UInt64.toNat_inj.mp (by rw [hz]; rfl))
      omega
    change (fuel - 1).toNat < fuel.toNat
    rw [UInt64.toNat_sub_of_le, h1]
    · omega
    · exact UInt64.le_iff_toNat_le.mpr (by rw [h1]; omega)

@[noinline] def chkNoDupMutArr (arr n : UInt64) : SolanaM Unit :=
  dupLoop arr n 0 1 (n * n + n + 1)

/-- Anchor 1.x `init` of a mint at a PDA with `mint::decimals`, `mint::authority` (no freeze
    authority): the account is created owned by the token program (1.x init semantics), then
    `InitializeMint2`, then `Account<Mint>::try_from_unchecked`, `mut`, rent exemption. -/
@[noinline] def initMintPda (sys tok payer mint : AccountView) (decimals : UInt8) (authPtr signers : UInt64) :
    SolanaM Unit := do
  anchorInitAccountV1 sys payer mint 82 (AccountView.keyPtr tok) signers
  tokInitializeMint2 tok mint decimals authPtr 0
  chkSplMint mint
  chkMut mint
  chkRentExempt mint

end Sol2Lean

namespace Sol2Lean

/-- `AccountInfo::resize(new_len)` (solana-account-info 3.x): `InvalidRealloc` beyond the
    original length + 10 KiB, new length in the serialized header, zero-filled growth. Anchor's code
    calls it with `?`: its error names no account. -/
@[noinline] def acctResize (acc : AccountView) (newLen : UInt64) : SolanaM Unit := do
  let old ← AccountView.dataLen acc
  if newLen != old then
    let orig := (← loadU32 acc ABI.accOrigDataLenOffset).toUInt64
    let growth := if newLen > orig then newLen - orig else 0
    SolanaM.require (growth <= ABI.maxPermittedDataIncrease) (Err.invalidRealloc ||| originNone)
    storeU64 acc ABI.accDataLenOffset newLen
    if newLen > old then
      memset (AccountView.dataPtr acc + old) 0 (newLen - old)

/-- Anchor 1.2.2 `#[account(mut, realloc = space, realloc::payer = payer, realloc::zero = …)]`
    (constraint codegen): no-op when the size is unchanged; otherwise `InvalidArgument` if
    `payer == acc`; growing: `AccountReallocExceedsLimit` beyond 10 KiB, then a System transfer up
    to the new rent minimum; shrinking: the excess above the new minimum moves to the payer
    directly (`ArithmeticOverflow` on overflow); then `resize`. -/
@[noinline] def anchorRealloc (sys payer acc : AccountView) (space : UInt64) : SolanaM Unit := do
  let cur ← AccountView.dataLen acc
  if space != cur then
    if ← pubkeyEq (AccountView.keyPtr payer) (AccountView.keyPtr acc) then
      failKeys (AccountView.keyPtr payer) (AccountView.keyPtr acc) Err.invalidArgument
    let minBal ← rentMinBalance space
    let lam ← AccountView.lamports acc
    if space > cur then
      requireA (space - cur <= ABI.maxPermittedDataIncrease) AErr.accountReallocExceedsLimit
      if minBal > lam then
        sysTransfer sys payer acc (minBal - lam) 0 0
    else
      -- Rust: `checked_sub(...).unwrap()` panics when the account is under-funded
      if lam < minBal then rustPanic
      let amt := lam - minBal
      let pl ← AccountView.lamports payer
      SolanaM.require (pl + amt >= pl) (Err.arithmeticOverflow ||| originNone)
      AccountView.setLamports payer (pl + amt)
      AccountView.setLamports acc ((← AccountView.lamports acc) - amt)
    acctResize acc space

/-- `realloc` as anchor-lang 0.27–1.1 generate it: as `anchorRealloc` without the
    `payer == acc` check, and the shrink credits the payer with `checked_add(..).unwrap()`
    (a panic on overflow). -/
@[noinline] def anchorReallocPanic (sys payer acc : AccountView) (space : UInt64) : SolanaM Unit := do
  let cur ← AccountView.dataLen acc
  if space != cur then
    let minBal ← rentMinBalance space
    let lam ← AccountView.lamports acc
    if space > cur then
      requireA (space - cur <= ABI.maxPermittedDataIncrease) AErr.accountReallocExceedsLimit
      if minBal > lam then
        sysTransfer sys payer acc (minBal - lam) 0 0
    else
      if lam < minBal then rustPanic
      let amt := lam - minBal
      let pl ← AccountView.lamports payer
      if pl + amt < pl then rustPanic
      AccountView.setLamports payer (pl + amt)
      AccountView.setLamports acc ((← AccountView.lamports acc) - amt)
    acctResize acc space

/-- `realloc` as anchor-lang 1.2.0–1.2.1 generate it: as `anchorRealloc` (the shrink's credit is
    `add_lamports`, `ArithmeticOverflow` on overflow) without the `payer == acc` check. -/
@[noinline] def anchorReallocV12 (sys payer acc : AccountView) (space : UInt64) : SolanaM Unit := do
  let cur ← AccountView.dataLen acc
  if space != cur then
    let minBal ← rentMinBalance space
    let lam ← AccountView.lamports acc
    if space > cur then
      requireA (space - cur <= ABI.maxPermittedDataIncrease) AErr.accountReallocExceedsLimit
      if minBal > lam then
        sysTransfer sys payer acc (minBal - lam) 0 0
    else
      if lam < minBal then rustPanic
      let amt := lam - minBal
      let pl ← AccountView.lamports payer
      SolanaM.require (pl + amt >= pl) (Err.arithmeticOverflow ||| originNone)
      AccountView.setLamports payer (pl + amt)
      AccountView.setLamports acc ((← AccountView.lamports acc) - amt)
    acctResize acc space

end Sol2Lean
