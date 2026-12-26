import Gen.Case_float_elements.Types

open LeanSVM
open Sol2Lean

namespace Gen.Case_float_elements

@[noinline] def handlePut (ctx _progId : Ptr) : SolanaM Unit := do
  let s := ctx + CtxPut.sRec
  storeU32 (← loadU64 (s + S.f_pair) 0) 4 (← loadU64 ctx CtxPut.arg_pair).toUInt32
  storeU64 heapUser 0 (← loadU64 ctx CtxPut.arg_list)
  storeU64 (s + S.f_list) 0 heapUser
  storeU64 (s + S.f_list) 8 1
  storeU64 (s + S.f_list) 16 8
  if (← loadU64 (s + S.f_points) 8) == 0 then rustPanic  -- `s.points[0]`
  storeU32 (← loadU64 (s + S.f_points) 0) 0 (← loadU64 ctx CtxPut.arg_point).toUInt32

end Gen.Case_float_elements
