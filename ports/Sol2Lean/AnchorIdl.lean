/-
  Sol2Lean.AnchorIdl
  The IDL instructions Anchor 0.27–0.32 compile into every program (`IDL_IX_TAG`, unless the
  `no-idl` feature): the bodies of `__idl_create_account`, `__idl_resize_account`,
  `__idl_write`, `__idl_set_buffer` (anchor-syn 0.30.1 `codegen/program/idl.rs`, the same in
  0.27–0.29; 0.32.3 differs only in `realloc` → `resize`). Their account validation and `exit`
  are generated like a program's (tools/s2l_gen.py, from the structs in gen/anchor-idl/v030); the
  generated `Idl.lean` of each program calls these bodies.

  `IdlAccount { authority: Pubkey, data_len: u32 }` (`#[account("internal")]`), followed by
  `data_len` bytes of compressed IDL from offset 44.
-/
import Sol2Lean.Constraints

open LeanSVM
open LeanSVM.CPI

namespace Sol2Lean.Idl

/-- `sha256("internal:IdlAccount")[..8]` -/
abbrev discIdlAccount : UInt64 := 0x9e7b903abf624618

/-- `__idl_create_account`, after its log and the `program` check: `create_account_with_seed`
    of `create_with_seed(find_program_address([], program).0, "anchor:idl", program)` with
    `min(8 + 32 + 4 + data_len, 10_000)` bytes, signed by the base PDA; then `authority = from`. The
    addition wraps; inlined in the two below, of which a program has one. -/
@[inline] def createAccountBody (fromA toA base sys progId dataLen : UInt64) : SolanaM Unit := do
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
  let space := if 44 + dataLen < 10000 then 44 + dataLen else 10000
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
  -- the program id is `system_program::ID` (a constant in Rust), not the key passed in its slot
  let sysId ← stackAlloc 32
  memset sysId 0 32
  LeanSVM.CPI.writeInstruction c sysId metas 3 d 102
  let rc ← sysInvokeSignedC c infos 4 (seeds + 16) 1
  SolanaM.require (rc == 0) rc
  -- try_deserialize_unchecked (36 bytes after the discriminator), authority = from, try_serialize
  let dl ← AccountView.dataLen toA
  requireA (dl >= 44) AErr.accountDidNotDeserialize
  let dp := AccountView.dataPtr toA
  let len ← loadU32 dp 40
  storeU64 dp 0 discIdlAccount
  pubkeyCopy (dp + 8) (AccountView.keyPtr fromA)
  storeU32 dp 40 len

/-- `__idl_create_account` of a build with `overflow-checks`, as in Anchor's release profile. -/
@[noinline] def createAccount (fromA toA base sys progId dataLen : UInt64) : SolanaM Unit := do
  if dataLen > 0xFFFFFFFFFFFFFFFF - 44 then rustPanic
  createAccountBody fromA toA base sys progId dataLen

/-- `__idl_create_account` of a build without overflow checks. -/
@[noinline] def createAccountWrapping (fromA toA base sys progId dataLen : UInt64) : SolanaM Unit := do
  createAccountBody fromA toA base sys progId dataLen

/-- `__idl_resize_account`, after its log. `lenCell`: the decoded `data_len` (record cell). -/
@[noinline] def resize (idl authority sys : AccountView) (lenCell dataLen : UInt64) : SolanaM Unit := do
  requireA ((← loadU64 lenCell 0) == 0) AErr.idlAccountNotEmpty
  let cur ← AccountView.dataLen idl
  -- `data_len.checked_sub(cur).expect(..)`, capped at 10 000; `cur + …` cannot overflow
  if dataLen < cur then rustPanic
  let inc := if dataLen - cur < 10000 then dataLen - cur else 10000
  let newSpace := cur + inc
  if newSpace > cur then
    let minBal ← rentMinBalance newSpace
    let lam ← AccountView.lamports idl
    -- `new_rent_minimum.checked_sub(idl.lamports()).unwrap()`, evaluated before the transfer
    if lam > minBal then rustPanic
    sysTransfer sys authority idl (minBal - lam) 0 0
    acctResize idl newSpace

/-- `__idl_write`, after its log: append `len` bytes at `p`. `lenCell`: the record's `data_len`. -/
@[noinline] def write (idl : AccountView) (lenCell p len : UInt64) : SolanaM Unit := do
  let prev ← loadU64 lenCell 0
  -- `data_len.checked_add(u32::try_from(len).unwrap()).unwrap()`
  if len > 0xFFFFFFFF then rustPanic
  if prev + len > 0xFFFFFFFF then rustPanic
  storeU64 lenCell 0 (prev + len)
  -- `&mut trailing_data_mut()[prev..prev + len]` panics past the account's end
  let dl ← AccountView.dataLen idl
  if 44 + prev + len > dl then rustPanic
  memcpy (AccountView.dataPtr idl + 44 + prev) p len

/-- `__idl_set_buffer`, after its log. `bufLenCell` / `idlLenCell`: the records' `data_len`. -/
@[noinline] def setBuffer (buffer idl : AccountView) (bufLenCell idlLenCell : UInt64) : SolanaM Unit := do
  let bl ← loadU64 bufLenCell 0
  storeU64 idlLenCell 0 bl
  -- the target is borrowed mutably first: the same account as the source cannot be borrowed
  if ← pubkeyEq (AccountView.keyPtr buffer) (AccountView.keyPtr idl) then rustPanic
  -- `&buffer.trailing_data()[..buffer_len]` panics past the buffer's end
  if 44 + bl > (← AccountView.dataLen buffer) then rustPanic
  -- `require_gte!(target.len(), buffer_len)`
  let room := (← AccountView.dataLen idl) - 44
  requireValues (room >= bl) room bl (aerr AErr.requireGteViolated)
  memcpy (AccountView.dataPtr idl + 44) (AccountView.dataPtr buffer + 44) bl

end Sol2Lean.Idl
