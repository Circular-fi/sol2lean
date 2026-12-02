/-
  Ports.BytesEqProbe — checks `Sol2Lean.bytesEq` (the `sol_memcmp_` syscall) end to end: the
  instruction data is `n` (one byte), then two `n`-byte slices, at odd offsets on purpose; the
  program emits one byte, 1 when the slices are equal (`Program data:`).
  harness/tests/bytes_eq_probe.rs compares it with Rust's slice equality.
-/
import Sol2Lean

open LeanSVM
open Sol2Lean

namespace Ports.BytesEqProbe

def entrypoint (input : Ptr) : SolanaM Unit := do
  let (ix, _) ← Input.parse0 input
  SolanaM.require (ix.len >= 1) Err.invalidInstructionData
  let n := (← loadU8 ix.ptr 0).toUInt64
  SolanaM.require (ix.len == 1 + 2 * n) Err.invalidInstructionData
  let out ← stackAlloc 8
  storeU64 out 0 (if ← bytesEq (ix.ptr + 1) (ix.ptr + 1 + n) n then 1 else 0)
  emitEvent out 1

end Ports.BytesEqProbe
