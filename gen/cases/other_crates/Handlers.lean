import Gen.Case_other_crates.Types

open LeanSVM
open Sol2Lean

namespace Gen.Case_other_crates

@[noinline] def handlePool (_ctx _progId : Ptr) : SolanaM Unit := do
  pure ()

@[noinline] def handleConfigs (ctx _progId : Ptr) : SolanaM Unit := do
  storeU64 ctx CtxConfigs.oursRec ((← loadU64 ctx CtxConfigs.oursRec) + 1)
  storeU64 ctx CtxConfigs.sharedRec ((← loadU64 ctx CtxConfigs.sharedRec) + 1)

@[noinline] def handlePrograms (_ctx _progId : Ptr) : SolanaM Unit := do
  pure ()

@[noinline] def handleBoard (_ctx _progId : Ptr) : SolanaM Unit := do
  pure ()

end Gen.Case_other_crates
