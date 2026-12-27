/-
  Sol2Lean.Pda — what a constraint function that derives an address accepts, exactly.

  Such a function writes: its seeds, then the address, on the stack, and the bump `find_program_address` found in the context.
  So its theorem says when it succeeds (`Accepts`), in terms of the state it starts from. The proof reads each write back:
  an address on the stack is `s.stackSp - c`, and a read goes through every write that is apart from it (`Apart`).

  What the theorems take as given:
  - `Placed s ctx`: the free stack, the context and the serialized accounts are three regions, in this order;
  - `Points s ctx cells`: these cells of the context hold pointers to the serialized accounts;
  - `Pda s create find`: the two syscalls are functions of the seeds and of the program.
-/
import Lean
import Sol2Lean.Spec

open LeanSVM

namespace Sol2Lean.Spec

/-! ### Bytes, words and keys -/

/-- Byte `i` of a word. -/
def byteOf (v : UInt64) (i : Nat) : UInt8 := (v >>> UInt64.ofNat (8 * i)).toUInt8

theorem getElem_mod32 (x : BitVec 64) (k : Nat) (h : k < 64) : (x % 4294967296#64)[k] = (decide (k < 32) && x[k]) := by
  have e : x % 4294967296#64 = (x.setWidth 32).setWidth 64 := by
    apply BitVec.eq_of_toNat_eq
    simp
    omega
  rw [e]
  simp only [BitVec.getElem_setWidth, BitVec.getLsbD_setWidth]
  rw [BitVec.getLsbD_eq_getElem h]

theorem byte_readU64 (s : SvmState) (p : UInt64) :
    s.mem p = byteOf (s.readU64 p) 0 ∧ s.mem (p + 1) = byteOf (s.readU64 p) 1 ∧ s.mem (p + 2) = byteOf (s.readU64 p) 2 ∧
    s.mem (p + 3) = byteOf (s.readU64 p) 3 ∧ s.mem (p + 4) = byteOf (s.readU64 p) 4 ∧ s.mem (p + 5) = byteOf (s.readU64 p) 5 ∧
    s.mem (p + 6) = byteOf (s.readU64 p) 6 ∧ s.mem (p + 7) = byteOf (s.readU64 p) 7 := by
  have a : ∀ x y : UInt64, p + x + y = p + (x + y) := fun x y => UInt64.add_assoc p x y
  unfold SvmState.readU64 SvmState.readU32 byteOf
  simp only [a]
  generalize s.mem p = b0
  generalize s.mem (p + 1) = b1
  generalize s.mem (p + 2) = b2
  generalize s.mem (p + 3) = b3
  generalize h4 : s.mem (p + 4) = b4
  have e5 : (4 : UInt64) + 1 = 5 := rfl
  have e6 : (4 : UInt64) + 2 = 6 := rfl
  have e7 : (4 : UInt64) + 3 = 7 := rfl
  rw [e5, e6, e7]
  generalize s.mem (p + 5) = b5
  generalize s.mem (p + 6) = b6
  generalize s.mem (p + 7) = b7
  refine ⟨?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_⟩ <;>
  · apply UInt8.toBitVec_inj.mp
    apply BitVec.eq_of_getLsbD_eq
    intro k hk
    have hk' : k = 0 ∨ k = 1 ∨ k = 2 ∨ k = 3 ∨ k = 4 ∨ k = 5 ∨ k = 6 ∨ k = 7 := by omega
    rcases hk' with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp [getElem_mod32]

/-- Two words are equal when their bytes are. -/
theorem readU64_congr {s t : SvmState} {p q : UInt64} (h : ∀ i : UInt64, i < 8 → s.mem (p + i) = t.mem (q + i)) :
    s.readU64 p = t.readU64 q := by
  have e : ∀ (u : SvmState) (r : UInt64), u.readU64 r = ((u.mem (r + 0)).toUInt32 ||| (u.mem (r + 1)).toUInt32 <<< 8 ||| (u.mem (r + 2)).toUInt32 <<< 16 |||
      (u.mem (r + 3)).toUInt32 <<< 24).toUInt64 ||| ((u.mem (r + 4)).toUInt32 ||| (u.mem (r + 5)).toUInt32 <<< 8 ||| (u.mem (r + 6)).toUInt32 <<< 16 |||
      (u.mem (r + 7)).toUInt32 <<< 24).toUInt64 <<< 32 := by
    intro u r
    unfold SvmState.readU64 SvmState.readU32
    simp only [UInt64.add_assoc, UInt64.add_zero]
    rfl
  rw [e, e]
  rw [h 0 (by decide), h 1 (by decide), h 2 (by decide), h 3 (by decide), h 4 (by decide), h 5 (by decide), h 6 (by decide), h 7 (by decide)]

theorem readBytes8 (s : SvmState) (p : UInt64) : s.readBytes p 8 =
    [s.mem p, s.mem (p + 1), s.mem (p + 2), s.mem (p + 3), s.mem (p + 4), s.mem (p + 5), s.mem (p + 6), s.mem (p + 7)] := by
  simp only [SvmState.readBytes, SvmState.readU8, UInt64.add_assoc]
  rfl

theorem word_iff {s t : SvmState} {p q : UInt64} : s.readU64 p = t.readU64 q ↔ s.readBytes p 8 = t.readBytes q 8 := by
  constructor
  · intro h
    have a := byte_readU64 s p
    have b := byte_readU64 t q
    rw [readBytes8, readBytes8, a.1, a.2.1, a.2.2.1, a.2.2.2.1, a.2.2.2.2.1, a.2.2.2.2.2.1, a.2.2.2.2.2.2.1, a.2.2.2.2.2.2.2,
      b.1, b.2.1, b.2.2.1, b.2.2.2.1, b.2.2.2.2.1, b.2.2.2.2.2.1, b.2.2.2.2.2.2.1, b.2.2.2.2.2.2.2, h]
  · intro h
    rw [readBytes8, readBytes8] at h
    simp only [List.cons.injEq, and_true] at h
    unfold SvmState.readU64 SvmState.readU32
    simp only [UInt64.add_assoc]
    obtain ⟨h0, h1, h2, h3, h4, h5, h6, h7⟩ := h
    have e5 : (4 : UInt64) + 1 = 5 := rfl
    have e6 : (4 : UInt64) + 2 = 6 := rfl
    have e7 : (4 : UInt64) + 3 = 7 := rfl
    rw [e5, e6, e7, h0, h1, h2, h3, h4, h5, h6, h7]

theorem readBytes_add (s : SvmState) (p : UInt64) (m n : Nat) :
    s.readBytes p (m + n) = s.readBytes p m ++ s.readBytes (p + UInt64.ofNat m) n := by
  induction m generalizing p with
  | zero => simp [SvmState.readBytes]
  | succ k ih =>
    rw [Nat.succ_add]
    simp only [SvmState.readBytes, List.cons_append, ih]
    rw [UInt64.add_assoc]
    congr 4
    rw [UInt64.add_comm]
    simp

theorem readBytes_length (s : SvmState) (p : UInt64) (n : Nat) : (s.readBytes p n).length = n := by
  induction n generalizing p with
  | zero => rfl
  | succ k ih => simp [SvmState.readBytes, ih]

/-- A key: 32 bytes. -/
abbrev Key := { l : List UInt8 // l.length = 32 }

/-- The key at `p`. -/
def keyAt (s : SvmState) (p : Ptr) : Key := ⟨s.readBytes p 32, readBytes_length s p 32⟩

/-- `pubkeyEq` compares the 32 bytes. -/
theorem keyEq_iff {s : SvmState} {p q : Ptr} : keyEq s p q ↔ keyAt s p = keyAt s q := by
  have e : ∀ r, s.readBytes r 32 = s.readBytes r 8 ++ (s.readBytes (r + 8) 8 ++ (s.readBytes (r + 16) 8 ++ s.readBytes (r + 24) 8)) := by
    intro r
    rw [show 32 = 8 + (8 + (8 + 8)) from rfl, readBytes_add, readBytes_add, readBytes_add]
    simp only [UInt64.add_assoc]
    rfl
  unfold keyEq
  rw [keyAt, keyAt, Subtype.mk.injEq, e, e, word_iff, word_iff, word_iff, word_iff]
  constructor
  · rintro ⟨a, b, c, d⟩; rw [a, b, c, d]
  · intro h
    have l := fun a b => (readBytes_length s a 8).trans (readBytes_length s b 8).symm
    obtain ⟨a, h⟩ := List.append_inj h (l _ _)
    obtain ⟨b, h⟩ := List.append_inj h (l _ _)
    obtain ⟨c, d⟩ := List.append_inj h (l _ _)
    exact ⟨a, b, c, d⟩

/-! ### Writes that a read does not see -/

theorem sub_add' (a b c : UInt64) : a - (b + c) = a - b - c := by
  apply UInt64.toNat_inj.mp
  have := a.toNat_lt; have := b.toNat_lt; have := c.toNat_lt
  simp only [UInt64.toNat_sub, UInt64.toNat_add]
  omega

/-- The `n` bytes at `a` and the `m` bytes at `y` are apart. -/
def Apart (a : UInt64) (n : Nat) (y : UInt64) (m : Nat) : Prop := ∀ i : UInt64, i.toNat < m → n ≤ (y + i - a).toNat

theorem mem_writeU8_out {t : SvmState} {a y : UInt64} {v : UInt8} (h : 1 ≤ (y - a).toNat) : (t.writeU8 a v).mem y = t.mem y := by
  unfold SvmState.writeU8
  have : (y == a) = false := by
    rw [beq_eq_false_iff_ne]; rintro rfl; simp at h
  simp [this]

theorem mem_writeBytes_out {t : SvmState} {a y : UInt64} {l : List UInt8} (h : l.length ≤ (y - a).toNat) :
    (t.writeBytes a l).mem y = t.mem y := by
  induction l generalizing t a with
  | nil => rfl
  | cons b r ih =>
    simp only [SvmState.writeBytes, List.length_cons] at h ⊢
    have e : (y - (a + 1)).toNat = (y - a).toNat - 1 := by
      have e1 : y - (a + 1) = y - a - 1 := by rw [sub_add']
      rw [e1, UInt64.toNat_sub_of_le]
      · rfl
      · rw [UInt64.le_iff_toNat_le]; simp only [UInt64.reduceToNat]; omega
    rw [ih (by rw [e]; omega), mem_writeU8_out (by omega)]

theorem mem_writeU64_out {t : SvmState} {a y v : UInt64} (h : 8 ≤ (y - a).toNat) : (t.writeU64 a v).mem y = t.mem y := by
  have k : ∀ c : UInt64, c.toNat < 8 → 1 ≤ (y - (a + c)).toNat := by
    intro c hc
    have e1 : y - (a + c) = y - a - c := by rw [sub_add']
    rw [e1, UInt64.toNat_sub_of_le]
    · omega
    · rw [UInt64.le_iff_toNat_le]; omega
  unfold SvmState.writeU64 SvmState.writeU32 SvmState.writeU16
  simp only [UInt64.add_assoc, UInt64.reduceAdd]
  have k0 : 1 ≤ (y - a).toNat := by omega
  rw [mem_writeU8_out (k 7 (by decide)), mem_writeU8_out (k 6 (by decide)), mem_writeU8_out (k 5 (by decide)), mem_writeU8_out (k 4 (by decide)),
    mem_writeU8_out (k 3 (by decide)), mem_writeU8_out (k 2 (by decide)), mem_writeU8_out (k 1 (by decide)), mem_writeU8_out k0]

theorem readBytes_congr {s t : SvmState} {p : UInt64} {n : Nat} (hn : n < 2 ^ 64) (h : ∀ i : UInt64, i.toNat < n → s.mem (p + i) = t.mem (p + i)) :
    s.readBytes p n = t.readBytes p n := by
  induction n generalizing p with
  | zero => rfl
  | succ k ih =>
    simp only [SvmState.readBytes, SvmState.readU8]
    have h0 := h 0 (by simp)
    simp only [UInt64.add_zero] at h0
    rw [h0, ih (by omega)]
    intro i hi
    have := h (1 + i) (by rw [UInt64.toNat_add]; simp only [UInt64.reduceToNat]; omega)
    rwa [← UInt64.add_assoc] at this

/-- The pointers of an instruction as lean-svm lays them out: the free stack below `s.stackSp`, the context above it, the
    serialized accounts and the instruction's data further up. -/
structure Placed (s : SvmState) (ctx : Ptr) : Prop where
  room : 65536 ≤ s.stackSp.toNat
  above : s.stackSp.toNat ≤ ctx.toNat
  below : ctx.toNat + 65536 ≤ 0x400000000

/-- `p` points into the input region: an account, its data, the instruction's data. -/
def Input (p : Ptr) : Prop := 0x400000000 ≤ p.toNat ∧ p.toNat + 65536 ≤ 2 ^ 64

/-- These cells of the context hold pointers into the input region. -/
def Points (s : SvmState) (ctx : Ptr) : List UInt64 → Prop
  | [] => True
  | k :: ks => Input (s.readU64 (ctx + k)) ∧ Points s ctx ks

/-- Two buffers of the stack. -/
theorem apart_stack {x c c' : UInt64} {n m : Nat} (h : n ≤ (c - c').toNat ∧ (c - c').toNat + m ≤ 2 ^ 64) : Apart (x - c) n (x - c') m := by
  intro i hi
  have := x.toNat_lt; have := c.toNat_lt; have := c'.toNat_lt; have := i.toNat_lt
  simp only [UInt64.toNat_sub, UInt64.toNat_add] at h ⊢
  omega

/-- Two cells of the context. -/
theorem apart_cells {x k k' : UInt64} {n m : Nat} (h : n ≤ (k' - k).toNat ∧ (k' - k).toNat + m ≤ 2 ^ 64) : Apart (x + k) n (x + k') m := by
  intro i hi
  have := x.toNat_lt; have := k.toNat_lt; have := k'.toNat_lt; have := i.toNat_lt
  simp only [UInt64.toNat_sub, UInt64.toNat_add] at h ⊢
  omega

/-- A buffer of the stack is below the context. -/
theorem apart_ctx {s : SvmState} {ctx c k : UInt64} {n m : Nat} (p : Placed s ctx) (h : n ≤ c.toNat ∧ c.toNat ≤ 65536 ∧ k.toNat + m ≤ 65536) :
    Apart (s.stackSp - c) n (ctx + k) m := by
  intro i hi
  have ⟨a, b, d⟩ := p
  have := s.stackSp.toNat_lt; have := ctx.toNat_lt; have := k.toNat_lt; have := i.toNat_lt; have := c.toNat_lt
  simp only [UInt64.toNat_sub, UInt64.toNat_add]
  omega

/-- The context is above the free stack. -/
theorem apart_ctx' {s : SvmState} {ctx c k : UInt64} {n m : Nat} (p : Placed s ctx) (h : m ≤ c.toNat ∧ c.toNat ≤ 65536 ∧ k.toNat + n ≤ 65536) :
    Apart (ctx + k) n (s.stackSp - c) m := by
  intro i hi
  have ⟨a, b, d⟩ := p
  have := s.stackSp.toNat_lt; have := ctx.toNat_lt; have := k.toNat_lt; have := i.toNat_lt; have := c.toNat_lt
  simp only [UInt64.toNat_sub, UInt64.toNat_add]
  omega

theorem apart_input {s : SvmState} {ctx p c k : UInt64} {n m : Nat} (q : Placed s ctx) (hp : Input p)
    (h : n ≤ c.toNat ∧ c.toNat ≤ 65536 ∧ k.toNat + m ≤ 65536) : Apart (s.stackSp - c) n (p + k) m := by
  intro i hi
  have ⟨a, b, d⟩ := q
  have ⟨e, f⟩ := hp
  have := s.stackSp.toNat_lt; have := ctx.toNat_lt; have := k.toNat_lt; have := i.toNat_lt; have := c.toNat_lt; have := p.toNat_lt
  simp only [UInt64.toNat_sub, UInt64.toNat_add]
  omega

theorem apart_ctx_input {s : SvmState} {ctx p k k' : UInt64} {n m : Nat} (q : Placed s ctx) (hp : Input p)
    (h : k.toNat + n ≤ 65536 ∧ k'.toNat + m ≤ 65536) : Apart (ctx + k) n (p + k') m := by
  intro i hi
  have ⟨a, b, d⟩ := q
  have ⟨e, f⟩ := hp
  have := s.stackSp.toNat_lt; have := ctx.toNat_lt; have := k.toNat_lt; have := i.toNat_lt; have := k'.toNat_lt; have := p.toNat_lt
  simp only [UInt64.toNat_sub, UInt64.toNat_add]
  omega

theorem Apart.at_zero {a p : UInt64} {n m : Nat} (h : Apart a n (p + 0) m) : Apart a n p m := by simpa using h

/-! ### Reads through writes -/

theorem u64_u64 {t : SvmState} {a y v : UInt64} (h : Apart a 8 y 8) : (t.writeU64 a v).readU64 y = t.readU64 y :=
  readU64_congr fun i hi => mem_writeU64_out (h i (UInt64.lt_iff_toNat_lt.mp hi))
theorem u64_u8 {t : SvmState} {a y : UInt64} {v : UInt8} (h : Apart a 1 y 8) : (t.writeU8 a v).readU64 y = t.readU64 y :=
  readU64_congr fun i hi => mem_writeU8_out (h i (UInt64.lt_iff_toNat_lt.mp hi))
theorem u64_key {t : SvmState} {a y : UInt64} {k : Key} (h : Apart a 32 y 8) : (t.writeBytes a k.1).readU64 y = t.readU64 y :=
  readU64_congr fun i hi => mem_writeBytes_out (by rw [k.2]; exact h i (UInt64.lt_iff_toNat_lt.mp hi))
theorem u8_u64 {t : SvmState} {a y v : UInt64} (h : Apart a 8 y 1) : (t.writeU64 a v).readU8 y = t.readU8 y :=
  mem_writeU64_out (by simpa using h 0 (by decide))
theorem u8_u8 {t : SvmState} {a y : UInt64} {v : UInt8} (h : Apart a 1 y 1) : (t.writeU8 a v).readU8 y = t.readU8 y :=
  mem_writeU8_out (by simpa using h 0 (by decide))
theorem u8_key {t : SvmState} {a y : UInt64} {k : Key} (h : Apart a 32 y 1) : (t.writeBytes a k.1).readU8 y = t.readU8 y :=
  mem_writeBytes_out (by rw [k.2]; simpa using h 0 (by decide))
theorem key_u64 {t : SvmState} {a y v : UInt64} (h : Apart a 8 y 32) : keyAt (t.writeU64 a v) y = keyAt t y :=
  Subtype.ext (readBytes_congr (by decide) fun i hi => mem_writeU64_out (h i hi))
theorem key_u8 {t : SvmState} {a y : UInt64} {v : UInt8} (h : Apart a 1 y 32) : keyAt (t.writeU8 a v) y = keyAt t y :=
  Subtype.ext (readBytes_congr (by decide) fun i hi => mem_writeU8_out (h i hi))
theorem key_key {t : SvmState} {a y : UInt64} {k : Key} (h : Apart a 32 y 32) : keyAt (t.writeBytes a k.1) y = keyAt t y :=
  Subtype.ext (readBytes_congr (by decide) fun i hi => mem_writeBytes_out (by rw [k.2]; exact h i hi))

theorem u64_same {t : SvmState} {a v : UInt64} : (t.writeU64 a v).readU64 a = v := SvmState.readU64_writeU64_same t a v
theorem u8_same {t : SvmState} {a : UInt64} {v : UInt8} : (t.writeU8 a v).readU8 a = v := by simp [SvmState.readU8, SvmState.writeU8]
theorem key_same {s t : SvmState} {ctx c : UInt64} {k : Key} (p : Placed s ctx) (h : c.toNat ≤ 65536) :
    keyAt (t.writeBytes (s.stackSp - c) k.1) (s.stackSp - c) = k := by
  apply Subtype.ext
  have ⟨a, b, d⟩ := p
  have e := SvmState.readBytes_writeBytes_same t (s.stackSp - c) k.1 (by
    rw [k.2]
    have := c.toNat_lt; have := s.stackSp.toNat_lt
    simp only [UInt64.toNat_sub]
    omega)
  rwa [k.2] at e

/-- A byte of a word that was just written. -/
theorem u8_in_u64 {t : SvmState} {x c c' v : UInt64} (h : (c - c').toNat < 8) :
    (t.writeU64 (x - c) v).readU8 (x - c') = byteOf v (c - c').toNat := by
  have a := byte_readU64 (t.writeU64 (x - c) v) (x - c)
  rw [u64_same] at a
  have e : x - c' = x - c + (c - c') := by
    apply UInt64.toNat_inj.mp
    have := x.toNat_lt; have := c.toNat_lt; have := c'.toNat_lt
    simp only [UInt64.toNat_sub, UInt64.toNat_add]
    omega
  rw [e]
  generalize hd : c - c' = d at h
  have cases8 : d = 0 ∨ d = 1 ∨ d = 2 ∨ d = 3 ∨ d = 4 ∨ d = 5 ∨ d = 6 ∨ d = 7 := by
    simp only [← UInt64.toNat_inj, UInt64.reduceToNat]; omega
  unfold SvmState.readU8
  rcases cases8 with h | h | h | h | h | h | h | h <;> subst h
  · simpa using a.1
  · exact a.2.1
  · exact a.2.2.1
  · exact a.2.2.2.1
  · exact a.2.2.2.2.1
  · exact a.2.2.2.2.2.1
  · exact a.2.2.2.2.2.2.1
  · exact a.2.2.2.2.2.2.2

/-! ### The stack -/

/-- `n` bytes taken from the stack. -/
def took (t : SvmState) (n : UInt64) : SvmState := { t with stackSp := t.stackSp - n }

theorem stackAlloc_iff {n : UInt64} {t s' : SvmState} {p : Ptr} :
    stackAlloc n t = .ok p s' ↔ p = t.stackSp - ((n + 7) &&& 0xFFFFFFFFFFFFFFF8) ∧ s' = took t ((n + 7) &&& 0xFFFFFFFFFFFFFFF8) := ok_iff
theorem storeU64_iff {p o v : UInt64} {t s' : SvmState} {u : Unit} : storeU64 p o v t = .ok u s' ↔ s' = t.writeU64 (p + o) v := by
  change SvmStep.ok () _ = _ ↔ _
  rw [ok_iff]; exact ⟨And.right, fun h => ⟨rfl, h⟩⟩
theorem storeU8_iff {p o : UInt64} {v : UInt8} {t s' : SvmState} {u : Unit} : storeU8 p o v t = .ok u s' ↔ s' = t.writeU8 (p + o) v := by
  change SvmStep.ok () _ = _ ↔ _
  rw [ok_iff]; exact ⟨And.right, fun h => ⟨rfl, h⟩⟩

theorem sub_sub' (a b c : UInt64) : a - b - c = a - (b + c) := (sub_add' a b c).symm
theorem sub_add_cancel' (a b c : UInt64) : a - b + c = a - (b - c) := by
  apply UInt64.toNat_inj.mp
  have := a.toNat_lt; have := b.toNat_lt; have := c.toNat_lt
  simp only [UInt64.toNat_sub, UInt64.toNat_add]
  omega

/-! ### Program addresses -/

/-- The seeds an array of `(pointer, length)` describes. -/
def seedsAt (t : SvmState) (arr : Ptr) : Nat → List (List UInt8)
  | 0 => []
  | k + 1 => t.readBytes (t.readU64 arr) (t.readU64 (arr + 8)).toNat :: seedsAt t (arr + 16) k

theorem readBytes_mem {s t : SvmState} {p : UInt64} {n : Nat} (h : s.mem = t.mem) : s.readBytes p n = t.readBytes p n := by
  induction n generalizing p with
  | zero => rfl
  | succ k ih => simp only [SvmState.readBytes, SvmState.readU8, h, ih]
theorem readU64_mem {s t : SvmState} {p : UInt64} (h : s.mem = t.mem) : s.readU64 p = t.readU64 p := by
  simp only [SvmState.readU64, SvmState.readU32, h]
theorem seeds_mem {s t : SvmState} {arr : UInt64} {n : Nat} (h : s.mem = t.mem) : seedsAt s arr n = seedsAt t arr n := by
  induction n generalizing arr with
  | zero => rfl
  | succ k ih => simp only [seedsAt, ih, readU64_mem h, readBytes_mem h]

/-- `create` and `find` are the runtime's `create_program_address` and `find_program_address`: functions of the seeds and of
    the program, wherever they are in memory. -/
structure Pda (s : SvmState) (create : List (List UInt8) → Key → Option Key) (find : List (List UInt8) → Key → Option (Key × UInt8)) :
    Prop where
  create_eq : ∀ (t : SvmState) (arr n prog : UInt64), s.pdaHandler t.mem arr n prog = (create (seedsAt t arr n.toNat) (keyAt t prog)).map (·.1)
  find_eq : ∀ (t : SvmState) (arr n prog : UInt64),
    s.findPdaHandler t.mem arr n prog = (find (seedsAt t arr n.toNat) (keyAt t prog)).map fun r => (r.1.1, r.2)

/-- `t` runs on the same runtime as `s`: writes and allocations do not change how addresses are derived. -/
def SamePda (t s : SvmState) : Prop := t.pdaHandler = s.pdaHandler ∧ t.findPdaHandler = s.findPdaHandler

variable {s : SvmState} {create : List (List UInt8) → Key → Option Key} {find : List (List UInt8) → Key → Option (Key × UInt8)}

theorem createPda_iff (h : Pda s create find) {sd n prog out : UInt64} {t s' : SvmState} {b : Bool} (ht : SamePda t s) :
    createPda sd n prog out t = .ok b s' ↔
    (∃ a, create (seedsAt t sd n.toNat) (keyAt t prog) = some a ∧ b = true ∧ s' = t.writeBytes out a.1) ∨
    (create (seedsAt t sd n.toNat) (keyAt t prog) = none ∧ b = false ∧ s' = t) := by
  unfold createPda
  simp only [bind_iff, pure_iff]
  unfold createProgramAddress sysCreateProgramAddress
  rw [ht.1, h.create_eq]
  cases create (seedsAt t sd n.toNat) (keyAt t prog) with
  | none => simp only [Option.map_none, ok_iff, and_assoc]; simp [and_comm]
  | some a => simp only [Option.map_some, ok_iff, and_assoc]; simp [and_comm]

/-! ### Normal form: addresses as `s.stackSp - c`, reads as reads of the state before -/

theorem took_u64 {t : SvmState} {n p : UInt64} : (took t n).readU64 p = t.readU64 p := rfl
theorem took_u8 {t : SvmState} {n p : UInt64} : (took t n).readU8 p = t.readU8 p := rfl
theorem took_bytes {t : SvmState} {n p : UInt64} {k : Nat} : (took t n).readBytes p k = t.readBytes p k := readBytes_mem rfl
theorem took_key {t : SvmState} {n p : UInt64} : keyAt (took t n) p = keyAt t p := Subtype.ext took_bytes
theorem took_sp {t : SvmState} {n : UInt64} : (took t n).stackSp = t.stackSp - n := rfl
theorem same_pda {s : SvmState} : SamePda s s := ⟨rfl, rfl⟩
theorem took_pda {t s : SvmState} {n : UInt64} : SamePda (took t n) s ↔ SamePda t s := Iff.rfl
theorem u64_sp {t : SvmState} {a v : UInt64} : (t.writeU64 a v).stackSp = t.stackSp := rfl
theorem u64_pda {t s : SvmState} {a v : UInt64} : SamePda (t.writeU64 a v) s ↔ SamePda t s := Iff.rfl
theorem u8_sp {t : SvmState} {a : UInt64} {v : UInt8} : (t.writeU8 a v).stackSp = t.stackSp := rfl
theorem u8_pda {t s : SvmState} {a : UInt64} {v : UInt8} : SamePda (t.writeU8 a v) s ↔ SamePda t s := Iff.rfl
theorem bytes_sp {t : SvmState} {a : UInt64} {l : List UInt8} : (t.writeBytes a l).stackSp = t.stackSp := by
  induction l generalizing t a with
  | nil => rfl
  | cons b r ih => exact ih
theorem bytes_pda {t s : SvmState} {a : UInt64} {l : List UInt8} : SamePda (t.writeBytes a l) s ↔ SamePda t s := by
  induction l generalizing t a with
  | nil => rfl
  | cons b r ih => exact ih

theorem apart_input0 {s : SvmState} {ctx p c : UInt64} {n m : Nat} (q : Placed s ctx) (hp : Input p)
    (h : n ≤ c.toNat ∧ c.toNat ≤ 65536 ∧ m ≤ 65536) : Apart (s.stackSp - c) n p m :=
  Apart.at_zero (apart_input q hp (by simpa using h))

theorem apart_ctx_input0 {s : SvmState} {ctx p k : UInt64} {n m : Nat} (q : Placed s ctx) (hp : Input p)
    (h : k.toNat + n ≤ 65536 ∧ m ≤ 65536) : Apart (ctx + k) n p m :=
  Apart.at_zero (apart_ctx_input q hp (by simpa using h))

theorem readBytes_32 {t : SvmState} {p : UInt64} : t.readBytes p 32 = (keyAt t p).1 := rfl
theorem readBytes_succ {t : SvmState} {p : UInt64} {n : Nat} : t.readBytes p (n + 1) = t.readU8 p :: t.readBytes (p + 1) n := rfl
theorem readBytes_zero {t : SvmState} {p : UInt64} : t.readBytes p 0 = [] := rfl
/-- An address derived, then compared with the key `k`. -/
theorem exists_compared {α : Type} {k : α} {p q : α → Prop} : (∃ a, p a ∧ k = a ∧ q a) ↔ p k ∧ q k := by
  constructor
  · rintro ⟨_, h, rfl, h'⟩; exact ⟨h, h'⟩
  · rintro ⟨h, h'⟩; exact ⟨k, h, rfl, h'⟩

theorem seedAt_iff {arr i p n : UInt64} {t s' : SvmState} {u : Unit} :
    seedAt arr i p n t = .ok u s' ↔ s' = (t.writeU64 (arr + 16 * i) p).writeU64 (arr + (16 * i + 8)) n := by
  unfold seedAt
  simp only [bind_iff, storeU64_iff]
  simp
theorem seeds_succ {t : SvmState} {arr : Ptr} {k : Nat} :
    seedsAt t arr (k + 1) = t.readBytes (t.readU64 arr) (t.readU64 (arr + 8)).toNat :: seedsAt t (arr + 16) k := rfl
theorem seeds_zero {t : SvmState} {arr : Ptr} : seedsAt t arr 0 = [] := rfl

/-! ### What a function that writes accepts -/

/-- `m` succeeds from `s`. -/
def Accepts {α : Type} (m : SolanaM α) (s : SvmState) : Prop := ∃ v s', m s = .ok v s'

@[written] theorem accepts_bind {α β : Type} {m : SolanaM α} {f : α → SolanaM β} {s : SvmState} :
    Accepts (m >>= f) s ↔ ∃ a s1, m s = .ok a s1 ∧ Accepts (f a) s1 := by
  simp only [Accepts, bind_iff]
  constructor
  · rintro ⟨v, s', a, s1, h, k⟩; exact ⟨a, s1, h, v, s', k⟩
  · rintro ⟨a, s1, h, v, s', k⟩; exact ⟨v, s', a, s1, h, k⟩
@[written] theorem accepts_ite {α : Type} {c : Prop} [Decidable c] {m n : SolanaM α} {s : SvmState} :
    Accepts (if c then m else n) s ↔ (c ∧ Accepts m s) ∨ (¬c ∧ Accepts n s) := by
  by_cases h : c <;> simp [h]
@[written] theorem accepts_pure {α : Type} {v : α} {s : SvmState} : Accepts (pure v) s ↔ True := by
  simp [Accepts]

/-- The two ways `create_program_address` ends. -/
theorem createPda_then (h : Pda s create find) {sd n prog out : UInt64} {t : SvmState} {R : Bool → SvmState → Prop} (ht : SamePda t s) :
    (∃ b s1, createPda sd n prog out t = .ok b s1 ∧ R b s1) ↔
    (∃ a, create (seedsAt t sd n.toNat) (keyAt t prog) = some a ∧ R true (t.writeBytes out a.1)) ∨
    (create (seedsAt t sd n.toNat) (keyAt t prog) = none ∧ R false t) := by
  simp only [createPda_iff h ht]
  constructor
  · rintro ⟨b, s1, ⟨a, e, rfl, rfl⟩ | ⟨e, rfl, rfl⟩, r⟩
    · exact .inl ⟨a, e, r⟩
    · exact .inr ⟨e, r⟩
  · rintro (⟨a, e, r⟩ | ⟨e, r⟩)
    · exact ⟨_, _, .inl ⟨a, e, rfl, rfl⟩, r⟩
    · exact ⟨_, _, .inr ⟨e, rfl, rfl⟩, r⟩

/-- The bytes of a text: a literal seed. -/
def text (t : String) : List UInt8 := t.toByteArray.data.toList

open Lean Meta Simp in
/-- Computes `byteOf` on literals. -/
dsimproc [written] byteOfLit (byteOf _ _) := fun e => do
  let_expr byteOf v i := e | return .continue
  let some v ← getUInt64Value? v | return .continue
  let some i ← getNatValue? i | return .continue
  return .done (toExpr (byteOf v i))

open Lean Meta Simp in
/-- Computes `text` on a literal. -/
dsimproc [written] textLit (text _) := fun e => do
  let_expr text t := e | return .continue
  let some t := getStringValue? t | return .continue
  return .done (← mkListLit (mkConst ``UInt8) ((text t).map toExpr))

/-- The 8 bytes of a `u64`, little-endian: an integer as a seed. -/
def le (v : UInt64) : List UInt8 := [byteOf v 0, byteOf v 1, byteOf v 2, byteOf v 3, byteOf v 4, byteOf v 5, byteOf v 6, byteOf v 7]

/-- The key of four words: a constant. -/
def keyOf (w0 w1 w2 w3 : UInt64) : Key := ⟨le w0 ++ le w1 ++ le w2 ++ le w3, rfl⟩

/-- The Associated Token program and the classic Token program. -/
def ataProgram : Key := keyOf Ids.ataW0 Ids.ataW1 Ids.ataW2 Ids.ataW3
def tokenProgram : Key := keyOf Ids.tokenW0 Ids.tokenW1 Ids.tokenW2 Ids.tokenW3

theorem readBytes_word {t : SvmState} {p : UInt64} : t.readBytes p 8 = le (t.readU64 p) := by
  have a := byte_readU64 t p
  rw [readBytes8, a.1, a.2.1, a.2.2.1, a.2.2.2.1, a.2.2.2.2.1, a.2.2.2.2.2.1, a.2.2.2.2.2.2.1, a.2.2.2.2.2.2.2]
  rfl

theorem keyAt_words {t : SvmState} {p : UInt64} : keyAt t p = keyOf (t.readU64 p) (t.readU64 (p + 8)) (t.readU64 (p + 16)) (t.readU64 (p + 24)) := by
  apply Subtype.ext
  change t.readBytes p 32 = le _ ++ le _ ++ le _ ++ le _
  rw [show 32 = 8 + (8 + (8 + 8)) from rfl, readBytes_add, readBytes_add, readBytes_add]
  simp only [readBytes_word, UInt64.add_assoc, List.append_assoc]
  rfl

/-- `storeKey`, read back. -/
@[written high] theorem key_stored {t : SvmState} {x c c1 c2 c3 w0 w1 w2 w3 : UInt64} (h : c - 8 = c1 ∧ c - 16 = c2 ∧ c - 24 = c3) :
    keyAt ((((t.writeU64 (x - c) w0).writeU64 (x - c1) w1).writeU64 (x - c2) w2).writeU64 (x - c3) w3) (x - c) = keyOf w0 w1 w2 w3 := by
  obtain ⟨rfl, rfl, rfl⟩ := h
  have e : ∀ k : UInt64, x - (c - k) = x - c + k := fun k => (sub_add_cancel' x c k).symm
  have a : ∀ (y : UInt64) {j k : UInt64}, 8 ≤ (k - j).toNat ∧ (k - j).toNat + 8 ≤ 2 ^ 64 → Apart (y + j) 8 (y + k) 8 := fun y _ _ h => apart_cells h
  have z : ∀ (y : UInt64) {k : UInt64}, 8 ≤ k.toNat ∧ k.toNat + 8 ≤ 2 ^ 64 → Apart (y + k) 8 y 8 ∧ Apart y 8 (y + k) 8 := by
    intro y k h
    constructor
    · intro i hi
      have := y.toNat_lt; have := k.toNat_lt; have := i.toNat_lt
      simp only [UInt64.toNat_sub, UInt64.toNat_add]
      omega
    · intro i hi
      have := y.toNat_lt; have := k.toNat_lt; have := i.toNat_lt
      simp only [UInt64.toNat_sub, UInt64.toNat_add]
      omega
  rw [keyAt_words, e, e, e]
  generalize x - c = y
  rw [u64_u64 (z y (by decide)).1, u64_u64 (z y (by decide)).1, u64_u64 (z y (by decide)).1, u64_same,
    u64_u64 (a y (by decide)), u64_u64 (a y (by decide)), u64_same, u64_u64 (a y (by decide)), u64_same, u64_same]

theorem bind_assoc' {α β γ : Type} {m : SolanaM α} {f : α → SolanaM β} {g : β → SolanaM γ} : (m >>= f) >>= g = m >>= fun a => f a >>= g := by
  funext s
  change SolanaM.bind (SolanaM.bind m f) g s = SolanaM.bind m _ s
  unfold SolanaM.bind
  cases m s <;> rfl
theorem pure_bind' {α β : Type} {a : α} {f : α → SolanaM β} : pure a >>= f = f a := rfl

/-- The one way `find_program_address` does not fail. -/
theorem findPda_then (h : Pda s create find) {sd n prog out : UInt64} {t : SvmState} {R : UInt8 → SvmState → Prop} (ht : SamePda t s) :
    (∃ b s1, findPda sd n prog out t = .ok b s1 ∧ R b s1) ↔
    ∃ a b, find (seedsAt t sd n.toNat) (keyAt t prog) = some (a, b) ∧ R b (((took t 8).writeBytes out a.1).writeU8 (t.stackSp - 8) b) := by
  unfold findPda
  simp only [bind_iff, stackAlloc_iff, require_iff, loadU8_iff]
  unfold tryFindProgramAddress sysTryFindProgramAddress
  have e : ∀ m : UInt64, (8 + 7 &&& 18446744073709551608 : UInt64) = 8 := fun _ => rfl
  simp only [e 0, and_assoc, exists_and_left, exists_eq_left]
  have hs : seedsAt (took t 8) sd n.toNat = seedsAt t sd n.toNat := seeds_mem rfl
  have hk : keyAt (took t 8) prog = keyAt t prog := Subtype.ext (readBytes_mem rfl)
  have hf := h.find_eq (took t 8) sd n prog
  rw [hs, hk] at hf
  have hh : (took t 8).findPdaHandler (took t 8).mem sd n prog = s.findPdaHandler (took t 8).mem sd n prog := by
    rw [show (took t 8).findPdaHandler = t.findPdaHandler from rfl, ht.2]
  rw [hh, hf]
  cases find (seedsAt t sd n.toNat) (keyAt t prog) with
  | none => simp
  | some r =>
    obtain ⟨a, b⟩ := r
    simp only [Option.map_some, ok_iff, UInt64.add_zero, Option.some.injEq, Prod.mk.injEq]
    constructor
    · rintro ⟨b', s1, ⟨_, _, ⟨rfl, rfl⟩, _, hb, _, rfl⟩, r⟩
      rw [u8_same] at hb
      subst hb
      exact ⟨a, b', ⟨rfl, rfl⟩, r⟩
    · rintro ⟨_, _, ⟨rfl, rfl⟩, r⟩
      exact ⟨_, _, ⟨_, _, ⟨rfl, rfl⟩, rfl, u8_same.symm, (), rfl⟩, r⟩

/-- A check that ends a function. -/
@[written] theorem accepts_unit {m : SolanaM Unit} {s : SvmState} : Accepts m s ↔ ∃ s', m s = .ok () s' := by
  constructor
  · rintro ⟨⟨⟩, s', h⟩; exact ⟨s', h⟩
  · rintro ⟨s', h⟩; exact ⟨(), s', h⟩

/-- What the theorems take as given holds of some state, whatever the two syscalls compute: they are not about nothing. -/
theorem given_holds (create : List (List UInt8) → Key → Option Key) (find : List (List UInt8) → Key → Option (Key × UInt8)) (cells : List UInt64) :
    ∃ s ctx, Placed s ctx ∧ Points s ctx cells ∧ Pda s create find := by
  refine ⟨{ mem := fun _ => 4, stackSp := 0x200001000
            pdaHandler := fun m arr n prog => (create (seedsAt { mem := m } arr n.toNat) (keyAt { mem := m } prog)).map (·.1)
            findPdaHandler := fun m arr n prog => (find (seedsAt { mem := m } arr n.toNat) (keyAt { mem := m } prog)).map fun r => (r.1.1, r.2) },
    0x300000000, ⟨?_, ?_, ?_⟩, ?_, fun t arr n prog => ?_, fun t arr n prog => ?_⟩
  · change 65536 ≤ (0x200001000 : UInt64).toNat; decide
  · change (0x200001000 : UInt64).toNat ≤ (0x300000000 : UInt64).toNat; decide
  · decide
  · generalize hs : SvmState.mk .. = s
    have four : ∀ p, s.readU64 p = 0x0404040404040404 := by
      intro p
      rw [← hs]
      unfold SvmState.readU64 SvmState.readU32
      dsimp only
      decide
    induction cells with
    | nil => trivial
    | cons k ks ih => exact ⟨by rw [four]; exact ⟨by decide, by decide⟩, ih⟩
  · change Option.map _ (create (seedsAt { mem := t.mem } arr n.toNat) (keyAt { mem := t.mem } prog)) = _
    rw [show seedsAt { mem := t.mem } arr n.toNat = seedsAt t arr n.toNat from seeds_mem rfl,
      show keyAt { mem := t.mem } prog = keyAt t prog from Subtype.ext (readBytes_mem rfl)]
  · change Option.map _ (find (seedsAt { mem := t.mem } arr n.toNat) (keyAt { mem := t.mem } prog)) = _
    rw [show seedsAt { mem := t.mem } arr n.toNat = seedsAt t arr n.toNat from seeds_mem rfl,
      show keyAt { mem := t.mem } prog = keyAt t prog from Subtype.ext (readBytes_mem rfl)]

/-! ### The simp set, and its tactic -/

attribute [written] stackAlloc_iff storeU64_iff storeU8_iff seedAt_iff took_u64 took_u8 took_key took_sp took_pda same_pda bytes_sp bytes_pda u64_sp
  u64_pda u8_sp u8_pda sub_sub' sub_add_cancel' UInt64.add_assoc u64_u64 u64_u8 u8_u64 u8_u8 key_u64 key_u8 key_key u64_key u8_key u64_same u8_same
  u8_in_u64 apart_stack apart_cells seeds_succ seeds_zero readBytes_zero keyEq_iff keyConst bind_assoc' pure_bind' exists_compared exists_eq_right' exists_or or_and_right
  and_true true_and exists_eq_right exists_eq exists_and_right le ataProgram tokenProgram List.take_succ_cons List.take_zero
  chkAssociated chkAssociatedClassic ataAddress storeKey
  AccountView.keyPtr AccountView.ownerPtr AccountView.dataPtr tokOwnerPtr tokMintPtr ABI.accKeyOffset ABI.accOwnerOffset ABI.accDataOffset
  ABI.accIsSignerOffset ABI.accIsWritableOffset ABI.accIsExecutableOffset ABI.accDataLenOffset ABI.accLamportsOffset
attribute [written high] readBytes_32
attribute [written low] readBytes_succ
attribute [written_proc] UInt64.reduceAdd UInt64.reduceSub UInt64.reduceMul UInt64.reduceAnd UInt64.reduceToNat Nat.reduceAdd Nat.reduceMul Nat.reducePow
  Nat.reduceLeDiff Nat.reduceLT

/-- Closes `Accepts (f ctx progId) s ↔ P` for `f` made of read-only checks and of derivations: runs `f`, reads each value
    back from what was written, and does the same to `P`. -/
macro "derives" f:ident h:ident q:ident ps:ident ip:ident : tactic => `(tactic| (
  simp only [Points] at $ps:ident
  simp only [$f:ident, isSigner, isWritable, isExecutable, checks, written, createPda_then $h, findPda_then $h, key_same $q, apart_ctx $q, apart_ctx' $q,
    apart_input $q, apart_input0 $q, apart_ctx_input $q, apart_ctx_input0 $q, $ps:ident, $ip:ident]))

end Sol2Lean.Spec
