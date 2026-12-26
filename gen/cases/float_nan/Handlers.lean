import Gen.Case_float_nan.Types

open LeanSVM
open Sol2Lean

namespace Gen.Case_float_nan

@[noinline] def handleGo (_ctx _progId : Ptr) : SolanaM Unit := do
  pure ()

@[noinline] def handlePut (ctx _progId : Ptr) : SolanaM Unit := do
  storeU64 ctx (CtxPut.sRec + S.f_f) (← loadU64 ctx CtxPut.arg_bits)

@[noinline] def handleLog (ctx _progId : Ptr) : SolanaM Unit := do
  E.emit (ctx + CtxLog.arg_bits)

@[noinline] def handleGet (ctx _progId : Ptr) : SolanaM Unit := do
  storeU64 ctx CtxGet.returned (← loadU64 ctx CtxGet.arg_bits)

end Gen.Case_float_nan
