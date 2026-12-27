/-
  Sol2Lean.Spec — what each account-validation check of the library guarantees when it succeeds.

  Every lemma has the shape `chk … s = .ok v s' → s' = s ∧ P s`: the check leaves the state
  unchanged and its Anchor predicate `P` holds. They are the building blocks of the per-field
  theorems `tools/s2l_gen.py` emits (Gen.<Program>.Proofs).
-/
import Sol2Lean.Accounts
import Sol2Lean.Anchor014
import Sol2Lean.Constraints

open LeanSVM

namespace Sol2Lean.Spec

/-- The 32 bytes at `p` and `q` are equal, as `pubkeyEq` compares them (four little-endian words). -/
def keyEq (s : SvmState) (p q : Ptr) : Prop :=
  s.readU64 p = s.readU64 q ∧ s.readU64 (p + 8) = s.readU64 (q + 8) ∧
  s.readU64 (p + 16) = s.readU64 (q + 16) ∧ s.readU64 (p + 24) = s.readU64 (q + 24)

/-- Account header flags. -/
def isSigner (s : SvmState) (acc : AccountView) : Prop := s.readU8 (acc + ABI.accIsSignerOffset) ≠ 0
def isWritable (s : SvmState) (acc : AccountView) : Prop := s.readU8 (acc + ABI.accIsWritableOffset) ≠ 0

theorem bind_ok {α β : Type} {m : SolanaM α} {f : α → SolanaM β} {s s' : SvmState} {v : β}
    (h : (m >>= f) s = .ok v s') : ∃ a s1, m s = .ok a s1 ∧ f a s1 = .ok v s' := by
  change SolanaM.bind m f s = .ok v s' at h
  unfold SolanaM.bind at h
  cases hm : m s with
  | ok a s1 => rw [hm] at h; exact ⟨a, s1, rfl, h⟩
  | err c s1 => rw [hm] at h; cases h

theorem pure_ok {α : Type} {a v : α} {s s' : SvmState} (h : (pure a : SolanaM α) s = .ok v s') : v = a ∧ s' = s := by
  cases h; exact ⟨rfl, rfl⟩

theorem require_ok {c : Bool} {code : UInt64} {s s' : SvmState} {v : Unit}
    (h : SolanaM.require c code s = .ok v s') : c = true ∧ s' = s := by
  unfold SolanaM.require at h
  cases c with
  | false => cases h
  | true => cases h; exact ⟨rfl, rfl⟩

theorem requireA_ok {c : Bool} {code : UInt32} {s s' : SvmState} {v : Unit}
    (h : requireA c code s = .ok v s') : c = true ∧ s' = s := require_ok h

theorem requireBare_ok {c : Bool} {code : UInt32} {s s' : SvmState} {v : Unit}
    (h : requireBare c code s = .ok v s') : c = true ∧ s' = s := require_ok h

/-- What gives an error its origin leaves success as it is. -/
theorem unnamed_ok {α : Type} {m : SolanaM α} {s s' : SvmState} {v : α} (h : unnamed m s = .ok v s') :
    m s = .ok v s' := by
  unfold unnamed at h
  cases hm : m s with
  | ok a s1 => rw [hm] at h; exact h
  | err e s1 => rw [hm] at h; cases h

theorem fail_ok {α : Type} {e : UInt64} {s s' : SvmState} {v : α} (h : (SolanaM.fail e : SolanaM α) s = .ok v s') :
    False := by cases h

theorem loadU8_ok {p off : UInt64} {s s' : SvmState} {v : UInt8} (h : loadU8 p off s = .ok v s') :
    v = s.readU8 (p + off) ∧ s' = s := by
  cases h; exact ⟨rfl, rfl⟩

theorem loadU64_ok {p off : UInt64} {s s' : SvmState} {v : UInt64} (h : loadU64 p off s = .ok v s') :
    v = s.readU64 (p + off) ∧ s' = s := by
  cases h; exact ⟨rfl, rfl⟩

theorem pubkeyEq_ok {p q : Ptr} {s s' : SvmState} {b : Bool} (h : pubkeyEq p q s = .ok b s') :
    s' = s ∧ (b = true ↔ keyEq s p q) := by
  unfold pubkeyEq at h
  simp only [Bind.bind, Pure.pure, SolanaM.bind, rawLoadU64] at h
  by_cases h0 : s.readU64 p = s.readU64 q <;>
  by_cases h1 : s.readU64 (p + 8) = s.readU64 (q + 8) <;>
  by_cases h2 : s.readU64 (p + 16) = s.readU64 (q + 16) <;>
  by_cases h3 : s.readU64 (p + 24) = s.readU64 (q + 24) <;>
  simp_all [keyEq, SolanaM.bind, rawLoadU64] <;>
  (cases h; subst_vars; simp_all)

theorem failKeys_ok {a b : Ptr} {e : UInt64} {s s' : SvmState} {v : Unit} (h : failKeys a b e s = .ok v s') :
    False := by
  unfold failKeys at h
  iterate 10 obtain ⟨_, _, _, h⟩ := bind_ok h
  exact fail_ok h

theorem failValues_ok {a b e : UInt64} {s s' : SvmState} {v : Unit} (h : failValues a b e s = .ok v s') : False := by
  unfold failValues at h
  iterate 2 obtain ⟨_, _, _, h⟩ := bind_ok h
  exact fail_ok h

/-- Two keys an error would show. -/
theorem requireSameKey_ok {a b : Ptr} {e : UInt64} {s s' : SvmState} {v : Unit} (h : requireSameKey a b e s = .ok v s') :
    s' = s ∧ keyEq s a b := by
  unfold requireSameKey at h
  obtain ⟨c, s1, h1, h2⟩ := bind_ok h
  obtain ⟨rfl, hb⟩ := pubkeyEq_ok h1
  cases c with
  | false => exact (failKeys_ok h2).elim
  | true => obtain ⟨_, rfl⟩ := pure_ok h2; exact ⟨rfl, hb.mp rfl⟩

/-- Two numbers an error would show. -/
theorem requireValues_ok {c : Bool} {a b e : UInt64} {s s' : SvmState} {v : Unit}
    (h : requireValues c a b e s = .ok v s') : c = true ∧ s' = s := by
  unfold requireValues at h
  cases c with
  | false => exact (failValues_ok h).elim
  | true => obtain ⟨_, rfl⟩ := pure_ok h; exact ⟨rfl, rfl⟩

theorem isWritable_ok {acc : AccountView} {s s' : SvmState} {b : Bool} (h : AccountView.isWritable acc s = .ok b s') :
    s' = s ∧ (b = true → isWritable s acc) := by
  unfold AccountView.isWritable at h
  simp only [Bind.bind, Pure.pure, SolanaM.bind, SolanaM.pure, rawLoadU8] at h
  cases h
  exact ⟨rfl, fun hb => by simpa [isWritable] using hb⟩

theorem isSigner_ok {acc : AccountView} {s s' : SvmState} {b : Bool} (h : AccountView.isSigner acc s = .ok b s') :
    s' = s ∧ (b = true → isSigner s acc) := by
  unfold AccountView.isSigner at h
  simp only [Bind.bind, Pure.pure, SolanaM.bind, SolanaM.pure, rawLoadU8] at h
  cases h
  exact ⟨rfl, fun hb => by simpa [isSigner] using hb⟩

/-! ### Checks -/

/-- `mut` (1.x / 0.32: `ConstraintMut` 2000). -/
theorem chkMut_ok {acc : AccountView} {s s' : SvmState} {v : Unit} (h : chkMut acc s = .ok v s') :
    s' = s ∧ isWritable s acc := by
  unfold chkMut at h
  obtain ⟨b, s1, h1, h2⟩ := bind_ok h
  obtain ⟨rfl, hb⟩ := isWritable_ok h1
  obtain ⟨hc, rfl⟩ := requireA_ok h2
  exact ⟨rfl, hb hc⟩

/-- `has_one = target` (1.x / 0.32: `ConstraintHasOne` 2001): the stored key equals the target's key. -/
theorem chkHasOne_ok {p : Ptr} {acc : AccountView} {s s' : SvmState} {v : Unit} (h : chkHasOne p acc s = .ok v s') :
    s' = s ∧ keyEq s p (AccountView.keyPtr acc) := by
  unfold chkHasOne at h
  exact requireSameKey_ok h

/-- `Signer<'info>` (`AccountNotSigner` 3010). -/
theorem chkSigner_ok {acc : AccountView} {s s' : SvmState} {v : Unit} (h : chkSigner acc s = .ok v s') :
    s' = s ∧ isSigner s acc := by
  unfold chkSigner at h
  obtain ⟨b, s1, h1, h2⟩ := bind_ok h
  obtain ⟨rfl, hb⟩ := isSigner_ok h1
  obtain ⟨hc, rfl⟩ := requireA_ok h2
  exact ⟨rfl, hb hc⟩

/-- `signer` constraint (1.x / 0.32: `ConstraintSigner` 2002). -/
theorem chkSignerConstraint_ok {acc : AccountView} {s s' : SvmState} {v : Unit}
    (h : chkSignerConstraint acc s = .ok v s') : s' = s ∧ isSigner s acc := by
  unfold chkSignerConstraint at h
  obtain ⟨b, s1, h1, h2⟩ := bind_ok h
  obtain ⟨rfl, hb⟩ := isSigner_ok h1
  obtain ⟨hc, rfl⟩ := requireA_ok h2
  exact ⟨rfl, hb hc⟩

/-- Anchor 0.14 `mut` (`ConstraintMut` 140). -/
theorem A014_chkMut_ok {acc : AccountView} {s s' : SvmState} {v : Unit} (h : A014.chkMut acc s = .ok v s') :
    s' = s ∧ isWritable s acc := by
  unfold A014.chkMut at h
  obtain ⟨b, s1, h1, h2⟩ := bind_ok h
  obtain ⟨rfl, hb⟩ := isWritable_ok h1
  obtain ⟨hc, rfl⟩ := requireA_ok h2
  exact ⟨rfl, hb hc⟩

/-- Anchor 0.14 `signer` (`ConstraintSigner` 142). -/
theorem A014_chkSigner_ok {acc : AccountView} {s s' : SvmState} {v : Unit} (h : A014.chkSigner acc s = .ok v s') :
    s' = s ∧ isSigner s acc := by
  unfold A014.chkSigner at h
  obtain ⟨b, s1, h1, h2⟩ := bind_ok h
  obtain ⟨rfl, hb⟩ := isSigner_ok h1
  obtain ⟨hc, rfl⟩ := requireA_ok h2
  exact ⟨rfl, hb hc⟩

/-- Anchor 0.14 `has_one` (`ConstraintHasOne` 141). -/
theorem A014_chkHasOne_ok {p : Ptr} {acc : AccountView} {s s' : SvmState} {v : Unit}
    (h : A014.chkHasOne p acc s = .ok v s') : s' = s ∧ keyEq s p (AccountView.keyPtr acc) := by
  unfold A014.chkHasOne at h
  obtain ⟨b, s1, h1, h2⟩ := bind_ok h
  obtain ⟨rfl, hb⟩ := pubkeyEq_ok h1
  obtain ⟨hc, rfl⟩ := requireA_ok h2
  exact ⟨rfl, hb.mp hc⟩

/-- `token::mint = m, token::authority = a` (`ConstraintTokenOwner` 2015, then `ConstraintTokenMint` 2014):
    the token account's owner field is `a`'s key and its mint field is `m`'s key. -/
theorem chkTokenMintAuthority_ok {tok mint auth : AccountView} {s s' : SvmState} {v : Unit}
    (h : chkTokenMintAuthority tok mint auth s = .ok v s') :
    s' = s ∧ keyEq s (tokOwnerPtr tok) (AccountView.keyPtr auth) ∧ keyEq s (tokMintPtr tok) (AccountView.keyPtr mint) := by
  unfold chkTokenMintAuthority at h
  obtain ⟨_, _, h1, h2⟩ := bind_ok h
  obtain ⟨rfl, ho⟩ := requireSameKey_ok h1
  obtain ⟨rfl, hm⟩ := requireSameKey_ok h2
  exact ⟨rfl, ho, hm⟩

/-- `mint::token_program = tok` (`ConstraintMintTokenProgram` 2022): the mint is owned by `tok`. -/
theorem chkMintTokenProgram_ok {mint tok : AccountView} {s s' : SvmState} {v : Unit}
    (h : chkMintTokenProgram mint tok s = .ok v s') : s' = s ∧ keyEq s (AccountView.ownerPtr mint) (AccountView.keyPtr tok) := by
  unfold chkMintTokenProgram at h
  exact requireSameKey_ok h

/-- A raw constraint `x == y` on two decoded scalars. -/
theorem requireA_beq_ok {x y : UInt64} {code : UInt32} {s s' : SvmState} {v : Unit}
    (h : requireA (x == y) code s = .ok v s') : s' = s ∧ x = y := by
  obtain ⟨hc, rfl⟩ := requireA_ok h
  exact ⟨rfl, beq_iff_eq.mp hc⟩

/-- A raw constraint with a custom error (`SolanaM.require (x == y) (aerr code)`). -/
theorem require_beq_ok {x y : UInt64} {code : UInt64} {s s' : SvmState} {v : Unit}
    (h : SolanaM.require (x == y) code s = .ok v s') : s' = s ∧ x = y := by
  obtain ⟨hc, rfl⟩ := require_ok h
  exact ⟨rfl, beq_iff_eq.mp hc⟩

/-- `close = dest` (validation part): the account is not its own destination. -/
theorem requireA_notKey_ok {b : Bool} {code : UInt32} {s s' : SvmState} {v : Unit}
    (h : requireA (!b) code s = .ok v s') : s' = s ∧ b = false := by
  obtain ⟨hc, rfl⟩ := requireA_ok h
  exact ⟨rfl, by simpa using hc⟩

end Sol2Lean.Spec
