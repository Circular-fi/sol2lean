/- Handlers of `optional_accounts`: the instruction bodies, over the context cells of
   Gen.Case_optional_accounts.Types (accounts, decoded records, arguments). Template generated once. -/
import Gen.Case_optional_accounts.Types

open LeanSVM
open Sol2Lean

set_option linter.unusedVariables false  -- generated code: contexts and records are passed whole
namespace Gen.Case_optional_accounts

@[noinline] def handleRead (ctx progId : Ptr) : SolanaM Unit := do
  pure ()

@[noinline] def handleOwned (ctx progId : Ptr) : SolanaM Unit := do
  pure ()

@[noinline] def handleNamed (ctx progId : Ptr) : SolanaM Unit := do
  pure ()

@[noinline] def handleEither (ctx progId : Ptr) : SolanaM Unit := do
  pure ()

@[noinline] def handleOpened (ctx progId : Ptr) : SolanaM Unit := do
  pure ()

@[noinline] def handleRequired (ctx progId : Ptr) : SolanaM Unit := do
  pure ()

@[noinline] def handleFound (ctx progId : Ptr) : SolanaM Unit := do
  pure ()

@[noinline] def handleAdd (ctx progId : Ptr) : SolanaM Unit := do
  if (← loadU64 ctx CtxAdd.a) != 0 then storeU64 ctx CtxAdd.aRec ((← loadU64 ctx CtxAdd.aRec) + 1)
  if (← loadU64 ctx CtxAdd.b) != 0 then storeU64 ctx CtxAdd.bRec ((← loadU64 ctx CtxAdd.bRec) + 1)
  storeU64 ctx CtxAdd.cRec ((← loadU64 ctx CtxAdd.cRec) + 1)

@[noinline] def handleShut (ctx progId : Ptr) : SolanaM Unit := do
  pure ()

@[noinline] def handleCreate (ctx progId : Ptr) : SolanaM Unit := do
  pure ()

@[noinline] def handleEnsure (ctx progId : Ptr) : SolanaM Unit := do
  pure ()

@[noinline] def handleFresh (ctx progId : Ptr) : SolanaM Unit := do
  pure ()

@[noinline] def handleGrow (ctx progId : Ptr) : SolanaM Unit := do
  pure ()

end Gen.Case_optional_accounts
