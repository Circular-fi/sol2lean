/-
  Ports.U256Probe — checks `Sol2Lean.U256`, the checked `u128` forms and the `i64` divisions end
  to end. The instruction data is an operation byte, then its operands (little-endian words, at an
  odd offset on purpose); the program emits the result (`Program data:`).
  harness/tests/u256_probe.rs compares it with `num-bigint` and with Rust's `u128` / `i64`.

  0 `mul128x128` a b (u128 each) → 32 bytes     5 `u256Add` a b → sum, carry (40 bytes)
  1 `div256` n d → q, r (64 bytes)               6 `u256Sub` a b → difference, borrow (40)
  2 `divRem128` n d (u128 each) → q, r (32)      7 `u256Lt` a b → 0 or 1 (8)
  3 `u256Shl` x s (u64) → 32                     8 `u256Words` x → count (8)
  4 `u256Shr` x s (u64) → 32                     9 `mulDiv128` a b (u64 each) d (u128) → 16
  10–13 `add128Or` `sub128Or` `mul128Or` `div128Or` a b (u128 each) → 16, else error 6001
  14–17 `add128Chk` `sub128Chk` `mul128Chk` `div128Chk` a b → 16, else a panic
  18–23 `divChkI64` `remChkI64` `divOrI64` `remOrI64` (error 6001) `divEuclidI64` `remEuclidI64`
        a b (i64 each) → 8
  24–25 `absChkI64` `absOrI64` (error 6001) a (i64) → 8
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
  else if op == 10 then do
    add128Or a (a + 16) out (aerr 6001)
    emitEvent out 16
  else if op == 11 then do
    sub128Or a (a + 16) out (aerr 6001)
    emitEvent out 16
  else if op == 12 then do
    mul128Or a (a + 16) out (aerr 6001)
    emitEvent out 16
  else if op == 13 then do
    div128Or a (a + 16) out (aerr 6001)
    emitEvent out 16
  else if op == 14 then do
    add128Chk a (a + 16) out
    emitEvent out 16
  else if op == 15 then do
    sub128Chk a (a + 16) out
    emitEvent out 16
  else if op == 16 then do
    mul128Chk a (a + 16) out
    emitEvent out 16
  else if op == 17 then do
    div128Chk a (a + 16) out
    emitEvent out 16
  else if op == 18 then do
    storeU64 out 0 (← divChkI64 (← loadU64 a 0) (← loadU64 a 8))
    emitEvent out 8
  else if op == 19 then do
    storeU64 out 0 (← remChkI64 (← loadU64 a 0) (← loadU64 a 8))
    emitEvent out 8
  else if op == 20 then do
    storeU64 out 0 (← divOrI64 (← loadU64 a 0) (← loadU64 a 8) (aerr 6001))
    emitEvent out 8
  else if op == 21 then do
    storeU64 out 0 (← remOrI64 (← loadU64 a 0) (← loadU64 a 8) (aerr 6001))
    emitEvent out 8
  else if op == 22 then do
    storeU64 out 0 (← divEuclidI64 (← loadU64 a 0) (← loadU64 a 8))
    emitEvent out 8
  else if op == 23 then do
    storeU64 out 0 (← remEuclidI64 (← loadU64 a 0) (← loadU64 a 8))
    emitEvent out 8
  else if op == 24 then do
    storeU64 out 0 (← absChkI64 (← loadU64 a 0))
    emitEvent out 8
  else if op == 25 then do
    storeU64 out 0 (← absOrI64 (← loadU64 a 0) (aerr 6001))
    emitEvent out 8
  else
    SolanaM.fail Err.invalidInstructionData

end Ports.U256Probe
