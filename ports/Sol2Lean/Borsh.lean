/-
  Sol2Lean.Borsh
  Dynamic Borsh without a heap: `String` / `Vec<String>` are read as slices of the buffer they
  live in (instruction data or account data) and written back with `memcpy`. Validation follows
  Rust exactly: Borsh `String` is `String::from_utf8` (`core::str::from_utf8` rules), lengths are
  `u32` little-endian, and running out of bytes is an error.

  Also: the text Rust's formatting machinery would print — base58 for `Pubkey` (`Display`) and
  `<str as Debug>` escaping (exact for ASCII; non-ASCII printable characters are copied as is,
  see docs/phase0/GATE-DYNAMIC.md).
-/
import Sol2Lean.Core
import Sol2Lean.U128

open LeanSVM

namespace Sol2Lean

/-- Termination of the fuel-driven loops below: `fuel ≠ 0 → (fuel - 1) < fuel`. -/
theorem fuel_dec {x : UInt64} (h : ¬ x = 0) : (x - 1).toNat < x.toNat := by
  have h1 : (1 : UInt64).toNat = 1 := rfl
  have hpos : 0 < x.toNat := by
    have hne : x.toNat ≠ 0 := fun hz => h (UInt64.toNat_inj.mp (by rw [hz]; rfl))
    omega
  rw [UInt64.toNat_sub_of_le, h1]
  · omega
  · exact UInt64.le_iff_toNat_le.mpr (by rw [h1]; omega)

/-- Lowercase hex digit of a nibble. -/
@[inline] def hexNib (n : UInt8) : UInt8 := if n < 10 then n + 48 else n + 87

/-! ### UTF-8 (`core::str::from_utf8`) -/

/-- Continuation byte `0x80..=0xBF`. -/
@[inline] def isCont (b : UInt8) : Bool := b >= 0x80 && b <= 0xBF

/-- Validate `len` bytes at `p` from offset `i` on; `fuel` bounds the steps. -/
def utf8Loop (p len i : UInt64) (fuel : UInt64) : SolanaM Bool := do
  if h : fuel = 0 then return false
  else if i >= len then return true
  else
    -- ASCII fast path: 8 bytes at a time when none has the high bit (as `core::str` does)
    if i + 8 <= len && ((← loadU64 p i) &&& 0x8080808080808080) == 0 then
      utf8Loop p len (i + 8) (fuel - 1)
    else
    let b ← loadU8 p i
    if b < 0x80 then
      utf8Loop p len (i + 1) (fuel - 1)
    else
      -- width and the allowed range of the second byte
      let w : UInt64 :=
        if b >= 0xC2 && b <= 0xDF then 2
        else if b >= 0xE0 && b <= 0xEF then 3
        else if b >= 0xF0 && b <= 0xF4 then 4
        else 0
      if w == 0 || i + w > len then return false
      else
        let b1 ← loadU8 p (i + 1)
        let lo : UInt8 := if b == 0xE0 then 0xA0 else if b == 0xF0 then 0x90 else 0x80
        let hi : UInt8 := if b == 0xED then 0x9F else if b == 0xF4 then 0x8F else 0xBF
        if b1 < lo || b1 > hi then return false
        else if w >= 3 && !isCont (← loadU8 p (i + 2)) then return false
        else if w == 4 && !isCont (← loadU8 p (i + 3)) then return false
        else utf8Loop p len (i + w) (fuel - 1)
termination_by fuel.toNat
decreasing_by all_goals exact fuel_dec h

@[noinline] def utf8Valid (p len : UInt64) : SolanaM Bool :=
  utf8Loop p len 0 (len + 1)

/-! ### Reading (zero-copy)

A reader is a 24-byte cell `r`: `[0] cursor · [8] end · [16] scratch`. -/

@[inline] def rdInit (r start stop : Ptr) : SolanaM Unit := do
  storeU64 r 0 start
  storeU64 r 8 stop

/-- Read `n` raw bytes; returns their address. `err` when fewer than `n` bytes remain. -/
@[noinline] def rdBytes (r : Ptr) (n err : UInt64) : SolanaM Ptr := do
  let cur ← loadU64 r 0
  let stop ← loadU64 r 8
  SolanaM.require (cur <= stop && n <= stop - cur) err
  storeU64 r 0 (cur + n)
  return cur

@[noinline] def rdU32 (r : Ptr) (err : UInt64) : SolanaM UInt64 := do
  let p ← rdBytes r 4 err
  return (← loadU32 p 0).toUInt64

@[noinline] def rdU64 (r : Ptr) (err : UInt64) : SolanaM UInt64 := do
  let p ← rdBytes r 8 err
  loadU64 p 0

@[noinline] def rdU8 (r : Ptr) (err : UInt64) : SolanaM UInt8 := do
  let p ← rdBytes r 1 err
  loadU8 p 0

/-- Borsh `u16` (little-endian), as a `UInt64`. -/
@[noinline] def rdU16 (r : Ptr) (err : UInt64) : SolanaM UInt64 := do
  let p ← rdBytes r 2 err
  return (← loadU16 p 0).toUInt64

/-- Borsh `bool`: one byte, 0 or 1 (borsh 1.x rejects anything else). -/
@[noinline] def rdBool (r : Ptr) (err : UInt64) : SolanaM Bool := do
  let b ← rdU8 r err
  SolanaM.require (b <= 1) err
  return b == 1

/-- `n` Borsh `bool`s in a row. -/
def rdBools (r : Ptr) (err : UInt64) (n : UInt64) : SolanaM Unit := do
  if h : n = 0 then return ()
  else
    let _ ← rdBool r err
    rdBools r err (n - 1)
termination_by n.toNat
decreasing_by exact fuel_dec h

/-- Borsh `String`: `u32` length, bytes, valid UTF-8. Writes `(ptr, len)` at `out`. -/
@[noinline] def rdString (r out : Ptr) (err : UInt64) : SolanaM Unit := do
  let n ← rdU32 r err
  let p ← rdBytes r n err
  SolanaM.require (← utf8Valid p n) err
  storeU64 out 0 p
  storeU64 out 8 n

/-- The checks of `rdString`, with nothing kept. -/
@[noinline] def skipString (r : Ptr) (err : UInt64) : SolanaM Unit := do
  let n ← rdU32 r err
  let p ← rdBytes r n err
  SolanaM.require (← utf8Valid p n) err

/-- Borsh `Vec<String>` elements (after the `u32` count): validates `count` strings. -/
def rdStrings (r tmp : Ptr) (err : UInt64) (count : UInt64) : SolanaM Unit := do
  if h : count = 0 then return ()
  else
    rdString r tmp err
    rdStrings r tmp err (count - 1)
termination_by count.toNat
decreasing_by exact fuel_dec h

/-- Borsh `Vec<String>`: returns `(start of the encoding, its byte length, count)` at `out`. -/
@[noinline] def rdVecString (r out : Ptr) (err : UInt64) : SolanaM Unit := do
  let start ← loadU64 r 0
  let n ← rdU32 r err
  let tmp ← stackAlloc 16
  rdStrings r tmp err n
  storeU64 out 0 start
  storeU64 out 8 ((← loadU64 r 0) - start)
  storeU64 out 16 n

/-! ### Writing (exit serialization)

A writer is a 16-byte cell `w`: `[0] cursor · [8] end`. Writing past the end is Anchor's
`AccountDidNotSerialize` (its `BpfWriter` refuses to write beyond the account data). -/

@[noinline] def wrBytes (w src n : UInt64) : SolanaM Unit := do
  let cur ← loadU64 w 0
  let stop ← loadU64 w 8
  requireA (cur <= stop && n <= stop - cur) AErr.accountDidNotSerialize
  memcpy cur src n
  storeU64 w 0 (cur + n)

/-- `wrBytes` for in-place re-serialization: bytes already at the cursor are not copied
    (`sol_memcpy_` refuses overlapping ranges, and an unchanged field overlaps itself). -/
@[noinline] def wrBytesKeep (w src n : UInt64) : SolanaM Unit := do
  let cur ← loadU64 w 0
  let stop ← loadU64 w 8
  requireA (cur <= stop && n <= stop - cur) AErr.accountDidNotSerialize
  if src != cur then memcpy cur src n
  storeU64 w 0 (cur + n)

@[noinline] def wrU64 (w v : UInt64) : SolanaM Unit := do
  let t ← stackAlloc 8
  storeU64 t 0 v
  wrBytes w t 8

@[noinline] def wrU8 (w v : UInt64) : SolanaM Unit := do
  let t ← stackAlloc 8
  storeU8 t 0 v.toUInt8
  wrBytes w t 1

@[noinline] def wrU16 (w v : UInt64) : SolanaM Unit := do
  let t ← stackAlloc 8
  storeU16 t 0 v.toUInt16
  wrBytes w t 2

@[noinline] def wrU32 (w v : UInt64) : SolanaM Unit := do
  let t ← stackAlloc 8
  storeU32 t 0 v.toUInt32
  wrBytes w t 4

/-! ### Base58 (`Pubkey` / `Address` `Display`)

The key is held as 8 big-endian 32-bit limbs (one per 8-byte cell) so each division by 58 takes
8 steps instead of 32. -/

/-- Divide the 8-limb number at `num` by 58 in place; returns the remainder. -/
def div58 (num : Ptr) (i rem : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return rem
  else
    let limb ← loadU64 num (8 * i)
    let cur := (rem <<< 32) ||| limb
    storeU64 num (8 * i) (cur / 58)
    div58 num (i + 1) (cur % 58) (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- True when the 8 limbs at `num` are all zero. -/
@[inline] def isZeroLimbs (num : Ptr) : SolanaM Bool := do
  let a ← loadU64 num 0
  let b ← loadU64 num 8
  let c ← loadU64 num 16
  let d ← loadU64 num 24
  let e ← loadU64 num 32
  let f ← loadU64 num 40
  let g ← loadU64 num 48
  let k ← loadU64 num 56
  return (a ||| b ||| c ||| d ||| e ||| f ||| g ||| k) == 0

/-- Base58 alphabet digit. -/
@[inline] def b58Char (d : UInt64) : UInt8 :=
  if d < 9 then (d + 49).toUInt8                       -- '1'..'9'
  else if d < 17 then (d - 9 + 65).toUInt8              -- 'A'..'H'
  else if d < 22 then (d - 17 + 74).toUInt8             -- 'J'..'N'
  else if d < 33 then (d - 22 + 80).toUInt8             -- 'P'..'Z'
  else if d < 44 then (d - 33 + 97).toUInt8             -- 'a'..'k'
  else (d - 44 + 109).toUInt8                           -- 'm'..'z'

/-- Digits, least significant first, into `tmp`; returns the count. -/
def b58Digits (num tmp n : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return n
  else if ← isZeroLimbs num then return n
  else
    let d ← div58 num 0 0 8
    storeU8 tmp n (b58Char d)
    b58Digits num tmp (n + 1) (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- Leading zero bytes of the key (each becomes a '1'). -/
def b58Zeros (key i : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return i
  else if (← loadU8 key i) != 0 then return i
  else b58Zeros key (i + 1) (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- Copy `tmp[0..n)` reversed to `dst`. -/
def revCopy (tmp dst n : UInt64) (k : UInt64) : SolanaM Unit := do
  if h : k = 0 then return ()
  else
    storeU8 dst (n - k) (← loadU8 tmp (k - 1))
    revCopy tmp dst n (k - 1)
termination_by k.toNat
decreasing_by exact fuel_dec h

/-- Big-endian 32-bit limb `i` of the key at `key`. -/
@[inline] def keyLimb (key i : UInt64) : SolanaM UInt64 := do
  let b0 := (← loadU8 key (4 * i)).toUInt64
  let b1 := (← loadU8 key (4 * i + 1)).toUInt64
  let b2 := (← loadU8 key (4 * i + 2)).toUInt64
  let b3 := (← loadU8 key (4 * i + 3)).toUInt64
  return (b0 <<< 24) ||| (b1 <<< 16) ||| (b2 <<< 8) ||| b3

def loadLimbs (num key : UInt64) (i : UInt64) (fuel : UInt64) : SolanaM Unit := do
  if h : fuel = 0 then return ()
  else
    storeU64 num (8 * i) (← keyLimb key i)
    loadLimbs num key (i + 1) (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- Base58 of the 32-byte key at `key`, written at `buf + off`; returns the new offset. -/
@[noinline] def fmtBase58 (buf off key : UInt64) : SolanaM UInt64 := do
  let num ← stackAlloc 64
  loadLimbs num key 0 8
  let tmp ← stackAlloc 48
  let z ← b58Zeros key 0 32
  let n ← b58Digits num tmp 0 48
  memset (buf + off) 49 z                     -- leading '1's
  revCopy tmp (buf + off + z) n n
  return off + z + n

/-! ### `<str as Debug>` -/

/-- Append one escaped byte of a string to `buf` at `off`; returns the new offset.
    ASCII follows `char::escape_debug` (`\"`, `\\`, `\n`, `\r`, `\t`, `\0`, `\u{..}` for other
    controls); bytes ≥ 0x80 are copied unchanged (printable non-ASCII characters print as is). -/
@[noinline] def escByte (buf off : UInt64) (b : UInt8) : SolanaM UInt64 := do
  let p := buf + off
  if b == 0x22 || b == 0x5C then                -- " \
    storeU8 p 0 0x5C
    storeU8 p 1 b
    return off + 2
  else if b == 0x0A || b == 0x0D || b == 0x09 || b == 0x00 then
    storeU8 p 0 0x5C
    storeU8 p 1 (if b == 0x0A then 0x6E else if b == 0x0D then 0x72 else if b == 0x09 then 0x74 else 0x30)
    return off + 2
  else if b < 0x20 || b == 0x7F then            -- \u{1f}
    storeU8 p 0 0x5C
    storeU8 p 1 0x75
    storeU8 p 2 0x7B
    let bv := b.toUInt64            -- (lean-svm: no `UInt8.shiftRight`)
    let hiN := (bv / 16).toUInt8
    let loN := (bv % 16).toUInt8
    if hiN == 0 then
      storeU8 p 3 (hexNib loN)
      storeU8 p 4 0x7D
      return off + 5
    else
      storeU8 p 3 (hexNib hiN)
      storeU8 p 4 (hexNib loN)
      storeU8 p 5 0x7D
      return off + 6
  else
    storeU8 p 0 b
    return off + 1

def escLoop (buf off src : UInt64) (i n : UInt64) (fuel : UInt64) : SolanaM UInt64 := do
  if h : fuel = 0 then return off
  else if i >= n then return off
  else
    let o ← escByte buf off (← loadU8 src i)
    escLoop buf o src (i + 1) n (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- `"…"` with Debug escaping of the `n` bytes at `src`, at `buf + off`. -/
@[noinline] def fmtDebugStr (buf off src n : UInt64) : SolanaM UInt64 := do
  storeU8 buf off 0x22
  let o ← escLoop buf (off + 1) src 0 n (n + 1)
  storeU8 buf o 0x22
  return o + 1

end Sol2Lean
