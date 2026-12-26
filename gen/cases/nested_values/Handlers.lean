import Gen.Case_nested_values.Types

open LeanSVM
open Sol2Lean

namespace Gen.Case_nested_values

@[noinline] def handleRead (_ctx _progId : Ptr) : SolanaM Unit := do
  pure ()

@[noinline] def handleAdd (ctx _progId : Ptr) : SolanaM Unit := do
  let last := ctx + CtxAdd.bookRec + Book.f_last
  storeU64 last 0 ((← loadU64 last 0) + 1)

@[noinline] def handleSet (ctx _progId : Ptr) : SolanaM Unit := do
  let book := ctx + CtxSet.bookRec
  storeU64 (book + Book.f_names) 0 (← loadU64 (ctx + CtxSet.arg_names) 0)
  storeU64 (book + Book.f_names) 8 (← loadU64 (ctx + CtxSet.arg_names) 8)
  storeU64 (book + Book.f_names) 16 (← loadU64 (ctx + CtxSet.arg_names) 16)
  storeU64 (book + Book.f_rules) 0 (← loadU64 (ctx + CtxSet.arg_rules) 0)

end Gen.Case_nested_values
