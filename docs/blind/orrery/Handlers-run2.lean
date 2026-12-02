/- Handlers of `orrery`: the instruction bodies, over the context cells of
   Gen.Orrery.Types (accounts, decoded records, arguments). Template generated once. -/
import Gen.Orrery.Types

open LeanSVM
open Sol2Lean

set_option linter.unusedVariables false  -- generated code: contexts and records are passed whole
namespace Gen.Orrery

/-! ### Shared helpers -/

/-- 64 zero bytes in the user heap: the target of `Pubkey::default()`, `[0u8; 32]`, `[0u8; 48]`.
    They must outlive the handler (`exit` reads them). -/
abbrev zeroBuf : Ptr := heapUser

@[noinline] def initZero : SolanaM Unit := memset zeroBuf 0 64

/-- `check_params`. -/
@[noinline] def checkParams (a : Ptr) : SolanaM Unit := do
  let g ← loadU64 a ParamsArgs.f_close_grace_secs
  requireA (sGe g 600 && sLe g 604800) errBadParams
  let u ← loadU64 a ParamsArgs.f_unbond_secs
  requireA (sGe u 3600 && sLe u 2592000) errBadParams
  let m ← loadU64 a ParamsArgs.f_min_deposit
  requireA (m > 0) errBadParams

/-- Every byte of `p[0..n)` is ASCII graphic (`0x21..=0x7e`). -/
def allGraphic (p : Ptr) (n : UInt64) : SolanaM Bool := do
  if h : n = 0 then return true
  else
    let b := (← loadU8 p 0).toUInt64
    if b < 0x21 || b > 0x7e then return false
    else allGraphic (p + 1) (n - 1)
termination_by n.toNat
decreasing_by exact fuel_dec h

/-- `check_endpoint(e)` on the `len` bytes at `p`. -/
@[noinline] def checkEndpoint (p len : UInt64) : SolanaM Unit := do
  requireA (len != 0 && len <= 120) errBadEndpoint
  requireA (← allGraphic p len) errBadEndpoint
  let https ← if len >= 8 then do
      pure ((← loadU64 p 0) == 0x2f2f3a7370747468)
    else pure false
  let http ← if len >= 7 then do
      let a := (← loadU32 p 0).toUInt64
      let b := (← loadU16 p 4).toUInt64
      let c := (← loadU8 p 6).toUInt64
      pure (a == 0x70747468 && b == 0x2f3a && c == 0x2f)
    else pure false
  requireA (https || http) errBadEndpoint

/-! ### Handlers -/

@[noinline] def handleInitialize (ctx progId : Ptr) : SolanaM Unit := do
  initZero
  let args := ctx + CtxInitialize.arg_args
  checkParams args
  let c := ctx + CtxInitialize.configRec
  let admin ← loadU64 ctx CtxInitialize.admin
  let settle ← loadU64 ctx CtxInitialize.settle_mint
  storeU64 c Config.f_admin (AccountView.keyPtr admin)
  storeU64 c Config.f_pending_admin zeroBuf
  storeU64 c Config.f_settle_mint (AccountView.keyPtr settle)
  storeU64 c Config.f_bond_mint zeroBuf
  storeU64 c Config.f_close_grace_secs (← loadU64 args ParamsArgs.f_close_grace_secs)
  storeU64 c Config.f_unbond_secs (← loadU64 args ParamsArgs.f_unbond_secs)
  storeU64 c Config.f_min_deposit (← loadU64 args ParamsArgs.f_min_deposit)
  storeU64 c Config.f_providers 0
  storeU64 c Config.f_channels 0
  storeU64 c Config.f_settled 0
  storeU64 c Config.f_bump ((← loadU64 ctx CtxInitialize.bump_config) &&& 0xff)
  let ev ← stackAlloc ParamsChanged.cells
  storeU64 ev ParamsChanged.f_close_grace_secs (← loadU64 args ParamsArgs.f_close_grace_secs)
  storeU64 ev ParamsChanged.f_unbond_secs (← loadU64 args ParamsArgs.f_unbond_secs)
  storeU64 ev ParamsChanged.f_min_deposit (← loadU64 args ParamsArgs.f_min_deposit)
  ParamsChanged.emit ev

@[noinline] def handleSetParams (ctx progId : Ptr) : SolanaM Unit := do
  let args := ctx + CtxSetParams.arg_args
  checkParams args
  let c := ctx + CtxSetParams.configRec
  storeU64 c Config.f_close_grace_secs (← loadU64 args ParamsArgs.f_close_grace_secs)
  storeU64 c Config.f_unbond_secs (← loadU64 args ParamsArgs.f_unbond_secs)
  storeU64 c Config.f_min_deposit (← loadU64 args ParamsArgs.f_min_deposit)
  let ev ← stackAlloc ParamsChanged.cells
  storeU64 ev ParamsChanged.f_close_grace_secs (← loadU64 args ParamsArgs.f_close_grace_secs)
  storeU64 ev ParamsChanged.f_unbond_secs (← loadU64 args ParamsArgs.f_unbond_secs)
  storeU64 ev ParamsChanged.f_min_deposit (← loadU64 args ParamsArgs.f_min_deposit)
  ParamsChanged.emit ev

@[noinline] def handleSetBondMint (ctx progId : Ptr) : SolanaM Unit := do
  let c := ctx + CtxSetBondMint.configRec
  requireA (← isSystemKey (← loadU64 c Config.f_bond_mint)) errBondMintSet
  let bm ← loadU64 ctx CtxSetBondMint.bond_mint
  storeU64 c Config.f_bond_mint (AccountView.keyPtr bm)
  let ev ← stackAlloc BondMintSet.cells
  storeU64 ev BondMintSet.f_bond_mint (AccountView.keyPtr bm)
  BondMintSet.emit ev

@[noinline] def handleProposeAdmin (ctx progId : Ptr) : SolanaM Unit := do
  let c := ctx + CtxProposeAdmin.configRec
  storeU64 c Config.f_pending_admin (← loadU64 ctx CtxProposeAdmin.arg_next)

@[noinline] def handleAcceptAdmin (ctx progId : Ptr) : SolanaM Unit := do
  initZero
  let c := ctx + CtxAcceptAdmin.configRec
  storeU64 c Config.f_admin (← loadU64 c Config.f_pending_admin)
  storeU64 c Config.f_pending_admin zeroBuf

@[noinline] def handleRegisterProvider (ctx progId : Ptr) : SolanaM Unit := do
  initZero
  let ep := ctx + CtxRegisterProvider.arg_endpoint
  let epPtr ← loadU64 ep 0
  let epCount ← loadU64 ep 8
  let epLen ← loadU64 ep 16
  checkEndpoint epPtr epLen
  let now ← clockUnixTimestamp
  let p := ctx + CtxRegisterProvider.providerRec
  let auth ← loadU64 ctx CtxRegisterProvider.authority
  let provAcc ← loadU64 ctx CtxRegisterProvider.provider
  let nodeKey ← loadU64 ctx CtxRegisterProvider.arg_node_key
  let mh ← loadU64 ctx CtxRegisterProvider.arg_manifest_hash
  storeU64 p Provider.f_authority (AccountView.keyPtr auth)
  storeU64 p Provider.f_node_key nodeKey
  storeU64 p (Provider.f_endpoint + 0) epPtr
  storeU64 p (Provider.f_endpoint + 8) epCount
  storeU64 p (Provider.f_endpoint + 16) epLen
  storeU64 p Provider.f_manifest_hash mh
  storeU64 p Provider.f_manifest_seq 1
  storeU64 p Provider.f_active 1
  storeU64 p Provider.f_tee_kind 0
  storeU64 p Provider.f_tee_measurement zeroBuf
  storeU64 p Provider.f_tee_report_hash zeroBuf
  storeU64 p Provider.f_tee_key zeroBuf
  storeU64 p Provider.f_tee_expires_at 0
  storeU64 p Provider.f_bonded 0
  storeU64 p Provider.f_unbonding 0
  storeU64 p Provider.f_unbond_at 0
  storeU64 p Provider.f_settled 0
  storeU64 p Provider.f_redeems 0
  storeU64 p Provider.f_channels 0
  storeU64 p Provider.f_registered_at now
  storeU64 p Provider.f_last_settled_at 0
  storeU64 p Provider.f_bump ((← loadU64 ctx CtxRegisterProvider.bump_provider) &&& 0xff)
  let c := ctx + CtxRegisterProvider.configRec
  storeU64 c Config.f_providers (← addChk (← loadU64 c Config.f_providers) 1)
  let ev ← stackAlloc ProviderRegistered.cells
  storeU64 ev ProviderRegistered.f_provider (AccountView.keyPtr provAcc)
  storeU64 ev ProviderRegistered.f_authority (AccountView.keyPtr auth)
  storeU64 ev ProviderRegistered.f_node_key nodeKey
  storeU64 ev (ProviderRegistered.f_endpoint + 0) epPtr
  storeU64 ev (ProviderRegistered.f_endpoint + 8) epCount
  storeU64 ev (ProviderRegistered.f_endpoint + 16) epLen
  storeU64 ev ProviderRegistered.f_manifest_hash mh
  ProviderRegistered.emit ev

@[noinline] def handleUpdateProvider (ctx progId : Ptr) : SolanaM Unit := do
  let p := ctx + CtxUpdateProvider.providerRec
  let args := ctx + CtxUpdateProvider.arg_args
  if (← loadU64 args UpdateProviderArgs.f_node_key) == 1 then
    storeU64 p Provider.f_node_key (← loadU64 args (UpdateProviderArgs.f_node_key + 8))
  if (← loadU64 args UpdateProviderArgs.f_endpoint) == 1 then
    let ePtr ← loadU64 args (UpdateProviderArgs.f_endpoint + 8)
    let eCount ← loadU64 args (UpdateProviderArgs.f_endpoint + 16)
    let eLen ← loadU64 args (UpdateProviderArgs.f_endpoint + 24)
    checkEndpoint ePtr eLen
    storeU64 p (Provider.f_endpoint + 0) ePtr
    storeU64 p (Provider.f_endpoint + 8) eCount
    storeU64 p (Provider.f_endpoint + 16) eLen
  if (← loadU64 args UpdateProviderArgs.f_manifest_hash) == 1 then
    let h ← loadU64 args (UpdateProviderArgs.f_manifest_hash + 8)
    let same ← pubkeyEq h (← loadU64 p Provider.f_manifest_hash)
    if !same then
      storeU64 p Provider.f_manifest_hash h
      let seq ← loadU64 p Provider.f_manifest_seq
      storeU64 p Provider.f_manifest_seq (if seq >= 0xFFFFFFFF then 0xFFFFFFFF else seq + 1)
  if (← loadU64 args UpdateProviderArgs.f_active) == 1 then
    storeU64 p Provider.f_active (← loadU64 args (UpdateProviderArgs.f_active + 8))
  let provAcc ← loadU64 ctx CtxUpdateProvider.provider
  let ev ← stackAlloc ProviderUpdated.cells
  storeU64 ev ProviderUpdated.f_provider (AccountView.keyPtr provAcc)
  storeU64 ev ProviderUpdated.f_node_key (← loadU64 p Provider.f_node_key)
  storeU64 ev (ProviderUpdated.f_endpoint + 0) (← loadU64 p (Provider.f_endpoint + 0))
  storeU64 ev (ProviderUpdated.f_endpoint + 8) (← loadU64 p (Provider.f_endpoint + 8))
  storeU64 ev (ProviderUpdated.f_endpoint + 16) (← loadU64 p (Provider.f_endpoint + 16))
  storeU64 ev ProviderUpdated.f_manifest_hash (← loadU64 p Provider.f_manifest_hash)
  storeU64 ev ProviderUpdated.f_manifest_seq (← loadU64 p Provider.f_manifest_seq)
  storeU64 ev ProviderUpdated.f_active (← loadU64 p Provider.f_active)
  ProviderUpdated.emit ev

@[noinline] def handleAttest (ctx progId : Ptr) : SolanaM Unit := do
  initZero
  let now ← clockUnixTimestamp
  let p := ctx + CtxAttest.providerRec
  let args := ctx + CtxAttest.arg_args
  let signer := AccountView.keyPtr (← loadU64 ctx CtxAttest.signer)
  let isAuth ← pubkeyEq signer (← loadU64 p Provider.f_authority)
  let isNode ← pubkeyEq signer (← loadU64 p Provider.f_node_key)
  requireA (isAuth || isNode) errNotProvider
  let kind ← loadU64 args AttestArgs.f_kind
  if kind == 0 then
    storeU64 p Provider.f_tee_kind 0
    storeU64 p Provider.f_tee_measurement zeroBuf
    storeU64 p Provider.f_tee_report_hash zeroBuf
    storeU64 p Provider.f_tee_key zeroBuf
    storeU64 p Provider.f_tee_expires_at 0
  else
    requireA (kind <= 3) errBadAttestation
    let exp ← loadU64 args AttestArgs.f_expires_at
    requireA (sGt exp now) errBadAttestation
    let lim ← addChkI64 now 2592000
    requireA (sLe exp lim) errBadAttestation
    let rh ← loadU64 args AttestArgs.f_report_hash
    let tk ← loadU64 args AttestArgs.f_tee_key
    let rhZero ← isSystemKey rh
    let tkZero ← isSystemKey tk
    requireA (!rhZero && !tkZero) errBadAttestation
    storeU64 p Provider.f_tee_kind kind
    storeU64 p Provider.f_tee_measurement (← loadU64 args AttestArgs.f_measurement)
    storeU64 p Provider.f_tee_report_hash rh
    storeU64 p Provider.f_tee_key tk
    storeU64 p Provider.f_tee_expires_at exp
  let provAcc ← loadU64 ctx CtxAttest.provider
  let ev ← stackAlloc Attested.cells
  storeU64 ev Attested.f_provider (AccountView.keyPtr provAcc)
  storeU64 ev Attested.f_kind (← loadU64 p Provider.f_tee_kind)
  storeU64 ev Attested.f_measurement (← loadU64 p Provider.f_tee_measurement)
  storeU64 ev Attested.f_report_hash (← loadU64 p Provider.f_tee_report_hash)
  storeU64 ev Attested.f_expires_at (← loadU64 p Provider.f_tee_expires_at)
  Attested.emit ev

@[noinline] def handleBond (ctx progId : Ptr) : SolanaM Unit := do
  let amount ← loadU64 ctx CtxBond.arg_amount
  requireA (amount > 0) errZeroAmount
  let auth ← loadU64 ctx CtxBond.authority
  let bondMint ← loadU64 ctx CtxBond.bond_mint
  let authTokens ← loadU64 ctx CtxBond.authority_tokens
  let bondVault ← loadU64 ctx CtxBond.bond_vault
  let tok ← loadU64 ctx CtxBond.token_program
  let dec ← mintDecimals bondMint
  tokTransferChecked tok authTokens bondMint bondVault auth amount dec 0 0
  let p := ctx + CtxBond.providerRec
  let bonded ← addOr (← loadU64 p Provider.f_bonded) amount (aerr errOverflow)
  storeU64 p Provider.f_bonded bonded
  let provAcc ← loadU64 ctx CtxBond.provider
  let ev ← stackAlloc Bonded.cells
  storeU64 ev Bonded.f_provider (AccountView.keyPtr provAcc)
  storeU64 ev Bonded.f_amount amount
  storeU64 ev Bonded.f_bonded bonded
  Bonded.emit ev

@[noinline] def handleUnbond (ctx progId : Ptr) : SolanaM Unit := do
  let amount ← loadU64 ctx CtxUnbond.arg_amount
  requireA (amount > 0) errZeroAmount
  let now ← clockUnixTimestamp
  let delay ← loadU64 (ctx + CtxUnbond.configRec) Config.f_unbond_secs
  let p := ctx + CtxUnbond.providerRec
  let bonded ← loadU64 p Provider.f_bonded
  requireA (amount <= bonded) errInsufficientBond
  let bonded' := bonded - amount
  storeU64 p Provider.f_bonded bonded'
  let unbonding ← addOr (← loadU64 p Provider.f_unbonding) amount (aerr errOverflow)
  storeU64 p Provider.f_unbonding unbonding
  let at_ ← addChkI64 now delay
  storeU64 p Provider.f_unbond_at at_
  let provAcc ← loadU64 ctx CtxUnbond.provider
  let ev ← stackAlloc Unbonding.cells
  storeU64 ev Unbonding.f_provider (AccountView.keyPtr provAcc)
  storeU64 ev Unbonding.f_amount amount
  storeU64 ev Unbonding.f_bonded bonded'
  storeU64 ev Unbonding.f_unbonding unbonding
  storeU64 ev Unbonding.f_unbond_at at_
  Unbonding.emit ev

@[noinline] def handleWithdrawBond (ctx progId : Ptr) : SolanaM Unit := do
  let now ← clockUnixTimestamp
  let p := ctx + CtxWithdrawBond.providerRec
  let amount ← loadU64 p Provider.f_unbonding
  let ready ← loadU64 p Provider.f_unbond_at
  let authority ← loadU64 p Provider.f_authority
  let bump ← loadU64 p Provider.f_bump
  requireA (amount > 0) errZeroAmount
  requireA (sGe now ready) errTooEarly
  let lit ← stackAlloc 16
  storeU64 lit 0 0x72656469766f7270
  storeU8 lit 8 bump.toUInt8
  let sd ← stackAlloc 48
  seedAt sd 0 lit 8
  seedAt sd 1 authority 32
  seedAt sd 2 (lit + 8) 1
  let signer ← stackAlloc 16
  signerAt signer sd 3
  let provAcc ← loadU64 ctx CtxWithdrawBond.provider
  let bondMint ← loadU64 ctx CtxWithdrawBond.bond_mint
  let authTokens ← loadU64 ctx CtxWithdrawBond.authority_tokens
  let bondVault ← loadU64 ctx CtxWithdrawBond.bond_vault
  let tok ← loadU64 ctx CtxWithdrawBond.token_program
  let dec ← mintDecimals bondMint
  tokTransferChecked tok bondVault bondMint authTokens provAcc amount dec signer 1
  storeU64 p Provider.f_unbonding 0
  storeU64 p Provider.f_unbond_at 0
  let ev ← stackAlloc BondWithdrawn.cells
  storeU64 ev BondWithdrawn.f_provider (AccountView.keyPtr provAcc)
  storeU64 ev BondWithdrawn.f_amount amount
  BondWithdrawn.emit ev

@[noinline] def handleOpenChannel (ctx progId : Ptr) : SolanaM Unit := do
  initZero
  let p := ctx + CtxOpenChannel.providerRec
  let c := ctx + CtxOpenChannel.configRec
  requireA ((← loadU64 p Provider.f_active) != 0) errProviderInactive
  let deposit ← loadU64 ctx CtxOpenChannel.arg_deposit
  let minDep ← loadU64 c Config.f_min_deposit
  requireA (deposit >= minDep && deposit > 0) errDepositTooSmall
  let sk ← loadU64 ctx CtxOpenChannel.arg_session_key
  requireA (!(← isSystemKey sk)) errBadVoucher
  let payer ← loadU64 ctx CtxOpenChannel.payer
  let mint ← loadU64 ctx CtxOpenChannel.mint
  let payerTokens ← loadU64 ctx CtxOpenChannel.payer_tokens
  let vault ← loadU64 ctx CtxOpenChannel.vault
  let tok ← loadU64 ctx CtxOpenChannel.token_program
  let dec ← mintDecimals mint
  tokTransferChecked tok payerTokens mint vault payer deposit dec 0 0
  let now ← clockUnixTimestamp
  let provAcc ← loadU64 ctx CtxOpenChannel.provider
  let chAcc ← loadU64 ctx CtxOpenChannel.channel
  let ch := ctx + CtxOpenChannel.channelRec
  storeU64 ch Channel.f_payer (AccountView.keyPtr payer)
  storeU64 ch Channel.f_provider (AccountView.keyPtr provAcc)
  storeU64 ch Channel.f_session_key sk
  storeU64 ch Channel.f_mint (AccountView.keyPtr mint)
  storeU64 ch Channel.f_id (← loadU64 ctx CtxOpenChannel.arg_id)
  storeU64 ch Channel.f_deposit deposit
  storeU64 ch Channel.f_redeemed 0
  storeU64 ch Channel.f_usage_hash zeroBuf
  storeU64 ch Channel.f_opened_at now
  storeU64 ch Channel.f_closing_at 0
  storeU64 ch Channel.f_bump ((← loadU64 ctx CtxOpenChannel.bump_channel) &&& 0xff)
  storeU64 p Provider.f_channels (← addChk (← loadU64 p Provider.f_channels) 1)
  storeU64 c Config.f_channels (← addChk (← loadU64 c Config.f_channels) 1)
  let ev ← stackAlloc ChannelOpened.cells
  storeU64 ev ChannelOpened.f_channel (AccountView.keyPtr chAcc)
  storeU64 ev ChannelOpened.f_payer (AccountView.keyPtr payer)
  storeU64 ev ChannelOpened.f_provider (AccountView.keyPtr provAcc)
  storeU64 ev ChannelOpened.f_session_key sk
  storeU64 ev ChannelOpened.f_deposit deposit
  ChannelOpened.emit ev

@[noinline] def handleTopUp (ctx progId : Ptr) : SolanaM Unit := do
  let amount ← loadU64 ctx CtxTopUp.arg_amount
  requireA (amount > 0) errZeroAmount
  let ch := ctx + CtxTopUp.channelRec
  requireA ((← loadU64 ch Channel.f_closing_at) == 0) errChannelClosing
  let payer ← loadU64 ctx CtxTopUp.payer
  let mint ← loadU64 ctx CtxTopUp.mint
  let payerTokens ← loadU64 ctx CtxTopUp.payer_tokens
  let vault ← loadU64 ctx CtxTopUp.vault
  let tok ← loadU64 ctx CtxTopUp.token_program
  let dec ← mintDecimals mint
  tokTransferChecked tok payerTokens mint vault payer amount dec 0 0
  let deposit ← addOr (← loadU64 ch Channel.f_deposit) amount (aerr errOverflow)
  storeU64 ch Channel.f_deposit deposit
  let chAcc ← loadU64 ctx CtxTopUp.channel
  let ev ← stackAlloc ToppedUp.cells
  storeU64 ev ToppedUp.f_channel (AccountView.keyPtr chAcc)
  storeU64 ev ToppedUp.f_amount amount
  storeU64 ev ToppedUp.f_deposit deposit
  ToppedUp.emit ev

/-! ### Voucher check (`voucher.rs`) over the Instructions sysvar -/

/-- `read_u16(data, at)`: `InvalidAccountData` past the end. -/
@[noinline] def rdU16At (d len at_ : UInt64) : SolanaM UInt64 := do
  SolanaM.require (at_ + 2 <= len) Err.invalidAccountData
  return (← loadU16 d at_).toUInt64

/-- `ed25519_instruction_matches(data, signer, message)` for the 88-byte message at `msg`. -/
@[noinline] def edMatches (d len signer msg : UInt64) : SolanaM Bool := do
  if len < 16 then return false
  else if (← loadU8 d 0) != 1 then return false
  else
    let sigOff := (← loadU16 d 2).toUInt64
    let sigIx := (← loadU16 d 4).toUInt64
    let pkOff := (← loadU16 d 6).toUInt64
    let pkIx := (← loadU16 d 8).toUInt64
    let msgOff := (← loadU16 d 10).toUInt64
    let msgSize := (← loadU16 d 12).toUInt64
    let msgIx := (← loadU16 d 14).toUInt64
    if sigIx != 0xFFFF || pkIx != 0xFFFF || msgIx != 0xFFFF then return false
    else if sigOff + 64 > len then return false
    else if pkOff + 32 > len || msgOff + msgSize > len then return false
    else if msgSize != 88 then return false
    else if !(← pubkeyEq (d + pkOff) signer) then return false
    else if !(← pubkeyEq (d + msgOff) msg) then return false
    else if !(← pubkeyEq (d + msgOff + 32) (msg + 32)) then return false
    else pubkeyEq (d + msgOff + 56) (msg + 56)

/-- The loop of `require_voucher`, from instruction `i` (of `n`) on. -/
def voucherLoop (d len signer msg i n : UInt64) (fuel : UInt64) : SolanaM Bool := do
  if h : fuel = 0 then return false
  else if i >= n then return false
  else
    let start ← rdU16At d len (2 + i * 2)
    let accounts ← rdU16At d len start
    let programAt := accounts * 33 + start + 2
    let programEnd := programAt + 32
    SolanaM.require (programEnd <= len) Err.invalidAccountData
    let ixLen ← rdU16At d len programEnd
    let dataAt := programEnd + 2
    SolanaM.require (dataAt + ixLen <= len) Err.invalidAccountData
    let isEd ← keyIs (d + programAt) 0xbefb937cd6467d03 0xff408d838f42f912 0x648af42749747005 0x000000804470cafc
    let ok ← if isEd then edMatches (d + dataAt) ixLen signer msg else pure false
    if ok then return true
    else voucherLoop d len signer msg (i + 1) n (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- `require_voucher(instructions, signer, message)`. -/
@[noinline] def requireVoucher (ixAcc : AccountView) (signer msg : Ptr) : SolanaM Unit := do
  let d := AccountView.dataPtr ixAcc
  let len ← AccountView.dataLen ixAcc
  let n ← rdU16At d len 0
  let ok ← voucherLoop d len signer msg 0 n n
  requireA ok errBadVoucher

@[noinline] def handleRedeem (ctx progId : Ptr) : SolanaM Unit := do
  let ch := ctx + CtxRedeem.channelRec
  let chAcc ← loadU64 ctx CtxRedeem.channel
  let channelKey := AccountView.keyPtr chAcc
  let sessionKey ← loadU64 ch Channel.f_session_key
  let deposit ← loadU64 ch Channel.f_deposit
  let redeemed ← loadU64 ch Channel.f_redeemed
  let payer ← loadU64 ch Channel.f_payer
  let provider ← loadU64 ch Channel.f_provider
  let id ← loadU64 ch Channel.f_id
  let bump ← loadU64 ch Channel.f_bump
  let cumulative ← loadU64 ctx CtxRedeem.arg_cumulative
  let usageHash ← loadU64 ctx CtxRedeem.arg_usage_hash
  requireA (cumulative > redeemed) errNothingToRedeem
  -- voucher_message
  let msg ← stackAlloc 88
  storeU64 msg 0 0x762f79726572726f
  storeU64 msg 8 0x312f72656863756f
  memcpy (msg + 16) channelKey 32
  storeU64 msg 48 cumulative
  memcpy (msg + 56) usageHash 32
  requireVoucher (← loadU64 ctx CtxRedeem.instructions) sessionKey msg
  let pay ← subOr (minU cumulative deposit) redeemed (aerr errNothingToRedeem)
  requireA (pay > 0) errNothingToRedeem
  -- seeds [CHANNEL_SEED, payer, provider, id, bump]
  let lit ← stackAlloc 24
  storeU64 lit 0 0x006c656e6e616863
  storeU64 lit 8 id
  storeU8 lit 16 bump.toUInt8
  let sd ← stackAlloc 80
  seedAt sd 0 lit 7
  seedAt sd 1 payer 32
  seedAt sd 2 provider 32
  seedAt sd 3 (lit + 8) 8
  seedAt sd 4 (lit + 16) 1
  let signer ← stackAlloc 16
  signerAt signer sd 5
  let mint ← loadU64 ctx CtxRedeem.mint
  let vault ← loadU64 ctx CtxRedeem.vault
  let payout ← loadU64 ctx CtxRedeem.payout
  let tok ← loadU64 ctx CtxRedeem.token_program
  let dec ← mintDecimals mint
  tokTransferChecked tok vault mint payout chAcc pay dec signer 1
  let now ← clockUnixTimestamp
  let newRedeemed ← addChk redeemed pay
  storeU64 ch Channel.f_redeemed newRedeemed
  storeU64 ch Channel.f_usage_hash usageHash
  let p := ctx + CtxRedeem.providerRec
  storeU64 p Provider.f_settled (← addOr (← loadU64 p Provider.f_settled) pay (aerr errOverflow))
  storeU64 p Provider.f_redeems (← addChk (← loadU64 p Provider.f_redeems) 1)
  storeU64 p Provider.f_last_settled_at now
  let c := ctx + CtxRedeem.configRec
  storeU64 c Config.f_settled (← addOr (← loadU64 c Config.f_settled) pay (aerr errOverflow))
  let ev ← stackAlloc Redeemed.cells
  storeU64 ev Redeemed.f_channel channelKey
  storeU64 ev Redeemed.f_provider provider
  storeU64 ev Redeemed.f_payer payer
  storeU64 ev Redeemed.f_cumulative cumulative
  storeU64 ev Redeemed.f_paid pay
  storeU64 ev Redeemed.f_redeemed newRedeemed
  storeU64 ev Redeemed.f_usage_hash usageHash
  Redeemed.emit ev

@[noinline] def handleRequestClose (ctx progId : Ptr) : SolanaM Unit := do
  let grace ← loadU64 (ctx + CtxRequestClose.configRec) Config.f_close_grace_secs
  let ch := ctx + CtxRequestClose.channelRec
  requireA ((← loadU64 ch Channel.f_closing_at) == 0) errChannelClosing
  let now ← clockUnixTimestamp
  let closingAt ← addChkI64 now grace
  storeU64 ch Channel.f_closing_at closingAt
  let chAcc ← loadU64 ctx CtxRequestClose.channel
  let ev ← stackAlloc CloseRequested.cells
  storeU64 ev CloseRequested.f_channel (AccountView.keyPtr chAcc)
  storeU64 ev CloseRequested.f_closing_at closingAt
  CloseRequested.emit ev

@[noinline] def handleCloseChannel (ctx progId : Ptr) : SolanaM Unit := do
  let now ← clockUnixTimestamp
  let closer := AccountView.keyPtr (← loadU64 ctx CtxCloseChannel.closer)
  let ch := ctx + CtxCloseChannel.channelRec
  let payer ← loadU64 ch Channel.f_payer
  let provider ← loadU64 ch Channel.f_provider
  let id ← loadU64 ch Channel.f_id
  let bump ← loadU64 ch Channel.f_bump
  let closingAt ← loadU64 ch Channel.f_closing_at
  let deposit ← loadU64 ch Channel.f_deposit
  let redeemed ← loadU64 ch Channel.f_redeemed
  let p := ctx + CtxCloseChannel.providerRec
  let isAuth ← pubkeyEq closer (← loadU64 p Provider.f_authority)
  let isNode ← pubkeyEq closer (← loadU64 p Provider.f_node_key)
  let byProvider := isAuth || isNode
  if !byProvider then
    requireA (← pubkeyEq closer payer) errNotPayer
    requireA (closingAt != 0 && sGe now closingAt) errTooEarly
  let vault ← loadU64 ctx CtxCloseChannel.vault
  let refund ← tokAmount vault
  let lit ← stackAlloc 24
  storeU64 lit 0 0x006c656e6e616863
  storeU64 lit 8 id
  storeU8 lit 16 bump.toUInt8
  let sd ← stackAlloc 80
  seedAt sd 0 lit 7
  seedAt sd 1 payer 32
  seedAt sd 2 provider 32
  seedAt sd 3 (lit + 8) 8
  seedAt sd 4 (lit + 16) 1
  let signer ← stackAlloc 16
  signerAt signer sd 5
  let chAcc ← loadU64 ctx CtxCloseChannel.channel
  let payerAcc ← loadU64 ctx CtxCloseChannel.payer
  let mint ← loadU64 ctx CtxCloseChannel.mint
  let payerTokens ← loadU64 ctx CtxCloseChannel.payer_tokens
  let tok ← loadU64 ctx CtxCloseChannel.token_program
  let dec ← mintDecimals mint
  if refund > 0 then
    tokTransferChecked tok vault mint payerTokens chAcc refund dec signer 1
  tokCloseAccount tok vault payerAcc chAcc signer 1
  let ev ← stackAlloc ChannelClosed.cells
  storeU64 ev ChannelClosed.f_channel (AccountView.keyPtr chAcc)
  storeU64 ev ChannelClosed.f_payer payer
  storeU64 ev ChannelClosed.f_provider provider
  storeU64 ev ChannelClosed.f_deposit deposit
  storeU64 ev ChannelClosed.f_redeemed redeemed
  storeU64 ev ChannelClosed.f_refund refund
  storeU64 ev ChannelClosed.f_by_provider (if byProvider then 1 else 0)
  ChannelClosed.emit ev

end Gen.Orrery
