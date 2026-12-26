/- Handlers of `nested_accounts_032`: `sides` writes in accounts of the two structs and in its own. -/
import Gen.Case_nested_accounts_032.Types

open LeanSVM
open Sol2Lean

set_option linter.unusedVariables false
namespace Gen.Case_nested_accounts_032

@[noinline] def handleGo (ctx progId : Ptr) : SolanaM Unit := do
  pure ()

@[noinline] def handleDeep (ctx progId : Ptr) : SolanaM Unit := do
  pure ()

@[noinline] def handleSides (ctx progId : Ptr) : SolanaM Unit := do
  let one := ctx + CtxSides.left_oneRec + Pool.f_n
  storeU64 one 0 (← addChk (← loadU64 one 0) 1)
  let one := ctx + CtxSides.right_oneRec + Pool.f_n
  storeU64 one 0 (← addChk (← loadU64 one 0) 10)
  let own := ctx + CtxSides.ownRec + Pool.f_n
  storeU64 own 0 (← addChk (← loadU64 own 0) 100)

@[noinline] def handleMake (ctx progId : Ptr) : SolanaM Unit := do
  pure ()

@[noinline] def handleResize (ctx progId : Ptr) : SolanaM Unit := do
  pure ()

@[noinline] def handleShut (ctx progId : Ptr) : SolanaM Unit := do
  pure ()

end Gen.Case_nested_accounts_032
