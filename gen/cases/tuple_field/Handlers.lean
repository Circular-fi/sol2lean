import Gen.Case_tuple_field.Types

open LeanSVM
open Sol2Lean

namespace Gen.Case_tuple_field

def handleGo (_ctx _progId : Ptr) : SolanaM Unit := do
  pure ()

@[noinline] def handlePut (ctx _progId : Ptr) : SolanaM Unit := do
  let s := ctx + CtxPut.sRec
  storeU64 (s + S.f_list) 0 (← loadU64 (ctx + CtxPut.arg_list) 0)
  storeU64 (s + S.f_list) 8 (← loadU64 (ctx + CtxPut.arg_list) 8)
  storeU64 (s + S.f_list) 16 (← loadU64 (ctx + CtxPut.arg_list) 16)
  storeU64 (s + S.f_pair) 0 (← loadU64 (ctx + CtxPut.arg_pair) 0)
  storeU64 (s + S.f_pair) 8 (← loadU64 (ctx + CtxPut.arg_pair) 8)
  let told ← stackAlloc Told.cells
  storeU64 (told + Told.f_deep) 0 (← loadU64 (s + S.f_deep) 0)
  storeU64 (told + Told.f_deep) 8 (← loadU64 (s + S.f_deep) 8)
  storeU64 (told + Told.f_deep) 16 (← loadU64 (s + S.f_deep) 16)
  storeU64 told Told.f_one 7
  Told.emit told
  storeU64 (ctx + CtxPut.returned) Tuple_u64_bool.f_0 (← loadU64 (s + S.f_pair) Tuple_u64_u64.f_1)
  storeU64 (ctx + CtxPut.returned) Tuple_u64_bool.f_1 (← loadU64 (s + S.f_tag) Tag.f_1)

def handleMake (_ctx _progId : Ptr) : SolanaM Unit := do
  pure ()

end Gen.Case_tuple_field
