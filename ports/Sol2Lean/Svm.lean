/-
  Sol2Lean.Svm
  PDAs, rent, events and the CPIs Anchor programs make (System, SPL Token / Token-2022, ATA),
  with the instruction bytes and account metas of the Rust instruction builders.

  Seeds arrays are `SolSignerSeedC` (`{ptr, len}`, 16 bytes each); a signer is one
  `SolSignerSeedsC` (`{seedsArr, nSeeds}`, 16 bytes). `signers = 0, nSigners = 0` means unsigned.
-/
import Sol2Lean.Errors

open LeanSVM
open LeanSVM.CPI

namespace Sol2Lean

/-! ### Seeds and PDAs -/

/-- Seed `i` of the array at `arr` is `len` bytes at `p`. -/
@[inline] def seedAt (arr : Ptr) (i : UInt64) (p len : UInt64) : SolanaM Unit := do
  storeU64 arr (16 * i) p
  storeU64 arr (16 * i + 8) len

/-- One signer over `nSeeds` seeds at `seedsArr`, written at `out` (16 bytes). -/
@[inline] def signerAt (out seedsArr nSeeds : Ptr) : SolanaM Unit := do
  storeU64 out 0 seedsArr
  storeU64 out 8 nSeeds

/-- `Pubkey::find_program_address`: writes the address at `out`, returns the bump.
    (Rust panics when no bump exists; here the instruction fails with `InvalidSeeds`.) -/
@[noinline] def findPda (seeds nSeeds progId out : Ptr) : SolanaM UInt8 := do
  let b ← stackAlloc 8
  let rc ← tryFindProgramAddress seeds nSeeds progId out b
  SolanaM.require (rc == 0) Err.invalidSeeds
  loadU8 b 0

/-- `Pubkey::create_program_address`: `true` and the address at `out`, or `false`. -/
@[noinline] def createPda (seeds nSeeds progId out : Ptr) : SolanaM Bool := do
  let rc ← createProgramAddress seeds nSeeds progId out
  return rc == 0

/-! ### Hashes -/

/-- `solana_program::keccak::hash(data)` (Keccak-256, Ethereum's): the 32-byte digest of the
    `len` bytes at `p`, written at `out`. For several slices, call LeanSVM's
    `keccak256 slices nSlices out` on an array of `{ptr, len}` (16 bytes each). -/
@[noinline] def keccakHash (p len out : Ptr) : SolanaM Unit := do
  let s ← stackAlloc 16
  storeU64 s 0 p
  storeU64 s 8 len
  let _ ← keccak256 s 1 out
  pure ()

/-- `solana_program::hash::hash(data)` (SHA-256), as `keccakHash`. -/
@[noinline] def sha256Hash (p len out : Ptr) : SolanaM Unit := do
  let s ← stackAlloc 16
  storeU64 s 0 p
  storeU64 s 8 len
  let _ ← sha256 s 1 out
  pure ()

/-! ### Rent -/

/-- `Rent::get()?.minimum_balance(space)`, exact for the two thresholds Agave uses
    (`1.0` since SIMD-0194, `2.0` before), as solana-rent 4.x computes them without floats.
    Any other threshold fails with `UnsupportedSysvar` (documented gap). -/
@[noinline] def rentMinBalance (space : UInt64) : SolanaM UInt64 := do
  let r ← stackAlloc 24
  let rc ← getRent r
  SolanaM.require (rc == 0) Err.unsupportedSysvar
  let lpby ← loadU64 r 0
  let thr ← loadU64 r 8
  let base := (128 + space) * lpby
  if thr == 0x3FF0000000000000 then
    return base
  else if thr == 0x4000000000000000 then
    return base * 2
  else
    SolanaM.fail Err.unsupportedSysvar

/-! ### Events -/

/-- `emit!`: `sol_log_data` of one slice (`8-byte event discriminator ++ Borsh fields`). -/
@[noinline] def emitEvent (buf len : Ptr) : SolanaM Unit := do
  let sl ← stackAlloc 16
  storeU64 sl 0 buf
  storeU64 sl 8 len
  logData sl 1

/-! ### Generic CPI -/

/-- Account `i` of a CPI: its 16-byte meta at `metas` and 56-byte info at `infos`. -/
@[inline] def cpiAcc (metas infos : Ptr) (i : UInt64) (acc : AccountView) (writable signer : UInt8) :
    SolanaM Unit := do
  writeMeta (metas + 16 * i) acc writable signer
  writeAccountInfo (infos + 56 * i) acc

/-- `invoke_signed`. A callee failure aborts the whole instruction inside the runtime, so a
    nonzero `rc` only comes from argument validation; it is returned unchanged. -/
@[noinline] def invoke (prog : AccountView) (ix metas nAcc data dlen infos signers nSigners : UInt64) :
    SolanaM Unit := do
  writeInstruction ix (AccountView.keyPtr prog) metas nAcc data dlen
  let rc ← sysInvokeSignedC ix infos nAcc signers nSigners
  SolanaM.require (rc == 0) rc

/-- `invoke_signed` of a program whose id is 32 bytes at `progIdPtr` (e.g. read from account
    data), rather than an account's key. -/
@[noinline] def invokeId (progIdPtr ix metas nAcc data dlen infos signers nSigners : UInt64) :
    SolanaM Unit := do
  writeInstruction ix progIdPtr metas nAcc data dlen
  let rc ← sysInvokeSignedC ix infos nAcc signers nSigners
  SolanaM.require (rc == 0) rc

/-- `emit_cpi!`: the program `progId` calls itself with the `len` bytes at `data` (the event tag, then
    the event), signed by `authority`, the PDA of `"__event_authority"` and `bump`. -/
@[noinline] def invokeEvent (authority : AccountView) (progId bump data len : UInt64) : SolanaM Unit := do
  let b ← stackAlloc 192   -- ix 40 · meta 16 · info 56 · signer 16 · seeds 32 · seed 17 (+7) · bump 1 (+7)
  let seeds := b + 128
  let seed := b + 160
  storeU64 seed 0 0x5f746e6576655f5f   -- "__event_"
  storeU64 seed 8 0x7469726f68747561   -- "authorit"
  storeU8 seed 16 0x79                 -- "y"
  storeU8 seed 24 bump.toUInt8
  seedAt seeds 0 seed 17
  seedAt seeds 1 (seed + 24) 1
  signerAt (b + 112) seeds 2
  cpiAcc (b + 40) (b + 56) 0 authority 0 1
  invokeId progId b (b + 40) 1 data len (b + 56) (b + 112) 1

/-! ### System program (bincode `SystemInstruction`, `u32` tag) -/

/-- `CreateAccount { lamports, space, owner }`: metas `from (w,s)`, `to (w,s)`. -/
@[noinline] def sysCreateAccount (sys fromA toA : AccountView) (lamports space ownerPtr : UInt64)
    (signers nSigners : UInt64) : SolanaM Unit := do
  let b ← stackAlloc 240   -- ix 40 · metas 32 · infos 112 · data 52 (+4)
  let metas := b + 40
  let infos := b + 72
  let d := b + 184
  storeU32 d 0 0
  storeU64 d 4 lamports
  storeU64 d 12 space
  memcpy (d + 20) ownerPtr 32
  cpiAcc metas infos 0 fromA 1 1
  cpiAcc metas infos 1 toA 1 1
  invoke sys b metas 2 d 52 infos signers nSigners

/-- `Transfer { lamports }`: metas `from (w,s)`, `to (w)`. -/
@[noinline] def sysTransfer (sys fromA toA : AccountView) (lamports signers nSigners : UInt64) :
    SolanaM Unit := do
  let b ← stackAlloc 200   -- ix 40 · metas 32 · infos 112 · data 12
  let metas := b + 40
  let infos := b + 72
  let d := b + 184
  storeU32 d 0 2
  storeU64 d 4 lamports
  cpiAcc metas infos 0 fromA 1 1
  cpiAcc metas infos 1 toA 1 0
  invoke sys b metas 2 d 12 infos signers nSigners

/-- `Allocate { space }`: meta `acc (w,s)`. -/
@[noinline] def sysAllocate (sys acc : AccountView) (space signers nSigners : UInt64) : SolanaM Unit := do
  let b ← stackAlloc 128   -- ix 40 · meta 16 · info 56 · data 12
  let metas := b + 40
  let infos := b + 56
  let d := b + 112
  storeU32 d 0 8
  storeU64 d 4 space
  cpiAcc metas infos 0 acc 1 1
  invoke sys b metas 1 d 12 infos signers nSigners

/-- `Assign { owner }`: meta `acc (w,s)`. -/
@[noinline] def sysAssign (sys acc : AccountView) (ownerPtr signers nSigners : UInt64) : SolanaM Unit := do
  let b ← stackAlloc 152   -- ix 40 · meta 16 · info 56 · data 36
  let metas := b + 40
  let infos := b + 56
  let d := b + 112
  storeU32 d 0 1
  memcpy (d + 4) ownerPtr 32
  cpiAcc metas infos 0 acc 1 1
  invoke sys b metas 1 d 36 infos signers nSigners

/-! ### SPL Token / Token-2022 (`TokenInstruction`, `u8` tag) -/

/-- `Transfer { amount }` (3): `source (w)`, `destination (w)`, `authority (s)`. -/
@[noinline] def tokTransfer (tok src dst auth : AccountView) (amount signers nSigners : UInt64) :
    SolanaM Unit := do
  let b ← stackAlloc 272   -- ix 40 · metas 48 · infos 168 · data 9 (+7)
  let metas := b + 40
  let infos := b + 88
  let d := b + 256
  storeU8 d 0 3
  storeU64 d 1 amount
  cpiAcc metas infos 0 src 1 0
  cpiAcc metas infos 1 dst 1 0
  cpiAcc metas infos 2 auth 0 1
  invoke tok b metas 3 d 9 infos signers nSigners

/-- `TransferChecked { amount, decimals }` (12): `source (w)`, `mint`, `destination (w)`,
    `authority (s)`. -/
@[noinline] def tokTransferChecked (tok src mint dst auth : AccountView) (amount : UInt64)
    (decimals : UInt8) (signers nSigners : UInt64) : SolanaM Unit := do
  let b ← stackAlloc 344   -- ix 40 · metas 64 · infos 224 · data 10 (+6)
  let metas := b + 40
  let infos := b + 104
  let d := b + 328
  storeU8 d 0 12
  storeU64 d 1 amount
  storeU8 d 9 decimals
  cpiAcc metas infos 0 src 1 0
  cpiAcc metas infos 1 mint 0 0
  cpiAcc metas infos 2 dst 1 0
  cpiAcc metas infos 3 auth 0 1
  invoke tok b metas 4 d 10 infos signers nSigners

/-- `MintTo { amount }` (7): `mint (w)`, `account (w)`, `owner (s)`. -/
@[noinline] def tokMintTo (tok mint dst auth : AccountView) (amount signers nSigners : UInt64) :
    SolanaM Unit := do
  let b ← stackAlloc 272
  let metas := b + 40
  let infos := b + 88
  let d := b + 256
  storeU8 d 0 7
  storeU64 d 1 amount
  cpiAcc metas infos 0 mint 1 0
  cpiAcc metas infos 1 dst 1 0
  cpiAcc metas infos 2 auth 0 1
  invoke tok b metas 3 d 9 infos signers nSigners

/-- `Burn { amount }` (8): `account (w)`, `mint (w)`, `owner (s)`. -/
@[noinline] def tokBurn (tok acc mint auth : AccountView) (amount signers nSigners : UInt64) :
    SolanaM Unit := do
  let b ← stackAlloc 272
  let metas := b + 40
  let infos := b + 88
  let d := b + 256
  storeU8 d 0 8
  storeU64 d 1 amount
  cpiAcc metas infos 0 acc 1 0
  cpiAcc metas infos 1 mint 1 0
  cpiAcc metas infos 2 auth 0 1
  invoke tok b metas 3 d 9 infos signers nSigners

/-- `CloseAccount` (9): `account (w)`, `destination (w)`, `owner (s)`. -/
@[noinline] def tokCloseAccount (tok acc dst auth : AccountView) (signers nSigners : UInt64) :
    SolanaM Unit := do
  let b ← stackAlloc 264
  let metas := b + 40
  let infos := b + 88
  let d := b + 256
  storeU8 d 0 9
  cpiAcc metas infos 0 acc 1 0
  cpiAcc metas infos 1 dst 1 0
  cpiAcc metas infos 2 auth 0 1
  invoke tok b metas 3 d 1 infos signers nSigners

/-- `InitializeMint2 { decimals, mint_authority, freeze_authority }` (20): `mint (w)`. Packed as
    `[20, decimals, authority(32), 0]` (35 bytes), or `[…, 1, freeze(32)]` (67 bytes), like
    spl-token's `pack_pubkey_option`. `freezePtr`: 0 for `None`. -/
@[noinline] def tokInitializeMint2 (tok mint : AccountView) (decimals : UInt8) (authPtr freezePtr : UInt64) :
    SolanaM Unit := do
  let b ← stackAlloc 184   -- ix 40 · meta 16 · info 56 · data 67 (+5)
  let metas := b + 40
  let infos := b + 56
  let d := b + 112
  storeU8 d 0 20
  storeU8 d 1 decimals
  memcpy (d + 2) authPtr 32
  storeU8 d 34 (if freezePtr == 0 then 0 else 1)
  if freezePtr != 0 then
    memcpy (d + 35) freezePtr 32
  cpiAcc metas infos 0 mint 1 0
  invoke tok b metas 1 d (if freezePtr == 0 then 35 else 67) infos 0 0

/-- `InitializeAccount3 { owner }` (18): `account (w)`, `mint`, data `[18, owner(32)]`, as
    anchor-spl's `token_interface::initialize_account3` invokes it (infos: account, mint). -/
@[noinline] def tokInitializeAccount3 (tok acc mint : AccountView) (ownerPtr : UInt64) :
    SolanaM Unit := do
  let b ← stackAlloc 224   -- ix 40 · metas 32 · infos 112 · data 33 (+7)
  let metas := b + 40
  let infos := b + 72
  let d := b + 184
  storeU8 d 0 18
  memcpy (d + 1) ownerPtr 32
  cpiAcc metas infos 0 acc 1 0
  cpiAcc metas infos 1 mint 0 0
  invoke tok b metas 2 d 33 infos 0 0

/-! ### Associated Token Account program -/

/-- `get_associated_token_address_with_program_id(wallet, mint, token_program)` written at `out`:
    `find_program_address([wallet, token_program, mint], ATA program)`. -/
@[noinline] def ataAddress (wallet mint tokProg out : Ptr) : SolanaM Unit := do
  let b ← stackAlloc 80   -- ATA program id 32 · seeds 48
  storeKey b Ids.ataW0 Ids.ataW1 Ids.ataW2 Ids.ataW3
  seedAt (b + 32) 0 wallet 32
  seedAt (b + 32) 1 tokProg 32
  seedAt (b + 32) 2 mint 32
  let _ ← findPda (b + 32) 3 b out
  return ()

/-- `Create` (`[0]`) or `CreateIdempotent` (`[1]`) as anchor-spl's `associated_token::create` makes
    it: the instruction builder derives the ATA address from `(wallet, mint, token_program)` and puts
    THAT key in the metas (`payer (w,s)`, `ata (w)`, `wallet`, `mint`, `system_program`,
    `token_program`), while the infos are the accounts given. A wrong `ata` account therefore fails
    in the runtime with `MissingAccount`, before the ATA program runs. -/
@[noinline] def ataCreate (ataProg payer ata wallet mint sys tok : AccountView) (kind : UInt8)
    (signers nSigners : UInt64) : SolanaM Unit := do
  let b ← stackAlloc 512   -- ix 40 · metas 96 · infos 336 · data 1 (+7) · derived key 32
  let metas := b + 40
  let infos := b + 136
  let d := b + 472
  let derived := b + 480
  ataAddress (AccountView.keyPtr wallet) (AccountView.keyPtr mint) (AccountView.keyPtr tok) derived
  storeU8 d 0 kind
  cpiAcc metas infos 0 payer 1 1
  cpiAcc metas infos 1 ata 1 0
  storeU64 metas 16 derived
  cpiAcc metas infos 2 wallet 0 0
  cpiAcc metas infos 3 mint 0 0
  cpiAcc metas infos 4 sys 0 0
  cpiAcc metas infos 5 tok 0 0
  invoke ataProg b metas 6 d 1 infos signers nSigners

end Sol2Lean

namespace Sol2Lean

/-! ### Anchor `init` of an account owned by this program (anchor-lang codegen, `init`) -/

/-- `init` of an account that has lamports: it is not its own payer (`TryingToInitPayerAsProgramAccount`). -/
@[inline] def chkNotPayer (payer acc : AccountView) : SolanaM Unit := do
  if ← pubkeyEq (AccountView.keyPtr payer) (AccountView.keyPtr acc) then
    failKeys (AccountView.keyPtr payer) (AccountView.keyPtr acc) (aerr AErr.tryingToInitPayerAsProgramAccount)

/-- `#[account(init, payer, space, seeds…)]`: with 0 lamports, `CreateAccount` signed by the PDA;
    otherwise `TryingToInitPayerAsProgramAccount` if `payer == acc`, top up to
    `max(minimum_balance, 1)`, then `Allocate` and `Assign` signed by the PDA.
    `signers` is one `SolSignerSeedsC` for `acc` (or `0` for a keypair account that signed). -/
@[noinline] def anchorInitAccount (sys payer acc : AccountView) (space : UInt64) (progId : Ptr)
    (signers : UInt64) : SolanaM Unit := do
  let nSig : UInt64 := if signers == 0 then 0 else 1
  let cur ← AccountView.lamports acc
  let minBal ← rentMinBalance space
  if cur == 0 then
    sysCreateAccount sys payer acc minBal space progId signers nSig
  else
    chkNotPayer payer acc
    let want := if minBal == 0 then 1 else minBal
    if want > cur then
      sysTransfer sys payer acc (want - cur) 0 0
    sysAllocate sys acc space signers nSig
    sysAssign sys acc progId signers nSig

/-- Rent-exemption check Anchor adds after every `init` (`ConstraintRentExempt`). -/
@[noinline] def chkRentExempt (acc : AccountView) : SolanaM Unit := do
  let lam ← AccountView.lamports acc
  let dlen ← AccountView.dataLen acc
  let minBal ← rentMinBalance dlen
  requireA (lam >= minBal) AErr.constraintRentExempt

end Sol2Lean
