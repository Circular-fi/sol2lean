/-
  Sol2Lean.Float
  IEEE 754 binary64 (Rust `f64`) in software, bit for bit what a Rust program compiled for sBPF
  computes. sBPF has no floating point: rustc lowers `f64` arithmetic to compiler-builtins'
  soft-float (`__adddf3`, `__subdf3`, `__muldf3`, `__divdf3`, `__floatundidf`, `__floatdidf`, the
  comparison and `fptoui.sat`/`fptosi.sat` helpers), round to nearest, ties to even, subnormals
  supported. An `f64` is its bit pattern in a `UInt64`.

  NaN results are those of compiler-builtins (platform-tools v1.54 / v1.57 sources, checked
  against them compiled natively):
  * `+` / `-`: a NaN operand `x` gives `(x & !SIGN) | QUIET` — the sign is dropped; `a` is looked
    at before `b` (for `a - b` the operand `b` is negated first, which the sign drop hides);
  * `*` / `/`: a NaN operand `x` gives `x | QUIET` (sign kept); `a` before `b`;
  * invalid operations (`inf - inf`, `0 * inf`, `0 / 0`, `inf / inf`) give `0x7FF8000000000000`.

  Internal form of a finite nonzero magnitude: a significand `sig` with bit 63 set and a biased
  exponent `be` offset by `kOff` (so it never wraps): the value is
  `sig / 2^63 * 2^(be - kOff - 1023)`. Bits of `sig` below the rounding point only matter as
  "zero or not" (sticky), which is how every operation feeds `pack`.
-/
import Sol2Lean.U128

open LeanSVM

namespace Sol2Lean

namespace F64

/-- Termination of the fuel loops: `fuel ≠ 0 → fuel - 1 < fuel`. -/
theorem fuelDec {x : UInt64} (h : ¬ x = 0) : (x - 1).toNat < x.toNat := by
  have h1 : (1 : UInt64).toNat = 1 := rfl
  have hpos : 0 < x.toNat := by
    have hne : x.toNat ≠ 0 := fun hz => h (UInt64.toNat_inj.mp (by rw [hz]; rfl))
    omega
  rw [UInt64.toNat_sub_of_le, h1]
  · omega
  · exact UInt64.le_iff_toNat_le.mpr (by rw [h1]; omega)

abbrev signBit : UInt64 := 0x8000000000000000
abbrev absMask : UInt64 := 0x7FFFFFFFFFFFFFFF
abbrev infRep : UInt64 := 0x7FF0000000000000
abbrev quietBit : UInt64 := 0x0008000000000000
abbrev qnanRep : UInt64 := 0x7FF8000000000000
abbrev fracMask : UInt64 := 0x000FFFFFFFFFFFFF
abbrev implicitBit : UInt64 := 0x0010000000000000
/-- Exponent offset of the internal form (keeps biased exponents of products / quotients ≥ 0). -/
abbrev kOff : UInt64 := 4096

/-- Leading zero bits of `x` (`x ≠ 0`; gives 63 for `x = 0`). -/
@[noinline] def clz (x : UInt64) : UInt64 :=
  let n1 : UInt64 := if x >>> 32 == 0 then 32 else 0
  let x1 := x <<< n1
  let n2 : UInt64 := if x1 >>> 48 == 0 then 16 else 0
  let x2 := x1 <<< n2
  let n3 : UInt64 := if x2 >>> 56 == 0 then 8 else 0
  let x3 := x2 <<< n3
  let n4 : UInt64 := if x3 >>> 60 == 0 then 4 else 0
  let x4 := x3 <<< n4
  let n5 : UInt64 := if x4 >>> 62 == 0 then 2 else 0
  let x5 := x4 <<< n5
  let n6 : UInt64 := if x5 >>> 63 == 0 then 1 else 0
  n1 + n2 + n3 + n4 + n5 + n6

/-- Significand of the finite nonzero magnitude `x` (sign cleared), shifted so bit 63 is set. -/
@[noinline] def normSig (x : UInt64) : UInt64 :=
  let m := x &&& fracMask
  if x >>> 52 == 0 then m <<< clz m else (m ||| implicitBit) <<< 11

/-- Biased exponent + `kOff` of the finite nonzero magnitude `x`, matching `normSig`
    (subnormals get `kOff + 12 - clz m ≤ kOff`). -/
@[noinline] def normExp (x : UInt64) : UInt64 :=
  let e := x >>> 52
  if e == 0 then kOff + 12 - clz (x &&& fracMask) else kOff + e

/-- High 64 bits of the 128-bit product `a * b`. -/
@[inline] def mulHi (a b : UInt64) : UInt64 :=
  let aL := a &&& m32
  let aH := a >>> 32
  let bL := b &&& m32
  let bH := b >>> 32
  let ll := aL * bL
  let lh := aL * bH
  let hl := aH * bL
  let hh := aH * bH
  let mid := (ll >>> 32) + (lh &&& m32) + (hl &&& m32)
  hh + (lh >>> 32) + (hl >>> 32) + (mid >>> 32)

/-- Round `sig / 2^63 * 2^(be - kOff - 1023)` (bit 63 of `sig` set; its low bits carry the
    sticky information) to the nearest `f64`, ties to even, with sign `sign` (0 or `signBit`):
    overflow gives ±inf, tiny results become subnormal or ±0. -/
@[noinline] def pack (sign be sig : UInt64) : UInt64 :=
  if be >= kOff + 2047 then sign ||| infRep
  else if be >= kOff + 1 then
    let q := sig >>> 11
    let rem := sig &&& 0x7FF
    let r := sign ||| (((be - kOff - 1) <<< 52) + q)
    if rem > 0x400 || (rem == 0x400 && (q &&& 1) == 1) then r + 1 else r
  else
    -- subnormal: the result is `sig >> t` units of 2^-1074, `t = 12 - (be - kOff) ≥ 12`
    let t := kOff + 12 - be
    if t >= 65 then sign
    else if t == 64 then (if sig > signBit then sign ||| 1 else sign)
    else
      let q := sig >>> t
      let rem := sig &&& (((1 : UInt64) <<< t) - 1)
      let half := (1 : UInt64) <<< (t - 1)
      let r := sign ||| q
      if rem > half || (rem == half && (q &&& 1) == 1) then r + 1 else r

/-! ### Arithmetic cores (pure) -/

/-- `x + y` for finite nonzero `x`, `y` with `|x| ≥ |y|`. Significands sit at bit 62 (room for the
    carry, ≥ 10 zero guard bits below); `y` is aligned with a sticky bit, exact cancellation gives +0. -/
@[noinline] def addCore (x y : UInt64) : UInt64 :=
  let xa := x &&& absMask
  let ya := y &&& absMask
  let ex := normExp xa
  let sx := normSig xa >>> 1
  let sy := normSig ya >>> 1
  let d := ex - normExp ya
  let syA :=
    if d == 0 then sy
    else if d >= 64 then 1
    else (sy >>> d) ||| (if sy <<< (64 - d) == 0 then 0 else 1)
  let s := if ((x ^^^ y) &&& signBit) == 0 then sx + syA else sx - syA
  if s == 0 then 0
  else
    let lz := clz s
    pack (x &&& signBit) (ex + 1 - lz) (s <<< lz)

/-- `a + b` as compiler-builtins `__adddf3` (special cases in its order). -/
def add (a b : UInt64) : UInt64 :=
  let aa := a &&& absMask
  let ba := b &&& absMask
  if aa - 1 >= infRep - 1 || ba - 1 >= infRep - 1 then
    if aa > infRep then aa ||| quietBit
    else if ba > infRep then ba ||| quietBit
    else if aa == infRep then (if (a ^^^ b) == signBit then qnanRep else a)
    else if ba == infRep then b
    else if aa == 0 then (if ba == 0 then a &&& b else b)
    else a
  else if ba > aa then addCore b a
  else addCore a b

/-- `a * b` as compiler-builtins `__muldf3`. -/
def mul (a b : UInt64) : UInt64 :=
  let aa := a &&& absMask
  let ba := b &&& absMask
  let sign := (a ^^^ b) &&& signBit
  if aa > infRep then a ||| quietBit
  else if ba > infRep then b ||| quietBit
  else if aa == infRep then (if ba != 0 then aa ||| sign else qnanRep)
  else if ba == infRep then (if aa != 0 then ba ||| sign else qnanRep)
  else if aa == 0 || ba == 0 then sign
  else
    let sa := normSig aa
    let sb := normSig ba
    let e := normExp aa + normExp ba - kOff - 1023
    let hi := mulHi sa sb
    let lo := sa * sb
    if hi >>> 63 != 0 then
      pack sign (e + 1) (hi ||| (if lo == 0 then 0 else 1))
    else
      pack sign e ((hi <<< 1) ||| (lo >>> 63) ||| (if lo <<< 1 == 0 then 0 else 1))

/-- `⌊(u1·2^64 + u0) / v⌋` with the remainder's sticky bit OR-ed into bit 0, for `u1 < v` and
    `v ≥ 2^63`: schoolbook division in base 2^32 (Hacker's Delight `divlu`); each estimated digit
    is too large by at most 2, hence the two unrolled corrections. Products that could wrap are
    only looked at when the `≥ b` test before them is false. -/
@[noinline] def divQ (u1 u0 v : UInt64) : UInt64 :=
  let b : UInt64 := 0x100000000
  let vn1 := v >>> 32
  let vn0 := v &&& m32
  let un1 := u0 >>> 32
  let un0 := u0 &&& m32
  -- high quotient digit
  let q1a := u1 / vn1
  let r1a := u1 - q1a * vn1
  let c1 := q1a >= b || q1a * vn0 > ((r1a <<< 32) ||| un1)
  let q1b := if c1 then q1a - 1 else q1a
  let r1b := if c1 then r1a + vn1 else r1a
  let c2 := c1 && r1b < b && (q1b >= b || q1b * vn0 > ((r1b <<< 32) ||| un1))
  let q1 := if c2 then q1b - 1 else q1b
  let un21 := (u1 <<< 32) + un1 - q1 * v
  -- low quotient digit
  let q0a := un21 / vn1
  let r0a := un21 - q0a * vn1
  let d1 := q0a >= b || q0a * vn0 > ((r0a <<< 32) ||| un0)
  let q0b := if d1 then q0a - 1 else q0a
  let r0b := if d1 then r0a + vn1 else r0a
  let d2 := d1 && r0b < b && (q0b >= b || q0b * vn0 > ((r0b <<< 32) ||| un0))
  let q0 := if d2 then q0b - 1 else q0b
  let rem := (un21 <<< 32) + un0 - q0 * v
  (q1 <<< 32) ||| q0 ||| (if rem == 0 then 0 else 1)

/-- `v as f64`: exact below 2^53, rounded to nearest (ties to even) above. -/
def ofU64 (v : UInt64) : UInt64 :=
  if v == 0 then 0
  else
    let lz := clz v
    pack 0 (kOff + 1023 + 63 - lz) (v <<< lz)

/-- Truncated `|a|` as an integer for a finite `a` with biased exponent `ef < 1087`. -/
@[inline] def truncMag (aa ef : UInt64) : UInt64 :=
  if ef < 1023 then 0
  else
    let m := (aa &&& fracMask) ||| implicitBit
    if ef >= 1075 then m <<< (ef - 1075) else m >>> (1075 - ef)

/-- `a < b`, IEEE (NaN → false, -0 = +0). -/
def lt (a b : UInt64) : Bool :=
  let aa := a &&& absMask
  let ba := b &&& absMask
  if aa > infRep || ba > infRep then false
  else if (aa ||| ba) == 0 then false
  else
    let sa := a >>> 63
    let sb := b >>> 63
    if sa != sb then sa == 1
    else if sa == 0 then a < b
    else a > b

/-- `a == b`, IEEE (NaN → false, -0 = +0). -/
def eq (a b : UInt64) : Bool :=
  let aa := a &&& absMask
  let ba := b &&& absMask
  if aa > infRep || ba > infRep then false
  else a == b || (aa ||| ba) == 0

/-! ### Big naturals for exact decimal output

`n` 64-bit limbs at `p`, least significant first. -/

/-- `p[0..n) *= k` (`k < 2^32`) from limb `i` on with the incoming `carry`; returns the new length. -/
def bnMulLoop (p k n i carry : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return n
  else if i >= n then
    if carry == 0 then return n
    else
      storeU64 p (i * 8) carry
      return n + 1
  else
    let x ← loadU64 p (i * 8)
    let lo := (x &&& m32) * k + carry
    let hi := (x >>> 32) * k + (lo >>> 32)
    storeU64 p (i * 8) ((lo &&& m32) ||| (hi <<< 32))
    bnMulLoop p k n (i + 1) (hi >>> 32) (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuelDec h

/-- `10^k` for `k ≤ 9`. -/
def pow10 (k : UInt64) : UInt64 :=
  if k == 0 then 1 else if k == 1 then 10 else if k == 2 then 100 else if k == 3 then 1000
  else if k == 4 then 10000 else if k == 5 then 100000 else if k == 6 then 1000000
  else if k == 7 then 10000000 else if k == 8 then 100000000 else 1000000000

/-- `p[0..n) *= 10^e` (9 digits per step); returns the new length. -/
def bnMulPow10 (p n e : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return n
  else if e == 0 then return n
  else
    let k := if e >= 9 then 9 else e
    let n' ← bnMulLoop p (pow10 k) n 0 0 (n + 1)
    bnMulPow10 p n' (e - k) (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuelDec h

/-- `p[0..i) /= d` (`d < 2^32`), limb `i - 1` first, `rem` the running remainder; returns the
    final remainder. -/
def bnDivLoop (p d rem : UInt64) (i : UInt64) : SolanaM UInt64 := do
  if h : i = 0 then return rem
  else
    let x ← loadU64 p ((i - 1) * 8)
    let t1 := (rem <<< 32) ||| (x >>> 32)
    let t2 := ((t1 % d) <<< 32) ||| (x &&& m32)
    storeU64 p ((i - 1) * 8) (((t1 / d) <<< 32) ||| (t2 / d))
    bnDivLoop p d (t2 % d) (i - 1)
termination_by i.toNat
decreasing_by exact fuelDec h

/-- Length of `p[0..n)` without its zero top limbs. -/
def bnTrim (p n : UInt64) : SolanaM UInt64 := do
  if h : n = 0 then return 0
  else if (← loadU64 p ((n - 1) * 8)) != 0 then return n
  else bnTrim p (n - 1)
termination_by n.toNat
decreasing_by exact fuelDec h

/-- Some limb of `p[0..k)` is nonzero. -/
def bnAnyNz (p k : UInt64) : SolanaM Bool := do
  if h : k = 0 then return false
  else if (← loadU64 p ((k - 1) * 8)) != 0 then return true
  else bnAnyNz p (k - 1)
termination_by k.toNat
decreasing_by exact fuelDec h

/-- Zero `p[0..k)`. -/
def bnZero (p k : UInt64) : SolanaM Unit := do
  if h : k = 0 then return ()
  else
    storeU64 p ((k - 1) * 8) 0
    bnZero p (k - 1)
termination_by k.toNat
decreasing_by exact fuelDec h

/-- `p[j] := p[j+L] >> b | p[j+L+1] << (64 - b)` for `j = i, i+1, …` (`fuel` limbs); limbs at
    or above `n` read as 0. In place: limb `j` is written after limbs `≥ j` are read. -/
def bnShrLoop (p L b n i : UInt64) (fuel : UInt64) : SolanaM Unit := do
  if h : fuel = 0 then return ()
  else
    let lo ← loadU64 p ((i + L) * 8)
    let hiP ← if b != 0 && i + L + 1 < n then do
        let y ← loadU64 p ((i + L + 1) * 8)
        pure (y <<< (64 - b))
      else pure 0
    storeU64 p (i * 8) ((lo >>> b) ||| hiP)
    bnShrLoop p L b n (i + 1) (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuelDec h

/-- `p[0..n) += 1` from limb `i` (carry propagation); returns the new length. -/
def bnInc (p n i : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return n
  else if i >= n then
    storeU64 p (i * 8) 1
    return n + 1
  else
    let x := (← loadU64 p (i * 8)) + 1
    storeU64 p (i * 8) x
    if x == 0 then bnInc p n (i + 1) (fuel - 1) else return n
termination_by fuel.toNat
decreasing_by exact fuelDec h

/-- `p[0..n) := p / 2^s` rounded half to even (`s ≥ 1`); returns the new length. -/
def bnShrRound (p n s : UInt64) : SolanaM UInt64 := do
  let hl := (s - 1) >>> 6
  let hb := (s - 1) &&& 63
  let hw ← if hl < n then loadU64 p (hl * 8) else pure 0
  let half := (hw >>> hb) &&& 1
  let below ← bnAnyNz p (if hl < n then hl else n)
  let sticky := below || (hw &&& (((1 : UInt64) <<< hb) - 1)) != 0
  let L := s >>> 6
  let n1 := if L >= n then 0 else n - L
  bnShrLoop p L (s &&& 63) n 0 n1
  let n2 ← bnTrim p n1
  let lsb ← if n2 == 0 then pure 0 else loadU64 p 0
  if half != 0 && (sticky || (lsb &&& 1) != 0) then bnInc p n2 0 (n2 + 1)
  else return n2

/-- Decimal digits of `p[0..n)`, least significant first, at `dst + pos`, with a `.` after the
    first `fd` digits when `fd > 0` and at least `fd + 1` digits. `chunk` holds the `left` digits
    not yet written of the last base-10^9 remainder. Returns the end position. -/
def emitRev (p dst fd n chunk left cnt pos : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return pos
  else if n == 0 && chunk == 0 && cnt > fd then return pos
  else if left == 0 && n != 0 then
    let r ← bnDivLoop p 1000000000 0 n
    let n' ← bnTrim p n
    emitRev p dst fd n' r 9 cnt pos (fuel - 1)
  else
    storeU8 dst pos ((chunk % 10).toUInt8 + 48)
    let left' := if left == 0 then 0 else left - 1
    if cnt + 1 == fd then
      storeU8 dst (pos + 1) 46
      emitRev p dst fd n (chunk / 10) left' (cnt + 1) (pos + 2) (fuel - 1)
    else
      emitRev p dst fd n (chunk / 10) left' (cnt + 1) (pos + 1) (fuel - 1)
termination_by fuel.toNat
decreasing_by all_goals exact fuelDec h

/-- Reverse `dst[i..=j]` in place. -/
def revBytes (dst i j : UInt64) (fuel : UInt64) : SolanaM Unit := do
  if h : fuel = 0 then return ()
  else if i >= j then return ()
  else
    let x ← loadU8 dst i
    let y ← loadU8 dst j
    storeU8 dst i y
    storeU8 dst j x
    revBytes dst (i + 1) (j - 1) (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuelDec h

/-- `k` ASCII zeros at `dst`. -/
def fillZeros (dst k : UInt64) : SolanaM Unit := do
  if h : k = 0 then return ()
  else
    storeU8 dst (k - 1) 48
    fillZeros dst (k - 1)
termination_by k.toNat
decreasing_by exact fuelDec h

end F64

/-! ### Public API (an `f64` is its bit pattern) -/

/-- `v as f64` for `v : u64` (compiler-builtins `__floatundidf`: round to nearest, ties to even). -/
@[noinline] def f64OfU64 (v : UInt64) : SolanaM UInt64 :=
  return F64.ofU64 v

/-- `(v as i64) as f64`, `v` holding the two's-complement bits (`__floatdidf`). -/
@[noinline] def f64OfI64 (v : UInt64) : SolanaM UInt64 :=
  if v >>> 63 == 0 then return F64.ofU64 v
  else return F64.signBit ||| F64.ofU64 (0 - v)

/-- `a + b` (`__adddf3`): IEEE round to nearest even, subnormals, ±inf, signed zeros. NaN operand
    `x` → `(x & !SIGN) | QUIET` (`a` checked first); `inf + -inf` → `0x7FF8000000000000`. -/
@[noinline] def f64Add (a b : UInt64) : SolanaM UInt64 :=
  return F64.add a b

/-- `a - b` (`__subdf3` = `__adddf3(a, -b)`, same NaN rules as `f64Add`). -/
@[noinline] def f64Sub (a b : UInt64) : SolanaM UInt64 :=
  f64Add a (b ^^^ F64.signBit)

/-- `a * b` (`__muldf3`). NaN operand `x` → `x | QUIET` (`a` first, sign kept);
    `0 * inf` → `0x7FF8000000000000`. -/
@[noinline] def f64Mul (a b : UInt64) : SolanaM UInt64 :=
  return F64.mul a b

/-- `a / b` (`__divdf3`). NaN operand `x` → `x | QUIET` (`a` first, sign kept); `0/0`, `inf/inf` →
    `0x7FF8000000000000`; `x/0` → ±inf; `x/inf` → ±0. -/
@[noinline] def f64Div (a b : UInt64) : SolanaM UInt64 := do
  let aa := a &&& F64.absMask
  let ba := b &&& F64.absMask
  let sign := (a ^^^ b) &&& F64.signBit
  if aa > F64.infRep then return a ||| F64.quietBit
  else if ba > F64.infRep then return b ||| F64.quietBit
  else if aa == F64.infRep then return (if ba == F64.infRep then F64.qnanRep else aa ||| sign)
  else if ba == F64.infRep then return sign
  else if aa == 0 then return (if ba == 0 then F64.qnanRep else sign)
  else if ba == 0 then return F64.infRep ||| sign
  else
    let sa := F64.normSig aa
    let sb := F64.normSig ba
    let e := F64.normExp aa + F64.kOff + 1023 - F64.normExp ba
    -- 64 quotient bits (top bit set) + sticky: ⌊sa·2^63 / sb⌋ when sa ≥ sb, else ⌊sa·2^64 / sb⌋
    if sa >= sb then return F64.pack sign e (F64.divQ (sa >>> 1) (sa <<< 63) sb)
    else return F64.pack sign (e - 1) (F64.divQ sa 0 sb)

/-- `a as u64` (Rust saturating cast): truncation toward zero, NaN → 0, negative → 0,
    `≥ 2^64` (and +inf) → `u64::MAX`. -/
@[noinline] def f64ToU64 (a : UInt64) : SolanaM UInt64 :=
  let aa := a &&& F64.absMask
  if aa > F64.infRep || a >>> 63 != 0 then return 0
  else
    let ef := aa >>> 52
    if ef >= 1087 then return 0xFFFFFFFFFFFFFFFF
    else return F64.truncMag aa ef

/-- `a as i64` (Rust saturating cast) as two's-complement bits: truncation toward zero, NaN → 0,
    `≥ 2^63` → `i64::MAX`, `≤ -2^63` → `i64::MIN`. -/
@[noinline] def f64ToI64 (a : UInt64) : SolanaM UInt64 :=
  let aa := a &&& F64.absMask
  let neg := a >>> 63 != 0
  if aa > F64.infRep then return 0
  else
    let ef := aa >>> 52
    if ef >= 1086 then return (if neg then 0x8000000000000000 else 0x7FFFFFFFFFFFFFFF)
    else
      let m := F64.truncMag aa ef
      return (if neg then 0 - m else m)

/-- `a < b` (IEEE: false when either is NaN; `-0 < +0` is false). -/
@[noinline] def f64Lt (a b : UInt64) : SolanaM Bool :=
  return F64.lt a b

/-- `a <= b` (IEEE: false when either is NaN; `-0 <= +0`). -/
@[noinline] def f64Le (a b : UInt64) : SolanaM Bool :=
  return F64.lt a b || F64.eq a b

/-- `a == b` (IEEE: NaN is unequal to everything, `-0 == +0`). -/
@[noinline] def f64Eq (a b : UInt64) : SolanaM Bool :=
  return F64.eq a b

/-- Writes what Rust's `format!("{:.prec$}", a)` writes, at `buf + off`; returns the new offset
    (as `fmtU64`). Exact for every `f64` and every `prec`: the exact binary value rounded to `prec`
    decimals, ties to even; `-` for any negative sign bit (`-0.0` → "-0.00", `-0.4` at 0 → "-0");
    "NaN" (any sign), "inf", "-inf" whatever `prec`. Output length is `sign + integer digits
    (≤ 309) + (prec > 0 ? 1 + prec : 0)`; the caller sizes `buf`. Uses 480 bytes of stack. -/
@[noinline] def fmtF64Fixed (buf off a prec : UInt64) : SolanaM UInt64 := do
  let aa := a &&& F64.absMask
  if aa > F64.infRep then
    storeU8 buf off 78
    storeU8 buf (off + 1) 97
    storeU8 buf (off + 2) 78
    return off + 3
  else
    let neg := a >>> 63 != 0
    if neg then storeU8 buf off 45
    let o1 := if neg then off + 1 else off
    if aa == F64.infRep then
      storeU8 buf o1 105
      storeU8 buf (o1 + 1) 110
      storeU8 buf (o1 + 2) 102
      return o1 + 3
    else
      -- |a| = mant * 2^(eb - 1075); the bignum gets ≤ 58 limbs (mant * 10^1074 < 2^3621)
      let p ← stackAlloc 480
      let ef := aa >>> 52
      let mant := if ef == 0 then aa else (aa &&& F64.fracMask) ||| F64.implicitBit
      let eb := if ef == 0 then 1 else ef
      let dst := buf + o1
      if eb >= 1075 then
        -- an integer: mant << e, no fraction digits to compute
        let e := eb - 1075
        let L := e >>> 6
        let b := e &&& 63
        F64.bnZero p L
        storeU64 p (L * 8) (mant <<< b)
        storeU64 p (L * 8 + 8) (if b == 0 then 0 else mant >>> (64 - b))
        let n ← F64.bnTrim p (L + 2)
        let len ← F64.emitRev p dst 0 n 0 0 0 0 (n * 40 + 8)
        F64.revBytes dst 0 (len - 1) len
        if prec == 0 then return o1 + len
        else
          storeU8 dst len 46
          F64.fillZeros (dst + len + 1) prec
          return o1 + len + 1 + prec
      else
        -- s fraction bits: the exact expansion has s decimals; compute the first fd of them
        -- as round(mant * 10^fd / 2^s), the rest (prec - fd) are zeros
        let s := 1075 - eb
        let fd := if prec < s then prec else s
        storeU64 p 0 mant
        let n0 : UInt64 := if mant == 0 then 0 else 1
        let n1 ← F64.bnMulPow10 p n0 fd fd
        let n2 ← F64.bnShrRound p n1 s
        let len ← F64.emitRev p dst fd n2 0 0 0 0 (2 * fd + n2 * 40 + 48)
        F64.revBytes dst 0 (len - 1) len
        F64.fillZeros (dst + len) (prec - fd)
        return o1 + len + (prec - fd)

end Sol2Lean
