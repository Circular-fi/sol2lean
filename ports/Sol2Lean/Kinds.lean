/-
  Sol2Lean.Kinds — what the type of an account asks of it, said of the state where the handler starts.

  A `chk…` of a type runs while the accounts are walked through: later the walk still writes 4 bytes in the header of each account.
  None of the propositions below reads them (`Same`).
-/
import Sol2Lean.Holds

open LeanSVM Sol2Lean

namespace Sol2Lean.Spec

/-! ### The types -/

/-- `Account<'info, T>`, for a `T` of the program at `prog`: owned by it, with the discriminator of `T` and at least `len` bytes after. -/
structure ProgramAccount (s : SvmState) (a : AccountView) (prog : Ptr) (disc len : UInt64) : Prop where
  owner : keyEq s (AccountView.ownerPtr a) prog
  tag : s.readU64 (AccountView.dataPtr a) = disc
  size : 8 + len ≤ s.readU64 (a + ABI.accDataLenOffset)

/-- `Program<'info, T>`: the program of this key. -/
def isProgram (s : SvmState) (a : AccountView) (w0 w1 w2 w3 : UInt64) : Prop := keyConst s (AccountView.keyPtr a) w0 w1 w2 w3 ∧ isExecutable s a

/-- The key at `p` is that of SPL Token. -/
def isToken (s : SvmState) (p : Ptr) : Prop := keyConst s p Ids.tokenW0 Ids.tokenW1 Ids.tokenW2 Ids.tokenW3
/-- The key at `p` is that of SPL Token or of Token-2022. -/
def isTokens (s : SvmState) (p : Ptr) : Prop := isToken s p ∨ keyConst s p Ids.token2022W0 Ids.token2022W1 Ids.token2022W2 Ids.token2022W3

/-- `Interface<'info, TokenInterface>`. -/
def isTokenProgram (s : SvmState) (a : AccountView) : Prop := isTokens s (AccountView.keyPtr a) ∧ isExecutable s a

/-- `Account<'info, TokenAccount>`: an initialized account of SPL Token. -/
structure TokenAccount (s : SvmState) (a : AccountView) : Prop where
  owner : isToken s (AccountView.ownerPtr a)
  size : s.readU64 (a + ABI.accDataLenOffset) = 165
  state : s.readU8 (AccountView.dataPtr a + 108) ≠ 0
/-- `Account<'info, Mint>`: an initialized mint of SPL Token. -/
structure Mint (s : SvmState) (a : AccountView) : Prop where
  owner : isToken s (AccountView.ownerPtr a)
  size : s.readU64 (a + ABI.accDataLenOffset) = 82
  initialized : s.readU8 (AccountView.dataPtr a + 45) = 1
/-- `InterfaceAccount<'info, TokenAccount>`: the same, of SPL Token or of Token-2022, which writes after the base which of the two it is. -/
structure AnyTokenAccount (s : SvmState) (a : AccountView) : Prop where
  owner : isTokens s (AccountView.ownerPtr a)
  size : 165 ≤ s.readU64 (a + ABI.accDataLenOffset)
  state : s.readU8 (AccountView.dataPtr a + 108) ≠ 0
  kind : 165 < s.readU64 (a + ABI.accDataLenOffset) → s.readU8 (AccountView.dataPtr a + 165) = 2
/-- `InterfaceAccount<'info, Mint>`. -/
structure AnyMint (s : SvmState) (a : AccountView) : Prop where
  owner : isTokens s (AccountView.ownerPtr a)
  size : 82 ≤ s.readU64 (a + ABI.accDataLenOffset)
  initialized : s.readU8 (AccountView.dataPtr a + 45) = 1
  kind : 82 < s.readU64 (a + ABI.accDataLenOffset) → s.readU8 (AccountView.dataPtr a + 165) = 1

/-- `SystemAccount<'info>`: owned by the System program. -/
def isSystemOwned (s : SvmState) (a : AccountView) : Prop := keyConst s (AccountView.ownerPtr a) 0 0 0 0
/-- `Sysvar<'info, Rent>`. -/
def isRent (s : SvmState) (a : AccountView) : Prop :=
  keyConst s (AccountView.keyPtr a) 0x515c2c1917d5a706 0x7ff14a3d4cc98c21 0x44fda19b08eeda58 0x000000008ad9dbe3

/-! ### They read nothing the walk writes -/

/-- `s` and `t` have the same bytes in the account `a`, but the 4 at 4, and the same key at `prog`. -/
structure Same (s t : SvmState) (a prog : Ptr) : Prop where
  view : ∀ i : UInt64, i.toNat < 4 ∨ 8 ≤ i.toNat ∧ i.toNat < 8192 → s.mem (a + i) = t.mem (a + i)
  prog : ∀ i : UInt64, i.toNat < 32 → s.mem (prog + i) = t.mem (prog + i)

section
variable {s t : SvmState} {a prog o : Ptr}

theorem Same.bytes (h : Same s t a prog) {n : Nat} (l : o.toNat + n ≤ 4 ∨ 8 ≤ o.toNat ∧ o.toNat + n ≤ 8192) :
    ∀ i : UInt64, i.toNat < n → s.mem (a + o + i) = t.mem (a + o + i) := by
  intro i hi
  rw [UInt64.add_assoc]
  have := o.toNat_lt; have := i.toNat_lt
  exact h.view _ (by simp only [UInt64.toNat_add]; omega)
theorem Same.u8 (h : Same s t a prog) (l : o.toNat + 1 ≤ 4 ∨ 8 ≤ o.toNat ∧ o.toNat + 1 ≤ 8192) : s.readU8 (a + o) = t.readU8 (a + o) := by
  have := h.bytes l 0 (by decide)
  rwa [UInt64.add_zero] at this
theorem Same.u64 (h : Same s t a prog) (l : o.toNat + 8 ≤ 4 ∨ 8 ≤ o.toNat ∧ o.toNat + 8 ≤ 8192) : s.readU64 (a + o) = t.readU64 (a + o) :=
  readU64_congr fun i hi => h.bytes l i (UInt64.lt_iff_toNat_lt.mp hi)
theorem Same.keyConst (h : Same s t a prog) {w0 w1 w2 w3 : UInt64} (l : 8 ≤ o.toNat ∧ o.toNat + 32 ≤ 8192) :
    keyConst s (a + o) w0 w1 w2 w3 = keyConst t (a + o) w0 w1 w2 w3 := by
  have k : ∀ c : UInt64, c.toNat ≤ 24 → s.readU64 (a + o + c) = t.readU64 (a + o + c) := by
    intro c hc
    rw [UInt64.add_assoc]
    have := o.toNat_lt
    exact h.u64 (.inr (by simp only [UInt64.toNat_add]; omega))
  have k0 := k 0 (by decide)
  rw [UInt64.add_zero] at k0
  unfold Spec.keyConst
  rw [k0, k 8 (by decide), k 16 (by decide), k 24 (by decide)]
theorem Same.keyEq (h : Same s t a prog) (l : 8 ≤ o.toNat ∧ o.toNat + 32 ≤ 8192) : keyEq s (a + o) prog = keyEq t (a + o) prog := by
  have e1 : keyAt s (a + o) = keyAt t (a + o) := Subtype.ext (readBytes_congr (by decide) (h.bytes (.inr l)))
  have e2 : keyAt s prog = keyAt t prog := Subtype.ext (readBytes_congr (by decide) h.prog)
  rw [propext keyEq_iff, propext keyEq_iff, e1, e2]
end

/-- A check of the walk, said of the last state. -/
theorem Says.view {ctx a prog k : Ptr} {create find S} {cells C : List UInt64} {H : Prop} {m : SolanaM Unit} {P : SvmState → AccountView → Prop}
    (vs : Views S ctx cells) (ip : Beyond S ctx cells prog) (at_ : H → a = S.readU64 (ctx + k)) (hk : among k cells = true) (gives : ∀ s x t, m s = .ok x t → P s a)
    (same : ∀ s, Same s S a prog → P s a → P S a) :
    Says ⟨ctx, create, find, S⟩ (Walking ctx (Held S ctx cells) C) H m (P S (S.readU64 (ctx + k))) := by
  intro j n s x t _ kept e ha
  replace ha := at_ ha
  have held : Held S ctx cells a := ⟨k, among_iff hk, ha⟩
  rw [← ha]
  refine same s ⟨fun i hi => ?_, fun i hi => ?_⟩ (gives s x t e)
  · have := i.toNat_lt
    have h := In.view (C := C) (o := i) (n := 1) vs held (by unfold reach; omega) 0 (by decide)
    rw [UInt64.add_zero] at h
    exact (kept.mem _ h).symm
  · have := ip.1.1; have := ip.1.2; have := i.toNat_lt
    have hy : 0x400000000 ≤ (prog + i).toNat := by simp only [UInt64.toNat_add]; omega
    refine (kept.mem _ (lasting_input (.inl ⟨hy, ?_⟩) hy)).symm
    rintro b ⟨c, hc, rfl⟩
    have h := ip.2 c hc
    unfold reach at h
    have := prog.toNat_lt; have := (S.readU64 (ctx + c)).toNat_lt; have := (vs.1 c hc).1
    simp only [UInt64.toNat_sub, UInt64.toNat_add]; simp only [UInt64.reduceToNat]; omega

section
variable {s t S : SvmState} {a prog o : Ptr} {v : Unit}

theorem isSigner.same (h : Same s S a prog) (p : isSigner s a) : isSigner S a := by
  unfold isSigner at p ⊢; rwa [← h.u8 (by decide)]
theorem isProgram.same {w0 w1 w2 w3 : UInt64} (h : Same s S a prog) (p : isProgram s a w0 w1 w2 w3) : isProgram S a w0 w1 w2 w3 := by
  unfold isProgram isExecutable AccountView.keyPtr at p ⊢; rwa [← h.keyConst (by decide), ← h.u8 (by decide)]
theorem ProgramAccount.same {disc len : UInt64} (h : Same s S a prog) (p : ProgramAccount s a prog disc len) : ProgramAccount S a prog disc len :=
  ⟨(h.keyEq (o := ABI.accOwnerOffset) (by decide)).mp p.owner, (h.u64 (o := ABI.accDataOffset) (by decide)).symm.trans p.tag,
    h.u64 (o := ABI.accDataLenOffset) (by decide) ▸ p.size⟩

theorem chkSigner.gives (e : chkSigner a s = .ok v t) : isSigner s a := (chkSigner_iff.mp e).1
theorem chkProgram.gives {w0 w1 w2 w3 : UInt64} (e : chkProgram a w0 w1 w2 w3 s = .ok v t) : isProgram s a w0 w1 w2 w3 := by
  simp only [chkProgram, checks] at e
  exact ⟨e.1, e.2.1⟩
theorem rawLoadU64_iff {p : UInt64} {x : UInt64} : rawLoadU64 p s = .ok x t ↔ x = s.readU64 p ∧ t = s := ok_iff
theorem rawLoadU8_iff {p : UInt64} {x : UInt8} : rawLoadU8 p s = .ok x t ↔ x = s.readU8 p ∧ t = s := ok_iff
theorem chkProgramAccount.gives {disc len : UInt64} (e : chkProgramAccount a prog disc len true s = .ok v t) : ProgramAccount s a prog disc len := by
  simp only [chkProgramAccount, chkInitialized, isSystemKey, AccountView.lamports, AccountView.readDataU64, rawLoadU64_iff, checks] at e
  rcases e with ⟨_, h, ⟨_, h', h'', _⟩ | ⟨h', _⟩⟩
  · exact ⟨h, h', h''⟩
  · exact absurd trivial h'
theorem A014.chkProgramAccount.gives {disc : UInt64} (e : A014.chkProgramAccount a prog disc true s = .ok v t) : ProgramAccount s a prog disc 0 := by
  simp only [A014.chkProgramAccount, AccountView.readDataU64, rawLoadU64_iff, checks] at e
  rcases e with ⟨h, ⟨h', h'', _⟩ | ⟨h', _⟩⟩
  · exact ⟨h, h'', h'⟩
  · exact absurd trivial h'
theorem chkTokenInterface.gives (e : chkTokenInterface a s = .ok v t) : isTokenProgram s a := by
  simp only [chkTokenInterface, isTokenKey, isToken2022Key, checks] at e
  exact ⟨e.1, e.2.1⟩
theorem chkSystemAccount.gives (e : chkSystemAccount a s = .ok v t) : isSystemOwned s a := by
  simp only [chkSystemAccount, isSystemKey, checks] at e
  exact e.1
theorem chkSysvarRent.gives (e : chkSysvarRent a s = .ok v t) : isRent s a := by
  simp only [chkSysvarRent, checks] at e
  exact e.1
theorem A014.chkRentSysvar.gives (e : A014.chkRentSysvar a s = .ok v t) : isRent s a := by
  simp only [A014.chkRentSysvar, checks] at e
  exact e.1
theorem chkSplMint.gives (e : chkSplMint a s = .ok v t) : Mint s a := by
  simp only [chkSplMint, chkTokenOwned, unpackMintBase, chkCOptionTag, chkInitialized, isSystemKey, AccountView.lamports, rawLoadU64_iff, checks] at e
  obtain ⟨_, h, h', _, _, _, h'', _⟩ := e
  exact ⟨h, h', h''⟩
theorem chkSplTokenAccount.gives (e : chkSplTokenAccount a s = .ok v t) : TokenAccount s a := by
  simp only [chkSplTokenAccount, chkTokenOwned, unpackTokenAccountBase, chkCOptionTag, chkInitialized, isSystemKey, AccountView.lamports, rawLoadU64_iff, checks] at e
  obtain ⟨_, h, h', _, _, _, _, h'', _⟩ := e
  exact ⟨h, h', h''⟩
/-- What follows a mint or an account of Token-2022 says which of the two it is. -/
theorem chkExtType.gives {n k w : UInt64} (e : chkExtType a n k w s = .ok v t) :
    t = s ∧ (n < s.readU64 (a + ABI.accDataLenOffset) → (s.readU8 (AccountView.dataPtr a + 165)).toUInt64 = k) := by
  simp only [chkExtType, AccountView.readDataU8, rawLoadU8_iff, checks] at e
  rcases e with ⟨_, _, h, h'⟩ | ⟨h, h'⟩
  · exact ⟨h', fun _ => by rw [AccountView.dataPtr, UInt64.add_assoc]; exact h⟩
  · exact ⟨h', fun h'' => absurd h'' h⟩
theorem chkIfaceMint.gives {w : UInt64} (e : chkIfaceMint a w s = .ok v t) : AnyMint s a := by
  simp only [chkIfaceMint, chkExtLen, isTokenKey, isToken2022Key, unpackMintBase, chkCOptionTag, chkInitialized, isSystemKey, AccountView.lamports,
    rawLoadU64_iff, checks] at e
  obtain ⟨_, h, h1, _, _, _, _, h2, _, _, h3, _⟩ := e
  exact ⟨h, h1, h2, fun l => UInt8.toUInt64_inj.mp ((chkExtType.gives h3).2 l)⟩
theorem chkIfaceTokenAccount.gives {w : UInt64} (e : chkIfaceTokenAccount a w s = .ok v t) : AnyTokenAccount s a := by
  simp only [chkIfaceTokenAccount, chkExtLen, isTokenKey, isToken2022Key, unpackTokenAccountBase, chkCOptionTag, chkInitialized, isSystemKey,
    AccountView.lamports, rawLoadU64_iff, checks] at e
  obtain ⟨_, h, h1, _, _, _, _, _, h2, h3⟩ := e
  exact ⟨h, h1, h2, fun l => UInt8.toUInt64_inj.mp ((chkExtType.gives h3).2 l)⟩

theorem isToken.same (h : Same s S a prog) (l : 8 ≤ o.toNat ∧ o.toNat + 32 ≤ 8192) : isToken s (a + o) = isToken S (a + o) := h.keyConst l
theorem isTokens.same (h : Same s S a prog) (l : 8 ≤ o.toNat ∧ o.toNat + 32 ≤ 8192) : isTokens s (a + o) = isTokens S (a + o) := by
  unfold isTokens; rw [isToken.same h l, h.keyConst l]
theorem isTokenProgram.same (h : Same s S a prog) (p : isTokenProgram s a) : isTokenProgram S a := by
  unfold isTokenProgram isExecutable AccountView.keyPtr at p ⊢; rwa [← isTokens.same h (by decide), ← h.u8 (by decide)]
theorem isSystemOwned.same (h : Same s S a prog) (p : isSystemOwned s a) : isSystemOwned S a := by
  unfold isSystemOwned AccountView.ownerPtr at p ⊢; rwa [← h.keyConst (by decide)]
theorem isRent.same (h : Same s S a prog) (p : isRent s a) : isRent S a := by
  unfold isRent AccountView.keyPtr at p ⊢; rwa [← h.keyConst (by decide)]
theorem Same.len (h : Same s S a prog) : s.readU64 (a + ABI.accDataLenOffset) = S.readU64 (a + ABI.accDataLenOffset) := h.u64 (by decide)
theorem Same.data (h : Same s S a prog) (l : o.toNat + 1 ≤ 8000) : s.readU8 (AccountView.dataPtr a + o) = S.readU8 (AccountView.dataPtr a + o) := by
  have : ABI.accDataOffset.toNat = 88 := rfl
  have := o.toNat_lt
  rw [AccountView.dataPtr, UInt64.add_assoc]
  exact h.u8 (.inr (by simp only [UInt64.toNat_add]; omega))
theorem Mint.same (h : Same s S a prog) (p : Mint s a) : Mint S a :=
  ⟨isToken.same h (o := ABI.accOwnerOffset) (by decide) ▸ p.owner, h.len ▸ p.size, h.data (o := 45) (by decide) ▸ p.initialized⟩
theorem TokenAccount.same (h : Same s S a prog) (p : TokenAccount s a) : TokenAccount S a :=
  ⟨isToken.same h (o := ABI.accOwnerOffset) (by decide) ▸ p.owner, h.len ▸ p.size, h.data (o := 108) (by decide) ▸ p.state⟩
theorem AnyMint.same (h : Same s S a prog) (p : AnyMint s a) : AnyMint S a :=
  ⟨isTokens.same h (o := ABI.accOwnerOffset) (by decide) ▸ p.owner, h.len ▸ p.size, h.data (o := 45) (by decide) ▸ p.initialized,
    h.len ▸ h.data (o := 165) (by decide) ▸ p.kind⟩
theorem AnyTokenAccount.same (h : Same s S a prog) (p : AnyTokenAccount s a) : AnyTokenAccount S a :=
  ⟨isTokens.same h (o := ABI.accOwnerOffset) (by decide) ▸ p.owner, h.len ▸ p.size, h.data (o := 108) (by decide) ▸ p.state,
    h.len ▸ h.data (o := 165) (by decide) ▸ p.kind⟩
end

/-! ### The lemmas `holds` uses, one for each `chk…` -/

section
variable {ctx a prog k : Ptr} {create : List (List UInt8) → Key → Option Key} {find : List (List UInt8) → Key → Option (Key × UInt8)} {S : SvmState}
  {cells C : List UInt64} {H : Prop} {w0 w1 w2 w3 disc len : UInt64}

theorem chkSigner.says (vs : Views S ctx cells) (ip : Beyond S ctx cells prog) (at_ : H → a = S.readU64 (ctx + k)) (hk : among k cells = true) :
    Says ⟨ctx, create, find, S⟩ (Walking ctx (Held S ctx cells) C) H (chkSigner a) (isSigner S (S.readU64 (ctx + k))) :=
  Says.view (P := fun s a => isSigner s a) vs ip at_ hk (fun _ _ _ => chkSigner.gives) fun _ => isSigner.same
theorem chkProgram.says (vs : Views S ctx cells) (ip : Beyond S ctx cells prog) (at_ : H → a = S.readU64 (ctx + k)) (hk : among k cells = true) :
    Says ⟨ctx, create, find, S⟩ (Walking ctx (Held S ctx cells) C) H (chkProgram a w0 w1 w2 w3) (isProgram S (S.readU64 (ctx + k)) w0 w1 w2 w3) :=
  Says.view (P := fun s a => isProgram s a w0 w1 w2 w3) vs ip at_ hk (fun _ _ _ => chkProgram.gives) fun _ => isProgram.same
theorem chkProgramAccount.says (vs : Views S ctx cells) (ip : Beyond S ctx cells prog) (at_ : H → a = S.readU64 (ctx + k)) (hk : among k cells = true) :
    Says ⟨ctx, create, find, S⟩ (Walking ctx (Held S ctx cells) C) H (chkProgramAccount a prog disc len true) (ProgramAccount S (S.readU64 (ctx + k)) prog disc len) :=
  Says.view (P := fun s a => ProgramAccount s a prog disc len) vs ip at_ hk (fun _ _ _ => chkProgramAccount.gives) fun _ => ProgramAccount.same
theorem A014.chkProgramAccount.says (vs : Views S ctx cells) (ip : Beyond S ctx cells prog) (at_ : H → a = S.readU64 (ctx + k)) (hk : among k cells = true) :
    Says ⟨ctx, create, find, S⟩ (Walking ctx (Held S ctx cells) C) H (A014.chkProgramAccount a prog disc true) (ProgramAccount S (S.readU64 (ctx + k)) prog disc 0) :=
  Says.view (P := fun s a => ProgramAccount s a prog disc 0) vs ip at_ hk (fun _ _ _ => A014.chkProgramAccount.gives) fun _ => ProgramAccount.same
theorem chkTokenInterface.says (vs : Views S ctx cells) (ip : Beyond S ctx cells prog) (at_ : H → a = S.readU64 (ctx + k)) (hk : among k cells = true) :
    Says ⟨ctx, create, find, S⟩ (Walking ctx (Held S ctx cells) C) H (chkTokenInterface a) (isTokenProgram S (S.readU64 (ctx + k))) :=
  Says.view (P := fun s a => isTokenProgram s a) vs ip at_ hk (fun _ _ _ => chkTokenInterface.gives) fun _ => isTokenProgram.same
theorem chkSystemAccount.says (vs : Views S ctx cells) (ip : Beyond S ctx cells prog) (at_ : H → a = S.readU64 (ctx + k)) (hk : among k cells = true) :
    Says ⟨ctx, create, find, S⟩ (Walking ctx (Held S ctx cells) C) H (chkSystemAccount a) (isSystemOwned S (S.readU64 (ctx + k))) :=
  Says.view (P := fun s a => isSystemOwned s a) vs ip at_ hk (fun _ _ _ => chkSystemAccount.gives) fun _ => isSystemOwned.same
theorem chkSysvarRent.says (vs : Views S ctx cells) (ip : Beyond S ctx cells prog) (at_ : H → a = S.readU64 (ctx + k)) (hk : among k cells = true) :
    Says ⟨ctx, create, find, S⟩ (Walking ctx (Held S ctx cells) C) H (chkSysvarRent a) (isRent S (S.readU64 (ctx + k))) :=
  Says.view (P := fun s a => isRent s a) vs ip at_ hk (fun _ _ _ => chkSysvarRent.gives) fun _ => isRent.same
theorem A014.chkRentSysvar.says (vs : Views S ctx cells) (ip : Beyond S ctx cells prog) (at_ : H → a = S.readU64 (ctx + k)) (hk : among k cells = true) :
    Says ⟨ctx, create, find, S⟩ (Walking ctx (Held S ctx cells) C) H (A014.chkRentSysvar a) (isRent S (S.readU64 (ctx + k))) :=
  Says.view (P := fun s a => isRent s a) vs ip at_ hk (fun _ _ _ => A014.chkRentSysvar.gives) fun _ => isRent.same
theorem chkSplMint.says (vs : Views S ctx cells) (ip : Beyond S ctx cells prog) (at_ : H → a = S.readU64 (ctx + k)) (hk : among k cells = true) :
    Says ⟨ctx, create, find, S⟩ (Walking ctx (Held S ctx cells) C) H (chkSplMint a) (Mint S (S.readU64 (ctx + k))) :=
  Says.view (P := fun s a => Mint s a) vs ip at_ hk (fun _ _ _ => chkSplMint.gives) fun _ => Mint.same
theorem chkSplTokenAccount.says (vs : Views S ctx cells) (ip : Beyond S ctx cells prog) (at_ : H → a = S.readU64 (ctx + k)) (hk : among k cells = true) :
    Says ⟨ctx, create, find, S⟩ (Walking ctx (Held S ctx cells) C) H (chkSplTokenAccount a) (TokenAccount S (S.readU64 (ctx + k))) :=
  Says.view (P := fun s a => TokenAccount s a) vs ip at_ hk (fun _ _ _ => chkSplTokenAccount.gives) fun _ => TokenAccount.same
theorem chkIfaceMint.says (vs : Views S ctx cells) (ip : Beyond S ctx cells prog) (at_ : H → a = S.readU64 (ctx + k)) (hk : among k cells = true) :
    Says ⟨ctx, create, find, S⟩ (Walking ctx (Held S ctx cells) C) H (chkIfaceMint a w0) (AnyMint S (S.readU64 (ctx + k))) :=
  Says.view (P := fun s a => AnyMint s a) vs ip at_ hk (fun _ _ _ => chkIfaceMint.gives) fun _ => AnyMint.same
theorem chkIfaceTokenAccount.says (vs : Views S ctx cells) (ip : Beyond S ctx cells prog) (at_ : H → a = S.readU64 (ctx + k)) (hk : among k cells = true) :
    Says ⟨ctx, create, find, S⟩ (Walking ctx (Held S ctx cells) C) H (chkIfaceTokenAccount a w0) (AnyTokenAccount S (S.readU64 (ctx + k))) :=
  Says.view (P := fun s a => AnyTokenAccount s a) vs ip at_ hk (fun _ _ _ => chkIfaceTokenAccount.gives) fun _ => AnyTokenAccount.same
end

end Sol2Lean.Spec
