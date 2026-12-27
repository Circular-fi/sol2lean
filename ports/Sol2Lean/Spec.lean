/-
  Sol2Lean.Spec — what each account-validation check of the library accepts, exactly.

  Every lemma has the shape `chk … s = .ok v s' ↔ P s ∧ s' = s`: the check succeeds when its Anchor predicate
  `P` holds and only then, and leaves the state unchanged. `read_only` runs a function made of such checks: it
  proves the per-field theorems `tools/s2l_gen.py` writes (Gen.<Program>.Proofs).
-/
import Sol2Lean.SpecAttr
import Sol2Lean.Accounts
import Sol2Lean.Anchor014
import Sol2Lean.Constraints

open LeanSVM

namespace Sol2Lean.Spec

/-- The 32 bytes at `p` and `q` are equal, as `pubkeyEq` compares them (four little-endian words). -/
def keyEq (s : SvmState) (p q : Ptr) : Prop :=
  s.readU64 p = s.readU64 q ∧ s.readU64 (p + 8) = s.readU64 (q + 8) ∧
  s.readU64 (p + 16) = s.readU64 (q + 16) ∧ s.readU64 (p + 24) = s.readU64 (q + 24)

/-- The 32 bytes at `p` are the constant key `w0..w3`. -/
def keyConst (s : SvmState) (p : Ptr) (w0 w1 w2 w3 : UInt64) : Prop :=
  s.readU64 p = w0 ∧ s.readU64 (p + 8) = w1 ∧ s.readU64 (p + 16) = w2 ∧ s.readU64 (p + 24) = w3

instance (s : SvmState) (p q : Ptr) : Decidable (keyEq s p q) := inferInstanceAs (Decidable (_ ∧ _))
instance (s : SvmState) (p : Ptr) (w0 w1 w2 w3 : UInt64) : Decidable (keyConst s p w0 w1 w2 w3) :=
  inferInstanceAs (Decidable (_ ∧ _))

/-- Account header flags. -/
def isSigner (s : SvmState) (acc : AccountView) : Prop := s.readU8 (acc + ABI.accIsSignerOffset) ≠ 0
def isWritable (s : SvmState) (acc : AccountView) : Prop := s.readU8 (acc + ABI.accIsWritableOffset) ≠ 0
def isExecutable (s : SvmState) (acc : AccountView) : Prop := s.readU8 (acc + ABI.accIsExecutableOffset) ≠ 0

/-! ### Statements -/

theorem ok_iff {α : Type} {a v : α} {s0 s' : SvmState} : (SvmStep.ok a s0 : SvmStep α) = .ok v s' ↔ v = a ∧ s' = s0 :=
  ⟨fun h => by cases h; exact ⟨rfl, rfl⟩, fun ⟨h1, h2⟩ => by rw [h1, h2]⟩

@[checks] theorem bind_iff {α β : Type} {m : SolanaM α} {f : α → SolanaM β} {s s' : SvmState} {v : β} :
    (m >>= f) s = .ok v s' ↔ ∃ a s1, m s = .ok a s1 ∧ f a s1 = .ok v s' := by
  change SolanaM.bind m f s = _ ↔ _
  unfold SolanaM.bind
  cases m s with
  | ok a s1 => exact ⟨fun h => ⟨a, s1, rfl, h⟩, fun ⟨_, _, h1, h2⟩ => by cases h1; exact h2⟩
  | err c s1 => exact ⟨nofun, fun ⟨_, _, h, _⟩ => nomatch h⟩

@[checks] theorem ite_iff {α : Type} {c : Prop} [Decidable c] {m n : SolanaM α} {s s' : SvmState} {v : α} :
    (if c then m else n) s = .ok v s' ↔ (c ∧ m s = .ok v s') ∨ (¬ c ∧ n s = .ok v s') := by
  by_cases h : c <;> simp [h]

@[checks] theorem pure_iff {α : Type} {a v : α} {s s' : SvmState} : (pure a : SolanaM α) s = .ok v s' ↔ v = a ∧ s' = s := ok_iff

@[checks] theorem fail_iff {α : Type} {e : UInt64} {s s' : SvmState} {v : α} : (SolanaM.fail e : SolanaM α) s = .ok v s' ↔ False :=
  ⟨nofun, False.elim⟩

@[checks] theorem require_iff {c : Bool} {e : UInt64} {s s' : SvmState} {v : Unit} :
    SolanaM.require c e s = .ok v s' ↔ c = true ∧ s' = s := by
  cases c
  · exact ⟨nofun, fun h => nomatch h.1⟩
  · exact ⟨fun h => by cases h; exact ⟨rfl, rfl⟩, fun h => by rw [h.2]; rfl⟩

@[checks] theorem requireA_iff {c : Bool} {e : UInt32} {s s' : SvmState} {v : Unit} : requireA c e s = .ok v s' ↔ c = true ∧ s' = s :=
  require_iff

@[checks] theorem requireBare_iff {c : Bool} {e : UInt32} {s s' : SvmState} {v : Unit} : requireBare c e s = .ok v s' ↔ c = true ∧ s' = s :=
  require_iff

/-- What gives an error its origin leaves success as it is. -/
@[checks] theorem unnamed_iff {α : Type} {m : SolanaM α} {s s' : SvmState} {v : α} : unnamed m s = .ok v s' ↔ m s = .ok v s' := by
  unfold unnamed
  cases m s with
  | ok a s1 => exact Iff.rfl
  | err e s1 => exact ⟨nofun, nofun⟩

@[checks] theorem loadU8_iff {p off : UInt64} {s s' : SvmState} {v : UInt8} : loadU8 p off s = .ok v s' ↔ v = s.readU8 (p + off) ∧ s' = s :=
  ok_iff

@[checks] theorem loadU32_iff {p off : UInt64} {s s' : SvmState} {v : UInt32} :
    loadU32 p off s = .ok v s' ↔ v = s.readU32 (p + off) ∧ s' = s := ok_iff

@[checks] theorem loadU64_iff {p off : UInt64} {s s' : SvmState} {v : UInt64} :
    loadU64 p off s = .ok v s' ↔ v = s.readU64 (p + off) ∧ s' = s := ok_iff
@[checks] theorem dataLen_iff {a : AccountView} {s s' : SvmState} {v : UInt64} :
    AccountView.dataLen a s = .ok v s' ↔ v = s.readU64 (a + ABI.accDataLenOffset) ∧ s' = s := ok_iff

/-! ### Reads -/

@[checks] theorem pubkeyEq_iff {p q : Ptr} {s s' : SvmState} {b : Bool} : pubkeyEq p q s = .ok b s' ↔ b = decide (keyEq s p q) ∧ s' = s := by
  have run : pubkeyEq p q s = .ok (decide (keyEq s p q)) s := by
    unfold pubkeyEq
    simp only [Bind.bind, Pure.pure, SolanaM.bind, rawLoadU64]
    by_cases h0 : s.readU64 p = s.readU64 q <;>
    by_cases h1 : s.readU64 (p + 8) = s.readU64 (q + 8) <;>
    by_cases h2 : s.readU64 (p + 16) = s.readU64 (q + 16) <;>
    by_cases h3 : s.readU64 (p + 24) = s.readU64 (q + 24) <;>
    simp_all [keyEq, SolanaM.bind, SolanaM.pure, rawLoadU64]
  rw [run]
  exact ok_iff

@[checks] theorem keyIs_iff {p : Ptr} {w0 w1 w2 w3 : UInt64} {s s' : SvmState} {b : Bool} :
    keyIs p w0 w1 w2 w3 s = .ok b s' ↔ b = decide (keyConst s p w0 w1 w2 w3) ∧ s' = s := by
  have run : keyIs p w0 w1 w2 w3 s = .ok (decide (keyConst s p w0 w1 w2 w3)) s := by
    change SvmStep.ok _ s = _
    congr 1
    rw [Bool.eq_iff_iff, decide_eq_true_iff]
    simp [keyConst, and_assoc]
  rw [run]
  exact ok_iff

@[checks] theorem isSigner_iff {acc : AccountView} {s s' : SvmState} {b : Bool} :
    AccountView.isSigner acc s = .ok b s' ↔ b = (s.readU8 (acc + ABI.accIsSignerOffset) != 0) ∧ s' = s := ok_iff

@[checks] theorem isWritable_iff {acc : AccountView} {s s' : SvmState} {b : Bool} :
    AccountView.isWritable acc s = .ok b s' ↔ b = (s.readU8 (acc + ABI.accIsWritableOffset) != 0) ∧ s' = s := ok_iff

@[checks] theorem isExecutable_iff {acc : AccountView} {s s' : SvmState} {b : Bool} :
    AccountView.isExecutable acc s = .ok b s' ↔ b = (s.readU8 (acc + ABI.accIsExecutableOffset) != 0) ∧ s' = s := ok_iff

/-! ### Failures -/

@[checks] theorem rustPanic_iff {s s' : SvmState} {v : Unit} : rustPanic s = .ok v s' ↔ False := by
  simp only [rustPanic, bind_iff, fail_iff, and_false, exists_false]

@[checks] theorem failKeys_iff {a b : Ptr} {e : UInt64} {s s' : SvmState} {v : Unit} : failKeys a b e s = .ok v s' ↔ False := by
  simp only [failKeys, bind_iff, fail_iff, and_false, exists_false]

@[checks] theorem failKeyConst_iff {a : Ptr} {w0 w1 w2 w3 e : UInt64} {s s' : SvmState} {v : Unit} :
    failKeyConst a w0 w1 w2 w3 e s = .ok v s' ↔ False := by
  simp only [failKeyConst, bind_iff, fail_iff, and_false, exists_false]

@[checks] theorem failValues_iff {a b e : UInt64} {s s' : SvmState} {v : Unit} : failValues a b e s = .ok v s' ↔ False := by
  simp only [failValues, bind_iff, fail_iff, and_false, exists_false]

/-! ### Checks -/

/-- The negation of a test as a proposition, whatever the test is made of. -/
@[checks] theorem not_iff {b : Bool} : (!b) = true ↔ ¬b = true := by simp

attribute [checks] and_assoc exists_and_left exists_eq_left exists_const exists_false decide_eq_true_eq decide_eq_false_iff_not bne_iff_ne beq_iff_eq ne_eq
  Bool.not_eq_false Bool.false_eq_true Bool.and_eq_true Bool.or_eq_true Decidable.not_not and_false false_and true_and or_false false_or

/-- Closes `f … s = .ok v s' ↔ P s ∧ s' = s` for `f` made of read-only checks: unfolds `f` and replaces each check by
    what it says. -/
macro "read_only" f:ident : tactic => `(tactic| simp only [$f:ident, isSigner, isWritable, isExecutable, checks])

/-- Two keys an error would show. -/
@[checks] theorem requireSameKey_iff {a b : Ptr} {e : UInt64} {s s' : SvmState} {v : Unit} :
    requireSameKey a b e s = .ok v s' ↔ keyEq s a b ∧ s' = s := by read_only requireSameKey

@[checks] theorem requireKeyConst_iff {a : Ptr} {w0 w1 w2 w3 e : UInt64} {s s' : SvmState} {v : Unit} :
    requireKeyConst a w0 w1 w2 w3 e s = .ok v s' ↔ keyConst s a w0 w1 w2 w3 ∧ s' = s := by read_only requireKeyConst

/-- Two numbers an error would show. -/
@[checks] theorem requireValues_iff {c : Bool} {a b e : UInt64} {s s' : SvmState} {v : Unit} :
    requireValues c a b e s = .ok v s' ↔ c = true ∧ s' = s := by read_only requireValues

/-- `mut` (1.x / 0.32: `ConstraintMut` 2000). -/
@[checks] theorem chkMut_iff {acc : AccountView} {s s' : SvmState} {v : Unit} : chkMut acc s = .ok v s' ↔ isWritable s acc ∧ s' = s := by
  read_only chkMut

/-- `Signer<'info>` (`AccountNotSigner` 3010). -/
@[checks] theorem chkSigner_iff {acc : AccountView} {s s' : SvmState} {v : Unit} : chkSigner acc s = .ok v s' ↔ isSigner s acc ∧ s' = s := by
  read_only chkSigner

/-- `signer` constraint (1.x / 0.32: `ConstraintSigner` 2002). -/
@[checks] theorem chkSignerConstraint_iff {acc : AccountView} {s s' : SvmState} {v : Unit} :
    chkSignerConstraint acc s = .ok v s' ↔ isSigner s acc ∧ s' = s := by read_only chkSignerConstraint

/-- `has_one = target` (1.x / 0.32: `ConstraintHasOne` 2001): the stored key equals the target's key. -/
@[checks] theorem chkHasOne_iff {p : Ptr} {acc : AccountView} {s s' : SvmState} {v : Unit} :
    chkHasOne p acc s = .ok v s' ↔ keyEq s p (AccountView.keyPtr acc) ∧ s' = s := by read_only chkHasOne

/-- Anchor 0.14 `mut` (`ConstraintMut` 140). -/
@[checks] theorem A014_chkMut_iff {acc : AccountView} {s s' : SvmState} {v : Unit} :
    A014.chkMut acc s = .ok v s' ↔ isWritable s acc ∧ s' = s := by read_only A014.chkMut

/-- Anchor 0.14 `signer` (`ConstraintSigner` 142). -/
@[checks] theorem A014_chkSigner_iff {acc : AccountView} {s s' : SvmState} {v : Unit} :
    A014.chkSigner acc s = .ok v s' ↔ isSigner s acc ∧ s' = s := by read_only A014.chkSigner

/-- Anchor 0.14 `has_one` (`ConstraintHasOne` 141). -/
@[checks] theorem A014_chkHasOne_iff {p : Ptr} {acc : AccountView} {s s' : SvmState} {v : Unit} :
    A014.chkHasOne p acc s = .ok v s' ↔ keyEq s p (AccountView.keyPtr acc) ∧ s' = s := by read_only A014.chkHasOne

/-- `token::mint = m, token::authority = a` (`ConstraintTokenOwner` 2015, then `ConstraintTokenMint` 2014):
    the token account's owner field is `a`'s key and its mint field is `m`'s key. -/
@[checks] theorem chkTokenMintAuthority_iff {tok mint auth : AccountView} {s s' : SvmState} {v : Unit} :
    chkTokenMintAuthority tok mint auth s = .ok v s' ↔
    keyEq s (tokOwnerPtr tok) (AccountView.keyPtr auth) ∧ keyEq s (tokMintPtr tok) (AccountView.keyPtr mint) ∧ s' = s := by
  read_only chkTokenMintAuthority

/-- `token::authority = a` alone (`ConstraintTokenOwner` 2015). -/
@[checks] theorem chkTokenAuthority_iff {tok auth : AccountView} {s s' : SvmState} {v : Unit} :
    chkTokenAuthority tok auth s = .ok v s' ↔ keyEq s (tokOwnerPtr tok) (AccountView.keyPtr auth) ∧ s' = s := by read_only chkTokenAuthority

/-- `token::mint = m` alone (`ConstraintTokenMint` 2014). -/
@[checks] theorem chkTokenMint_iff {tok mint : AccountView} {s s' : SvmState} {v : Unit} :
    chkTokenMint tok mint s = .ok v s' ↔ keyEq s (tokMintPtr tok) (AccountView.keyPtr mint) ∧ s' = s := by read_only chkTokenMint

/-- `token::token_program = tp` (`ConstraintTokenTokenProgram` 2021): the token account is owned by `tp`. -/
@[checks] theorem chkTokenTokenProgram_iff {tok tp : AccountView} {s s' : SvmState} {v : Unit} :
    chkTokenTokenProgram tok tp s = .ok v s' ↔ keyEq s (AccountView.ownerPtr tok) (AccountView.keyPtr tp) ∧ s' = s := by
  read_only chkTokenTokenProgram

/-- `mint::token_program = tp` (`ConstraintMintTokenProgram` 2022): the mint is owned by `tp`. -/
@[checks] theorem chkMintTokenProgram_iff {mint tp : AccountView} {s s' : SvmState} {v : Unit} :
    chkMintTokenProgram mint tp s = .ok v s' ↔ keyEq s (AccountView.ownerPtr mint) (AccountView.keyPtr tp) ∧ s' = s := by
  read_only chkMintTokenProgram

end Sol2Lean.Spec
