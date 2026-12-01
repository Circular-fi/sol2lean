/- Handlers of `anchor-realloc` (solana-developers/program-examples basics/realloc/anchor,
   Anchor 1.2.1) over the context cells of Gen.Realloc.Types. The account was resized by the
   generated `realloc` constraint; `exit` writes the record. -/
import Gen.Realloc.Types

open LeanSVM
open Sol2Lean

namespace Gen.Realloc

@[inline] def setMessage (rec arg : Ptr) : SolanaM Unit := do
  storeU64 rec Message.f_message (← loadU64 arg 0)
  storeU64 rec (Message.f_message + 8) (← loadU64 arg 8)
  storeU64 rec (Message.f_message + 16) (← loadU64 arg 16)

@[noinline] def handleInitialize (ctx _progId : Ptr) : SolanaM Unit := do
  setMessage (ctx + CtxInitialize.message_accountRec) (ctx + CtxInitialize.arg_input)

@[noinline] def handleUpdate (ctx _progId : Ptr) : SolanaM Unit := do
  setMessage (ctx + CtxUpdate.message_accountRec) (ctx + CtxUpdate.arg_input)

end Gen.Realloc
