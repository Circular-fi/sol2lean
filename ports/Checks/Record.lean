/-
  Checks.Record — `T.Read` says what the record of an account is: here for a type with an `Option` and a `Vec`, whose fields are not at
  fixed places. It is true of the record `loadAcc` fills, false of the bytes one further, and the cells hold the values encoded.
-/
import Gen.NcnSnapshot.Proofs
import Checks.Holds

open LeanSVM Sol2Lean Sol2Lean.Spec Gen.NcnSnapshot Checks.Holds

namespace Checks.Record

instance (S : SvmState) (p rec : Ptr) : Decidable (ProgramConfig.Read S p rec) := by unfold ProgramConfig.Read; infer_instance

/-- A configuration with `operators` operators, a threshold of 6000, a vote of 77 seconds; `proposed` is its `Option<Pubkey>`. -/
def config (proposed : List UInt8) (operators : Nat) : List UInt8 :=
  le acctProgramConfig ++ key 1 ++ proposed ++ le32 (UInt64.ofNat operators) ++ (List.replicate operators (key 3)).flatten ++ [0x70, 0x17] ++ key 4 ++ le 77 ++ key 5

/-- The error, or: whether the record is what `Read` says, also said of the next byte; the threshold, the duration, a byte of the last key. -/
def run (data : List UInt8) : Except UInt64 (Bool × Bool × UInt64 × UInt64 × UInt8) :=
  match (do let rec ← stackAlloc ProgramConfig.cells; ProgramConfig.loadAcc base rec; return rec : SolanaM Ptr) (start (account 0 0 (key 7) (key 5) data).toArray) with
  | .err e _ => .error (e % 0x100000000)
  | .ok rec S =>
    let p := AccountView.dataPtr base + 8
    .ok (decide (ProgramConfig.Read S p rec), decide (ProgramConfig.Read S (p + 1) rec), S.readU64 (rec + 48), S.readU64 (rec + 64), S.readU8 (S.readU64 (rec + 72)))

#guard run (config [0] 0) == .ok (true, false, 6000, 77, 5)
#guard run (config ([1] ++ key 2) 0) == .ok (true, false, 6000, 77, 5)
#guard run (config [0] 3) == .ok (true, false, 6000, 77, 5)
#guard run (config ([1] ++ key 2) 3) == .ok (true, false, 6000, 77, 5)
#guard run (config [2] 3) == .error 3003                       -- not an `Option`
#guard run ((config [0] 3).dropLast) == .error 3003            -- a byte is missing

end Checks.Record
