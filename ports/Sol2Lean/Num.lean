/-
  Sol2Lean.Num
  Rust integer arithmetic as Anchor programs are built (`overflow-checks = true` in the release
  profile of every Anchor workspace: an overflow is a panic), its `checked_*().ok_or(err)` forms,
  signed `i64` on two's-complement bits, and `Clock::get()`.

  Check the program's `Cargo.toml` (`[profile.release] overflow-checks`): without it, `+ - *` wrap
  and only explicit `checked_*` calls fail.
-/
import Sol2Lean.Core

open LeanSVM

namespace Sol2Lean

/-! ### `u64` with overflow checks (a panic, as `a + b` with `overflow-checks = true`) -/

/-- `a + b` (u64): panics on overflow. -/
@[noinline] def addChk (a b : UInt64) : SolanaM UInt64 := do
  if a + b < a then rustPanic
  return a + b

/-- `a - b` (u64): panics when `b > a`. -/
@[noinline] def subChk (a b : UInt64) : SolanaM UInt64 := do
  if b > a then rustPanic
  return a - b

/-- `a * b` (u64): panics on overflow. -/
@[noinline] def mulChk (a b : UInt64) : SolanaM UInt64 := do
  if a != 0 && (a * b) / a != b then rustPanic
  return a * b

/-- `a / b` and `a % b` (u64) panic on a zero divisor (always, even without overflow checks). -/
@[noinline] def divChk (a b : UInt64) : SolanaM UInt64 := do
  if b == 0 then rustPanic
  return a / b

/-- `a % b` (u64): panics on a zero divisor. -/
@[noinline] def remChk (a b : UInt64) : SolanaM UInt64 := do
  if b == 0 then rustPanic
  return a % b

/-- `a + b` for a narrower unsigned type whose maximum is `max` (`u32`: `0xFFFFFFFF`, `u16`,
    `u8`): panics above `max`. Operands must already be `≤ max`. -/
@[noinline] def addChkMax (a b max : UInt64) : SolanaM UInt64 := do
  if a + b < a || a + b > max then rustPanic
  return a + b

/-- `a * b` for a narrower unsigned type whose maximum is `max`: panics above `max`. -/
@[noinline] def mulChkMax (a b max : UInt64) : SolanaM UInt64 := do
  if a != 0 && ((a * b) / a != b || a * b > max) then rustPanic
  return a * b

/-! ### `checked_*().ok_or(err)?`: a program error instead of a panic -/

/-- `a.checked_add(b).ok_or(err)?` (u64): fails with `err` on overflow (`aerr code` for a
    program error). -/
@[noinline] def addOr (a b err : UInt64) : SolanaM UInt64 := do
  SolanaM.require (a + b >= a) err
  return a + b

/-- `a.checked_sub(b).ok_or(err)?` (u64). -/
@[noinline] def subOr (a b err : UInt64) : SolanaM UInt64 := do
  SolanaM.require (b <= a) err
  return a - b

/-- `a.checked_mul(b).ok_or(err)?` (u64). -/
@[noinline] def mulOr (a b err : UInt64) : SolanaM UInt64 := do
  SolanaM.require (a == 0 || (a * b) / a == b) err
  return a * b

/-- `a.checked_div(b).ok_or(err)?` (u64): fails with `err` when `b = 0`. -/
@[noinline] def divOr (a b err : UInt64) : SolanaM UInt64 := do
  SolanaM.require (b != 0) err
  return a / b

/-! ### Pure helpers -/

/-- `a.saturating_sub(b)` (u64). -/
@[inline] def satSub (a b : UInt64) : UInt64 := if b > a then 0 else a - b

/-- `a.saturating_add(b)` (u64). -/
@[inline] def satAdd (a b : UInt64) : UInt64 := if a + b < a then 0xFFFFFFFFFFFFFFFF else a + b

/-- `a.min(b)` (u64). -/
@[inline] def minU (a b : UInt64) : UInt64 := if a <= b then a else b

/-- `a.max(b)` (u64). -/
@[inline] def maxU (a b : UInt64) : UInt64 := if a >= b then a else b

/-! ### `i64` on two's-complement bits (`UInt64` cells hold `i64` values as their bits) -/

/-- `(a as i64) < (b as i64)`. -/
@[inline] def sLt (a b : UInt64) : Bool := (a ^^^ 0x8000000000000000) < (b ^^^ 0x8000000000000000)

/-- `(a as i64) <= (b as i64)`. -/
@[inline] def sLe (a b : UInt64) : Bool := (a ^^^ 0x8000000000000000) <= (b ^^^ 0x8000000000000000)

/-- `(a as i64) > (b as i64)`. -/
@[inline] def sGt (a b : UInt64) : Bool := sLt b a

/-- `(a as i64) >= (b as i64)`. -/
@[inline] def sGe (a b : UInt64) : Bool := sLe b a

/-- `(a as i64) < 0`. -/
@[inline] def sNeg (a : UInt64) : Bool := a >= 0x8000000000000000

/-- `a + b` (i64): panics on signed overflow (both operands of one sign, a result of the other). -/
@[noinline] def addChkI64 (a b : UInt64) : SolanaM UInt64 := do
  let r := a + b
  if sNeg a == sNeg b && sNeg r != sNeg a then rustPanic
  return r

/-- `a - b` (i64): panics on signed overflow. -/
@[noinline] def subChkI64 (a b : UInt64) : SolanaM UInt64 := do
  let r := a - b
  if sNeg a != sNeg b && sNeg r != sNeg a then rustPanic
  return r

/-- `a.checked_add(b).ok_or(err)?` (i64). -/
@[noinline] def addOrI64 (a b err : UInt64) : SolanaM UInt64 := do
  let r := a + b
  SolanaM.require (!(sNeg a == sNeg b && sNeg r != sNeg a)) err
  return r

/-- `a.checked_sub(b).ok_or(err)?` (i64). -/
@[noinline] def subOrI64 (a b err : UInt64) : SolanaM UInt64 := do
  let r := a - b
  SolanaM.require (!(sNeg a != sNeg b && sNeg r != sNeg a)) err
  return r

/-! ### `i64` division (`/`, `%`, `checked_*`, `div_euclid`, `rem_euclid`)

Rust's `/` on `i64` rounds toward zero and `%` takes the dividend's sign. Both panic on a zero
divisor and on `i64::MIN / -1` (`i64::MIN % -1`) in every build, overflow checks or not. -/

/-- `i64::MIN`'s bits. -/
abbrev i64Min : UInt64 := 0x8000000000000000

/-- `(a as i64).unsigned_abs()`: `|a|` as a `u64` (`i64::MIN` gives 2⁶³). -/
@[inline] def absI64 (a : UInt64) : UInt64 := if sNeg a then 0 - a else a

/-- `a.abs()` (i64) with `overflow-checks = true`: `|a|`, and a panic on `i64::MIN` (`i64::abs`
    takes the overflow checks of the crate that calls it). Without them, it wraps to `i64::MIN`:
    `absI64`'s bits. -/
@[noinline] def absChkI64 (a : UInt64) : SolanaM UInt64 := do
  if a == i64Min then rustPanic
  return absI64 a

/-- `a.checked_abs().ok_or(err)?` (i64): `err` on `i64::MIN`. -/
@[noinline] def absOrI64 (a err : UInt64) : SolanaM UInt64 := do
  SolanaM.require (a != i64Min) err
  return absI64 a

/-- The divisions Rust refuses: a zero divisor, `i64::MIN / -1`. -/
@[inline] def divFailsI64 (a b : UInt64) : Bool := b == 0 || (a == i64Min && b == 0xFFFFFFFFFFFFFFFF)

/-- `a / b` (i64) rounded toward zero, for `b` that `divFailsI64` accepts. -/
@[inline] def divTruncI64 (a b : UInt64) : UInt64 :=
  let q := absI64 a / absI64 b
  if sNeg a != sNeg b then 0 - q else q

/-- `a % b` (i64), the sign of `a`, for `b` that `divFailsI64` accepts. -/
@[inline] def remTruncI64 (a b : UInt64) : UInt64 :=
  let r := absI64 a % absI64 b
  if sNeg a then 0 - r else r

/-- `a / b` (i64), rounded toward zero: panics on a zero divisor and on `i64::MIN / -1`. -/
@[noinline] def divChkI64 (a b : UInt64) : SolanaM UInt64 := do
  if divFailsI64 a b then rustPanic
  return divTruncI64 a b

/-- `a % b` (i64), the sign of `a`: panics on a zero divisor and on `i64::MIN % -1`. -/
@[noinline] def remChkI64 (a b : UInt64) : SolanaM UInt64 := do
  if divFailsI64 a b then rustPanic
  return remTruncI64 a b

/-- `a * b` (i64): panics on signed overflow (dividing the product back does not give `b`). -/
@[noinline] def mulChkI64 (a b : UInt64) : SolanaM UInt64 := do
  let r := a * b
  if a != 0 && (divFailsI64 r a || divTruncI64 r a != b) then rustPanic
  return r

/-! ### Narrower signed types, held sign-extended to 64 bits -/

/-- The 8 bytes of `x` in the other order (`x.swap_bytes()`). -/
@[inline] def swapBytes (x : UInt64) : UInt64 :=
  let m8 : UInt64 := 0x00ff00ff00ff00ff
  let m16 : UInt64 := 0x0000ffff0000ffff
  let x : UInt64 := ((x >>> (8 : UInt64)) &&& m8) ||| ((x &&& m8) <<< (8 : UInt64))
  let x : UInt64 := ((x >>> (16 : UInt64)) &&& m16) ||| ((x &&& m16) <<< (16 : UInt64))
  (x >>> (32 : UInt64)) ||| (x <<< (32 : UInt64))

/-- The low `bits` bits of `v` (`i8`: 8, `i16`: 16, `i32`: 32) sign-extended to 64. -/
@[inline] def signExt (bits v : UInt64) : UInt64 :=
  let sign := (1 : UInt64) <<< (bits - 1)
  ((v &&& (sign + sign - 1)) ^^^ sign) - sign

/-- `v` if it is a value of the `bits`-bit signed type: panics otherwise, as an overflow does. -/
@[noinline] def fitChkI (bits v : UInt64) : SolanaM UInt64 := do
  if signExt bits v != v then rustPanic
  return v

/-- `a.checked_div(b).ok_or(err)?` (i64): `err` on a zero divisor or `i64::MIN / -1`. -/
@[noinline] def divOrI64 (a b err : UInt64) : SolanaM UInt64 := do
  SolanaM.require (!divFailsI64 a b) err
  return divTruncI64 a b

/-- `a.checked_rem(b).ok_or(err)?` (i64). -/
@[noinline] def remOrI64 (a b err : UInt64) : SolanaM UInt64 := do
  SolanaM.require (!divFailsI64 a b) err
  return remTruncI64 a b

/-- `a.div_euclid(b)` (i64): the `q` of `a = b·q + r` with `0 ≤ r < |b|`, so rounding down when
    `b > 0`. Panics as `/` does. -/
@[noinline] def divEuclidI64 (a b : UInt64) : SolanaM UInt64 := do
  if divFailsI64 a b then rustPanic
  let q := divTruncI64 a b
  if sNeg (remTruncI64 a b) then
    return (if sNeg b then q + 1 else q - 1)
  else
    return q

/-- `a.rem_euclid(b)` (i64): the `r` of `div_euclid`, never negative. Panics as `%` does. -/
@[noinline] def remEuclidI64 (a b : UInt64) : SolanaM UInt64 := do
  if divFailsI64 a b then rustPanic
  let r := remTruncI64 a b
  return (if sNeg r then r + absI64 b else r)

/-- `(v as i64) as u64` reinterpretation is the identity on bits; `u64 as i64` too. A cast
    `(x as i64)` of a `u64` above `i64::MAX` gives a negative value: compare with `sLt`. -/
@[inline] def i64Bits (v : UInt64) : UInt64 := v

/-! ### `Clock::get()?` -/

/-- The word at `off` of `Clock::get()?`. -/
@[noinline] def clockWord (off : UInt64) : SolanaM UInt64 := do
  let b ← stackAlloc 40
  let rc ← getClock b
  SolanaM.require (rc == 0) rc
  loadU64 b off

/-- `Clock::get()?.unix_timestamp` (an `i64`, as its bits). The sysvar is 40 bytes: `slot` (0),
    `epoch_start_timestamp` (8), `epoch` (16), `leader_schedule_epoch` (24), `unix_timestamp`
    (32); `getClock` (LeanSVM) reads it whole. -/
@[noinline] def clockUnixTimestamp : SolanaM UInt64 := do
  let b ← stackAlloc 40
  let rc ← getClock b
  SolanaM.require (rc == 0) rc
  loadU64 b 32

/-- `Clock::get()?.slot`. -/
@[noinline] def clockSlot : SolanaM UInt64 := do
  let b ← stackAlloc 40
  let rc ← getClock b
  SolanaM.require (rc == 0) rc
  loadU64 b 0

/-- `Clock::get()?.epoch`. -/
@[noinline] def clockEpoch : SolanaM UInt64 := do
  let b ← stackAlloc 40
  let rc ← getClock b
  SolanaM.require (rc == 0) rc
  loadU64 b 16

end Sol2Lean
