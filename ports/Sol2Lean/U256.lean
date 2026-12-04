/-
  Sol2Lean.U256
  256-bit unsigned arithmetic with Rust's exact results: the 128 × 128-bit product and the
  256-bit division that DeFi math (`U256`, `mul_u256`, `mul_div`) relies on, and the 128-bit
  division built on it.

  A `u256` lives in memory as 32 bytes, four 64-bit words, lowest first: `[p]` holds bits 0–63,
  `[p + 24]` bits 192–255 (a `u128` in `Sol2Lean.U128`: `[p]` low, `[p + 8]` high).

  Division is Knuth's algorithm D (TAOCP vol. 2, 4.3.1) on 64-bit words. sBPF divides only 64-bit
  values, so its 128 / 64-bit step works on 32-bit halves (Hacker's Delight, `divlu`). It costs a
  few hundred compute units, where the bitwise long division costs one step per bit.
-/
import Sol2Lean.Core
import Sol2Lean.U128
import Sol2Lean.Borsh
import Sol2Lean.Float

open LeanSVM

namespace Sol2Lean

/-- `x >>> (64 - s)` for `s ∈ [0, 63]`, and 0 for `s = 0`: a shift by 64 is a shift by 0 here. -/
@[inline] def carryBits (x s : UInt64) : UInt64 :=
  if s == 0 then 0 else x >>> (64 - s)

/-- `x <<< (64 - s)` for `s ∈ [0, 63]`, and 0 for `s = 0`. -/
@[inline] def spillBits (x s : UInt64) : UInt64 :=
  if s == 0 then 0 else x <<< (64 - s)

/-! ### Words, comparison, addition, shifts -/

/-- Number of significant 64-bit words of the 256-bit value at `p` (0 for zero). -/
@[noinline] def u256Words (p : Ptr) : SolanaM UInt64 := do
  let w3 ← loadU64 p 24
  if w3 != 0 then return 4
  else do
    let w2 ← loadU64 p 16
    if w2 != 0 then return 3
    else do
      let w1 ← loadU64 p 8
      if w1 != 0 then return 2
      else do
        let w0 ← loadU64 p 0
        if w0 != 0 then return 1 else return 0

/-- `a < b`, comparing words `i - 1` down to 0 (`i = 4` for the whole value). -/
def ltWords (a b : Ptr) (i : UInt64) : SolanaM Bool := do
  if h : i = 0 then return false
  else
    let x ← loadU64 a (8 * (i - 1))
    let y ← loadU64 b (8 * (i - 1))
    if x < y then return true
    else if x > y then return false
    else ltWords a b (i - 1)
termination_by i.toNat
decreasing_by exact fuel_dec h

/-- `a < b` for 256-bit values. -/
@[noinline] def u256Lt (a b : Ptr) : SolanaM Bool := ltWords a b 4

/-- `out[i..) = a[i..) + b[i..) + carry`, word by word; returns the carry out. -/
def addWords (a b out : Ptr) (i carry : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return carry
  else
    let x ← loadU64 a (8 * i)
    let y ← loadU64 b (8 * i)
    let t := x + y
    let s := t + carry
    storeU64 out (8 * i) s
    let c : UInt64 := (if t < x then 1 else 0) + (if s < t then 1 else 0)
    addWords a b out (i + 1) c (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- `out[i..) = a[i..) - b[i..) - borrow`, word by word; returns the borrow out. -/
def subWords (a b out : Ptr) (i borrow : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return borrow
  else
    let x ← loadU64 a (8 * i)
    let y ← loadU64 b (8 * i)
    let t := x - y
    let s := t - borrow
    storeU64 out (8 * i) s
    let c : UInt64 := (if x < y then 1 else 0) + (if t < borrow then 1 else 0)
    subWords a b out (i + 1) c (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- `a + b` mod 2²⁵⁶ at `out` (which may be `a` or `b`); returns 1 when the sum overflows. -/
@[noinline] def u256Add (a b out : Ptr) : SolanaM UInt64 := addWords a b out 0 0 4

/-- `a - b` mod 2²⁵⁶ at `out` (which may be `a` or `b`); returns 1 when `a < b`. -/
@[noinline] def u256Sub (a b out : Ptr) : SolanaM UInt64 := subWords a b out 0 0 4

/-- Word `i` of `(w0, w1, w2, w3)`, 0 outside `[0, 3]`. -/
@[inline] def word4 (w0 w1 w2 w3 i : UInt64) : UInt64 :=
  if i == 0 then w0 else if i == 1 then w1 else if i == 2 then w2 else if i == 3 then w3 else 0

/-- `x << s` mod 2²⁵⁶ at `out` (which may be `x`); 0 for `s ≥ 256`. -/
@[noinline] def u256Shl (x s out : Ptr) : SolanaM Unit := do
  let w0 ← loadU64 x 0
  let w1 ← loadU64 x 8
  let w2 ← loadU64 x 16
  let w3 ← loadU64 x 24
  let ws := s >>> 6
  let bs := s &&& 63
  storeU64 out 0 ((word4 w0 w1 w2 w3 (0 - ws) <<< bs) ||| carryBits (word4 w0 w1 w2 w3 (0 - ws - 1)) bs)
  storeU64 out 8 ((word4 w0 w1 w2 w3 (1 - ws) <<< bs) ||| carryBits (word4 w0 w1 w2 w3 (1 - ws - 1)) bs)
  storeU64 out 16 ((word4 w0 w1 w2 w3 (2 - ws) <<< bs) ||| carryBits (word4 w0 w1 w2 w3 (2 - ws - 1)) bs)
  storeU64 out 24 ((word4 w0 w1 w2 w3 (3 - ws) <<< bs) ||| carryBits (word4 w0 w1 w2 w3 (3 - ws - 1)) bs)

/-- `x >> s` at `out` (which may be `x`); 0 for `s ≥ 256`. -/
@[noinline] def u256Shr (x s out : Ptr) : SolanaM Unit := do
  let w0 ← loadU64 x 0
  let w1 ← loadU64 x 8
  let w2 ← loadU64 x 16
  let w3 ← loadU64 x 24
  let ws : UInt64 := if s >= 256 then 4 else s >>> 6
  let bs := s &&& 63
  storeU64 out 0 ((word4 w0 w1 w2 w3 ws >>> bs) ||| spillBits (word4 w0 w1 w2 w3 (ws + 1)) bs)
  storeU64 out 8 ((word4 w0 w1 w2 w3 (ws + 1) >>> bs) ||| spillBits (word4 w0 w1 w2 w3 (ws + 2)) bs)
  storeU64 out 16 ((word4 w0 w1 w2 w3 (ws + 2) >>> bs) ||| spillBits (word4 w0 w1 w2 w3 (ws + 3)) bs)
  storeU64 out 24 ((word4 w0 w1 w2 w3 (ws + 3) >>> bs) ||| spillBits (word4 w0 w1 w2 w3 (ws + 4)) bs)

/-! ### Product -/

/-- `(a as U256) * (b as U256)` for the `u128` values `a = (aHi, aLo)` and `b = (bHi, bLo)`:
    the 256-bit product at `out` (it never overflows). -/
@[noinline] def mul128x128 (aHi aLo bHi bLo : UInt64) (out : Ptr) : SolanaM Unit := do
  let llHi := F64.mulHi aLo bLo
  let lhLo := aLo * bHi
  let lhHi := F64.mulHi aLo bHi
  let hlLo := aHi * bLo
  let hlHi := F64.mulHi aHi bLo
  let hhLo := aHi * bHi
  let hhHi := F64.mulHi aHi bHi
  -- word 1 = llHi + lhLo + hlLo, carries c1a + c1b ≤ 2
  let t1 := llHi + lhLo
  let w1 := t1 + hlLo
  let c1 : UInt64 := (if t1 < llHi then 1 else 0) + (if w1 < t1 then 1 else 0)
  -- word 2 = lhHi + hlHi + hhLo + c1
  let t2 := lhHi + hlHi
  let t3 := t2 + hhLo
  let w2 := t3 + c1
  let c2 : UInt64 := (if t2 < lhHi then 1 else 0) + (if t3 < t2 then 1 else 0) + (if w2 < t3 then 1 else 0)
  storeU64 out 0 (aLo * bLo)
  storeU64 out 8 w1
  storeU64 out 16 w2
  storeU64 out 24 (hhHi + c2)

/-! ### Division -/

/-- Correction of a 32-bit quotient digit (`divlu`): while it is ≥ 2³² or too large, decrement it
    and add `vn1` to `rhat`, until `rhat` reaches 2³². At most two steps. -/
def fixDigit (q rhat vn1 vn0 un : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return q
  else
    if q >= 0x100000000 || q * vn0 > (rhat <<< 32) + un then
      let r' := rhat + vn1
      if r' >= 0x100000000 then return q - 1
      else fixDigit (q - 1) r' vn1 vn0 un (fuel - 1)
    else return q
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- `(u1 · 2⁶⁴ + u0) / v` for `v` with bit 63 set and `u1 < v`, so the quotient fits in 64 bits.
    The remainder is `u0 - q * v` (wrapping): it is below `v`. -/
@[noinline] def divluNorm (u1 u0 v : UInt64) : SolanaM UInt64 := do
  let vn1 := v >>> 32
  let vn0 := v &&& m32
  let un1 := u0 >>> 32
  let un0 := u0 &&& m32
  let e1 := u1 / vn1
  let q1 ← fixDigit e1 (u1 - e1 * vn1) vn1 vn0 un1 2
  let un21 := (u1 <<< 32) + un1 - q1 * v
  let e0 := un21 / vn1
  let q0 ← fixDigit e0 (un21 - e0 * vn1) vn1 vn0 un0 2
  return (q1 <<< 32) + q0

/-- Knuth's correction of `q̂` (at most two steps): while `q̂ · v[k-2] > r̂ · 2⁶⁴ + u[j+k-2]`,
    decrement `q̂` and add `v[k-1]` to `r̂`, until `r̂` overflows. -/
def fixQhat (qhat rhat vtop vnext u2 : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return qhat
  else
    if lt128 rhat u2 (F64.mulHi qhat vnext) (qhat * vnext) then
      let r' := rhat + vtop
      if r' < rhat then return qhat - 1
      else fixQhat (qhat - 1) r' vtop vnext u2 (fuel - 1)
    else return qhat
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- Knuth's `q̂` for one step, from the dividend's top words `u[j+k]`, `u[j+k-1]`, `u[j+k-2]`
    and the divisor's `v[k-1]`, `v[k-2]`. -/
@[noinline] def qhatEstimate (ujk ujk1 ujk2 vtop vnext : UInt64) : SolanaM UInt64 := do
  if ujk >= vtop then
    -- q̂ = 2⁶⁴ − 1 and r̂ = u[j+k-1] + v[k-1]; no correction once r̂ ≥ 2⁶⁴
    let rhat := ujk1 + vtop
    if rhat < ujk1 then return 0xFFFFFFFFFFFFFFFF
    else fixQhat 0xFFFFFFFFFFFFFFFF rhat vtop vnext ujk2 2
  else
    let qhat ← divluNorm ujk ujk1 vtop
    fixQhat qhat (ujk1 - qhat * vtop) vtop vnext ujk2 2

/-- `u[i..k) -= q̂ · v[i..k)`, word by word; returns the borrow into `u[k]` (it fits in a word). -/
def mulSub (u v : Ptr) (qhat i borrow : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return borrow
  else
    let vi ← loadU64 v (8 * i)
    let pLo := qhat * vi
    let s := pLo + borrow
    let ui ← loadU64 u (8 * i)
    storeU64 u (8 * i) (ui - s)
    let c : UInt64 := (if s < pLo then 1 else 0) + (if ui < s then 1 else 0)
    mulSub u v qhat (i + 1) (F64.mulHi qhat vi + c) (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- Knuth D, steps `j = cnt - 1` down to 0: `un` is the normalized dividend (`m + 1` words), `vn`
    the normalized divisor (`k ≥ 2` words, bit 63 of the top one set); quotient word `j` into `q`.
    The remainder is left, normalized, in `un[0..k)`. -/
def knuthSteps (un vn q k : UInt64) (cnt : UInt64) : SolanaM Unit := do
  if h : cnt = 0 then return ()
  else
    let j := cnt - 1
    let u := un + 8 * j
    let ujk ← loadU64 u (8 * k)
    let ujk1 ← loadU64 u (8 * (k - 1))
    let ujk2 ← loadU64 u (8 * (k - 2))
    let vtop ← loadU64 vn (8 * (k - 1))
    let vnext ← loadU64 vn (8 * (k - 2))
    let qhat ← qhatEstimate ujk ujk1 ujk2 vtop vnext
    let borrow ← mulSub u vn qhat 0 0 k
    storeU64 u (8 * k) (ujk - borrow)
    if ujk < borrow then
      -- q̂ was one too large: add the divisor back (the carry out cancels the borrow)
      let c ← addWords u vn u 0 0 k
      let top ← loadU64 u (8 * k)
      storeU64 u (8 * k) (top + c)
      storeU64 q (8 * j) (qhat - 1)
      knuthSteps un vn q k (cnt - 1)
    else
      storeU64 q (8 * j) qhat
      knuthSteps un vn q k (cnt - 1)
termination_by cnt.toNat
decreasing_by all_goals exact fuel_dec h

/-- Division by one normalized word `v`, words `cnt - 1` down to 0 of `un`, `rem < v` carried;
    quotient words into `q`. Returns the remainder, normalized. -/
def shortSteps (un q v rem : UInt64) (cnt : UInt64) : SolanaM UInt64 := do
  if h : cnt = 0 then return rem
  else
    let uj ← loadU64 un (8 * (cnt - 1))
    let qj ← divluNorm rem uj v
    storeU64 q (8 * (cnt - 1)) qj
    shortSteps un q v (uj - qj * v) (cnt - 1)
termination_by cnt.toNat
decreasing_by exact fuel_dec h

/-- `dst[i..n] = src[i..n) << s` for `s ∈ [0, 63]`, with `n = i + fuel` and `prev` the word below
    `i`; word `n` of `dst` gets the bits shifted out. -/
def shlWords (src dst s i prev : UInt64) (fuel : UInt64) : SolanaM Unit := do
  if h : fuel = 0 then storeU64 dst (8 * i) (carryBits prev s)
  else
    let w ← loadU64 src (8 * i)
    storeU64 dst (8 * i) ((w <<< s) ||| carryBits prev s)
    shlWords src dst s (i + 1) w (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- `dst[i..i + fuel) = src >> s` word by word, `s ∈ [0, 63]` (reads `src[i + fuel]`). -/
def shrWords (src dst s i : UInt64) (fuel : UInt64) : SolanaM Unit := do
  if h : fuel = 0 then return ()
  else
    let w ← loadU64 src (8 * i)
    let w1 ← loadU64 src (8 * (i + 1))
    storeU64 dst (8 * i) ((w >>> s) ||| spillBits w1 s)
    shrWords src dst s (i + 1) (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- Zero the 32 bytes at `p`. -/
@[inline] def zero256 (p : Ptr) : SolanaM Unit := do
  storeU64 p 0 0
  storeU64 p 8 0
  storeU64 p 16 0
  storeU64 p 24 0

/-- `n / d` and `n % d` for 256-bit `n` and `d`: the quotient at `q`, the remainder at `r` (32 bytes
    each, overlapping neither `n` nor `d` nor each other). A zero divisor panics, as in Rust. -/
@[noinline] def div256 (n d q r : Ptr) : SolanaM Unit := do
  let m ← u256Words n
  let k ← u256Words d
  zero256 q
  if k == 0 then rustPanic
  else if m < k then do
    let w0 ← loadU64 n 0
    let w1 ← loadU64 n 8
    let w2 ← loadU64 n 16
    let w3 ← loadU64 n 24
    storeU64 r 0 w0
    storeU64 r 8 w1
    storeU64 r 16 w2
    storeU64 r 24 w3
  else do
    let un ← stackAlloc 40
    let vn ← stackAlloc 40
    let top ← loadU64 d (8 * (k - 1))
    let s := F64.clz top
    shlWords n un s 0 0 m
    zero256 r
    if k == 1 then do
      let v0 ← loadU64 d 0
      let v := v0 <<< s
      let hi ← loadU64 un (8 * m)
      let rem ← shortSteps un q v hi m
      storeU64 r 0 (rem >>> s)
    else do
      shlWords d vn s 0 0 k
      knuthSteps un vn q k (m - k + 1)
      shrWords un r s 0 k

/-- `n / d` and `n % d` for 128-bit `n = (nHi, nLo)`, `d = (dHi, dLo)`: the quotient at `q`, the
    remainder at `r` (16 bytes each). A zero divisor panics, as in Rust. -/
@[noinline] def divRem128 (nHi nLo dHi dLo : UInt64) (q r : Ptr) : SolanaM Unit := do
  if nHi == 0 && dHi == 0 then
    if dLo == 0 then rustPanic
    else
      storeU64 q 0 (nLo / dLo)
      storeU64 q 8 0
      storeU64 r 0 (nLo % dLo)
      storeU64 r 8 0
  else do
    let nb ← stackAlloc 32
    let db ← stackAlloc 32
    let qb ← stackAlloc 32
    let rb ← stackAlloc 32
    storeU64 nb 0 nLo
    storeU64 nb 8 nHi
    storeU64 nb 16 0
    storeU64 nb 24 0
    storeU64 db 0 dLo
    storeU64 db 8 dHi
    storeU64 db 16 0
    storeU64 db 24 0
    div256 nb db qb rb
    let q0 ← loadU64 qb 0
    let q1 ← loadU64 qb 8
    let r0 ← loadU64 rb 0
    let r1 ← loadU64 rb 8
    storeU64 q 0 q0
    storeU64 q 8 q1
    storeU64 r 0 r0
    storeU64 r 8 r1

/-- `n / d` (128-bit, `d ≠ 0`: the caller checks; zero panics) at `out` (16 bytes). -/
@[noinline] def div128 (nHi nLo dHi dLo : UInt64) (out : Ptr) : SolanaM Unit := do
  let r ← stackAlloc 16
  divRem128 nHi nLo dHi dLo out r

/-- `((a as u128) * (b as u128)) / d` with a 128-bit divisor `(dHi, dLo)`, `d ≠ 0`, at `out`. -/
@[noinline] def mulDiv128 (a b dHi dLo : UInt64) (out : Ptr) : SolanaM Unit := do
  let p ← stackAlloc 16
  mul64x64 a b p
  let pLo ← loadU64 p 0
  let pHi ← loadU64 p 8
  div128 pHi pLo dHi dLo out

/-! ### Checked `u128` multiplication and division (memory layout as `add128Or`) -/

/-- `a * b` on `u128`: `true` and the product at `out`, or `false` (nothing written) when it
    leaves 128 bits. `out` may be `a` or `b`. -/
@[noinline] def mul128 (a b out : Ptr) : SolanaM Bool := do
  let aLo ← loadU64 a 0
  let aHi ← loadU64 a 8
  let bLo ← loadU64 b 0
  let bHi ← loadU64 b 8
  let p ← stackAlloc 32
  mul128x128 aHi aLo bHi bLo p
  let p2 ← loadU64 p 16
  let p3 ← loadU64 p 24
  if p2 != 0 || p3 != 0 then
    return false
  else
    let p0 ← loadU64 p 0
    let p1 ← loadU64 p 8
    storeU64 out 0 p0
    storeU64 out 8 p1
    return true

/-- `a.checked_mul(b).ok_or(err)?` on `u128`. -/
@[noinline] def mul128Or (a b out err : UInt64) : SolanaM Unit := do
  let ok ← mul128 a b out
  SolanaM.require ok err

/-- `a * b` on `u128`, panicking on overflow. -/
@[noinline] def mul128Chk (a b out : Ptr) : SolanaM Unit := do
  let ok ← mul128 a b out
  if !ok then rustPanic

/-- `a.checked_div(b).ok_or(err)?` on `u128`: `err` when `b = 0`, else the quotient at `out`. -/
@[noinline] def div128Or (a b out err : UInt64) : SolanaM Unit := do
  let aLo ← loadU64 a 0
  let aHi ← loadU64 a 8
  let bLo ← loadU64 b 0
  let bHi ← loadU64 b 8
  SolanaM.require (bLo != 0 || bHi != 0) err
  div128 aHi aLo bHi bLo out

/-- `a / b` on `u128` in memory: panics when `b = 0`. -/
@[noinline] def div128Chk (a b out : Ptr) : SolanaM Unit := do
  let aLo ← loadU64 a 0
  let aHi ← loadU64 a 8
  let bLo ← loadU64 b 0
  let bHi ← loadU64 b 8
  div128 aHi aLo bHi bLo out

end Sol2Lean
