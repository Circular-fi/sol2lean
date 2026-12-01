/-
  Sol2Lean.Anchor014
  Anchor 0.14 (mid-2021) semantics, for programs deployed with it. Differences from 0.29+:
  framework errors are numbered from 100 (constraints 140–153, accounts 160–167), program errors
  from 300; `ProgramAccount` checks the owner (167) before the discriminator (161/162);
  `init`/`zero` fields are taken with `&accounts[0]` and `&data[..8]` without length checks
  (Rust panics); `Sysvar<T>` checks the key and bincode-decodes the account (`InvalidArgument`);
  `exit` serializes through a `Cursor` (`AccountDidNotSerialize` 164 past the end); handlers do
  not log `Instruction: …`.
-/
import Sol2Lean.Core
import Sol2Lean.Accounts
import Sol2Lean.Anchor.ErrorCode014
import Sol2Lean.Svm
import Sol2Lean.Borsh

open LeanSVM

namespace Sol2Lean.A014

/-- Program error `#[error]` variant `i` (offset 300). -/
@[inline] def userErr (i : UInt32) : UInt64 := aerr (300 + i)

/-- `try_accounts` of `ProgramAccount` / `AccountInfo` / `Sysvar`: 165 when no account is left. -/
@[inline] def next (w : Ptr) : SolanaM AccountView := nextAccE w (aerr AErr014.accountNotEnoughKeys)

/-- `ProgramAccount::try_from` / `try_from_unchecked`: owner (167), then, when `checked`, at
    least 8 bytes (161) and the discriminator (162). The Borsh body is validated by the caller
    (163). With `checked = false` fewer than 8 bytes panics (`&buf[8..]`). -/
@[noinline] def chkProgramAccount (acc : AccountView) (progId : Ptr) (disc : UInt64) (checked : Bool) :
    SolanaM Unit := do
  requireA (← pubkeyEq (AccountView.ownerPtr acc) progId) AErr014.accountNotProgramOwned
  let dlen ← AccountView.dataLen acc
  if checked then
    requireA (dlen >= 8) AErr014.accountDiscriminatorNotFound
    requireA ((← AccountView.readDataU64 acc 0) == disc) AErr014.accountDiscriminatorMismatch
  else
    if dlen < 8 then rustPanic

/-- `#[account(zero)]` before `try_from_unchecked`: `&data[..8]` (panic under 8 bytes), then a
    non-zero discriminator is `ConstraintZero` (153). -/
@[noinline] def chkZeroDisc (acc : AccountView) : SolanaM Unit := do
  if (← AccountView.dataLen acc) < 8 then rustPanic
  requireA ((← AccountView.readDataU64 acc 0) == 0) AErr014.constraintZero

/-- `Sysvar<Rent>`: key `SysvarRent111111111111111111111111111111111` and a bincode-decodable
    `Rent` (17 bytes), else `InvalidArgument`. -/
@[noinline] def chkRentSysvar (acc : AccountView) : SolanaM Unit := do
  let ok ← keyIs (AccountView.keyPtr acc) 0x515c2c1917d5a706 0x7ff14a3d4cc98c21 0x44fda19b08eeda58 0x000000008ad9dbe3
  SolanaM.require ok Err.invalidArgument
  SolanaM.require ((← AccountView.dataLen acc) >= 17) Err.invalidArgument

/-- `rent_exempt = enforce` (default for `init` / `zero` in 0.14): `ConstraintRentExempt` (145). -/
@[noinline] def chkRentExempt (acc : AccountView) : SolanaM Unit := do
  let minBal ← rentMinBalance (← AccountView.dataLen acc)
  requireA ((← AccountView.lamports acc) >= minBal) AErr014.constraintRentExempt

@[inline] def chkMut (acc : AccountView) : SolanaM Unit := do
  requireA (← AccountView.isWritable acc) AErr014.constraintMut

@[inline] def chkSigner (acc : AccountView) : SolanaM Unit := do
  requireA (← AccountView.isSigner acc) AErr014.constraintSigner

@[inline] def chkHasOne (fieldPtr : Ptr) (target : AccountView) : SolanaM Unit := do
  requireA (← pubkeyEq fieldPtr (AccountView.keyPtr target)) AErr014.constraintHasOne

end Sol2Lean.A014

/-! ## Anchor 0.14 IDL instructions (`IDL_IX_TAG`), in every Anchor 0.14 program

`IdlAccount { authority: Pubkey, data: Vec<u8> }` with discriminator
`sha256("internal:IdlAccount")[..8]`, at `create_with_seed(find_program_address([], program).0,
"anchor:idl", program)`. Check order from anchor-lang 0.14 `idl.rs` / `ctor.rs` and the
expansion of a 0.14 program (`__idl_dispatch`). -/

namespace Sol2Lean.A014

abbrev discIdl : UInt64 := 0x9e7b903abf624618

/-- Validate a stored `IdlAccount` (Borsh, 163). Cells: `[0] data len · [8] data ptr`. -/
@[noinline] def loadIdl (acc : AccountView) (out : Ptr) : SolanaM Unit := do
  let err := aerr AErr014.accountDidNotDeserialize
  let r ← stackAlloc 24
  let dp := AccountView.dataPtr acc
  rdInit r (dp + 8) (dp + (← AccountView.dataLen acc))
  let _ ← rdBytes r 32 err
  let n ← rdU32 r err
  let p ← rdBytes r n err
  storeU64 out 0 n
  storeU64 out 8 p

/-- Serialize `IdlAccount { authority, data }` from pieces (`Cursor`: 164 when it does not fit).
    `data` is `len1` bytes at `p1` followed by `len2` bytes at `p2`. -/
@[noinline] def writeIdl (acc : AccountView) (authority p1 len1 p2 len2 : UInt64) : SolanaM Unit := do
  let len ← AccountView.dataLen acc
  requireA (8 + 32 + 4 + len1 + len2 <= len) AErr014.accountDidNotSerialize
  let dp := AccountView.dataPtr acc
  -- `sol_memcpy_` refuses overlapping ranges: the old data is often already in place
  if p1 != dp + 44 then
    memcpy (dp + 44) p1 len1
  memcpy (dp + 44 + len1) p2 len2
  storeU64 dp 0 discIdl
  pubkeyCopy (dp + 8) authority
  storeU32 dp 40 (len1 + len2).toUInt32

/-- `authority`: `AccountInfo` with `signer` (142) and `constraint = key != [0; 32]` (143). -/
@[noinline] def chkIdlAuthority (acc : AccountView) : SolanaM Unit := do
  chkSigner acc
  requireA (!(← isSystemKey (AccountView.keyPtr acc))) AErr014.constraintRaw

/-- `IdlAccounts` (`Write`, `SetAuthority`): idl (mut 140, has_one authority 141), authority. -/
@[noinline] def idlAccounts (input progId cells out : Ptr) : SolanaM Unit := do
  let w ← stackAlloc walkBytes
  walkInit w input
  let idl ← next w
  chkProgramAccount idl progId discIdl true
  loadIdl idl cells
  let auth ← next w
  chkMut idl
  chkHasOne (AccountView.dataPtr idl + 8) auth
  chkIdlAuthority auth
  storeU64 out 0 idl
  storeU64 out 8 auth

/-- `Create { data_len }` (`Ctor` accounts: from signer, to mut, base, system_program, program). -/
@[noinline] def idlCreate (input progId : Ptr) (dataLen : UInt64) : SolanaM Unit := do
  let w ← stackAlloc walkBytes
  walkInit w input
  let fromA ← next w
  let toA ← next w
  let base ← next w
  let sys ← next w
  let prog ← next w
  chkSigner fromA
  chkMut toA
  requireA (← pubkeyEq progId (AccountView.keyPtr prog)) AErr014.idlInstructionInvalidProgram
  -- base = find_program_address([], program_id); to = create_with_seed(base, "anchor:idl", program)
  let b ← stackAlloc 256
  let baseKey := b
  let nonceCell := b + 32
  let derived := b + 40
  let seedLit := b + 72        -- "anchor:idl" (10 bytes)
  let slices := b + 88         -- sha256 slices (3 × 16)
  let seeds := b + 136         -- signer seed [nonce] (16) + signer (16)
  let bump ← findPda seeds 0 progId baseKey
  storeU8 nonceCell 0 bump
  storeU64 seedLit 0 0x693a726f68636e61
  storeU16 seedLit 8 0x6c64
  seedAt slices 0 baseKey 32
  seedAt slices 1 seedLit 10
  seedAt slices 2 progId 32
  let _ ← sha256 slices 3 derived
  -- space and rent (Rust: `8 + 32 + 4 + data_len as usize`, no overflow checks)
  let space := 44 + dataLen
  let lamports ← rentMinBalance space
  -- CreateAccountWithSeed { base, seed, lamports, space, owner }: metas from (w,s), to (w), base (s)
  let c ← stackAlloc 416   -- ix 40 · metas 3×16 · infos 4×56 · data 102
  let metas := c + 40
  let infos := c + 88
  let d := c + 312
  storeU32 d 0 3
  memcpy (d + 4) baseKey 32
  storeU64 d 36 10
  memcpy (d + 44) seedLit 10
  storeU64 d 54 lamports
  storeU64 d 62 space
  memcpy (d + 70) progId 32
  LeanSVM.CPI.writeMeta metas fromA 1 1
  storeU64 (metas + 16) 0 derived
  storeU8 (metas + 16) 8 1
  storeU8 (metas + 16) 9 0
  storeU64 (metas + 32) 0 baseKey
  storeU8 (metas + 32) 8 0
  storeU8 (metas + 32) 9 1
  LeanSVM.CPI.writeAccountInfo infos fromA
  LeanSVM.CPI.writeAccountInfo (infos + 56) toA
  LeanSVM.CPI.writeAccountInfo (infos + 112) base
  LeanSVM.CPI.writeAccountInfo (infos + 168) sys
  seedAt seeds 0 nonceCell 1
  signerAt (seeds + 16) seeds 1
  -- the System program's id, as Rust builds the instruction (`system_program::ID`), not the key
  -- of the account passed in its place: the runtime then refuses a call whose program is missing
  let sysId ← stackAlloc 32
  memset sysId 0 32
  LeanSVM.CPI.writeInstruction c sysId metas 3 d 102
  let rc ← sysInvokeSignedC c infos 4 (seeds + 16) 1
  SolanaM.require (rc == 0) rc
  -- try_deserialize_unchecked, authority = from, serialize
  let cells ← stackAlloc 16
  loadIdl toA cells
  writeIdl toA (AccountView.keyPtr fromA) (← loadU64 cells 8) (← loadU64 cells 0) 0 0

/-- `CreateBuffer`: buffer `#[account(zero)]`, authority. -/
@[noinline] def idlCreateBuffer (input progId : Ptr) : SolanaM Unit := do
  let w ← stackAlloc walkBytes
  walkInit w input
  let buf ← nextAccPanic w
  let auth ← next w
  chkZeroDisc buf
  chkProgramAccount buf progId discIdl false
  let cells ← stackAlloc 16
  loadIdl buf cells
  chkMut buf
  let minBal ← rentMinBalance (← AccountView.dataLen buf)
  requireA ((← AccountView.lamports buf) >= minBal) AErr014.constraintRentExempt
  chkIdlAuthority auth
  writeIdl buf (AccountView.keyPtr auth) (← loadU64 cells 8) (← loadU64 cells 0) 0 0

/-- `Write { data }`: `idl.data.extend(data)`. -/
@[noinline] def idlWrite (input progId ixPtr ixLen : Ptr) : SolanaM Unit := do
  let r ← stackAlloc 24
  rdInit r (ixPtr + 9) (ixPtr + ixLen)
  let n ← rdU32 r 102
  let p ← rdBytes r n 102
  let cells ← stackAlloc 16
  let a ← stackAlloc 16
  idlAccounts input progId cells a
  let idl ← loadU64 a 0
  writeIdl idl (AccountView.dataPtr idl + 8) (← loadU64 cells 8) (← loadU64 cells 0) p n

/-- `SetAuthority { new_authority }`. -/
@[noinline] def idlSetAuthority (input progId ixPtr ixLen : Ptr) : SolanaM Unit := do
  let r ← stackAlloc 24
  rdInit r (ixPtr + 9) (ixPtr + ixLen)
  let na ← rdBytes r 32 102
  let cells ← stackAlloc 16
  let a ← stackAlloc 16
  idlAccounts input progId cells a
  let idl ← loadU64 a 0
  writeIdl idl na (← loadU64 cells 8) (← loadU64 cells 0) 0 0

/-- `SetBuffer`: buffer (mut 140, `buffer.authority == idl.authority` 143), idl (mut, has_one),
    authority; `idl.data = buffer.data`; exit writes buffer (unchanged) then idl. -/
@[noinline] def idlSetBuffer (input progId : Ptr) : SolanaM Unit := do
  let w ← stackAlloc walkBytes
  walkInit w input
  let buf ← next w
  chkProgramAccount buf progId discIdl true
  let bc ← stackAlloc 16
  loadIdl buf bc
  let idl ← next w
  chkProgramAccount idl progId discIdl true
  let ic ← stackAlloc 16
  loadIdl idl ic
  let auth ← next w
  chkMut buf
  requireA (← pubkeyEq (AccountView.dataPtr buf + 8) (AccountView.dataPtr idl + 8)) AErr014.constraintRaw
  chkMut idl
  chkHasOne (AccountView.dataPtr idl + 8) auth
  chkIdlAuthority auth
  writeIdl idl (AccountView.dataPtr idl + 8) (← loadU64 bc 8) (← loadU64 bc 0) 0 0

/-- `__idl_dispatch`: Borsh `IdlInstruction` after the 8-byte tag (102 when it does not parse). -/
@[noinline] def idlDispatch (input progId ixPtr ixLen : Ptr) : SolanaM Unit := do
  SolanaM.require (ixLen >= 9) 102
  let v ← loadU8 ixPtr 8
  if v == 0 then
    SolanaM.require (ixLen >= 17) 102
    idlCreate input progId (← loadU64 ixPtr 9)
  else if v == 1 then
    idlCreateBuffer input progId
  else if v == 2 then
    idlWrite input progId ixPtr ixLen
  else if v == 3 then
    idlSetBuffer input progId
  else if v == 4 then
    idlSetAuthority input progId ixPtr ixLen
  else
    SolanaM.fail 102

end Sol2Lean.A014
