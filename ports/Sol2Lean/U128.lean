/-
  Sol2Lean.U128
  Rust `u128` arithmetic with Rust's exact results (wrapping `as u64` truncation, `checked_*`,
  `isqrt`), for ports of programs that widen to `u128`. lean-svm's `mulDiv64` fails when the
  quotient leaves 64 bits; Rust code often compares or truncates such quotients instead.

  A `u128` lives in memory as 16 bytes: `[p] = low 64 bits`, `[p + 8] = high 64 bits`.
  The 128-bit divisions (`div128`, `divRem128`, `mulDiv128`) and the checked multiplication and
  division (`mul128Or`, `div128Or`, …) are in `Sol2Lean.U256`.
-/
import Sol2Lean.Core

open LeanSVM

namespace Sol2Lean

abbrev m32 : UInt64 := 0xFFFFFFFF

/-- `(a as u128) * (b as u128)` at `out` (never overflows). -/
@[noinline] def mul64x64 (a b out : UInt64) : SolanaM Unit := do
  let aL := a &&& m32
  let aH := a >>> 32
  let bL := b &&& m32
  let bH := b >>> 32
  let ll := aL * bL
  let lh := aL * bH
  let hl := aH * bL
  let hh := aH * bH
  let mid := (ll >>> 32) + (lh &&& m32) + (hl &&& m32)
  storeU64 out 0 ((ll &&& m32) ||| (mid <<< 32))
  storeU64 out 8 (hh + (lh >>> 32) + (hl >>> 32) + (mid >>> 32))

/-- `a < b` on 128-bit values given as (hi, lo). -/
@[inline] def lt128 (aHi aLo bHi bLo : UInt64) : Bool :=
  aHi < bHi || (aHi == bHi && aLo < bLo)

/-- `(a as u128) * (sHi:sLo)` checked: `true` and the product at `out`, or `false` on overflow. -/
@[noinline] def mul64x128Checked (a sHi sLo out : UInt64) : SolanaM Bool := do
  let lo ← stackAlloc 16
  let hi ← stackAlloc 16
  mul64x64 a sLo lo
  mul64x64 a sHi hi
  let loHi ← loadU64 lo 8
  let hiLo ← loadU64 hi 0
  let hiHi ← loadU64 hi 8
  let top := loHi + hiLo
  if hiHi != 0 || top < loHi then
    return false
  else
    storeU64 out 0 (← loadU64 lo 0)
    storeU64 out 8 top
    return true

/-! ### Checked `u128` in memory

The operands and the result are 16 bytes each, low word first (a record's `u128` field). `out`
may be `a` or `b`. `checked_*().ok_or(err)?` is `…128Or a b out err` (`aerr code` for a program
error); `a + b` with `overflow-checks = true` is `…128Chk a b out`, a panic. -/

/-- `a + b` on `u128`: `true` and the sum at `out`, or `false` (nothing written) on overflow. -/
@[noinline] def add128 (a b out : Ptr) : SolanaM Bool := do
  let aLo ← loadU64 a 0
  let aHi ← loadU64 a 8
  let bLo ← loadU64 b 0
  let bHi ← loadU64 b 8
  let lo := aLo + bLo
  let t := aHi + bHi
  let hi := t + (if lo < aLo then 1 else 0)
  if t < aHi || hi < t then
    return false
  else
    storeU64 out 0 lo
    storeU64 out 8 hi
    return true

/-- `a - b` on `u128`: `true` and the difference at `out`, or `false` (nothing written) when
    `b > a`. -/
@[noinline] def sub128 (a b out : Ptr) : SolanaM Bool := do
  let aLo ← loadU64 a 0
  let aHi ← loadU64 a 8
  let bLo ← loadU64 b 0
  let bHi ← loadU64 b 8
  if lt128 aHi aLo bHi bLo then
    return false
  else
    storeU64 out 0 (aLo - bLo)
    storeU64 out 8 (aHi - bHi - (if aLo < bLo then 1 else 0))
    return true

/-- `a.checked_add(b).ok_or(err)?` on `u128`. -/
@[noinline] def add128Or (a b out err : UInt64) : SolanaM Unit := do
  let ok ← add128 a b out
  SolanaM.require ok err

/-- `a.checked_sub(b).ok_or(err)?` on `u128`. -/
@[noinline] def sub128Or (a b out err : UInt64) : SolanaM Unit := do
  let ok ← sub128 a b out
  SolanaM.require ok err

/-- `a + b` on `u128`, panicking on overflow. -/
@[noinline] def add128Chk (a b out : Ptr) : SolanaM Unit := do
  let ok ← add128 a b out
  if !ok then rustPanic

/-- `a - b` on `u128`, panicking when `b > a`. -/
@[noinline] def sub128Chk (a b out : Ptr) : SolanaM Unit := do
  let ok ← sub128 a b out
  if !ok then rustPanic

/-- Binary search of `⌊√x⌋` for a 128-bit `x`: sets bit `b` of `r` when `(r | 2^b)² ≤ x`. -/
def isqrtSteps (xHi xLo r tmp : UInt64) (bit : UInt64) (steps : UInt64) : SolanaM UInt64 := do
  if h : steps = 0 then
    return r
  else
    let cand := r ||| bit
    mul64x64 cand cand tmp
    let sLo ← loadU64 tmp 0
    let sHi ← loadU64 tmp 8
    let r' := if lt128 xHi xLo sHi sLo then r else cand
    isqrtSteps xHi xLo r' tmp (bit >>> 1) (steps - 1)
termination_by steps.toNat
decreasing_by
  have h1 : (1 : UInt64).toNat = 1 := rfl
  have hpos : 0 < steps.toNat := by
    have hne : steps.toNat ≠ 0 := fun hz => h (UInt64.toNat_inj.mp (by rw [hz]; rfl))
    omega
  change (steps - 1).toNat < steps.toNat
  rw [UInt64.toNat_sub_of_le, h1]
  · omega
  · exact UInt64.le_iff_toNat_le.mpr (by rw [h1]; omega)

/-- `u128::isqrt` of `(xHi, xLo)` (the result always fits in 64 bits). -/
@[noinline] def isqrt128 (xHi xLo : UInt64) : SolanaM UInt64 := do
  let tmp ← stackAlloc 16
  isqrtSteps xHi xLo 0 tmp 0x8000000000000000 64

/-! ### Decimal formatting for `msg!` -/

/-- Write the decimal digits of `v` at `buf + off`; returns the new offset (`v = 0` → "0"). -/
@[noinline] def fmtU64 (buf off v : UInt64) : SolanaM UInt64 := do
  let tmp ← stackAlloc 24
  let n ← fmtDigits tmp v 0 20
  copyRev tmp (buf + off) n n
  return off + n
where
  /-- Digits of `v`, least significant first, into `tmp`; returns their count (≥ 1). -/
  fmtDigits (tmp v i : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
    if h : fuel = 0 then return i
    else
      storeU8 tmp i ((v % 10).toUInt8 + 48)
      if v < 10 then return i + 1
      else fmtDigits tmp (v / 10) (i + 1) (fuel - 1)
  termination_by fuel.toNat
  decreasing_by
    have h1 : (1 : UInt64).toNat = 1 := rfl
    have hpos : 0 < fuel.toNat := by
      have hne : fuel.toNat ≠ 0 := fun hz => h (UInt64.toNat_inj.mp (by rw [hz]; rfl))
      omega
    change (fuel - 1).toNat < fuel.toNat
    rw [UInt64.toNat_sub_of_le, h1]
    · omega
    · exact UInt64.le_iff_toNat_le.mpr (by rw [h1]; omega)
  /-- Copy `tmp[0..n)` reversed to `dst`. -/
  copyRev (tmp dst n : UInt64) (k : UInt64) : SolanaM Unit := do
    if h : k = 0 then return ()
    else
      let c ← loadU8 tmp (k - 1)
      storeU8 dst (n - k) c
      copyRev tmp dst n (k - 1)
  termination_by k.toNat
  decreasing_by
    have h1 : (1 : UInt64).toNat = 1 := rfl
    have hpos : 0 < k.toNat := by
      have hne : k.toNat ≠ 0 := fun hz => h (UInt64.toNat_inj.mp (by rw [hz]; rfl))
      omega
    change (k - 1).toNat < k.toNat
    rw [UInt64.toNat_sub_of_le, h1]
    · omega
    · exact UInt64.le_iff_toNat_le.mpr (by rw [h1]; omega)

/-- Write the decimal digits of `v`, the 64 bits of a signed integer, after a `-` when it is negative. -/
@[noinline] def fmtI64 (buf off v : UInt64) : SolanaM UInt64 := do
  if v < 0x8000000000000000 then fmtU64 buf off v
  else
    storeU8 buf off 45
    fmtU64 buf (off + 1) (0 - v)

end Sol2Lean
