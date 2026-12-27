import Gen.Case_fallback.Types

open LeanSVM
open Sol2Lean

namespace Gen.Case_fallback

@[noinline] def handleGo (_ctx _progId : Ptr) : SolanaM Unit := do
  pure ()

@[noinline] def handleFallback (input _progId _ixPtr ixLen : Ptr) : SolanaM Unit := do
  SolanaM.require (ixLen != 3) (errAt errThree Src.lib 9)
  SolanaM.require ((← loadU64 input 0) == 1) (errAt errFell Src.lib 10)

end Gen.Case_fallback
