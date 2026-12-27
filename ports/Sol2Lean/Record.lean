/-
  Sol2Lean.Record — the record of an account is the value its data encodes.

  `T.load` decodes a value into the cells of a record: for a key, bytes or a list, where it is in the data; for the rest, the value.
  `T.Read s p rec`, generated, says so of the value encoded at `p`. `Fills` runs through `T.load` with the place of the reader in the
  data and the cells already written (`Filling`); the tactic `loads` proves `Loads T.load T.Read …`.
-/
import Sol2Lean.Frame

open LeanSVM Sol2Lean

namespace Sol2Lean.Spec

/-! ### Cells -/

/-- The `n` bytes at `k` are clear of the cells `C`, and all are in the context. Computed: `decide` is slow on a `∀ c ∈ C`. -/
def clear (k n : Nat) : List UInt64 → Bool
  | [] => Nat.ble (k + n) 65536
  | c :: C => Nat.ble (c.toNat + 8) 65536 && (Nat.ble (c.toNat + 8) k || Nat.ble (k + n) c.toNat) && clear k n C

theorem clear_iff {k n : Nat} {C : List UInt64} (h : clear k n C = true) :
    k + n ≤ 65536 ∧ ∀ c ∈ C, c.toNat + 8 ≤ 65536 ∧ (c.toNat + 8 ≤ k ∨ k + n ≤ c.toNat) := by
  induction C with
  | nil => exact ⟨Nat.le_of_ble_eq_true h, fun _ h => nomatch h⟩
  | cons c C ih =>
    simp only [clear, Bool.and_eq_true, Bool.or_eq_true, Nat.ble_eq] at h
    exact ⟨(ih h.2).1, List.forall_mem_cons.mpr ⟨⟨h.1.1, h.1.2⟩, (ih h.2).2⟩⟩

/-- `k` is one of the cells `C`. -/
def among (k : UInt64) : List UInt64 → Bool
  | [] => false
  | c :: C => Nat.beq k.toNat c.toNat || among k C

theorem among_iff {k : UInt64} {C : List UInt64} (h : among k C = true) : k ∈ C := by
  induction C with
  | nil => exact absurd h nofun
  | cons c C ih =>
    simp only [among, Bool.or_eq_true, Nat.beq_eq] at h
    rcases h with h | h
    · rw [UInt64.toNat_inj.mp h]; exact .head _
    · exact .tail _ (ih h)

/-- The cells of a record that are written, each with its value. -/
abbrev Filled := List (UInt64 × UInt64)

/-- The record `rec` has them. -/
def Cells (s : SvmState) (rec : Ptr) : Filled → Prop
  | [] => True
  | c :: L => s.readU64 (rec + c.1) = c.2 ∧ Cells s rec L

theorem Cells.at {s : SvmState} {rec k v : Ptr} {L : Filled} (h : Cells s rec L) (m : (k, v) ∈ L) : s.readU64 (rec + k) = v := by
  induction L with
  | nil => cases m
  | cons c L ih => cases m with
    | head => exact h.1
    | tail _ m => exact ih h.2 m
/-- From a state to another with the same cells. -/
theorem Cells.to {s t : SvmState} {rec : Ptr} {L : Filled} (h : Cells s rec L) (e : ∀ c ∈ L, t.readU64 (rec + c.1) = s.readU64 (rec + c.1)) :
    Cells t rec L := by
  induction L with
  | nil => trivial
  | cons c L ih => exact ⟨(e c (.head _)).trans h.1, ih h.2 fun c m => e c (.tail _ m)⟩

/-! ### On the way through `T.load` -/

/-- From the reader up. -/
def From (r : Ptr) : Zone := fun y => r.toNat ≤ y.toNat

/-- In `s` the reader `r` is at `c`, the bytes left, up to `stop`, are those of `S`, and the cells `L` of the record are written.
    The record is above the reader, the data above the record. -/
structure Filling (S : SvmState) (r rec stop c : Ptr) (L : Filled) (s : SvmState) : Prop where
  cursor : s.readU64 r = c
  limit : s.readU64 (r + 8) = stop
  here : Input c
  top : stop.toNat ≤ 0x500000000
  bytes : ∀ y, c.toNat ≤ y.toNat → y.toNat < stop.toNat → s.mem y = S.mem y
  ready : Ready (From r) 0 s
  below : r.toNat + 16 ≤ rec.toNat
  above : rec.toNat + 32768 ≤ 0x400000000
  small : ∀ e ∈ L, e.1.toNat + 8 ≤ 32768
  cells : Cells s rec L

variable {S s t : SvmState} {r rec stop c c' n err p o k v : Ptr} {L : Filled} {α β : Type}

theorem Filling.kept (i : Filling S r rec stop c L s) (h : Kept (From r) 0 s t) : Filling S r rec stop c L t := by
  have hr := i.below; have ha := i.above; have := r.toNat_lt
  have r8 : ∀ {a : Ptr}, r.toNat ≤ a.toNat → a.toNat + 8 ≤ 2 ^ 64 → t.readU64 a = s.readU64 a := fun h1 h2 =>
    readU64_congr fun j hj => h.mem _ (by
      have hj' : j.toNat < 8 := UInt64.lt_iff_toNat_lt.mp hj
      simp only [From, UInt64.toNat_add]; omega)
  refine ⟨(r8 (Nat.le_refl _) (by omega)).trans i.cursor, (r8 ?_ ?_).trans i.limit, i.here, i.top, fun y h1 h2 => ?_, i.ready.after (a := 0) (b := 0) h,
    i.below, i.above, i.small, i.cells.to fun e m => r8 ?_ ?_⟩
  any_goals have := i.small e m; have := e.1.toNat_lt
  any_goals try simp only [UInt64.toNat_add, UInt64.reduceToNat]
  any_goals omega
  · have := i.here.1
    exact (h.mem y (by simp only [From]; omega)).trans (i.bytes y h1 h2)

/-- `m` starts with the reader at `c` and the cells `L`; where it succeeds, `Q` holds of its value, of the reader's place and of the cells. -/
def Fills (S : SvmState) (r rec stop c : Ptr) (L : Filled) (m : SolanaM α) (Q : α → Ptr → Filled → Prop) : Prop :=
  ∀ s v t, Filling S r rec stop c L s → m s = .ok v t → ∃ c' L', Filling S r rec stop c' L' t ∧ Q v c' L'

variable {Q : α → Ptr → Filled → Prop}

theorem Fills.bind {m : SolanaM α} {f : α → SolanaM β} {Q : β → Ptr → Filled → Prop}
    (h : Fills S r rec stop c L m fun x c' L' => Fills S r rec stop c' L' (f x) Q) : Fills S r rec stop c L (m >>= f) Q := by
  intro s v t i e
  obtain ⟨x, u, e1, e2⟩ := bind_iff.mp e
  obtain ⟨_, _, i, h⟩ := h s x u i e1
  exact h u v t i e2
theorem Fills.pure {x : α} (h : Q x c L) : Fills S r rec stop c L (Pure.pure x) Q := by
  intro s v t i e
  obtain ⟨rfl, rfl⟩ := pure_iff.mp e
  exact ⟨c, L, i, h⟩
theorem Fills.ite {b : Prop} [Decidable b] {m k : SolanaM α} (h : b → Fills S r rec stop c L m Q) (h' : ¬b → Fills S r rec stop c L k Q) :
    Fills S r rec stop c L (if b then m else k) Q := by
  split
  · exact h ‹_›
  · exact h' ‹_›
theorem Fills.require {b : Bool} {Q : Unit → Ptr → Filled → Prop} (h : b = true → Q () c L) : Fills S r rec stop c L (SolanaM.require b err) Q := by
  intro s v t i e
  obtain ⟨hb, rfl⟩ := require_iff.mp e
  exact ⟨c, L, i, h hb⟩
/-- A statement that keeps what is above the reader. -/
theorem Fills.kept {m : SolanaM α} (h : Keeps (From r) 0 m) (q : ∀ x, Q x c L) : Fills S r rec stop c L m Q :=
  fun s v t i e => ⟨c, L, i.kept (h s v t i.ready e), q v⟩

/-- The reader passes `n` bytes. -/
theorem rdBytes_fills (i : Filling S r rec stop c L s) (e : rdBytes r n err s = .ok v t) :
    v = c ∧ Filling S r rec stop (c + n) L t ∧ c.toNat + n.toNat ≤ stop.toNat ∧ ∀ y, c.toNat ≤ y.toNat → y.toNat < stop.toNat → t.mem y = S.mem y := by
  unfold rdBytes at e
  simp only [bind_iff, loadU64_iff, storeU64_iff, require_iff, pure_iff, UInt64.add_zero, Bool.and_eq_true, decide_eq_true_eq] at e
  obtain ⟨_, _, ⟨rfl, rfl⟩, _, _, ⟨rfl, rfl⟩, _, _, ⟨⟨h1, h2⟩, rfl⟩, _, _, rfl, rfl, rfl⟩ := e
  rename_i s _
  rw [i.cursor, i.limit] at h1 h2
  rw [i.cursor]
  have hr := i.below; have ha := i.above; have hl := i.here.1; have ht := i.top
  have := c.toNat_lt; have := n.toNat_lt; have := r.toNat_lt
  rw [UInt64.le_iff_toNat_le] at h1
  rw [UInt64.le_iff_toNat_le, UInt64.toNat_sub_of_le _ _ (UInt64.le_iff_toNat_le.mpr h1)] at h2
  have hc : (c + n).toNat = c.toNat + n.toNat := by rw [UInt64.toNat_add]; omega
  have bytes : ∀ y, c.toNat ≤ y.toNat → y.toNat < stop.toNat → (s.writeU64 r (c + n)).mem y = S.mem y := fun y h3 h4 => by
    rw [mem_writeU64_out (by have := y.toNat_lt; simp only [UInt64.toNat_sub]; omega)]
    exact i.bytes y h3 h4
  have out : ∀ {a : Ptr}, r.toNat + 8 ≤ a.toNat → a.toNat + 8 ≤ 2 ^ 64 → (s.writeU64 r (c + n)).readU64 a = s.readU64 a := fun h3 h4 =>
    u64_u64 fun j hj => by have := j.toNat_lt; simp only [UInt64.toNat_sub, UInt64.toNat_add]; omega
  refine ⟨rfl, ⟨u64_same, (out ?_ ?_).trans i.limit, ⟨by omega, by omega⟩, i.top, fun y h3 h4 => bytes y (by omega) h4,
    ⟨i.ready.room, i.ready.above, i.ready.created, i.ready.found⟩, i.below, i.above, i.small, i.cells.to fun e m => out ?_ ?_⟩, by omega, bytes⟩
  any_goals have := i.small e m; have := e.1.toNat_lt
  all_goals simp only [UInt64.toNat_add, UInt64.reduceToNat]; omega

theorem Fills.bytes {Q : Ptr → Ptr → Filled → Prop} (e : c + n = c') (h : Input c → Q c c' L) : Fills S r rec stop c L (rdBytes r n err) Q := by
  intro s v t i e'
  subst e
  obtain ⟨rfl, i', _⟩ := rdBytes_fills i e'
  exact ⟨_, _, i', h i.here⟩

/-- What a read of `m` bytes at `c` gives is that of the last state. -/
theorem same_bytes {m : Nat} (hc : 0x400000000 ≤ c.toNat) (h : ∀ y, c.toNat ≤ y.toNat → y.toNat < stop.toNat → t.mem y = S.mem y)
    (l : c.toNat + m ≤ stop.toNat) (ht : stop.toNat ≤ 0x500000000) {j : UInt64} (hj : j.toNat < m) : t.mem (c + j) = S.mem (c + j) := by
  have := j.toNat_lt
  exact h _ (by simp only [UInt64.toNat_add]; omega) (by simp only [UInt64.toNat_add]; omega)

theorem Fills.u64 {Q : UInt64 → Ptr → Filled → Prop} (e : c + 8 = c') (h : Q (S.readU64 c) c' L) : Fills S r rec stop c L (rdU64 r err) Q := by
  intro s v t i e'
  subst e
  unfold rdU64 at e'
  simp only [bind_iff, loadU64_iff, UInt64.add_zero] at e'
  obtain ⟨_, _, e', rfl, rfl⟩ := e'
  obtain ⟨rfl, i', l, b⟩ := rdBytes_fills i e'
  refine ⟨_, _, i', ?_⟩
  rwa [readU64_congr fun j hj => same_bytes (m := 8) i.here.1 b l i.top (UInt64.lt_iff_toNat_lt.mp hj)]
theorem Fills.u32 {Q : UInt64 → Ptr → Filled → Prop} (e : c + 4 = c') (h : Q (S.readU32 c).toUInt64 c' L) : Fills S r rec stop c L (rdU32 r err) Q := by
  intro s v t i e'
  subst e
  unfold rdU32 at e'
  simp only [bind_iff, loadU32_iff, pure_iff, UInt64.add_zero] at e'
  obtain ⟨_, _, e', _, _, ⟨rfl, rfl⟩, rfl, rfl⟩ := e'
  obtain ⟨rfl, i', l, b⟩ := rdBytes_fills i e'
  refine ⟨_, _, i', ?_⟩
  have h' := fun j hj => same_bytes (m := 4) (j := j) i.here.1 b l i.top hj
  have h0 := h' 0 (by decide)
  rw [UInt64.add_zero] at h0
  unfold SvmState.readU32 at h ⊢
  rwa [h0, h' 1 (by decide), h' 2 (by decide), h' 3 (by decide)]
theorem Fills.u16 {Q : UInt64 → Ptr → Filled → Prop} (e : c + 2 = c') (h : Q (S.readU16 c).toUInt64 c' L) : Fills S r rec stop c L (rdU16 r err) Q := by
  intro s v t i e'
  subst e
  unfold rdU16 at e'
  simp only [bind_iff, pure_iff] at e'
  obtain ⟨_, _, e', _, _, e1, rfl, rfl⟩ := e'
  obtain ⟨rfl, rfl⟩ := ok_iff.mp e1
  obtain ⟨rfl, i', l, b⟩ := rdBytes_fills i e'
  refine ⟨_, _, i', ?_⟩
  have h' := fun j hj => same_bytes (m := 2) (j := j) i.here.1 b l i.top hj
  have h0 := h' 0 (by decide)
  rw [UInt64.add_zero] at h0
  unfold SvmState.readU16 at h ⊢
  rw [UInt64.add_zero]
  rwa [h0, h' 1 (by decide)]
theorem Fills.u8 {Q : UInt8 → Ptr → Filled → Prop} (e : c + 1 = c') (h : Q (S.readU8 c) c' L) : Fills S r rec stop c L (rdU8 r err) Q := by
  intro s v t i e'
  subst e
  unfold rdU8 at e'
  simp only [bind_iff, loadU8_iff, UInt64.add_zero] at e'
  obtain ⟨_, _, e', rfl, rfl⟩ := e'
  obtain ⟨rfl, i', l, b⟩ := rdBytes_fills i e'
  have h0 := same_bytes (m := 1) (j := 0) i.here.1 b l i.top (by decide)
  rw [UInt64.add_zero] at h0
  exact ⟨_, _, i', by unfold SvmState.readU8 at h ⊢; rwa [h0]⟩
theorem Fills.bool {Q : Bool → Ptr → Filled → Prop} (e : c + 1 = c') (h : S.readU8 c ≤ 1 → Q (S.readU8 c == 1) c' L) :
    Fills S r rec stop c L (rdBool r err) Q :=
  .bind (.u8 e (.bind (.require fun hb => .pure (h (by simpa using hb)))))

/-- A cell of the record is written. -/
theorem Fills.store {Q : Unit → Ptr → Filled → Prop} (hk : p + o = rec + k) (hc : (Nat.ble (k.toNat + 8) 32768 && clear k.toNat 8 (L.map (·.1))) = true)
    (h : Q () c ((k, v) :: L)) : Fills S r rec stop c L (storeU64 p o v) Q := by
  intro s x t i e
  obtain rfl := storeU64_iff.mp e
  rw [hk]
  rw [Bool.and_eq_true, Nat.ble_eq] at hc
  have hk' := hc.1
  have hc' := (clear_iff hc.2).2
  have hr := i.below; have ha := i.above; have hl := i.here.1; have := k.toNat_lt; have := r.toNat_lt; have := rec.toNat_lt
  have low : (s.writeU64 (rec + k) v).readU64 r = s.readU64 r ∧ (s.writeU64 (rec + k) v).readU64 (r + 8) = s.readU64 (r + 8) := by
    constructor <;> refine u64_u64 fun j hj => ?_ <;> have := j.toNat_lt <;> simp only [UInt64.toNat_sub, UInt64.toNat_add, UInt64.reduceToNat] <;> omega
  refine ⟨c, (k, v) :: L, ⟨low.1.trans i.cursor, low.2.trans i.limit, i.here, i.top, fun y h1 h2 => ?_,
    ⟨i.ready.room, i.ready.above, i.ready.created, i.ready.found⟩, i.below, i.above, ?_, u64_same, i.cells.to fun e m => u64_u64 fun j hj => ?_⟩, h⟩
  · rw [mem_writeU64_out (by have := y.toNat_lt; simp only [UInt64.toNat_sub, UInt64.toNat_add]; omega)]
    exact i.bytes y h1 h2
  · rintro e (_ | ⟨_, m⟩)
    · exact hk'
    · exact i.small e m
  · have := i.small e m; have := e.1.toNat_lt; have := j.toNat_lt
    have := (hc' e.1 (List.mem_map_of_mem m)).2
    simp only [UInt64.toNat_sub, UInt64.toNat_add]; omega
/-- A cell of the record is written again, with the value it has. -/
theorem Fills.again {Q : Unit → Ptr → Filled → Prop} (hk : p + o = rec + k) (hm : (k, v) ∈ L)
    (hc : (L.all fun e => Nat.beq e.1.toNat k.toNat || Nat.ble (e.1.toNat + 8) k.toNat || Nat.ble (k.toNat + 8) e.1.toNat) = true) (h : Q () c L) :
    Fills S r rec stop c L (storeU64 p o v) Q := by
  intro s x t i e
  obtain rfl := storeU64_iff.mp e
  rw [hk]
  have hk' : k.toNat + 8 ≤ 32768 := i.small _ hm
  have hr := i.below; have ha := i.above; have hl := i.here.1; have := k.toNat_lt; have := r.toNat_lt; have := rec.toNat_lt
  have low : (s.writeU64 (rec + k) v).readU64 r = s.readU64 r ∧ (s.writeU64 (rec + k) v).readU64 (r + 8) = s.readU64 (r + 8) := by
    constructor <;> refine u64_u64 fun j hj => ?_ <;> have := j.toNat_lt <;> simp only [UInt64.toNat_sub, UInt64.toNat_add, UInt64.reduceToNat] <;> omega
  refine ⟨c, L, ⟨low.1.trans i.cursor, low.2.trans i.limit, i.here, i.top, fun y h1 h2 => ?_,
    ⟨i.ready.room, i.ready.above, i.ready.created, i.ready.found⟩, i.below, i.above, i.small, i.cells.to fun e m => ?_⟩, h⟩
  · rw [mem_writeU64_out (by have := y.toNat_lt; simp only [UInt64.toNat_sub, UInt64.toNat_add]; omega)]
    exact i.bytes y h1 h2
  · have hc' := List.all_eq_true.mp hc e m
    simp only [Bool.or_eq_true, Nat.beq_eq, Nat.ble_eq] at hc'
    have := i.small e m; have := e.1.toNat_lt
    by_cases h' : e.1.toNat = k.toNat
    · rw [UInt64.toNat_inj.mp h', u64_same, i.cells.at hm]
    · refine u64_u64 fun j hj => ?_
      have := j.toNat_lt
      simp only [UInt64.toNat_sub, UInt64.toNat_add]; omega
/-- A cell of the record is read. -/
theorem Fills.cell {Q : UInt64 → Ptr → Filled → Prop} (hk : p + o = rec + k) (hm : (k, v) ∈ L) (h : Q v c L) :
    Fills S r rec stop c L (loadU64 p o) Q := by
  intro s x t i e
  obtain ⟨rfl, rfl⟩ := loadU64_iff.mp e
  rw [hk, i.cells.at hm]
  exact ⟨c, L, i, h⟩
/-- Where the reader is. -/
theorem Fills.place {Q : UInt64 → Ptr → Filled → Prop} (h : Input c → Q c c L) : Fills S r rec stop c L (loadU64 r 0) Q := by
  intro s x t i e
  obtain ⟨rfl, rfl⟩ := loadU64_iff.mp e
  rw [UInt64.add_zero, i.cursor]
  exact ⟨c, L, i, h i.here⟩

/-! ### Values of a size the data gives -/

theorem Fills.mono {m : SolanaM α} {Q' : α → Ptr → Filled → Prop} (h : Fills S r rec stop c L m Q') (q : ∀ v c' L', Q' v c' L' → Q v c' L') :
    Fills S r rec stop c L m Q := fun s v t i e => let ⟨c', L', i', h'⟩ := h s v t i e; ⟨c', L', i', q v c' L' h'⟩

/-- A loop that checks values and passes them: the reader ends further. -/
def Passes (m : Ptr → SolanaM Unit) : Prop := ∀ S r rec stop c L, Fills S r rec stop c L (m r) fun _ _ L' => L' = L

theorem Fills.pass {Q : Unit → Ptr → Filled → Prop} {m : Ptr → SolanaM Unit} (hm : Passes m) (h : ∀ c', Q () c' L) :
    Fills S r rec stop c L (m r) Q := (hm S r rec stop c L).mono fun _ c' _ e => e ▸ h c'

theorem rdBools_fills : Fills S r rec stop c L (rdBools r err n) fun _ c' L' => c' = c + n ∧ L' = L := by
  induction n using rdBools.induct generalizing c with
  | case1 => unfold rdBools; rw [dite_eq_left rfl]; exact .pure ⟨(UInt64.add_zero c).symm, rfl⟩
  | case2 n hn ih =>
    unfold rdBools; rw [dite_eq_right hn]
    refine .bind (.bool rfl fun _ => ih.mono fun _ c' _ h => ⟨h.1.trans ?_, h.2⟩)
    rw [UInt64.add_assoc, UInt64.add_comm 1, UInt64.sub_add_cancel]
theorem Fills.bools {Q : Unit → Ptr → Filled → Prop} (h : Q () (c + n) L) : Fills S r rec stop c L (rdBools r err n) Q :=
  rdBools_fills.mono fun _ _ _ e => e.1 ▸ e.2 ▸ h

/-- A string: where its bytes are, and how many. -/
theorem Fills.string {Q : Unit → Ptr → Filled → Prop} (hk : p = rec + k) (hk' : p + 8 = rec + o)
    (hc : (Nat.ble (k.toNat + 8) 32768 && clear k.toNat 8 (L.map (·.1))) = true)
    (hc' : (Nat.ble (o.toNat + 8) 32768 && clear o.toNat 8 (k :: L.map (·.1))) = true) (e : c + 4 = c')
    (h : Input c' → Q () (c' + (S.readU32 c).toUInt64) ((o, (S.readU32 c).toUInt64) :: (k, c') :: L)) :
    Fills S r rec stop c L (rdString r p err) Q := by
  unfold rdString
  refine .bind (.u32 e (.bind (.bytes rfl fun hi => .bind (.kept Sol2Lean.utf8Loop.keeps fun _ => .bind (.require fun _ => ?_)))))
  exact .bind (.store ((UInt64.add_zero p).trans hk) hc (.store hk' hc' (h hi)))

/-! ### The record of a type, and of an account -/

/-- Each of these cells is the tag of an `Option`; when it is 1, the cell after it points to the input. -/
def PointsIf (s : SvmState) (ctx : Ptr) : List UInt64 → Prop
  | [] => True
  | k :: ks => (s.readU64 (ctx + k) = 1 → Input (s.readU64 (ctx + (k + 8)))) ∧ PointsIf s ctx ks

/-- `load` fills a record with the value at the reader's place: `Read` says how, `K` are the cells it writes, those of `P` point to the data,
    and what follows those of `O` when they are 1. -/
def Loads (load : Ptr → Ptr → UInt64 → SolanaM Unit) (Read : SvmState → Ptr → Ptr → Prop) (K P O : List UInt64) : Prop :=
  ∀ S r rec stop c err, Fills S r rec stop c [] (load r rec err) fun _ _ L => (L.all fun e => among e.1 K) = true ∧ (Cells S rec L → Read S c rec ∧ Points S rec P ∧ PointsIf S rec O)

/-- What an account takes of the input: its header, its data, the room to grow. -/
def reach (S : SvmState) (a : Ptr) : Nat := a.toNat + 88 + (S.readU64 (a + ABI.accDataLenOffset)).toNat + 10240

/-- `a` is an account of the input region. -/
def Fits (S : SvmState) (a : Ptr) : Prop := 0x400000000 ≤ a.toNat ∧ reach S a ≤ 0x500000000

/-- `load` fills a record with the data of an account, after the `d` bytes of its discriminator. -/
def LoadsAccount (load : AccountView → Ptr → SolanaM Unit) (Read : SvmState → Ptr → Ptr → Prop) (d : UInt64) (K P O : List UInt64) : Prop :=
  ∀ S a rec s v t, Fits S a → Ready (From s.stackSp) 24 s → s.stackSp.toNat ≤ rec.toNat → rec.toNat + 32768 ≤ 0x400000000 →
    (∀ i : UInt64, 80 ≤ i.toNat → a.toNat + i.toNat < reach S a → s.mem (a + i) = S.mem (a + i)) → load a rec s = .ok v t →
    (∀ k ∈ K, S.readU64 (rec + k) = t.readU64 (rec + k)) → Read S (AccountView.dataPtr a + d) rec ∧ Points S rec P ∧ PointsIf S rec O

theorem Loads.account {load : Ptr → Ptr → UInt64 → SolanaM Unit} {Read : SvmState → Ptr → Ptr → Prop} {K P O : List UInt64} {d err : UInt64}
    (h : Loads load Read K P O) (hd : d.toNat ≤ 10000) :
    LoadsAccount (fun acc rec => do
      let r ← stackAlloc 24
      let dp := AccountView.dataPtr acc
      rdInit r (dp + d) (dp + (← AccountView.dataLen acc))
      load r rec err) Read d K P O := by
  intro S a rec s v t fit ready low high same e after
  dsimp only at e
  simp only [bind_iff, AccountView.dataLen, rdInit, storeU64_iff, UInt64.add_zero] at e
  obtain ⟨r, s1, e1, _, _, e2, _, _, ⟨_, _, rfl, rfl⟩, e⟩ := e
  obtain ⟨rfl, rfl⟩ := stackAlloc_iff.mp e1
  obtain ⟨rfl, rfl⟩ := ok_iff.mp e2
  rw [show ((24 + 7 : UInt64) &&& 0xFFFFFFFFFFFFFFF8) = 24 from rfl] at e
  have hr := ready.room
  have hf := fit.1; have hf' := fit.2
  unfold reach at hf' same
  have h80 : ABI.accDataLenOffset.toNat = 80 := rfl
  have h88 : ABI.accDataOffset.toNat = 88 := rfl
  have sp : (s.stackSp - 24).toNat = s.stackSp.toNat - 24 := UInt64.toNat_sub_of_le _ _ (UInt64.le_iff_toNat_le.mpr hr)
  have len : (took s 24).readU64 (a + ABI.accDataLenOffset) = S.readU64 (a + ABI.accDataLenOffset) := readU64_congr fun j hj => by
    have hj' : j.toNat < 8 := UInt64.lt_iff_toNat_lt.mp hj
    rw [UInt64.add_assoc]
    exact same _ (by simp only [UInt64.toNat_add]; omega) (by simp only [UInt64.toNat_add]; omega)
  rw [len] at e
  generalize hl : S.readU64 (a + ABI.accDataLenOffset) = l at *
  have := a.toNat_lt; have := l.toNat_lt; have := d.toNat_lt; have := s.stackSp.toNat_lt; have := rec.toNat_lt
  have hd' : (AccountView.dataPtr a + d).toNat = a.toNat + 88 + d.toNat := by simp only [AccountView.dataPtr, UInt64.toNat_add]; omega
  have hs' : (AccountView.dataPtr a + l).toNat = a.toNat + 88 + l.toNat := by simp only [AccountView.dataPtr, UInt64.toNat_add]; omega
  generalize h2 : ((took s 24).writeU64 (s.stackSp - 24) (AccountView.dataPtr a + d)).writeU64 (s.stackSp - 24 + 8) (AccountView.dataPtr a + l) = s2 at e
  have out : ∀ y : UInt64, 0x400000000 ≤ y.toNat → s2.mem y = s.mem y := fun y hy => by
    have := y.toNat_lt
    rw [← h2, mem_writeU64_out (by rw [UInt64.toNat_sub, UInt64.toNat_add, sp]; simp only [UInt64.reduceToNat]; omega),
      mem_writeU64_out (by rw [UInt64.toNat_sub, sp]; omega)]
    rfl
  have ready' : Ready (From (s.stackSp - 24)) 0 s2 := by
    subst h2
    exact ⟨Nat.zero_le _, fun _ hy => by rw [u64_sp, u64_sp, took_sp]; exact hy, ready.created, ready.found⟩
  have cursor : s2.readU64 (s.stackSp - 24) = AccountView.dataPtr a + d := by
    rw [← h2, u64_u64 fun j hj => by have := j.toNat_lt; rw [UInt64.toNat_sub, UInt64.toNat_add, UInt64.toNat_add, sp]; simp only [UInt64.reduceToNat]; omega]
    exact u64_same
  have limit : s2.readU64 (s.stackSp - 24 + 8) = AccountView.dataPtr a + l := by rw [← h2]; exact u64_same
  have bytes : ∀ y, (AccountView.dataPtr a + d).toNat ≤ y.toNat → y.toNat < (AccountView.dataPtr a + l).toNat → s2.mem y = S.mem y := fun y h1 h2 => by
    rw [out y (by omega)]
    have := y.toNat_lt
    have e : y = a + (y - a) := by rw [UInt64.add_comm, UInt64.sub_add_cancel]
    have : (y - a).toNat = y.toNat - a.toNat := UInt64.toNat_sub_of_le _ _ (UInt64.le_iff_toNat_le.mpr (by omega))
    rw [e]
    exact same _ (by omega) (by omega)
  obtain ⟨_, L, i, hk, q⟩ := h S (s.stackSp - 24) rec (AccountView.dataPtr a + l) (AccountView.dataPtr a + d) err s2 v t
    ⟨cursor, limit, ⟨by omega, by omega⟩, by omega, bytes, ready', by omega, high, nofun, trivial⟩ e
  exact q (i.cells.to fun e m => after _ (among_iff (List.all_eq_true.mp hk e m)))

/-! ### `loads` -/

theorem sum_step {x rec a b c : UInt64} (h : x = rec + a) (e : a + b = c) : x + b = rec + c := by
  subst h; subst e; exact UInt64.add_assoc rec a b

theorem one_times (c n : UInt64) : c + 1 * n = c + n := by rw [UInt64.one_mul]

theorem tag_one (x : UInt8) : (x.toUInt64 = 1) = ((x == 1) = true) := by
  rw [beq_iff_eq, show (1 : UInt64) = (1 : UInt8).toUInt64 from rfl, UInt8.toUInt64_inj]
theorem up_to (a b : UInt64) : a + (b - a) = b := by rw [UInt64.add_comm, UInt64.sub_add_cancel]

open Lean Meta in
/-- The value of a literal. -/
def literal? (e : Expr) : Option Nat := if e.isAppOfArity ``OfNat.ofNat 3 then (e.getArg! 1).rawNatLit? else none

open Lean Meta in
/-- `e` as `base + k`, for the literals it adds to `base`: `k`, and the proof. -/
partial def offset (base e : Expr) : MetaM (Nat × Expr) := do
  let some b := if e.isAppOfArity ``HAdd.hAdd 6 then literal? (e.getArg! 5) else none | throwError "loads: {e} is not a cell of {base}"
  let x := e.getArg! 4
  if x == base then return (b, ← mkEqRefl e)
  let (a, h) ← offset base x
  let c ← mkNumeral (mkConst ``UInt64) (a + b)
  return (a + b, ← mkAppOptM ``sum_step #[x, base, none, e.getArg! 5, c, h, ← mkEqRefl c])

open Lean Meta in
/-- The place `n` bytes after `c`, with the literals at its end added up, and the proof. -/
def after (c n : Expr) : MetaM Expr := do
  if let (some a, some b) := (if c.isAppOfArity ``HAdd.hAdd 6 then literal? (c.getArg! 5) else none, literal? n) then
    let k ← mkNumeral (mkConst ``UInt64) (a + b)
    return ← mkAppOptM ``sum_step #[c, c.getArg! 4, none, n, k, ← mkEqRefl c, ← mkEqRefl k]
  if n.isAppOfArity ``HMul.hMul 6 && literal? (n.getArg! 4) == some 1 then return ← mkAppM ``one_times #[c, n.getArg! 5]
  mkEqRefl (← mkAdd c n)

open Lean Meta Elab Tactic in
/-- One goal of `loads`: `Fills S r rec stop c L m Q`. -/
partial def runLoads (g : MVarId) : TacticM (List MVarId) := g.withContext do
  let t := (← instantiateMVars (← g.getType)).consumeMData.headBeta
  if t.isForall then
    let (_, g) ← g.intros
    return ← runLoads g
  unless t.isAppOfArity ``Fills 9 do return [← g.change t]
  let args := t.getAppArgs
  let (r, rec, c, L) := (args[2]!, args[3]!, args[5]!, args[6]!)
  let m := args[7]!.consumeMData.headBeta
  let g ← g.change (mkAppN t.getAppFn (args.set! 7 m))
  let use (rule : Term) : TacticM (List MVarId) := do
    let mut left := []
    for g in ← g.apply (← elabTermForApply rule) do
      unless ← g.isAssigned do
        let t := (← instantiateMVars (← g.getType)).consumeMData.headBeta
        unless ← isProp t do continue
        if t.isAppOf ``Membership.mem then
          left := left ++ (← evalTacticAt (← `(tactic| (show List.Mem _ _; repeat first | with_reducible exact .head _ | apply List.Mem.tail))) g)
        else if t.isAppOf ``Eq then left := left ++ (← evalTacticAt (← `(tactic| rfl)) g)
        else left := left ++ (← runLoads g)
    return left
  let next (n : Expr) : TacticM Term := do Term.exprToSyntax (← after c n)
  let bytes (n : Nat) : TacticM Term := do next (← mkNumeral (mkConst ``UInt64) n)
  let cell (p o : Expr) : TacticM (Nat × Term) := do
    let (k, h) ← offset rec (← mkAdd p o)
    return (k, ← Term.exprToSyntax h)
  let written (k : Nat) : Bool := (L.find? fun e => e.isAppOfArity ``Prod.mk 4 && literal? (e.getArg! 2) == some k).isSome
  match m with
  | .letE _ _ v b _ => runLoads (← g.change (mkAppN t.getAppFn (args.set! 7 (b.instantiate1 v))))
  | _ =>
    let a := m.getAppArgs
    match m.getAppFn.constName? with
    | some ``Bind.bind => use (← `(Fills.bind))
    | some ``Pure.pure => use (← `(Fills.pure))
    | some ``ite => use (← `(Fills.ite))
    | some ``SolanaM.require => use (← `(Fills.require))
    | some ``rdBytes => use (← `(Fills.bytes $(← next a[1]!)))
    | some ``rdU64 => use (← `(Fills.u64 $(← bytes 8)))
    | some ``rdU32 => use (← `(Fills.u32 $(← bytes 4)))
    | some ``rdU16 => use (← `(Fills.u16 $(← bytes 2)))
    | some ``rdU8 => use (← `(Fills.u8 $(← bytes 1)))
    | some ``rdBool => use (← `(Fills.bool $(← bytes 1)))
    | some ``rdBools => use (← `(Fills.bools))
    | some ``rdString =>
      let (_, h) ← cell (a[1]!.getArg! 4) (a[1]!.getArg! 5)
      let (_, h') ← cell a[1]! (← mkNumeral (mkConst ``UInt64) 8)
      use (← `(Fills.string $h $h' rfl rfl $(← bytes 4)))
    | some ``storeU64 =>
      let (k, h) ← cell a[0]! a[1]!
      if written k then use (← `(Fills.again $h)) else use (← `(Fills.store $h))
    | some ``loadU64 => if a[0]! == r then use (← `(Fills.place)) else use (← `(Fills.cell $((← cell a[0]! a[1]!).2)))
    | some f =>
      if (← getEnv).contains (f ++ `passes) then return ← use (← `(Fills.pass $(mkIdent (f ++ `passes))))
      for h in (← getLCtx).decls.toArray.reverse do
        if let some h := h then
          unless h.isImplementationDetail do
            if let some gs ← observing? (withReducible (g.apply h.toExpr)) then return gs
      let some m' ← unfoldDefinition? m | throwError "loads: `{f}` needs a lemma `{f ++ `passes}`"
      runLoads (← g.change (mkAppN t.getAppFn (args.set! 7 m')))
    | none => throwError "loads: {m}"

open Lean Meta Simp in
/-- `x + a + b` as `x + (a + b)`, for two literals: how `after` writes a place. -/
simproc_decl addLiterals ((_ + _ : UInt64)) := fun e => do
  let c := e.getArg! 4
  unless e.isAppOfArity ``HAdd.hAdd 6 && c.isAppOfArity ``HAdd.hAdd 6 do return .continue
  let (some _, some _) := (literal? (c.getArg! 5), literal? (e.getArg! 5)) | return .continue
  let h ← withDefault (after c (e.getArg! 5))
  let some (_, _, e') := (← inferType h).eq? | return .continue
  return .visit { expr := e', proof? := h }

open Lean Elab Tactic in
elab "run_loads" : tactic => do replaceMainGoal (← runLoads (← getMainGoal))

/-- Proves `Loads f R K P O`. -/
macro "loads" f:ident R:ident : tactic => `(tactic| (
  intro S r rec stop c err
  unfold $f
  run_loads
  all_goals (
    refine ⟨rfl, fun h => ?_⟩
    simp only [Cells, UInt64.one_mul] at h
    simp only [$R:ident, Points, PointsIf, UInt64.reduceAdd, tag_one, addLiterals, up_to, *, ↓reduceIte, true_implies, false_implies, and_true, true_and, and_self])))

theorem _root_.Sol2Lean.skipString.passes {err : UInt64} : Passes fun r => skipString r err := fun S r rec stop c L => by
  unfold skipString
  exact .bind (.u32 rfl (.bind (.bytes rfl fun _ => .bind (.kept Sol2Lean.utf8Loop.keeps fun _ => .require fun _ => rfl))))

/-- `loads` for a loop on its count `n`: where it leaves the reader is not said. -/
macro "passes_all" f:ident n:ident : tactic => do
  let ind := Lean.mkIdent (f.getId ++ `induct)
  `(tactic| (
    intro S r rec stop c L
    induction $n:ident using $ind:ident generalizing c with
    | case1 => unfold $f; dsimp only; rw [dite_eq_left rfl]; exact .pure rfl
    | case2 n hn ih => unfold $f; dsimp only; rw [dite_eq_right hn]; run_loads))

end Sol2Lean.Spec
