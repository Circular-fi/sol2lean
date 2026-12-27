/-
  Sol2Lean.Frame — what a function leaves as it was.

  `Keeps Z n m`: when `m` succeeds, the bytes of the zone `Z` are unchanged, and `m` took at most `n` bytes of the stack. The
  zone is above the free stack, so a buffer a function takes is outside of it (`Off`).

  `keeps` proves it by running through the function: a statement `f …` with a lemma `f.keeps` uses it, any other is unfolded.
  A loop therefore needs a lemma; `off` proves that a write is outside the zone.
-/
import Lean
import Sol2Lean.Pda

open LeanSVM

namespace Sol2Lean.Spec

/-- The addresses whose bytes are to stay the same. -/
abbrev Zone := UInt64 → Prop

/-- No byte: a function keeps it whatever it writes. -/
def Nowhere : Zone := fun _ => False

/-- From `s` to `s'`: the same bytes in `Z`, at most `n` bytes more of the stack, the same runtime. -/
structure Kept (Z : Zone) (n : Nat) (s s' : SvmState) : Prop where
  mem : ∀ y, Z y → s'.mem y = s.mem y
  down : s'.stackSp.toNat ≤ s.stackSp.toNat
  used : s.stackSp.toNat ≤ s'.stackSp.toNat + n
  same : SamePda s' s

variable {Z Z' : Zone} {n n' a b : Nat} {s s' t : SvmState} {α β : Type}

theorem Kept.refl : Kept Z n s s := ⟨fun _ _ => rfl, Nat.le_refl _, Nat.le_add_right _ _, rfl, rfl⟩
theorem Kept.trans (h : Kept Z a s t) (k : Kept Z b t s') : Kept Z (a + b) s s' :=
  ⟨fun y hy => (k.mem y hy).trans (h.mem y hy), Nat.le_trans k.down h.down, by have := h.used; have := k.used; omega,
    k.same.1.trans h.same.1, k.same.2.trans h.same.2⟩
theorem Kept.sub (h : Kept Z n s s') (hz : ∀ y, Z' y → Z y) (hn : n ≤ n') : Kept Z' n' s s' :=
  ⟨fun y hy => h.mem y (hz y hy), h.down, Nat.le_trans h.used (Nat.add_le_add_left hn _), h.same⟩

/-- Where a function starts: `n` bytes of free stack, the zone above it, and a runtime whose addresses are keys. -/
structure Ready (Z : Zone) (n : Nat) (s : SvmState) : Prop where
  room : n ≤ s.stackSp.toNat
  above : ∀ y, Z y → s.stackSp.toNat ≤ y.toNat
  created : ∀ m sd k prog l, s.pdaHandler m sd k prog = some l → l.length = 32
  found : ∀ m sd k prog l b, s.findPdaHandler m sd k prog = some (l, b) → l.length = 32

theorem Ready.after (h : Ready Z (a + b) s) (k : Kept Z a s t) : Ready Z b t :=
  ⟨by have := h.room; have := k.used; omega, fun y hy => Nat.le_trans k.down (h.above y hy),
    by rw [k.same.1]; exact h.created, by rw [k.same.2]; exact h.found⟩
theorem Ready.le (h : Ready Z b s) (l : a ≤ b) : Ready Z a s := ⟨Nat.le_trans l h.room, h.above, h.created, h.found⟩

/-- `m`, when it succeeds, keeps the bytes of the zone and takes at most `n` bytes of the stack. -/
def Keeps (Z : Zone) (n : Nat) (m : SolanaM α) : Prop := ∀ s v s', Ready Z n s → m s = .ok v s' → Kept Z n s s'

/-- The `k` bytes at `p` are outside the zone. -/
def Off (Z : Zone) (p : Ptr) (k : Nat) : Prop := ∀ y, Z y → k ≤ (y - p).toNat

theorem Off.nowhere {p : Ptr} {k : Nat} : Off Nowhere p k := fun _ h => h.elim

theorem Off.add {p o : Ptr} {k m : Nat} (h : Off Z p m) (l : o.toNat + k ≤ m) : Off Z (p + o) k := by
  intro y hy
  have := h y hy
  rw [sub_add', UInt64.toNat_sub_of_le _ _ (UInt64.le_iff_toNat_le.mpr (by omega))]
  omega

theorem Off.sub {p : Ptr} {k m : Nat} (h : Off Z p m) (l : k ≤ m) : Off Z p k := fun y hy => Nat.le_trans l (h y hy)

/-! ### The rules of `keeps` -/

theorem Keeps.le {m : SolanaM α} (h : Keeps Z a m) (l : a ≤ b) : Keeps Z b m :=
  fun s v s' r e => (h s v s' (r.le l) e).sub (fun _ h => h) l

theorem Keeps.of_never {m : SolanaM α} (h : ∀ s v s', m s ≠ .ok v s') : Keeps Z 0 m := fun s v s' _ e => absurd e (h s v s')
theorem Keeps.of_read {m : SolanaM α} (h : ∀ s v s', m s = .ok v s' → s' = s) : Keeps Z 0 m := by
  intro s v s' _ e
  rw [h s v s' e]
  exact Kept.refl

theorem Keeps.pure {v : α} : Keeps Z 0 (Pure.pure v : SolanaM α) := Keeps.of_read fun _ _ _ e => (pure_iff.mp e).2

theorem Keeps.bind {m : SolanaM α} {f : α → SolanaM β} (h : Keeps Z a m) (k : ∀ x, Keeps Z b (f x)) : Keeps Z (a + b) (m >>= f) := by
  intro s v s' r e
  obtain ⟨x, t, e1, e2⟩ := bind_iff.mp e
  have k1 := h s x t (r.le (Nat.le_add_right _ _)) e1
  exact k1.trans (k x t v s' (r.after k1) e2)

/-- `size` on the stack, as `stackAlloc` rounds it. -/
abbrev room (size : UInt64) : Nat := ((size + 7) &&& 0xFFFFFFFFFFFFFFF8).toNat

theorem Keeps.alloc {size : UInt64} {f : Ptr → SolanaM β} (k : ∀ p, Off Z p (room size) → Keeps Z b (f p)) : Keeps Z (room size + b) (stackAlloc size >>= f) := by
  intro s v s' r e
  have hn := r.room
  obtain ⟨p, t, e1, e2⟩ := bind_iff.mp e
  obtain ⟨rfl, rfl⟩ := stackAlloc_iff.mp e1
  have hr : ((size + 7) &&& 0xFFFFFFFFFFFFFFF8).toNat = room size := rfl
  have hsp : (s.stackSp - ((size + 7) &&& 0xFFFFFFFFFFFFFFF8)).toNat = s.stackSp.toNat - room size := by
    rw [UInt64.toNat_sub_of_le _ _ (UInt64.le_iff_toNat_le.mpr (by omega))]
  have k1 : Kept Z (room size) s (took s ((size + 7) &&& 0xFFFFFFFFFFFFFFF8)) :=
    ⟨fun _ _ => rfl, by rw [took_sp, hsp]; omega, by rw [took_sp, hsp]; omega, rfl, rfl⟩
  refine k1.trans (k _ ?_ _ v s' (r.after k1) e2)
  intro y hy
  have := r.above y hy
  rw [UInt64.toNat_sub_of_le _ _ (UInt64.le_iff_toNat_le.mpr (by omega)), hsp]
  omega

theorem Keeps.ite {c : Prop} [Decidable c] {m k : SolanaM α} (h : Keeps Z a m) (h' : Keeps Z b k) : Keeps Z (max a b) (if c then m else k) := by
  split
  · exact h.le (Nat.le_max_left _ _)
  · exact h'.le (Nat.le_max_right _ _)

theorem Keeps.dite {c : Prop} [Decidable c] {m : c → SolanaM α} {k : ¬c → SolanaM α} (h : ∀ x, Keeps Z a (m x)) (h' : ∀ x, Keeps Z b (k x)) :
    Keeps Z (max a b) (if x : c then m x else k x) := by
  split
  · exact (h _).le (Nat.le_max_left _ _)
  · exact (h' _).le (Nat.le_max_right _ _)

/-- What follows an `if` without `else`: `do` names it once, for both branches. -/
theorem Keeps.shared {Z : Zone} {a b : Nat} {α γ β : Type} (K : β → SolanaM α) (B : (β → SolanaM α) → SolanaM γ) (h : ∀ x, Keeps Z a (K x))
    (h' : ∀ jp : β → SolanaM α, (∀ x, Keeps Z a (jp x)) → Keeps Z b (B jp)) : Keeps Z b (B K) := h' K h

theorem kept_write {p : Ptr} {k : Nat} (hs : s'.stackSp = s.stackSp) (hr : SamePda s' s) (h : Off Z p k) (hm : ∀ y, k ≤ (y - p).toNat → s'.mem y = s.mem y) :
    Kept Z 0 s s' := ⟨fun y hy => hm y (h y hy), by rw [hs]; exact Nat.le_refl _, by rw [hs]; exact Nat.le_refl _, hr⟩

/-- Proves `Off Z p k`: a write outside the zone. A file adds a rule with `macro_rules`. -/
syntax "off" : tactic
macro_rules | `(tactic| off) => `(tactic| (
  try simp only [UInt64.add_assoc, UInt64.reduceAdd, UInt64.reduceMul]
  first
  | with_reducible exact Off.nowhere
  | with_reducible assumption
  | ((with_reducible apply Off.add); (focus (with_reducible assumption)); decide)
  | ((with_reducible apply Off.sub); (focus (with_reducible assumption)); decide)))

open Lean Meta Elab Tactic in
/-- One goal of `keeps`: what is left of it. -/
partial def runKeeps (g : MVarId) : TacticM (List MVarId) := g.withContext do
  let t := (← instantiateMVars (← g.getType)).consumeMData
  let rest (gs : List MVarId) : TacticM (List MVarId) := do
    let mut left := []
    for g in gs do
      unless ← g.isAssigned do
        if ← isProp (← g.getType) then left := left ++ (← runKeeps g)
    return left
  if t.isForall then
    let (_, g) ← g.intros
    return ← runKeeps g
  if t.isAppOf ``Off then
    return ← evalTacticAt (← `(tactic| off)) g
  unless t.isAppOfArity ``Keeps 4 do return [g]
  let m := (t.getArg! 3).consumeMData.headBeta
  let g ← g.change (mkApp t.appFn! m)
  let use (n : Name) : TacticM (List MVarId) := do rest (← g.apply (← mkConstWithFreshMVarLevels n))
  match m with
  | .letE x ty v b _ =>
    if v.isLambda then
      let n ← mkFreshExprMVar (mkConst ``Nat)
      rest (← g.apply (mkAppN (mkConst ``Keeps.shared) #[t.getArg! 1, n, t.getArg! 2, ty.bindingBody!.consumeMData.appArg!, t.getArg! 0, ty.bindingDomain!, v, .lam x ty b .default]))
    else
      runKeeps (← g.change (mkApp t.appFn! (b.instantiate1 v)))
  | _ =>
    let known : TacticM (Option (List MVarId)) := do
      for h in (← getLCtx).decls.toArray.reverse do
        if let some h := h then
          unless h.isImplementationDetail do
            if let some gs ← observing? (withReducible (g.apply h.toExpr)) then return some (← rest gs)
      return none
    match m.getAppFn with
    | .fvar _ => return (← known).getD [g]
    | .const ``Bind.bind _ => use (if (m.getArg! 4).consumeMData.isAppOf ``stackAlloc then ``Keeps.alloc else ``Keeps.bind)
    | .const ``Pure.pure _ => use ``Keeps.pure
    | .const ``ite _ => use ``Keeps.ite
    | .const ``dite _ => use ``Keeps.dite
    | .const c _ =>
      if (← getEnv).contains (c ++ `keeps) then return ← use (c ++ `keeps)
      if let some gs ← known then return gs
      match ← unfoldDefinition? m with
      | some m' => runKeeps (← g.change (mkApp t.appFn! m'))
      | none => throwError "keeps: `{c}` needs a lemma `{c ++ `keeps}`"
    | _ => return [g]

open Lean Elab Tactic in
/-- Proves `Keeps Z n m` by running through `m`: it takes at most `n` bytes of the stack. -/
elab "keeps" : tactic => do
  let mut left := []
  let mut last := []
  for g in ← (← getMainGoal).apply (← Meta.mkConstWithFreshMVarLevels ``Keeps.le) do
    let t ← instantiateMVars (← g.getType)
    if t.isAppOf ``Keeps then left := left ++ (← runKeeps g)
    else if ← Meta.isProp t then last := last ++ [g]
  for g in last do left := left ++ (← evalTacticAt (← `(tactic| decide)) g)
  replaceMainGoal left

/-- `keeps` for a loop on its count `n`, which its body does not read. -/
macro "keeps_all" f:ident n:ident : tactic => do
  let ind := Lean.mkIdent (f.getId ++ `induct)
  `(tactic| (induction $n:ident using $ind:ident with
    | case1 => unfold $f; rw [dite_eq_left rfl]; exact Keeps.pure
    | case2 n hn ih => unfold $f; keeps))

end Sol2Lean.Spec

/-! ### Statements -/

section
open Sol2Lean Sol2Lean.Spec
variable {Z : Zone} {a : Nat} {α : Type}

theorem LeanSVM.storeU64.keeps {p o v : UInt64} (h : Off Z (p + o) 8) : Keeps Z 0 (storeU64 p o v) := by
  intro s u s' _ e
  obtain rfl := storeU64_iff.mp e
  exact kept_write rfl ⟨rfl, rfl⟩ h fun y hy => mem_writeU64_out hy
theorem LeanSVM.storeU8.keeps {p o : UInt64} {v : UInt8} (h : Off Z (p + o) 1) : Keeps Z 0 (storeU8 p o v) := by
  intro s u s' _ e
  obtain rfl := storeU8_iff.mp e
  exact kept_write rfl ⟨rfl, rfl⟩ h fun y hy => mem_writeU8_out hy
theorem LeanSVM.loadU64.keeps {p o : UInt64} : Keeps Z 0 (loadU64 p o) := Keeps.of_read fun _ _ _ e => (loadU64_iff.mp e).2
theorem LeanSVM.loadU32.keeps {p o : UInt64} : Keeps Z 0 (loadU32 p o) := Keeps.of_read fun _ _ _ e => (loadU32_iff.mp e).2
theorem LeanSVM.loadU16.keeps {p o : UInt64} : Keeps Z 0 (loadU16 p o) := Keeps.of_read fun _ _ _ e => (ok_iff.mp e).2
theorem LeanSVM.loadU8.keeps {p o : UInt64} : Keeps Z 0 (loadU8 p o) := Keeps.of_read fun _ _ _ e => (loadU8_iff.mp e).2
theorem LeanSVM.rawLoadU64.keeps {p : UInt64} : Keeps Z 0 (rawLoadU64 p) := Keeps.of_read fun _ _ _ e => (ok_iff.mp e).2
theorem LeanSVM.rawLoadU32.keeps {p : UInt64} : Keeps Z 0 (rawLoadU32 p) := Keeps.of_read fun _ _ _ e => (ok_iff.mp e).2
theorem LeanSVM.rawLoadU8.keeps {p : UInt64} : Keeps Z 0 (rawLoadU8 p) := Keeps.of_read fun _ _ _ e => (ok_iff.mp e).2
theorem LeanSVM.SolanaM.fail.keeps {e : UInt64} : Keeps Z 0 (SolanaM.fail e : SolanaM α) := Keeps.of_never fun _ _ _ h => nomatch h
theorem Sol2Lean.failKeys.keeps {x y : Ptr} {e : UInt64} : Keeps Z 0 (failKeys x y e) := Keeps.of_never fun _ _ _ h => failKeys_iff.mp h
theorem Sol2Lean.failKeyConst.keeps {x : Ptr} {w0 w1 w2 w3 e : UInt64} : Keeps Z 0 (failKeyConst x w0 w1 w2 w3 e) :=
  Keeps.of_never fun _ _ _ h => failKeyConst_iff.mp h
theorem Sol2Lean.failValues.keeps {x y e : UInt64} : Keeps Z 0 (failValues x y e) := Keeps.of_never fun _ _ _ h => failValues_iff.mp h
theorem LeanSVM.SolanaM.pure.keeps {v : α} : Keeps Z 0 (SolanaM.pure v) := Keeps.pure
theorem Sol2Lean.rustPanic.keeps : Keeps Z 0 rustPanic := Keeps.of_never fun _ _ _ h => rustPanic_iff.mp h

/-! An error that gets its origin on the way changes nothing else. -/

theorem onAccount_iff {i : UInt64} {m : SolanaM α} {s s' : SvmState} {v : α} : onAccount i m s = .ok v s' ↔ m s = .ok v s' := by
  unfold onAccount; cases m s <;> simp
theorem onSource_iff {i j : UInt64} {m : SolanaM α} {s s' : SvmState} {v : α} : onSource i j m s = .ok v s' ↔ m s = .ok v s' := by
  unfold onSource; cases m s <;> simp
theorem onDuplicate_iff {f : UInt64 → UInt64} {m : SolanaM Unit} {s s' : SvmState} {v : Unit} : onDuplicate f m s = .ok v s' ↔ m s = .ok v s' := by
  unfold onDuplicate; cases m s <;> simp
theorem Sol2Lean.onAccount.keeps {i : UInt64} {m : SolanaM α} (h : Keeps Z a m) : Keeps Z a (onAccount i m) :=
  fun s v s' r e => h s v s' r (onAccount_iff.mp e)
theorem Sol2Lean.onSource.keeps {i j : UInt64} {m : SolanaM α} (h : Keeps Z a m) : Keeps Z a (onSource i j m) :=
  fun s v s' r e => h s v s' r (onSource_iff.mp e)
theorem Sol2Lean.onDuplicate.keeps {f : UInt64 → UInt64} {m : SolanaM Unit} (h : Keeps Z a m) : Keeps Z a (onDuplicate f m) :=
  fun s v s' r e => h s v s' r (onDuplicate_iff.mp e)
theorem Sol2Lean.unnamed.keeps {m : SolanaM Unit} (h : Keeps Z a m) : Keeps Z a (unnamed m) :=
  fun s v s' r e => h s v s' r (unnamed_iff.mp e)

/-! ### Loops: each step keeps the zone, and takes nothing of the stack -/

theorem Sol2Lean.rdBytes.keeps {r n err : UInt64} (h : Off Z r 16) : Keeps Z 0 (rdBytes r n err) := by unfold rdBytes; keeps
theorem Sol2Lean.utf8Loop.keeps {p len i fuel : UInt64} : Keeps Z 0 (utf8Loop p len i fuel) := by
  generalize hk : fuel.toNat = k
  induction k using Nat.strongRecOn generalizing i fuel with
  | _ k ih =>
    replace ih : ∀ i f : UInt64, f.toNat < fuel.toNat → Keeps Z 0 (utf8Loop p len i f) := fun i f h => ih _ (hk ▸ h) rfl
    unfold utf8Loop
    keeps <;> exact fuel_dec ‹_›
theorem Sol2Lean.rdBools.keeps {r err n : UInt64} (h : Off Z r 16) : Keeps Z 0 (rdBools r err n) := by
  induction n using rdBools.induct with
  | case1 => unfold rdBools; rw [dite_eq_left rfl]; exact Keeps.pure
  | case2 n hn ih => unfold rdBools; keeps
theorem Sol2Lean.rdString.keeps {r out err : UInt64} (h : Off Z r 16) (h' : Off Z out 16) : Keeps Z 0 (rdString r out err) := by unfold rdString; keeps
theorem Sol2Lean.rdStrings.keeps {r tmp err n : UInt64} (h : Off Z r 16) (h' : Off Z tmp 16) : Keeps Z 0 (rdStrings r tmp err n) := by
  induction n using rdStrings.induct with
  | case1 => unfold rdStrings; rw [dite_eq_left rfl]; exact Keeps.pure
  | case2 n hn ih => unfold rdStrings; keeps
theorem Sol2Lean.dupLoop.keeps {arr n i j fuel : UInt64} : Keeps Z 0 (dupLoop arr n i j fuel) := by
  generalize hk : fuel.toNat = k
  induction k using Nat.strongRecOn generalizing i j fuel with
  | _ k ih =>
    replace ih : ∀ i j f : UInt64, f.toNat < fuel.toNat → Keeps Z 0 (dupLoop arr n i j f) := fun i j f h => ih _ (hk ▸ h) rfl
    unfold dupLoop
    keeps <;> exact fuel_dec ‹_›

/-! ### Program addresses -/

theorem Sol2Lean.createPda.keeps {sd n prog out : UInt64} (h : Off Z out 32) : Keeps Z 0 (createPda sd n prog out) := by
  intro s v s' r e
  unfold createPda at e
  simp only [bind_iff, pure_iff] at e
  obtain ⟨_, t, e, _, rfl⟩ := e
  unfold createProgramAddress sysCreateProgramAddress at e
  split at e
  · next l hl =>
    obtain ⟨_, rfl⟩ := ok_iff.mp e
    have := r.created _ _ _ _ _ hl
    exact kept_write bytes_sp (bytes_pda.mpr same_pda) h fun y hy => mem_writeBytes_out (by rwa [this])
  · obtain ⟨_, rfl⟩ := ok_iff.mp e
    exact Kept.refl

theorem Sol2Lean.findPda.keeps {sd n prog out : UInt64} (h : Off Z out 32) : Keeps Z 8 (findPda sd n prog out) := by
  unfold findPda
  refine Keeps.alloc (size := 8) (b := 0) fun p hp => Keeps.bind (a := 0) (b := 0) ?_ fun _ => by keeps
  intro s v s' r e
  unfold tryFindProgramAddress sysTryFindProgramAddress at e
  split at e
  · next l b hl =>
    obtain ⟨_, rfl⟩ := ok_iff.mp e
    have := r.found _ _ _ _ _ _ hl
    exact (kept_write bytes_sp (bytes_pda.mpr same_pda) h fun y hy => mem_writeBytes_out (by rwa [this])).trans
      (b := 0) (kept_write rfl ⟨rfl, rfl⟩ (hp.sub (by decide)) fun y hy => mem_writeU8_out hy)
  · obtain ⟨_, rfl⟩ := ok_iff.mp e
    exact Kept.refl
end
