/-
  Checks.Holds — the theorem of an instruction is not empty: on an input serialized as the runtime does it, `approve` of the
  multisig succeeds, and both what `validateApprove_holds` takes as given and what it says are true. One change to the input
  makes each check fail, with its own error.
-/
import Gen.Multisig.Proofs

open LeanSVM Sol2Lean Sol2Lean.Spec Gen.Multisig

namespace Checks.Holds

def base : Ptr := 0x400000000
def key (b : UInt8) : List UInt8 := List.replicate 32 b

/-- An account: its header, its data, the room to grow, the padding, the rent epoch. -/
def account (signer writable : UInt8) (address owner data : List UInt8) : List UInt8 :=
  [0xff, signer, writable, 0, 0, 0, 0, 0] ++ address ++ owner ++ le 1000 ++ le (UInt64.ofNat data.length) ++ data ++
    List.replicate (10240 + (8 - data.length % 8) % 8) 0 ++ le 0

/-- `approve` with a multisig of no owner and a transaction of it: 3 accounts, 8 bytes of data, the program's id. -/
def input (stored owner signer writable : UInt8) (disc : UInt64 := acctMultisig) : Array UInt8 :=
  (le 3 ++ account 0 0 (key 7) (key 5) (le disc ++ List.replicate 100 0) ++
    account 0 writable (key 8) (key owner) (le acctTransaction ++ key stored ++ List.replicate 100 0) ++
    account signer 0 (key 9) (key 0) [] ++ le 8 ++ le 0 ++ key 5).toArray

def far (a b : Ptr) : Bool := (a - b).toNat ≥ 8192 && (b - a).toNat ≥ 8192
def inInput (p : Ptr) : Bool := p.toNat ≥ 0x400000000 && p.toNat + 65536 ≤ 2 ^ 64

/-- The error, or whether the hypotheses and the conclusion hold. -/
def run (bytes : Array UInt8) : Except UInt64 (Bool × Bool) :=
  let prog := base + UInt64.ofNat (bytes.size - 32)
  let start : SvmState := { mem := fun y => bytes.getD (y - base).toNat 0 }
  match (do let ctx ← stackAlloc CtxApprove.size; validateApprove base prog (prog - 8) 8 ctx; return ctx : SolanaM Ptr) start with
  | .err e _ => .error (e % 0x100000000)
  | .ok ctx S =>
    let cell (k : UInt64) := S.readU64 (ctx + k)
    let (m, t, o) := (cell 0, cell 8, cell 16)
    let given := decide (0x100000000 ≤ ctx.toNat ∧ ctx.toNat + 65536 ≤ 0x300000000) && [m, t, o, prog, cell 64].all inInput &&
      far m t && far m o && far t o && [m, t, o].all (far prog)
    let owned (a : Ptr) (disc : UInt64) := decide (keyEq S (AccountView.ownerPtr a) prog) && S.readU64 (AccountView.dataPtr a) == disc
    .ok (given, owned m acctMultisig && owned t acctTransaction && S.readU8 (o + 1) != 0 && S.readU8 (t + 2) != 0 &&
      decide (keyEq S (cell 64) (AccountView.keyPtr m)))

deriving instance BEq for Except

#guard run (input 7 5 1 1) == .ok (true, true)
#guard run (input 6 5 1 1) == .error 2001            -- `has_one = multisig`: the transaction of another one
#guard run (input 7 5 1 0) == .error 2000            -- `mut`: not writable
#guard run (input 7 5 0 1) == .error 3010            -- `Signer`: did not sign
#guard run (input 7 6 1 1) == .error 3007            -- `Account<Transaction>`: owned by another program
#guard run (input 7 5 1 1 acctTransaction) == .error 3002  -- `Account<Multisig>`: the discriminator of another type

end Checks.Holds
