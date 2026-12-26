import Gen.Case_cached_copy.Types

open LeanSVM
open Sol2Lean

namespace Gen.Case_cached_copy

@[noinline] def handleWipe (ctx _progId : Ptr) : SolanaM Unit := do
  let acc ← loadU64 ctx CtxWipe.s
  S.detach (ctx + CtxWipe.sRec)
  memset (AccountView.dataPtr acc + 8) 0xaa ((← AccountView.dataLen acc) - 8)

end Gen.Case_cached_copy
