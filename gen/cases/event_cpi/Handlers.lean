import Gen.Case_event_cpi.Types

open LeanSVM
open Sol2Lean

namespace Gen.Case_event_cpi

@[noinline] def handleGo (ctx progId : Ptr) : SolanaM Unit := do
  let ev ← stackAlloc Ev.cells
  storeU64 ev Ev.f_n 1
  Ev.emitCpi ev (← loadU64 ctx CtxGo.event_authority) progId

@[noinline] def handlePlain (_ctx _progId : Ptr) : SolanaM Unit := do
  pure ()

end Gen.Case_event_cpi
