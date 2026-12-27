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
def le32 (n : UInt64) : List UInt8 := (le n).take 4

/-- An account: its header, its data, the room to grow, the padding, the rent epoch. -/
def account (signer writable : UInt8) (address owner data : List UInt8) : List UInt8 :=
  [0xff, signer, writable, 0, 0, 0, 0, 0] ++ address ++ owner ++ le 1000 ++ le (UInt64.ofNat data.length) ++ data ++
    List.replicate (10240 + (8 - data.length % 8) % 8) 0 ++ le 0

/-- Two owners, a threshold of 2, a nonce of 254. -/
def multisig (disc : UInt64) : List UInt8 := le disc ++ le32 2 ++ key 9 ++ key 10 ++ le 2 ++ [254]
/-- A transaction of the multisig `of`: one account, 3 bytes of data, signed by the first of the two owners, not executed. -/
def transaction (of : UInt8) : List UInt8 :=
  le acctTransaction ++ key of ++ key 11 ++ le32 1 ++ key 12 ++ [1, 0] ++ le32 3 ++ [1, 2, 3] ++ le32 2 ++ [1, 0] ++ [0]

/-- `approve`: 3 accounts, 8 bytes of data, the program's id. -/
def input (of owner signer writable : UInt8) (disc : UInt64 := acctMultisig) : Array UInt8 :=
  (le 3 ++ account 0 0 (key 7) (key 5) (multisig disc) ++ account 0 writable (key 8) (key owner) (transaction of) ++
    account signer 0 (key 9) (key 0) [] ++ le 8 ++ le 0 ++ key 5).toArray

section
variable (S : SvmState) (ctx p rec : Ptr) (a : AccountView) (cells : List UInt64)
instance : Decidable (Input p) := by unfold Input; infer_instance
instance : Decidable (Fits S p) := by unfold Fits; infer_instance
instance : Decidable (Aside S p rec) := by unfold Aside; infer_instance
instance : Decidable (Views S ctx cells) :=
  decidable_of_iff ((cells.all fun k => decide (Fits S (S.readU64 (ctx + k)))) ∧
      cells.all fun k => cells.all fun j => decide (Aside S (S.readU64 (ctx + k)) (S.readU64 (ctx + j)))) (by simp only [Views, List.all_eq_true, decide_eq_true_eq])
instance : Decidable (Beyond S ctx cells p) :=
  decidable_of_iff (Input p ∧ cells.all fun k => decide (reach S (S.readU64 (ctx + k)) ≤ p.toNat)) (by simp only [Beyond, List.all_eq_true, decide_eq_true_eq])
instance : Decidable (Multisig.Read S p rec) := by unfold Multisig.Read; infer_instance
instance : Decidable (Transaction.Read S p rec) := by unfold Transaction.Read; infer_instance
instance (disc len : UInt64) : Decidable (ProgramAccount S a p disc len) :=
  decidable_of_iff (keyEq S (AccountView.ownerPtr a) p ∧ S.readU64 (AccountView.dataPtr a) = disc ∧ 8 + len ≤ S.readU64 (a + ABI.accDataLenOffset))
    ⟨fun h => ⟨h.1, h.2.1, h.2.2⟩, fun h => ⟨h.owner, h.tag, h.size⟩⟩
end

/-- What the theorem takes as given of the input. -/
def given (S : SvmState) (ctx prog : Ptr) : Bool := decide (Views S ctx [0, 8, 16] ∧ Beyond S ctx [0, 8, 16] prog ∧ 0x100000000 ≤ ctx.toNat ∧ ctx.toNat + 65536 ≤ 0x300000000)

/-- What it says. -/
def Said (S : SvmState) (ctx prog : Ptr) : Prop :=
  ProgramAccount S (S.readU64 (ctx + 0)) prog acctMultisig 0 ∧ Multisig.Read S (AccountView.dataPtr (S.readU64 (ctx + 0)) + 8) (ctx + 24) ∧
  ProgramAccount S (S.readU64 (ctx + 8)) prog acctTransaction 0 ∧ Transaction.Read S (AccountView.dataPtr (S.readU64 (ctx + 8)) + 8) (ctx + 64) ∧
  isSigner S (S.readU64 (ctx + 16)) ∧ isWritable S (S.readU64 (ctx + 8)) ∧ keyEq S (S.readU64 (ctx + (64 + 0))) (AccountView.keyPtr (S.readU64 (ctx + 0)))
instance (S : SvmState) (ctx prog : Ptr) : Decidable (Said S ctx prog) := by unfold Said isSigner isWritable; infer_instance

example {input prog ixPtr ixLen ctx : Ptr} {s S : SvmState} {v : Unit} {create find} (h : Pda s create find) (l : Laid s ctx) (vs : Views S ctx [0, 8, 16])
    (ip : Beyond S ctx [0, 8, 16] prog) (ok : validateApprove input prog ixPtr ixLen ctx s = .ok v S) : Said S ctx prog := validateApprove_holds h l vs ip ok

def start (bytes : Array UInt8) : SvmState := { mem := fun y => bytes.getD (y - base).toNat 0 }

/-- The error, or whether the hypotheses and the conclusion hold. -/
def run (bytes : Array UInt8) : Except UInt64 (Bool × Bool) :=
  let prog := base + UInt64.ofNat (bytes.size - 32)
  match (do let ctx ← stackAlloc CtxApprove.size; validateApprove base prog (prog - 8) 8 ctx; return ctx : SolanaM Ptr) (start bytes) with
  | .err e _ => .error (e % 0x100000000)
  | .ok ctx S => .ok (given S ctx prog, decide (Said S ctx prog))

deriving instance BEq for Except

#guard run (input 7 5 1 1) == .ok (true, true)
#guard run (input 6 5 1 1) == .error 2001            -- `has_one = multisig`: the transaction of another one
#guard run (input 7 5 1 0) == .error 2000            -- `mut`: not writable
#guard run (input 7 5 0 1) == .error 3010            -- `Signer`: did not sign
#guard run (input 7 6 1 1) == .error 3007            -- `Account<Transaction>`: owned by another program
#guard run (input 7 5 1 1 acctTransaction) == .error 3002  -- `Account<Multisig>`: the discriminator of another type

end Checks.Holds
