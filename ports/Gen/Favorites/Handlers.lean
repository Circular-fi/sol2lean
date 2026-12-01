/- Handlers of `favorites` (solana-developers/program-examples basics/favorites/anchor, Anchor 1.2.1)
   over the context cells of Gen.Favorites.Types. The `msg!` formatting helpers are the hand port's
   (`Ports.Favorites`), writing at `heapUser` (the start of the heap is the generated walker's). -/
import Gen.Favorites.Types

open LeanSVM
open Sol2Lean

namespace Gen.Favorites

/-- `{hobbies:?}`: `["a", "b"]` from the Borsh encoding (`u32` count, then strings). -/
def debugHobbies (buf off p : UInt64) (first : Bool) (count : UInt64) : SolanaM UInt64 := do
  if h : count = 0 then return off
  else
    let o ← if first then pure off else do
      storeU8 buf off 0x2C     -- ","
      storeU8 buf (off + 1) 0x20
      pure (off + 2)
    let n := (← loadU32 p 0).toUInt64
    let o2 ← fmtDebugStr buf o (p + 4) n
    debugHobbies buf o2 (p + 4 + n) false (count - 1)
termination_by count.toNat
decreasing_by exact fuel_dec h

/-- `"User {key}'s favorite number is {number}, favorite color is: {color}, and their hobbies are {hobbies:?}"`. -/
@[noinline] def logUser (user : AccountView) (number colorPtr colorLen vecPtr count : UInt64) :
    SolanaM Unit := do
  let b := heapUser
  storeU64 b 0 0x2072657355                  -- "User "
  let o1 ← fmtBase58 b 5 (AccountView.keyPtr user)
  storeU64 b o1 0x726f766166207327           -- "'s favo"
  storeU64 b (o1 + 8) 0x626d756e20657469     -- "rite numb"
  storeU64 b (o1 + 16) 0x207369207265        -- "er is "
  let o2 ← fmtU64 b (o1 + 22) number
  storeU64 b o2 0x69726f766166202c           -- ", favori"
  storeU64 b (o2 + 8) 0x726f6c6f63206574     -- "te color"
  storeU64 b (o2 + 16) 0x203a736920          -- " is: "
  memcpy (b + o2 + 21) colorPtr colorLen
  let o3 := o2 + 21 + colorLen
  storeU64 b o3 0x687420646e61202c           -- ", and th"
  storeU64 b (o3 + 8) 0x62626f6820726965     -- "eir hobb"
  storeU64 b (o3 + 16) 0x2065726120736569    -- "ies are "
  storeU8 b (o3 + 24) 0x5B                   -- "["
  let o4 ← debugHobbies b (o3 + 25) (vecPtr + 4) true count
  storeU8 b o4 0x5D                          -- "]"
  logBuf b (o4 + 1)


/-- `msg!("Greetings from {}", program_id)`, the user line, then
    `favorites.set_inner(Favorites { number, color, hobbies })` (written by `exit`). -/
@[noinline] def handleSetFavorites (ctx _progId : Ptr) : SolanaM Unit := do
  LeanSVM.log "Greetings from ww9C83noARSQVBnqmCUmaVdbJjmiwcV9j2LkXYMoUCV"
  let number ← loadU64 ctx CtxSetFavorites.arg_number
  let color := ctx + CtxSetFavorites.arg_color
  let hobbies := ctx + CtxSetFavorites.arg_hobbies
  -- the user line wants the Borsh encoding of `hobbies` (its count first)
  logUser (← loadU64 ctx CtxSetFavorites.user) number (← loadU64 color 0) (← loadU64 color 16)
    ((← loadU64 hobbies 0) - 4) (← loadU64 hobbies 8)
  let f := ctx + CtxSetFavorites.favoritesRec
  storeU64 f Favorites.f_number number
  storeU64 f Favorites.f_color (← loadU64 color 0)
  storeU64 f (Favorites.f_color + 8) (← loadU64 color 8)
  storeU64 f (Favorites.f_color + 16) (← loadU64 color 16)
  storeU64 f Favorites.f_hobbies (← loadU64 hobbies 0)
  storeU64 f (Favorites.f_hobbies + 8) (← loadU64 hobbies 8)
  storeU64 f (Favorites.f_hobbies + 16) (← loadU64 hobbies 16)

end Gen.Favorites
