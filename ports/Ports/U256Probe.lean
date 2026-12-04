/-
  Ports.U256Probe — checks `Sol2Lean.U256` end to end. The instruction data is an operation byte,
  then its operands (little-endian words, at an odd offset on purpose); the program emits the
  result (`Program data:`). harness/tests/u256_probe.rs compares it with `num-bigint`.

  0 `mul128x128` a b (u128 each) → 32 bytes     5 `u256Add` a b → sum, carry (40 bytes)
  1 `div256` n d → q, r (64 bytes)               6 `u256Sub` a b → difference, borrow (40)
  2 `divRem128` n d (u128 each) → q, r (32)      7 `u256Lt` a b → 0 or 1 (8)
  3 `u256Shl` x s (u64) → 32                     8 `u256Words` x → count (8)
  4 `u256Shr` x s (u64) → 32                     9 `mulDiv128` a b (u64 each) d (u128) → 16
-/
import Sol2Lean

open LeanSVM
open Sol2Lean

namespace Ports.U256Probe

def entrypoint (input : Ptr) : SolanaM Unit := do
  let (ix, _) ← Input.parse0 input
  SolanaM.require (ix.len >= 1) Err.invalidInstructionData
  let op := (← loadU8 ix.ptr 0).toUInt64
  let a := ix.ptr + 1
  let out ← stackAlloc 72
  if op == 0 then do
    let aLo ← loadU64 a 0
    let aHi ← loadU64 a 8
    let bLo ← loadU64 a 16
    let bHi ← loadU64 a 24
    mul128x128 aHi aLo bHi bLo out
    emitEvent out 32
  else if op == 1 then do
    div256 a (a + 32) out (out + 32)
    emitEvent out 64
  else if op == 2 then do
    let nLo ← loadU64 a 0
    let nHi ← loadU64 a 8
    let dLo ← loadU64 a 16
    let dHi ← loadU64 a 24
    divRem128 nHi nLo dHi dLo out (out + 16)
    emitEvent out 32
  else if op == 3 then do
    let s ← loadU64 a 32
    u256Shl a s out
    emitEvent out 32
  else if op == 4 then do
    let s ← loadU64 a 32
    u256Shr a s out
    emitEvent out 32
  else if op == 5 then do
    let c ← u256Add a (a + 32) out
    storeU64 out 32 c
    emitEvent out 40
  else if op == 6 then do
    let c ← u256Sub a (a + 32) out
    storeU64 out 32 c
    emitEvent out 40
  else if op == 7 then do
    let lt ← u256Lt a (a + 32)
    storeU64 out 0 (if lt then 1 else 0)
    emitEvent out 8
  else if op == 8 then do
    let n ← u256Words a
    storeU64 out 0 n
    emitEvent out 8
  else if op == 9 then do
    let x ← loadU64 a 0
    let y ← loadU64 a 8
    let dLo ← loadU64 a 16
    let dHi ← loadU64 a 24
    mulDiv128 x y dHi dLo out
    emitEvent out 16
  else
    SolanaM.fail Err.invalidInstructionData

end Ports.U256Probe
