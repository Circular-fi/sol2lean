/-
  Sol2Lean.Holds — what holds when the handler of an instruction starts.

  `validate…` decodes the arguments, walks through the accounts, checks the type of each, then the constraints of each field.
  A check speaks of the state it runs in. `Ends` carries what it says to the last state, `S`, where the handler starts: what
  comes after the check writes neither the accounts nor the cells of the context it read (`Walking`, `Checking`). The record of an
  account is what its data encodes (Sol2Lean.Record), so the keys a constraint reads in it are known to be in the input.

  What the theorems take as given:
  - `Laid s ctx`: the free stack, the context, the heap and the serialized accounts are apart, in this order;
  - `Views S ctx cells`: these cells of the context hold accounts as the runtime serializes them, each two the same or one after the other;
  - `Beyond S ctx cells p`: `p`, the program's id, is after them;
  - `Pda s create find`, and `Points S ctx cells` when a key is not known to be in the input: as in Sol2Lean.Pda.
-/
import Sol2Lean.Record
import Sol2Lean.Anchor014

open LeanSVM Sol2Lean

namespace Sol2Lean.Spec

variable {Z : Zone}

/-! ### Zones -/

/-- Where an instruction starts: room on the stack, below the context, below the heap. -/
structure Laid (s : SvmState) (ctx : Ptr) : Prop where
  room : 0x100000000 ≤ s.stackSp.toNat
  above : s.stackSp.toNat ≤ ctx.toNat
  below : ctx.toNat + 65536 ≤ 0x300000000

/-- Two accounts of the input: the same, or one after what the other takes. -/
def Aside (S : SvmState) (a b : Ptr) : Prop := a = b ∨ reach S a ≤ b.toNat ∨ reach S b ≤ a.toNat

/-- These cells of the context hold accounts of the input. -/
def Views (S : SvmState) (ctx : Ptr) (cells : List UInt64) : Prop :=
  (∀ k ∈ cells, Fits S (S.readU64 (ctx + k))) ∧ ∀ k ∈ cells, ∀ j ∈ cells, Aside S (S.readU64 (ctx + k)) (S.readU64 (ctx + j))

theorem Fits.input {S : SvmState} {a : Ptr} (h : Fits S a) : Input a := ⟨h.1, by have := h.2; unfold reach at this; omega⟩

/-- `p`, the program's id, is after the accounts of the input. -/
def Beyond (S : SvmState) (ctx : Ptr) (cells : List UInt64) (p : Ptr) : Prop :=
  Input p ∧ ∀ k ∈ cells, reach S (S.readU64 (ctx + k)) ≤ p.toNat

/-- `a` is an account the context holds. -/
def Held (S : SvmState) (ctx : Ptr) (cells : List UInt64) (a : Ptr) : Prop := ∃ k ∈ cells, a = S.readU64 (ctx + k)

/-- Where the walker counts the accounts it has given, in the heap. -/
def Count (y : UInt64) : Prop := 0x300000010 ≤ y.toNat ∧ y.toNat < 0x300000018
/-- What stays from a statement to the last state: the zone, but the walker's count. -/
def Lasting (Z : Zone) : Zone := fun y => Z y ∧ ¬Count y

/-- While the accounts `A` are walked through: the input, but the 4 bytes of each header where the walk notes a length; the
    cells `C` of the context, already written; the walker's count. -/
def Walking (ctx : Ptr) (A : Ptr → Prop) (C : List UInt64) : Zone := fun y =>
  (0x400000000 ≤ y.toNat ∧ ∀ a, A a → 4 ≤ (y - (a + 4)).toNat) ∨ (∃ c ∈ C, c.toNat + 8 ≤ 65536 ∧ (y - (ctx + c)).toNat < 8) ∨ Count y

/-- While the constraints are checked: the input, and the context but the cells `W`, for the bumps they find. -/
def Checking (ctx : Ptr) (W : List UInt64) : Zone := fun y =>
  0x400000000 ≤ y.toNat ∨ (ctx.toNat ≤ y.toNat ∧ y.toNat < ctx.toNat + 65536 ∧ ∀ k ∈ W, 8 ≤ (y - (ctx + k)).toNat)

/-- `clear`, for `simp`. -/
def Clear (k n : Nat) (C : List UInt64) : Prop := clear k n C = true
theorem clear_nil {k n : Nat} : Clear k n [] ↔ k + n ≤ 65536 := by simp only [Clear, clear, Nat.ble_eq]
theorem clear_cons {k n : Nat} {c : UInt64} {C : List UInt64} :
    Clear k n (c :: C) ↔ c.toNat + 8 ≤ 65536 ∧ (c.toNat + 8 ≤ k ∨ k + n ≤ c.toNat) ∧ Clear k n C := by
  simp only [Clear, clear, Bool.and_eq_true, Bool.or_eq_true, Nat.ble_eq, and_assoc]

/-- The context is below the heap. -/
def Low (ctx : Ptr) : Prop := ctx.toNat + 65536 ≤ 0x300000000

theorem off_bump {ctx k : Ptr} {W : List UInt64} (l : Low ctx) (h : among k W = true ∧ k.toNat + 8 ≤ 65536) :
    Off (Checking ctx W) (ctx + k) 8 := by
  intro y hy
  unfold Low at l
  have := ctx.toNat_lt; have := k.toNat_lt; have := y.toNat_lt
  rcases hy with hy | ⟨_, _, hy⟩
  · simp only [UInt64.toNat_sub, UInt64.toNat_add]; omega
  · exact hy k (among_iff h.1)

theorem off_cell {ctx k : Ptr} {A : Ptr → Prop} {C : List UInt64} {n : Nat} (l : Low ctx)
    (h : clear k.toNat n C = true) : Off (Walking ctx A C) (ctx + k) n := by
  intro y hy
  replace h := clear_iff h
  unfold Low at l
  have := ctx.toNat_lt; have := k.toNat_lt; have := y.toNat_lt
  rcases hy with ⟨hy, _⟩ | ⟨c, hc, hc', hy⟩ | ⟨hy, _⟩
  · simp only [UInt64.toNat_sub, UInt64.toNat_add]; omega
  · have := h.2 c hc
    simp only [UInt64.toNat_sub, UInt64.toNat_add] at hy ⊢; omega
  · simp only [UInt64.toNat_sub, UInt64.toNat_add]; omega

/-- `m` bytes of the stack at `p`: below the context. -/
def Under (ctx p : Ptr) (m : Nat) : Prop := p.toNat + m ≤ ctx.toNat

theorem off_under {ctx p : Ptr} {m n : Nat} (up : ∀ y, Z y → ctx.toNat ≤ y.toNat) (h : Under ctx p m) (l : n ≤ m) : Off Z p n := by
  intro y hy
  unfold Under at h
  have := up y hy; have := y.toNat_lt; have := p.toNat_lt
  simp only [UInt64.toNat_sub]; omega
theorem walking_up {ctx : Ptr} {A : Ptr → Prop} {C : List UInt64} (low : Low ctx) : ∀ y, Walking ctx A C y → ctx.toNat ≤ y.toNat := by
  unfold Low at low
  rintro y (⟨hy, _⟩ | ⟨c, hc, h1, h2⟩ | ⟨hy, _⟩)
  · omega
  · have := ctx.toNat_lt; have := y.toNat_lt; have := c.toNat_lt
    simp only [UInt64.toNat_sub, UInt64.toNat_add] at h2; omega
  · omega
theorem checking_up {ctx : Ptr} {W : List UInt64} (low : Low ctx) : ∀ y, Checking ctx W y → ctx.toNat ≤ y.toNat := by
  unfold Low at low
  rintro y (hy | ⟨hy, _⟩) <;> omega
theorem off_walking {ctx p : Ptr} {A : Ptr → Prop} {C : List UInt64} {m n : Nat} (low : Low ctx) (h : Under ctx p m) (l : n ≤ m) :
    Off (Walking ctx A C) p n := off_under (walking_up low) h l
theorem off_walking' {ctx p o : Ptr} {A : Ptr → Prop} {C : List UInt64} {m n : Nat} (low : Low ctx) (h : Under ctx p m) (l : o.toNat + n ≤ m) :
    Off (Walking ctx A C) (p + o) n := (off_under (n := m) (walking_up low) h (Nat.le_refl _)).add l

macro_rules | `(tactic| off) => `(tactic| (
  try simp only [UInt64.add_assoc, UInt64.reduceAdd, UInt64.reduceMul]
  first
  | ((with_reducible apply off_bump); (focus (with_reducible assumption)); decide)
  | ((with_reducible apply off_cell); (focus (with_reducible assumption)); decide)
  | ((with_reducible apply off_walking); (focus (with_reducible assumption)); (focus (with_reducible assumption)); decide)
  | ((with_reducible apply off_walking'); (focus (with_reducible assumption)); (focus (with_reducible assumption)); decide)))

/-! ### Reads that stay the same -/

/-- The `n` bytes at `p` are in the zone. -/
def In (Z : Zone) (p : Ptr) (n : Nat) : Prop := ∀ i : UInt64, i.toNat < n → Z (p + i)

section
variable {Z : Zone} {n : Nat} {s t : SvmState} {p : Ptr}

theorem kept_u8 (k : Kept Z n s t) (h : In Z p 1) : s.readU8 p = t.readU8 p := by
  have := k.mem (p + 0) (h 0 (by decide))
  simpa only [UInt64.add_zero, SvmState.readU8] using this.symm
theorem kept_bytes {m : Nat} (k : Kept Z n s t) (hm : m < 2 ^ 64) (h : In Z p m) : s.readBytes p m = t.readBytes p m :=
  readBytes_congr hm fun i hi => (k.mem _ (h i hi)).symm
theorem kept_u64 (k : Kept Z n s t) (h : In Z p 8) : s.readU64 p = t.readU64 p := by
  have r : ∀ i : UInt64, i.toNat < 8 → s.mem (p + i) = t.mem (p + i) := fun i hi => (k.mem _ (h i hi)).symm
  have r0 := r 0 (by decide)
  rw [UInt64.add_zero] at r0
  unfold SvmState.readU64 SvmState.readU32
  simp only [UInt64.add_assoc, UInt64.reduceAdd, r0, r 1 (by decide), r 2 (by decide), r 3 (by decide), r 4 (by decide), r 5 (by decide),
    r 6 (by decide), r 7 (by decide)]
theorem kept_u32 (k : Kept Z n s t) (h : In Z p 4) : s.readU32 p = t.readU32 p := by
  have r : ∀ i : UInt64, i.toNat < 4 → s.mem (p + i) = t.mem (p + i) := fun i hi => (k.mem _ (h i hi)).symm
  have r0 := r 0 (by decide)
  rw [UInt64.add_zero] at r0
  unfold SvmState.readU32
  simp only [r0, r 1 (by decide), r 2 (by decide), r 3 (by decide)]
theorem kept_key (k : Kept Z n s t) (h : In Z p 32) : keyAt s p = keyAt t p := Subtype.ext (kept_bytes k (by decide) h)
end

theorem lasting_input {Z : Zone} {y : UInt64} (hz : Z y) (h : 0x400000000 ≤ y.toNat) : Lasting Z y := ⟨hz, fun c => by have := c.2; omega⟩
theorem In.input {ctx p o : Ptr} {W : List UInt64} {n : Nat} (h : Input p) (l : o.toNat + n ≤ 65536) : In (Lasting (Checking ctx W)) (p + o) n := by
  intro i hi
  have := h.1; have := h.2; have := i.toNat_lt; have := o.toNat_lt
  have : 0x400000000 ≤ (p + o + i).toNat := by simp only [UInt64.toNat_add]; omega
  exact lasting_input (.inl this) this
theorem In.input0 {ctx p : Ptr} {W : List UInt64} {n : Nat} (h : Input p) (l : n ≤ 65536) : In (Lasting (Checking ctx W)) p n := by
  have := In.input (ctx := ctx) (W := W) (o := 0) h (n := n) (by simpa using l)
  rwa [UInt64.add_zero] at this
theorem In.cell {ctx k : Ptr} {W : List UInt64} (l : Low ctx)
    (h : clear k.toNat 8 W = true) : In (Lasting (Checking ctx W)) (ctx + k) 8 := by
  intro i hi
  replace h := clear_iff h
  unfold Low at l
  have := ctx.toNat_lt; have := k.toNat_lt; have := i.toNat_lt
  refine ⟨.inr ⟨?_, ?_, fun w hw => ?_⟩, fun c => ?_⟩
  · simp only [UInt64.toNat_add]; omega
  · simp only [UInt64.toNat_add]; omega
  · have := h.2 w hw; have := w.toNat_lt
    simp only [UInt64.toNat_sub, UInt64.toNat_add]; omega
  · have := c.1; simp only [UInt64.toNat_add] at this; omega
theorem In.walked {ctx k : Ptr} {A : Ptr → Prop} {C : List UInt64} (l : Low ctx) (h : k ∈ C ∧ k.toNat + 8 ≤ 65536) :
    In (Lasting (Walking ctx A C)) (ctx + k) 8 := by
  intro i hi
  unfold Low at l
  have := ctx.toNat_lt; have := k.toNat_lt; have := i.toNat_lt
  refine ⟨.inr (.inl ⟨k, h.1, h.2, ?_⟩), fun c => ?_⟩
  · simp only [UInt64.toNat_sub, UInt64.toNat_add]; omega
  · have := c.1; simp only [UInt64.toNat_add] at this; omega
/-- What is read of an account: its header but the 4 bytes at 4, and its data. -/
theorem In.view {S : SvmState} {ctx a o : Ptr} {cells C : List UInt64} {n : Nat} (vs : Views S ctx cells) (ha : Held S ctx cells a)
    (l : 8 ≤ o.toNat ∧ a.toNat + o.toNat + n ≤ reach S a ∨ o.toNat + n ≤ 4) : In (Lasting (Walking ctx (Held S ctx cells) C)) (a + o) n := by
  intro i hi
  obtain ⟨k, hk, rfl⟩ := ha
  have hv := vs.1 k hk
  have := hv.1; have := hv.2; have := i.toNat_lt; have := o.toNat_lt
  have low : ∀ a, a.toNat + 10328 ≤ reach S a := fun a => by unfold reach; omega
  have := low (S.readU64 (ctx + k))
  have hy : 0x400000000 ≤ (S.readU64 (ctx + k) + o + i).toNat := by simp only [UInt64.toNat_add]; omega
  refine lasting_input (.inl ⟨hy, ?_⟩) hy
  rintro b ⟨j, hj, rfl⟩
  have := (S.readU64 (ctx + k)).toNat_lt; have := (S.readU64 (ctx + j)).toNat_lt; have := low (S.readU64 (ctx + j)); have := (vs.1 j hj).1; have := (vs.1 j hj).2
  rcases vs.2 k hk j hj with e | h | h
  · rw [← e]; simp only [UInt64.toNat_sub, UInt64.toNat_add]; simp only [UInt64.reduceToNat]; omega
  all_goals simp only [UInt64.toNat_sub, UInt64.toNat_add]; simp only [UInt64.reduceToNat]; omega

/-! ### To the last state -/

/-- What stays the same in a theorem: the context, the runtime's addresses, the state where the handler starts. -/
structure Run where
  ctx : Ptr
  create : List (List UInt8) → Key → Option Key
  find : List (List UInt8) → Key → Option (Key × UInt8)
  last : SvmState

variable {R : Run} {Z Z' : Zone} {n a b j : Nat} {s t : SvmState} {α β γ : Type} {H P Q : Prop}

/-- A state on the way: `n` bytes of the stack for the statements left, `j` accounts already given, what a constraint needs. -/
structure At (R : Run) (Z : Zone) (j n : Nat) (s : SvmState) : Prop where
  room : n + 65536 ≤ s.stackSp.toNat
  above : s.stackSp.toNat ≤ R.ctx.toNat
  up : ∀ y, Z y → R.ctx.toNat ≤ y.toNat
  low : Low R.ctx
  pda : Pda s R.create R.find
  count : (∀ y, Count y → Z y) → (s.readU64 (heapBase + 16)).toNat = j

theorem Pda.same {create find} (h : Pda s create find) (k : SamePda t s) : Pda t create find :=
  ⟨by rw [k.1]; exact h.create_eq, by rw [k.2]; exact h.find_eq⟩

theorem At.ready (h : At R Z j n s) : Ready Z n s := by
  refine ⟨by have := h.room; omega, fun y hy => Nat.le_trans h.above (h.up y hy), fun m sd k prog l e => ?_, fun m sd k prog l b e => ?_⟩
  · rw [h.pda.create_eq { s with mem := m }] at e
    obtain ⟨x, _, rfl⟩ := Option.map_eq_some_iff.mp e
    exact x.2
  · rw [h.pda.find_eq { s with mem := m }] at e
    obtain ⟨x, _, e⟩ := Option.map_eq_some_iff.mp e
    cases e
    exact x.1.2
theorem At.after (h : At R Z j (a + b) s) (k : Kept Z a s t) : At R Z j b t := by
  refine ⟨by have := h.room; have := k.used; omega, Nat.le_trans k.down h.above, h.up, h.low, h.pda.same k.same, fun c => ?_⟩
  rw [← kept_u64 k fun i hi => c _ ?_]; · exact h.count c
  constructor <;> simp only [heapBase, UInt64.toNat_add, UInt64.reduceToNat] <;> omega
theorem At.le (h : At R Z j b s) (l : a ≤ b) : At R Z j a s := ⟨by have := h.room; omega, h.above, h.up, h.low, h.pda, h.count⟩
theorem At.placed (h : At R Z j n s) : Placed s R.ctx := ⟨by have := h.room; omega, h.above, by have := h.low; unfold Low at this; omega⟩

/-- From a state on the way, `m` ends in the last one: it keeps the zone, and `Q` holds there, given `H`. -/
def Ends (R : Run) (Z : Zone) (j n : Nat) (H : Prop) (m : SolanaM α) (Q : Prop) : Prop :=
  ∀ s v, At R Z j n s → m s = .ok v R.last → Kept (Lasting Z) n s R.last ∧ (H → Q)

theorem Kept.lasting (h : Kept Z n s t) : Kept (Lasting Z) n s t := h.sub (fun _ h => h.1) (Nat.le_refl _)

theorem Ends.le {m : SolanaM α} (h : Ends R Z j a H m Q) (l : a ≤ b) : Ends R Z j b H m Q := fun s v i e =>
  ⟨(h s v (i.le l) e).1.sub (fun _ h => h) l, (h s v (i.le l) e).2⟩

/-- A statement that says nothing. -/
theorem Ends.skip {m : SolanaM α} {f : α → SolanaM β} (h : Keeps Z a m) (r : ∀ x, Ends R Z j b H (f x) Q) : Ends R Z j (a + b) H (m >>= f) Q := by
  intro s v i e
  obtain ⟨x, t, e1, e2⟩ := bind_iff.mp e
  have k := h s x t (i.ready.le (Nat.le_add_right _ _)) e1
  obtain ⟨k', q⟩ := r x t v (i.after k) e2
  exact ⟨k.lasting.trans k', q⟩

/-- What `m` says of the last state. -/
def Says (R : Run) (Z : Zone) (H : Prop) (m : SolanaM α) (P : Prop) : Prop :=
  ∀ j n s x t, At R Z j n s → Kept (Lasting Z) n s R.last → m s = .ok x t → H → P

theorem Ends.fact {m : SolanaM α} {f : α → SolanaM β} (h : Keeps Z a m) (p : Says R Z H m P) (r : ∀ x, Ends R Z j b H (f x) Q) :
    Ends R Z j (a + b) H (m >>= f) (P ∧ Q) := by
  intro s v i e
  obtain ⟨x, t, e1, e2⟩ := bind_iff.mp e
  have k := (h s x t (i.ready.le (Nat.le_add_right _ _)) e1)
  obtain ⟨k', q⟩ := r x t v (i.after k) e2
  exact ⟨k.lasting.trans k', fun hh => ⟨p _ _ s x t i (k.lasting.trans k') e1 hh, q hh⟩⟩
/-- The last fact, with statements left. -/
theorem Ends.then {m : SolanaM α} {f : α → SolanaM β} (h : Keeps Z a m) (p : Says R Z H m P) (r : ∀ x, Keeps Z b (f x)) :
    Ends R Z j (a + b) H (m >>= f) P := by
  intro s v i e
  obtain ⟨x, t, e1, e2⟩ := bind_iff.mp e
  have k := h s x t (i.ready.le (Nat.le_add_right _ _)) e1
  have k' := (k.trans (r x t v _ (i.after k).ready e2)).lasting
  exact ⟨k', p _ _ s x t i k' e1⟩
theorem Ends.end {m : SolanaM α} (h : Keeps Z a m) (p : Says R Z H m P) : Ends R Z j a H m P := by
  intro s v i e
  have k := (h s v _ i.ready e).lasting
  exact ⟨k, p _ _ s v _ i k e⟩

theorem Ends.alloc {size : UInt64} {f : Ptr → SolanaM β} (r : ∀ p, Under R.ctx p (room size) → Ends R Z j b H (f p) Q) :
    Ends R Z j (room size + b) H (stackAlloc size >>= f) Q := by
  intro s v i e
  have hn := i.room
  obtain ⟨p, t, e1, e2⟩ := bind_iff.mp e
  obtain ⟨rfl, rfl⟩ := stackAlloc_iff.mp e1
  have hr : ((size + 7) &&& 0xFFFFFFFFFFFFFFF8).toNat = room size := rfl
  have hsp : (s.stackSp - ((size + 7) &&& 0xFFFFFFFFFFFFFFF8)).toNat = s.stackSp.toNat - room size := by
    rw [UInt64.toNat_sub_of_le _ _ (UInt64.le_iff_toNat_le.mpr (by omega))]
  have k : Kept Z (room size) s (took s ((size + 7) &&& 0xFFFFFFFFFFFFFFF8)) :=
    ⟨fun _ _ => rfl, by rw [took_sp, hsp]; omega, by rw [took_sp, hsp]; omega, rfl, rfl⟩
  obtain ⟨k', q⟩ := r _ (by have := i.above; unfold Under; rw [hsp]; omega) _ v (i.after k) e2
  exact ⟨k.lasting.trans k', q⟩
theorem Ends.ite {c : Prop} [Decidable c] {m k : SolanaM α} (h : Ends R Z j a H m Q) (h' : Ends R Z j b H k Q) :
    Ends R Z j (max a b) H (if c then m else k) Q := by
  split
  · exact h.le (Nat.le_max_left _ _)
  · exact h'.le (Nat.le_max_right _ _)
theorem Ends.shared {R : Run} {Z : Zone} {j a b : Nat} {H Q : Prop} {α β γ : Type} (K : β → SolanaM α) (B : (β → SolanaM α) → SolanaM γ)
    (h : ∀ x, Ends R Z j a H (K x) Q) (h' : ∀ jp : β → SolanaM α, (∀ x, Ends R Z j a H (jp x) Q) → Ends R Z j b H (B jp) Q) :
    Ends R Z j b H (B K) Q := h' K h

theorem Ends.assoc {m : SolanaM α} {f : α → SolanaM β} {g : β → SolanaM γ} (h : Ends R Z j n H (m >>= fun x => f x >>= g) Q) :
    Ends R Z j n H ((m >>= f) >>= g) Q := by
  intro s v i e
  refine h s v i ?_
  obtain ⟨y, t, e1, e2⟩ := bind_iff.mp e
  obtain ⟨x, u, e3, e4⟩ := bind_iff.mp e1
  exact bind_iff.mpr ⟨x, u, e3, bind_iff.mpr ⟨y, t, e4, e2⟩⟩
theorem Ends.ret {x : α} {f : α → SolanaM β} (h : Ends R Z j n H (f x) Q) : Ends R Z j n H (Pure.pure x >>= f) Q := by
  intro s v i e
  obtain ⟨y, t, e1, e2⟩ := bind_iff.mp e
  obtain ⟨rfl, rfl⟩ := pure_iff.mp e1
  exact h _ v i e2
theorem Ends.named {i : UInt64} {m : SolanaM α} {f : α → SolanaM β} (h : Ends R Z j n H (m >>= f) Q) : Ends R Z j n H (onAccount i m >>= f) Q := by
  intro s v k e
  obtain ⟨x, t, e1, e2⟩ := bind_iff.mp e
  exact h s v k (bind_iff.mpr ⟨x, t, onAccount_iff.mp e1, e2⟩)
theorem Ends.named' {i : UInt64} {m : SolanaM α} (h : Ends R Z j n H m Q) : Ends R Z j n H (onAccount i m) Q :=
  fun s v k e => h s v k (onAccount_iff.mp e)

/-! ### The walk through the accounts -/

theorem storeU32_iff {p o : UInt64} {v : UInt32} {t s' : SvmState} {u : Unit} : storeU32 p o v t = .ok u s' ↔ s' = t.writeU32 (p + o) v := by
  change SvmStep.ok () _ = _ ↔ _
  rw [ok_iff]; exact ⟨And.right, fun h => ⟨rfl, h⟩⟩
theorem mem_writeU32_out {t : SvmState} {a y : UInt64} {v : UInt32} (h : 4 ≤ (y - a).toNat) : (t.writeU32 a v).mem y = t.mem y := by
  have k : ∀ c : UInt64, c.toNat < 4 → 1 ≤ (y - (a + c)).toNat := by
    intro c hc
    have e1 : y - (a + c) = y - a - c := by rw [sub_add']
    rw [e1, UInt64.toNat_sub_of_le]
    · omega
    · rw [UInt64.le_iff_toNat_le]; omega
  unfold SvmState.writeU32 SvmState.writeU16
  simp only [UInt64.add_assoc, UInt64.reduceAdd]
  have k0 : 1 ≤ (y - a).toNat := by omega
  rw [mem_writeU8_out (k 3 (by decide)), mem_writeU8_out (k 2 (by decide)), mem_writeU8_out (k 1 (by decide)), mem_writeU8_out k0]

theorem nextCursor_same {c v : Ptr} {s t : SvmState} (h : AccountView.nextCursor c s = .ok v t) : t = s := by
  unfold AccountView.nextCursor rawLoadU8 rawLoadU64 at h
  obtain ⟨d, _, e, h1⟩ := bind_iff.mp h
  obtain ⟨-, rfl⟩ := ok_iff.mp e
  split at h1
  · obtain ⟨n, _, e, h2⟩ := bind_iff.mp h1
    obtain ⟨-, rfl⟩ := ok_iff.mp e
    exact (pure_iff.mp h2).2
  · exact (pure_iff.mp h1).2

/-- The next account: the walker writes in its own cells and in 4 bytes of the account's header, and counts one more. -/
theorem nextAcc_mem {e : UInt64} {s t : SvmState} {a : Ptr} {j : Nat} (hc : (s.readU64 (heapBase + 16)).toNat = j) (hj : j < 256)
    (h : nextAccE heapBase e s = .ok a t) :
    t.stackSp = s.stackSp ∧ SamePda t s ∧ (t.readU64 (heapBase + 16)).toNat = j + 1 ∧
    ∀ y : UInt64, 4 ≤ (y - (a + 4)).toNat → y.toNat < 0x300000008 ∨ 0x300001000 ≤ y.toNat → t.mem y = s.mem y := by
  unfold nextAccE at h
  simp only [bind_iff, loadU64_iff, loadU8_iff, require_iff] at h
  obtain ⟨rem, _, ⟨rfl, rfl⟩, _, _, ⟨_, rfl⟩, cur, _, ⟨rfl, rfl⟩, idx, _, ⟨rfl, rfl⟩, _, _, ⟨rfl, rfl⟩, _, _, ⟨-, rfl⟩, d, _, ⟨rfl, rfl⟩, h⟩ := h
  rename_i s _
  generalize s.readU64 (heapBase + 16) = idx at h hc
  have cell : ∀ {y o : UInt64}, o.toNat < 0x800 → 8 ≤ o.toNat → y.toNat < 0x300000008 ∨ 0x300001000 ≤ y.toNat → 8 ≤ (y - (heapBase + o)).toNat := by
    intro y o h1 h2 h3
    have := y.toNat_lt
    simp only [heapBase, UInt64.toNat_sub, UInt64.toNat_add, UInt64.reduceToNat]
    omega
  have slot : ∀ {y : UInt64}, y.toNat < 0x300000008 ∨ 0x300001000 ≤ y.toNat → 8 ≤ (y - (heapBase + 32 + idx * 8)).toNat := by
    intro y h3
    have := y.toNat_lt
    simp only [heapBase, UInt64.toNat_sub, UInt64.toNat_add, UInt64.toNat_mul, UInt64.reduceToNat]
    omega
  have more : ∀ (u : SvmState) (v : UInt64), (((u.writeU64 (heapBase + 16) (idx + 1)).writeU64 (heapBase + 24) v).readU64 (heapBase + 16)).toNat = j + 1 := by
    intro u v
    rw [u64_u64 (by intro i hi; simp only [heapBase, UInt64.toNat_sub, UInt64.toNat_add, UInt64.reduceToNat]; omega), u64_same, UInt64.toNat_add]
    simp only [UInt64.reduceToNat]; omega
  split at h
  · simp only [bind_iff, pure_iff, loadU32_iff, storeU32_iff, storeU64_iff] at h
    obtain ⟨len, _, ⟨rfl, rfl⟩, _, _, rfl, _, _, ⟨rfl, rfl⟩, _, _, rfl, nxt, _, hn, _, _, rfl, _, _, rfl, _, _, rfl, rfl, rfl⟩ := h
    obtain rfl := nextCursor_same hn
    refine ⟨rfl, ⟨rfl, rfl⟩, more _ _, fun y h1 h2 => ?_⟩
    rw [mem_writeU64_out (cell (by decide) (by decide) h2), mem_writeU64_out (cell (by decide) (by decide) h2),
      mem_writeU64_out (cell (by decide) (by decide) h2), mem_writeU64_out (slot h2), mem_writeU32_out h1]
  · simp only [bind_iff, pure_iff, loadU64_iff, storeU64_iff] at h
    obtain ⟨_, _, ⟨rfl, rfl⟩, _, _, rfl, nxt, _, hn, _, _, rfl, _, _, rfl, _, _, rfl, rfl, rfl⟩ := h
    obtain rfl := nextCursor_same hn
    refine ⟨rfl, ⟨rfl, rfl⟩, more _ _, fun y h1 h2 => ?_⟩
    rw [mem_writeU64_out (cell (by decide) (by decide) h2), mem_writeU64_out (cell (by decide) (by decide) h2),
      mem_writeU64_out (cell (by decide) (by decide) h2), mem_writeU64_out (slot h2)]

/-- The walk starts: from here the accounts are kept. -/
theorem Ends.walk {ctx : Ptr} {A : Ptr → Prop} {create find S} {input cap : Ptr} {f : Unit → SolanaM α}
    (h : ∀ x, Ends ⟨ctx, create, find, S⟩ (Walking ctx A []) 0 n H (f x) Q) :
    Ends ⟨ctx, create, find, S⟩ Nowhere j n H (walkInitCap heapBase input cap >>= f) Q := by
  intro s v i e
  obtain ⟨x, t, e1, e2⟩ := bind_iff.mp e
  unfold walkInitCap at e1
  simp only [bind_iff, loadU64_iff, storeU64_iff] at e1
  obtain ⟨_, _, ⟨-, rfl⟩, _, _, rfl, _, _, rfl, _, _, rfl, rfl⟩ := e1
  obtain ⟨k, q⟩ := h x _ v (by
    refine ⟨i.room, i.above, walking_up i.low, i.low, i.pda.same ⟨rfl, rfl⟩, fun _ => ?_⟩
    rw [u64_u64 (by intro i hi; simp only [heapBase, UInt64.toNat_sub, UInt64.toNat_add, UInt64.reduceToNat]; omega), u64_same]; rfl) e2
  exact ⟨⟨fun _ h => h.1.elim, k.down, k.used, k.same⟩, q⟩

/-- `m` puts `x` in the cell `k` of the context, then does `m'`. -/
def Stored (ctx k x : Ptr) (m m' : SolanaM α) : Prop := m = storeU64 ctx k x >>= fun _ => m'
theorem Stored.here {ctx k x : Ptr} {f : Unit → SolanaM α} : Stored ctx k x (storeU64 ctx k x >>= f) (f ()) := rfl
theorem Stored.within {ctx k x : Ptr} {m m' : SolanaM α} {f : α → SolanaM β} (h : Stored ctx k x m m') : Stored ctx k x (m >>= f) (m' >>= f) := by
  unfold Stored at h ⊢
  rw [h, bind_assoc']

/-- An account of the context: what comes after knows where it is. -/
theorem Ends.account {ctx k : Ptr} {cells C : List UInt64} {create find S} {err : UInt64} {f g : Ptr → SolanaM α}
    (vs : Views S ctx cells) (hf : ∀ x, Stored ctx k x (f x) (g x)) (hk' : j < 256 ∧ among k cells = true ∧ clear k.toNat 8 C = true)
    (h : ∀ x, Ends ⟨ctx, create, find, S⟩ (Walking ctx (Held S ctx cells) (k :: C)) (j + 1) n (H ∧ x = S.readU64 (ctx + k)) (g x) Q) :
    Ends ⟨ctx, create, find, S⟩ (Walking ctx (Held S ctx cells) C) j n H
      (nextAccE heapBase err >>= f) Q := by
  intro s v i e
  have hk := And.intro hk'.1 (And.intro (among_iff hk'.2.1) (clear_iff hk'.2.2))
  obtain ⟨x, t, e1, e⟩ := bind_iff.mp e
  rw [hf x] at e
  obtain ⟨_, u, e2, e3⟩ := bind_iff.mp e
  obtain rfl := storeU64_iff.mp e2
  have low : ctx.toNat + 65536 ≤ 0x300000000 := i.low
  have := ctx.toNat_lt; have := k.toNat_lt
  obtain ⟨sp, pda, more, mem⟩ := nextAcc_mem (i.count fun y hy => .inr (.inr hy)) hk.1 e1
  obtain ⟨kept, q⟩ := h x _ v (by
    refine ⟨by rw [u64_sp, sp]; exact i.room, by rw [u64_sp, sp]; exact i.above, walking_up i.low, i.low, i.pda.same pda, fun _ => ?_⟩
    rw [u64_u64 (by intro i hi; simp only [heapBase, UInt64.toNat_sub, UInt64.toNat_add, UInt64.reduceToNat]; omega)]; exact more) e3
  have hx : x = S.readU64 (ctx + k) := by
    rw [← kept_u64 kept (In.walked i.low ⟨.head _, hk.2.2.1⟩), u64_same]
  have hv := (vs.1 k hk.2.1).input
  rw [← hx] at hv
  refine ⟨⟨fun y hy => ?_, by have := kept.down; rwa [u64_sp, sp] at this, by have := kept.used; rwa [u64_sp, sp] at this, kept.same.1.trans pda.1, kept.same.2.trans pda.2⟩, fun hh => q ⟨hh, hx⟩⟩
  have := y.toNat_lt; have := hv.1; have := hv.2
  obtain ⟨hy, hn⟩ := hy
  have hy' : Walking ctx (Held S ctx cells) (k :: C) y := by
    rcases hy with hy | ⟨c, hc, hy⟩ | hy
    · exact .inl hy
    · exact .inr (.inl ⟨c, .tail _ hc, hy⟩)
    · exact .inr (.inr hy)
  rw [kept.mem y ⟨hy', hn⟩]
  rcases hy with ⟨hy, ha⟩ | ⟨c, hc, h1, h2⟩ | hy
  · rw [mem_writeU64_out (by simp only [UInt64.toNat_sub, UInt64.toNat_add]; omega), mem y (ha x ⟨k, hk.2.1, hx⟩) (by omega)]
  · have := (hk.2.2.2 c hc).2; have := c.toNat_lt
    simp only [UInt64.toNat_sub, UInt64.toNat_add] at h2
    rw [mem_writeU64_out (by simp only [UInt64.toNat_sub, UInt64.toNat_add]; omega),
      mem y (by simp only [UInt64.toNat_sub, UInt64.toNat_add, UInt64.reduceToNat]; omega) (by omega)]
  · exact absurd hy hn

/-- The record of an account: what comes after knows that it is what its data encodes, and where its pointers go. -/
theorem Ends.record {ctx off k d x : Ptr} {cells C C' K P P' O O' : List UInt64} {create find S} {load : AccountView → Ptr → SolanaM Unit}
    {Read : SvmState → Ptr → Ptr → Prop} {f : Unit → SolanaM α} (hl : LoadsAccount load Read d K P O) (vs : Views S ctx cells)
    (hC : C' = K.map (off + ·) ++ C) (hP : P' = P.map (off + ·)) (hO : O' = O.map (off + ·)) (at_ : H → x = S.readU64 (ctx + k))
    (hk : (among k cells && Nat.ble (off.toNat + 32768) 65536 && K.all fun c => Nat.ble (c.toNat + 8) 32768) = true)
    (keep : Keeps (Walking ctx (Held S ctx cells) C) 24 (load x (ctx + off)))
    (h : ∀ u, Ends ⟨ctx, create, find, S⟩ (Walking ctx (Held S ctx cells) C') j b (H ∧ Points S ctx P' ∧ PointsIf S ctx O') (f u) Q) :
    Ends ⟨ctx, create, find, S⟩ (Walking ctx (Held S ctx cells) C) j (24 + b) H (load x (ctx + off) >>= f)
      (Read S (AccountView.dataPtr (S.readU64 (ctx + k)) + d) (ctx + off) ∧ Q) := by
  subst hC; subst hP; subst hO
  simp only [Bool.and_eq_true, Nat.ble_eq, List.all_eq_true] at hk
  obtain ⟨⟨hk, ho⟩, hK⟩ := hk
  intro s v i e
  obtain ⟨u, t, e1, e2⟩ := bind_iff.mp e
  have k1 := keep s u t (i.ready.le (Nat.le_add_right _ _)) e1
  have i' := i.after k1
  obtain ⟨k2, q⟩ := h u t v ⟨i'.room, i'.above, walking_up i.low, i.low, i'.pda, fun _ => i'.count fun y hy => .inr (.inr hy)⟩ e2
  have k3 := k1.lasting.trans (k2.sub (Z' := Lasting (Walking ctx (Held S ctx cells) C)) (fun y hy => ⟨?_, hy.2⟩) (Nat.le_refl _))
  · refine ⟨k3, fun hh => ?_⟩
    have low : ctx.toNat + 65536 ≤ 0x300000000 := i.low
    have hx := at_ hh
    have held : Held S ctx cells x := ⟨k, among_iff hk, hx⟩
    have room := i.room; have above : s.stackSp.toNat ≤ ctx.toNat := i.above
    have hrec : (ctx + off).toNat = ctx.toNat + off.toNat := by have := ctx.toNat_lt; rw [UInt64.toNat_add]; omega
    have same : ∀ o : UInt64, 80 ≤ o.toNat → x.toNat + o.toNat < reach S x → s.mem (x + o) = S.mem (x + o) := fun o h1 h2 => by
      have hj := In.view (C := C) (o := o) (n := 1) vs held (.inl ⟨by omega, by omega⟩) 0 (by decide)
      rw [UInt64.add_zero] at hj
      exact (k3.mem _ hj).symm
    have cell : ∀ c ∈ K, S.readU64 (ctx + off + c) = t.readU64 (ctx + off + c) := fun c hc => by
      rw [UInt64.add_assoc]
      have := hK c hc
      exact (kept_u64 k2 (In.walked i.low ⟨List.mem_append_left _ (List.mem_map_of_mem hc), by rw [UInt64.toNat_add]; omega⟩)).symm
    obtain ⟨read, points, given⟩ := hl S x (ctx + off) s u t (hx ▸ vs.1 k (among_iff hk)) ⟨by omega, fun _ hy => hy, i.ready.created, i.ready.found⟩
      (by omega) (by omega) same e1 cell
    rw [hx] at read
    refine ⟨read, q ⟨hh, ?_, ?_⟩⟩ <;> clear hl hK k2 q h cell
    · induction P with
      | nil => trivial
      | cons c P ih => exact ⟨by rw [← UInt64.add_assoc]; exact points.1, ih points.2⟩
    · induction O with
      | nil => trivial
      | cons c O ih => exact ⟨by rw [UInt64.add_assoc off, ← UInt64.add_assoc, ← UInt64.add_assoc]; exact given.1, ih given.2⟩
  · rcases hy.1 with hy | ⟨c, hc, hy⟩ | hy
    · exact .inl hy
    · exact .inr (.inl ⟨c, List.mem_append_right _ hc, hy⟩)
    · exact .inr (.inr hy)
/-- When a record is the last thing said. -/
theorem Ends.last {m : SolanaM α} (h : Ends R Z j n H m (P ∧ True)) : Ends R Z j n H m P :=
  fun s v i e => ⟨(h s v i e).1, fun hh => ((h s v i e).2 hh).1⟩
theorem Ends.rest {m : SolanaM α} (h : Keeps Z n m) : Ends R Z j n H m True :=
  fun s v i e => ⟨(h s v _ i.ready e).lasting, fun _ => trivial⟩

/-- From the accounts to the constraints. -/
theorem Ends.check {ctx : Ptr} {A : Ptr → Prop} {C W : List UInt64} {create find S} {m : SolanaM α}
    (hc' : W.all (fun w => clear w.toNat 8 C) = true)
    (h : Ends ⟨ctx, create, find, S⟩ (Checking ctx W) j n H m Q) : Ends ⟨ctx, create, find, S⟩ (Walking ctx A C) j n H m Q := by
  intro s v i e
  have hc : ∀ w ∈ W, _ := fun w hw => clear_iff (List.all_eq_true.mp hc' w hw)
  have low : ctx.toNat + 65536 ≤ 0x300000000 := i.low
  have := ctx.toNat_lt
  have sub : ∀ y, Lasting (Walking ctx A C) y → Lasting (Checking ctx W) y := by
    rintro y ⟨⟨hy, _⟩ | ⟨c, hc1, hc2, hy⟩ | hy, hn⟩
    · exact ⟨.inl hy, hn⟩
    · have := y.toNat_lt; have := c.toNat_lt
      simp only [UInt64.toNat_sub, UInt64.toNat_add] at hy
      refine ⟨.inr ⟨by omega, by omega, fun w hw => ?_⟩, hn⟩
      have := ((hc w hw).2 c hc1).2; have := w.toNat_lt; have := (hc w hw).1
      simp only [UInt64.toNat_sub, UInt64.toNat_add]; omega
    · exact absurd hy hn
  obtain ⟨k, q⟩ := h s v ⟨i.room, i.above, checking_up i.low, i.low, i.pda, fun _ => i.count fun y hy => .inr (.inr hy)⟩ e
  exact ⟨k.sub sub (Nat.le_refl _), q⟩

/-! ### A constraint, said of the last state -/

/-- `n` bytes at `p`, all in the input. -/
def Near (p : Ptr) (n : Nat) : Prop := 0x400000000 ≤ p.toNat ∧ p.toNat + n ≤ 2 ^ 64

theorem near_add {p o : Ptr} {m : Nat} (h : Input p) (l : 0 < m ∧ o.toNat + m ≤ 65536) : Near (p + o) m := by
  have := h.1; have := h.2; have := o.toNat_lt
  constructor <;> simp only [UInt64.toNat_add] <;> omega
theorem near_at {p : Ptr} {m : Nat} (h : Input p) (l : m ≤ 65536) : Near p m := ⟨h.1, by have := h.2; omega⟩
theorem near_key {a : AccountView} (h : Input a) : Near (AccountView.keyPtr a) 32 := near_add h (by decide)
theorem near_owner {a : AccountView} (h : Input a) : Near (AccountView.ownerPtr a) 32 := near_add h (by decide)
theorem near_data {a : AccountView} {m : Nat} (h : Input a) (l : 0 < m ∧ m ≤ 60000) : Near (AccountView.dataPtr a) m :=
  near_add h (by have : ABI.accDataOffset.toNat = 88 := rfl; omega)
theorem near_field {a : AccountView} {o : Ptr} {m : Nat} (h : Input a) (l : 0 < m ∧ o.toNat + m ≤ 60000) : Near (AccountView.dataPtr a + o) m := by
  have := h.1; have := h.2; have := o.toNat_lt
  have : ABI.accDataOffset.toNat = 88 := rfl
  constructor <;> simp only [AccountView.dataPtr, UInt64.toNat_add] <;> omega
theorem near_mint {a : AccountView} (h : Input a) : Near (tokMintPtr a) 32 := near_data h (by decide)
theorem near_authority {a : AccountView} (h : Input a) : Near (tokOwnerPtr a) 32 := by
  unfold tokOwnerPtr AccountView.dataPtr
  rw [UInt64.add_assoc]; exact near_add h (by decide)

section
variable {ctx p q : Ptr} {W : List UInt64} {n : Nat} {s t : SvmState}

theorem In.near {m : Nat} (h : Near p m) : In (Lasting (Checking ctx W)) p m := by
  intro i hi
  have := h.1; have := h.2; have := i.toNat_lt
  have : 0x400000000 ≤ (p + i).toNat := by simp only [UInt64.toNat_add]; omega
  exact lasting_input (.inl this) this

theorem last_cell {c : UInt64} (k : Kept (Lasting (Checking ctx W)) n s t) (l : Low ctx)
    (h : Clear c.toNat 8 W) :
    s.readU64 (ctx + c) = t.readU64 (ctx + c) := kept_u64 k (In.cell l h)
theorem last_u64 (k : Kept (Lasting (Checking ctx W)) n s t) (h : Near p 8) : s.readU64 p = t.readU64 p := kept_u64 k (In.near h)
theorem last_u32 (k : Kept (Lasting (Checking ctx W)) n s t) (h : Near p 4) : s.readU32 p = t.readU32 p := kept_u32 k (In.near h)
theorem last_u8 (k : Kept (Lasting (Checking ctx W)) n s t) (h : Near p 1) : s.readU8 p = t.readU8 p := kept_u8 k (In.near h)
theorem last_bytes {m : Nat} (k : Kept (Lasting (Checking ctx W)) n s t) (h : Near p m) : s.readBytes p m = t.readBytes p m :=
  kept_bytes k (by have := h.1; have := h.2; omega) (In.near h)
theorem last_key (k : Kept (Lasting (Checking ctx W)) n s t) (h : Near p 32) : keyAt s p = keyAt t p := kept_key k (In.near h)
theorem last_keyEq (k : Kept (Lasting (Checking ctx W)) n s t) (h : Near p 32) (h' : Near q 32) : keyEq s p q = keyEq t p q := by
  rw [propext keyEq_iff, propext keyEq_iff, last_key k h, last_key k h']
theorem Near.at_ {o : Ptr} {m l : Nat} (h : Near p m) (e : o.toNat + l ≤ m) (l0 : 0 < l) : Near (p + o) l := by
  have := h.1; have := h.2; have := o.toNat_lt
  constructor <;> simp only [UInt64.toNat_add] <;> omega
theorem last_keyConst {w0 w1 w2 w3 : UInt64} (k : Kept (Lasting (Checking ctx W)) n s t) (h : Near p 32) :
    keyConst s p w0 w1 w2 w3 = keyConst t p w0 w1 w2 w3 := by
  unfold keyConst
  rw [last_u64 k ⟨h.1, by have := h.2; omega⟩, last_u64 k (h.at_ (o := 8) (by decide) (by decide)), last_u64 k (h.at_ (o := 16) (by decide) (by decide)),
    last_u64 k (h.at_ (o := 24) (by decide) (by decide))]
theorem last_signer {a : AccountView} (k : Kept (Lasting (Checking ctx W)) n s t) (h : Input a) : isSigner s a = isSigner t a := by
  unfold isSigner; rw [last_u8 k (near_add h (by decide))]
theorem last_writable {a : AccountView} (k : Kept (Lasting (Checking ctx W)) n s t) (h : Input a) : isWritable s a = isWritable t a := by
  unfold isWritable; rw [last_u8 k (near_add h (by decide))]
theorem last_executable {a : AccountView} (k : Kept (Lasting (Checking ctx W)) n s t) (h : Input a) : isExecutable s a = isExecutable t a := by
  unfold isExecutable; rw [last_u8 k (near_add h (by decide))]
end

/-- From a conjunction, its first members. -/
syntax "first_of " term : tactic
macro_rules | `(tactic| first_of $h) => `(tactic| first | exact $h | exact And.left $h | (refine ⟨And.left $h, ?_⟩; first_of (And.right $h)))

/-- One of the members of a conjunction. -/
syntax "member_of " term : tactic
macro_rules | `(tactic| member_of $h) => `(tactic| first | exact And.left $h | (have more := And.right $h; member_of more) | exact $h)

/-- From `((H ∧ a) ∧ b) ∧ c`, one of `c`, `b`, `a`. -/
syntax "last_of " term : tactic
macro_rules | `(tactic| last_of $h) => `(tactic| first | exact And.right $h | (have more := And.left $h; last_of more))

/-- `Says … (con… ctx progId) P`, from the theorem of `con…`: `p` is what the theorem says of the state the constraint ran in. -/
macro "carried" k:ident low:ident pv:ident "at" p:ident : tactic => `(tactic| (
  simp only [last_cell $k $low, last_u64 $k, last_u32 $k, last_u8 $k, last_bytes $k, last_key $k, last_keyEq $k, last_keyConst $k, last_signer $k, last_writable $k, last_executable $k,
    near_add, near_at, near_key, near_owner, near_data, near_field, ABI.accDataLenOffset, ABI.accLamportsOffset, near_mint, near_authority, $pv:ident, List.forall_mem_cons,
    List.not_mem_nil, false_implies, implies_true, and_true, true_and, true_or, or_true,
    clear_nil, clear_cons, written_proc] at $p:ident ⊢))

/-- The theorem of a statement, and its form: `f_accepts`, `f_spec`, `f.says` for the type of an account (Sol2Lean.Kinds), `f.reads` for its record. -/
inductive Form | accepts | spec | says | record

open Lean in
/-- What `holds` knows of the function `c`. An account just created is not checked: `checked` is `false`. -/
def theoremOf (env : Environment) (x : Expr) : Option (Name × Form) := do
  let c ← x.getAppFn.constName?
  if env.contains (c ++ `reads) then return (c ++ `reads, .record)
  let says := (`Sol2Lean.Spec ++ c.replacePrefix `Sol2Lean .anonymous) ++ `says
  if env.contains (c.appendAfter "_accepts") then return (c.appendAfter "_accepts", .accepts)
  if env.contains (c.appendAfter "_spec") then return (c.appendAfter "_spec", .spec)
  if env.contains says && !x.getAppArgs.any (·.isConstOf ``Bool.false) then return (says, .says)
  none

open Lean in
/-- The cells of a list of them; Lean writes a long one in parts, with `have`. -/
partial def cellsOf (e : Expr) : List Nat := match e.consumeMData.headBeta with
  | .letE _ _ v b _ => cellsOf (b.instantiate1 v)
  | e => if e.isAppOfArity ``List.cons 3 then (literal? (e.getArg! 1)).toList ++ cellsOf (e.getArg! 2) else []

open Lean in
/-- From `h : H`, a conjunction, the proofs of its `Points`, and those of each cell of its `PointsIf`. -/
partial def pointsOf (H : Expr) (h : Term) : MacroM (List Term × List Term) := do
  if H.isAppOfArity ``And 2 then
    let (a, b) ← pointsOf (H.getArg! 0) (← `(And.left $h))
    let (a', b') ← pointsOf (H.getArg! 1) (← `(And.right $h))
    return (a ++ a', b ++ b')
  if H.isAppOf ``Points then return ([h], [])
  let mut given := []
  if H.isAppOf ``PointsIf then
    let mut h := h
    for _ in cellsOf H.appArg! do
      given := given ++ [← `(And.left $h)]
      h ← `(And.right $h)
  return ([], given)

open Lean Meta Elab Tactic in
/-- One goal of `holds`: `Ends R Z j n H m Q`. -/
partial def runEnds (vs pv ip low : TSyntax `ident) (bumps : Term) (g : MVarId) : TacticM (List MVarId) := g.withContext do
  let t := (← instantiateMVars (← g.getType)).consumeMData
  let go := runEnds vs pv ip low bumps
  let rest (gs : List MVarId) : TacticM (List MVarId) := do
    let mut left := []
    for g in gs do
      unless ← g.isAssigned do
        if ← isProp (← g.getType) then left := left ++ (← go g)
    return left
  if t.isForall then
    let (_, g) ← g.intros
    return ← go g
  if t.isAppOf ``Keeps then return ← runKeeps g
  unless t.isAppOfArity ``Ends 8 do return [g]
  let args := t.getAppArgs
  let m := args[6]!.consumeMData.headBeta
  let g ← g.change (mkAppN t.getAppFn (args.set! 6 m))
  let use (n : Name) : TacticM (List MVarId) := do rest (← g.apply (← mkConstWithFreshMVarLevels n))
  if args[7]!.isConstOf ``True then return ← use ``Ends.rest
  let checking := args[2]!.isAppOf ``Checking
  let env ← getEnv
  let says (thm : Name) (form : Form) : TacticM (TSyntax `tactic) := do
    let thm := mkIdent thm
    let hh := mkIdent `hh
    let mut known ← `(tactic| skip)
    let (points, given) ← liftMacroM (pointsOf args[5]! hh)
    for h in points do known ← `(tactic| ($known; have $pv := And.intro $h $pv))
    known ← `(tactic| ($known; try simp only [Points, and_true, and_assoc] at $pv:ident))
    -- the key in an `Option` is known to be in the input once a fact says there is one
    let mut more ← `(tactic| skip)
    for h in given do more ← `(tactic| ($more; try (have $pv := And.intro ($h (by member_of p)) $pv; simp only [UInt64.reduceAdd] at $pv:ident; carried k low $pv at p)))
    match form with
    | .record => throwError "holds: a record among the constraints"
    | .says => `(tactic| exact ($thm $vs $ip (fun h => by last_of h) (by decide)))
    | .accepts => `(tactic| (
        intro j n s x t i k e $hh:ident
        try replace e := onAccount_iff.mp e
        have low := i.low
        $known
        dsimp only at k low
        have p := ($thm i.pda i.placed (by simp only [Points]; all_goals carried k low $pv at e) ($ip).1).mp ⟨_, _, e⟩
        carried k low $pv at p
        $more
        all_goals exact p))
    | .spec => `(tactic| (
        intro j n s x t i k e $hh:ident
        try replace e := onAccount_iff.mp e
        have low := i.low
        $known
        dsimp only at k low
        have p := ($thm).mp e
        carried k low $pv at p
        $more
        all_goals first_of p))
  let fact (n : Name) (thm : Name) (form : Form) : TacticM (List MVarId) := do
    let mut left := []
    for g in ← g.apply (← mkConstWithFreshMVarLevels n) do
      unless ← g.isAssigned do
        let t ← instantiateMVars (← g.getType)
        if t.isAppOf ``Says then left := left ++ (← evalTacticAt (← says thm form) g)
        else if ← isProp t then left := left ++ (← go g)
    return left
  /- the record of `x`, at `ctx + off` -/
  let record (thm : Name) (x : Expr) : TacticM (List MVarId) := do
    let l := (← getConstInfo thm).type.getAppArgs
    let some off := literal? (x.getArg! 1 |>.getArg! 5) | throwError "holds: {x}"
    let list (l : List Nat) : TacticM Expr := do mkListLit (mkConst ``UInt64) (← l.mapM (mkNumeral (mkConst ``UInt64) ·))
    let C ← Term.exprToSyntax (← list ((cellsOf l[3]!).map (off + ·) ++ cellsOf (args[2]!.getArg! 2)))
    let P ← Term.exprToSyntax (← list ((cellsOf l[4]!).map (off + ·)))
    let O ← Term.exprToSyntax (← list ((cellsOf l[5]!).map (off + ·)))
    rest (← g.apply (← elabTermForApply (← `(Ends.record (C' := $C) (P' := $P) (O' := $O) $(mkIdent thm) $vs rfl rfl rfl (fun h => by last_of h) (by decide)))))
  let toChecks : TacticM (List MVarId) := do
    rest (← g.apply (← elabTermForApply (← `(Ends.check (W := $bumps) (by decide)))))
  match m with
  | .letE x ty v b _ =>
    if v.isLambda then
      let n ← mkFreshExprMVar (mkConst ``Nat)
      rest (← g.apply (mkAppN (mkConst ``Ends.shared)
        #[args[1]!, args[2]!, args[3]!, n, args[4]!, args[5]!, args[7]!, ty.bindingBody!.consumeMData.appArg!, ty.bindingDomain!, args[0]!, v, .lam x ty b .default]))
    else go (← g.change (mkAppN t.getAppFn (args.set! 6 (b.instantiate1 v))))
  | _ =>
    match m.getAppFn with
    | .fvar _ =>
      for h in (← getLCtx).decls.toArray.reverse do
        if let some h := h then
          unless h.isImplementationDetail do
            if let some gs ← observing? (withReducible (g.apply h.toExpr)) then return ← rest gs
      return [g]
    | .const ``ite _ => use ``Ends.ite
    | .const ``Bind.bind _ =>
      let x := (m.getArg! 4).consumeMData.headBeta
      if let some (thm, form) := theoremOf env (if x.isAppOf ``onAccount then x.appArg! else x) then
        -- a fact may be a conjunction: the last one is known by what follows it
        let more := (m.getArg! 5).find? fun y => y.isApp && (theoremOf env y).isSome
        if form matches .record then
          if more.isSome || args[7]!.appArg!.isConstOf ``True then return ← record thm x
          return ← go (← g.apply (← mkConstWithFreshMVarLevels ``Ends.last)).head!
        unless form matches .says || checking do return ← toChecks
        return ← fact (if more.isSome then ``Ends.fact else ``Ends.then) thm form
      match x.getAppFn.constName? with
      | some ``onAccount => use ``Ends.named
      | some ``Bind.bind => use ``Ends.assoc
      | some ``Pure.pure => use ``Ends.ret
      | some ``stackAlloc => use ``Ends.alloc
      | some ``walkInitCap => use ``Ends.walk
      | some ``nextAcc | some ``A014.next =>
        let some x' ← unfoldDefinition? x | throwError "holds: {x}"
        go (← g.change (mkAppN t.getAppFn (args.set! 6 (mkAppN m.getAppFn (m.getAppArgs.set! 4 x')))))
      | some ``nextAccE =>
        let mut left := []
        for g in ← g.apply (← elabTermForApply (← `(Ends.account $vs))) do
          unless ← g.isAssigned do
            let (_, g) ← g.intros
            left := left ++ (← g.withContext do
              let t ← instantiateMVars (← g.getType)
              if t.isAppOf ``Stored then
                evalTacticAt (← `(tactic| repeat first | with_reducible exact Stored.here | with_reducible apply Stored.within)) g
              else if t.isAppOf ``Ends then go g
              else if ← isProp t then evalTacticAt (← `(tactic| decide)) g else return [])
        return left
      | _ => use ``Ends.skip
    | _ =>
      let some (thm, form) := theoremOf env (if m.isAppOf ``onAccount then m.appArg! else m)
        | if m.isAppOf ``onAccount then use ``Ends.named' else return [g]
      unless form matches .says || checking do return ← toChecks
      fact ``Ends.end thm form

/-- The start of a proof by `holds`. -/
theorem Ends.start {ctx : Ptr} {create find} {S : SvmState} {m : SolanaM α} {v : α} {n : Nat} (h : Pda s create find) (l : Laid s ctx)
    (ok : m s = .ok v S) (e : Ends ⟨ctx, create, find, S⟩ Nowhere 0 n True m Q) (hn : n ≤ 65536) : Q :=
  (e s v ⟨by have := l.room; omega, l.above, fun _ h => h.elim, l.below, h, fun k => (k 0x300000010 (by constructor <;> decide)).elim⟩ ok).2 trivial

open Lean Elab Tactic in
/-- The constraints of the fields hold in `S`, where `f … s = .ok v S` ends: runs through `f`, and carries the theorem of each
    `con…` to `S`. The cells after `bumps` are those the constraints write. -/
elab "holds" f:ident h:ident l:ident vs:ident ps:term:max ip:ident ok:ident bumps:term : tactic => do
  let pv := mkIdent `pv
  let low := mkIdent `low
  evalTactic (← `(tactic| (
    have $pv := And.intro (fun k hk => (($vs).1 k hk).input) (And.intro $ps ($ip).1)
    have $low : Low _ := ($l).below
    simp only [List.forall_mem_cons, List.not_mem_nil, false_implies, implies_true, and_true, true_and, and_assoc, Points] at $pv:ident
    apply Ends.start $h $l $ok)))
  let gs ← getUnsolvedGoals
  let mut left := []
  let mut last := []
  for g in gs do
    if (← instantiateMVars (← g.getType)).isAppOf ``Ends then
      for g in ← evalTacticAt (← `(tactic| unfold $f)) g do left := left ++ (← runEnds vs pv ip low bumps g)
    else last := last ++ [g]
  for g in last do
    if ← Meta.isProp (← g.getType) then left := left ++ (← evalTacticAt (← `(tactic| decide)) g)
  replaceMainGoal left

end Sol2Lean.Spec
