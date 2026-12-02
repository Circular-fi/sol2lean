/- Handlers of `orrery`: the instruction bodies, over the context cells of
   Gen.Orrery.Types (accounts, decoded records, arguments). Template generated once. -/
import Gen.Orrery.Types

open LeanSVM
open Sol2Lean

set_option linter.unusedVariables false  -- generated code: contexts and records are passed whole
namespace Gen.Orrery

@[noinline] def handleInitialize (ctx progId : Ptr) : SolanaM Unit := do
  SolanaM.fail (aerr 999999)  -- TODO

@[noinline] def handleSetParams (ctx progId : Ptr) : SolanaM Unit := do
  SolanaM.fail (aerr 999999)  -- TODO

@[noinline] def handleSetBondMint (ctx progId : Ptr) : SolanaM Unit := do
  SolanaM.fail (aerr 999999)  -- TODO

@[noinline] def handleProposeAdmin (ctx progId : Ptr) : SolanaM Unit := do
  SolanaM.fail (aerr 999999)  -- TODO

@[noinline] def handleAcceptAdmin (ctx progId : Ptr) : SolanaM Unit := do
  SolanaM.fail (aerr 999999)  -- TODO

@[noinline] def handleRegisterProvider (ctx progId : Ptr) : SolanaM Unit := do
  SolanaM.fail (aerr 999999)  -- TODO

@[noinline] def handleUpdateProvider (ctx progId : Ptr) : SolanaM Unit := do
  SolanaM.fail (aerr 999999)  -- TODO

@[noinline] def handleAttest (ctx progId : Ptr) : SolanaM Unit := do
  SolanaM.fail (aerr 999999)  -- TODO

@[noinline] def handleBond (ctx progId : Ptr) : SolanaM Unit := do
  SolanaM.fail (aerr 999999)  -- TODO

@[noinline] def handleUnbond (ctx progId : Ptr) : SolanaM Unit := do
  SolanaM.fail (aerr 999999)  -- TODO

@[noinline] def handleWithdrawBond (ctx progId : Ptr) : SolanaM Unit := do
  SolanaM.fail (aerr 999999)  -- TODO

@[noinline] def handleOpenChannel (ctx progId : Ptr) : SolanaM Unit := do
  SolanaM.fail (aerr 999999)  -- TODO

@[noinline] def handleTopUp (ctx progId : Ptr) : SolanaM Unit := do
  SolanaM.fail (aerr 999999)  -- TODO

@[noinline] def handleRedeem (ctx progId : Ptr) : SolanaM Unit := do
  SolanaM.fail (aerr 999999)  -- TODO

@[noinline] def handleRequestClose (ctx progId : Ptr) : SolanaM Unit := do
  SolanaM.fail (aerr 999999)  -- TODO

@[noinline] def handleCloseChannel (ctx progId : Ptr) : SolanaM Unit := do
  SolanaM.fail (aerr 999999)  -- TODO

end Gen.Orrery
