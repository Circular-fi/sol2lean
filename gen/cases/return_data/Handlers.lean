import Gen.Case_return_data.Types

open LeanSVM
open Sol2Lean

namespace Gen.Case_return_data

@[noinline] def handleNext (ctx _progId : Ptr) : SolanaM Unit := do
  storeU64 ctx CtxNext.returned ((← loadU64 ctx (CtxNext.sRec + S.f_n)) + 1)

@[noinline] def handleEcho (ctx progId : Ptr) : SolanaM Unit := do
  let r := ctx + CtxEcho.returned
  storeU64 r Echo.f_program progId
  if (← loadU64 ctx (CtxEcho.sRec + S.f_n)) == 0 then
    storeU64 r Echo.f_small 0
  else
    storeU64 r Echo.f_small 1
    storeU64 r (Echo.f_small + 8) 7
  storeU64 r Echo.f_v (← loadU64 ctx CtxEcho.arg_v)
  storeU64 r (Echo.f_v + 8) (← loadU64 ctx (CtxEcho.arg_v + 8))
  storeU64 r (Echo.f_v + 16) (← loadU64 ctx (CtxEcho.arg_v + 16))

end Gen.Case_return_data
