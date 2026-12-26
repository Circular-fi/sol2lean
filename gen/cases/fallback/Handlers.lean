import Gen.Case_fallback.Types

open LeanSVM
open Sol2Lean

namespace Gen.Case_fallback

@[noinline] def handleGo (_ctx _progId : Ptr) : SolanaM Unit := do
  pure ()

@[noinline] def handleFallback (input _progId _ixPtr ixLen : Ptr) : SolanaM Unit := do
  requireA (ixLen != 3) errThree
  requireA ((← loadU64 input 0) == 1) errFell

end Gen.Case_fallback
