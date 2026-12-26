import Gen.Case_data_enums.Types

open LeanSVM
open Sol2Lean

namespace Gen.Case_data_enums

/-- The three cells of an enum. -/
@[noinline] def copyEnum (dst src : Ptr) : SolanaM Unit := do
  storeU64 dst 0 (← loadU64 src 0)
  storeU64 dst 8 (← loadU64 src 8)
  storeU64 dst 16 (← loadU64 src 16)

def handleRead (_ctx _progId : Ptr) : SolanaM Unit := do
  pure ()

@[noinline] def handlePut (ctx _progId : Ptr) : SolanaM Unit := do
  let plan := ctx + CtxPut.planRec
  copyEnum (plan + Plan.f_rule) (ctx + CtxPut.arg_rule)
  storeU64 (plan + Plan.f_last) 0 1
  copyEnum (plan + Plan.f_last + 8) (ctx + CtxPut.arg_step)
  storeU32 heapUser 0 (← loadU64 ctx CtxPut.arg_rate).toUInt32
  storeU64 (plan + Plan.f_rate) 0 1
  storeU64 (plan + Plan.f_rate) 8 heapUser
  storeU64 (plan + Plan.f_rate) 16 4

@[noinline] def handleMake (ctx _progId : Ptr) : SolanaM Unit := do
  let plan := ctx + CtxMake.planRec
  copyEnum (plan + Plan.f_rule) (ctx + CtxMake.arg_rule)
  storeU64 heapUser 0 3
  storeU64 (plan + Plan.f_rate) 0 0
  storeU64 (plan + Plan.f_rate) 8 heapUser
  storeU64 (plan + Plan.f_rate) 16 2

@[noinline] def handleTell (ctx _progId : Ptr) : SolanaM Unit := do
  let plan := ctx + CtxTell.planRec
  let told ← stackAlloc Told.cells
  copyEnum (told + Told.f_rule) (plan + Plan.f_rule)
  storeU64 told Told.f_end (← loadU64 plan Plan.f_end)
  Told.emit told
  storeU64 ctx CtxTell.returned (← loadU64 plan Plan.f_last)
  copyEnum (ctx + CtxTell.returned + 8) (plan + Plan.f_last + 8)

end Gen.Case_data_enums
