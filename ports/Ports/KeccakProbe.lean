/-
  Ports.KeccakProbe — checks `sol_keccak256` end to end (lean-svm patch 0001): the program hashes
  its instruction data with `Sol2Lean.keccakHash` and emits the digest (`Program data:`).
  harness/tests/keccak_probe.rs compares it with Rust's Keccak-256.
-/
import Sol2Lean

open LeanSVM
open Sol2Lean

namespace Ports.KeccakProbe

def entrypoint (input : Ptr) : SolanaM Unit := do
  let (ix, _) ← Input.parse0 input
  let out ← stackAlloc 32
  keccakHash ix.ptr ix.len out
  emitEvent out 32

end Ports.KeccakProbe
