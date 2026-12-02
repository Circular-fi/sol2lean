/- Handlers of `orrery`: the instruction bodies, over the context cells of
   Gen.Orrery.Types (accounts, decoded records, arguments). Template generated once. -/
import Gen.Orrery.Types

open LeanSVM
open Sol2Lean

set_option linter.unusedVariables false  -- generated code: contexts and records are passed whole
namespace Gen.Orrery

/-! ### Helpers -/

/-- A 64-byte zero buffer in `heapUser` that outlives the handler (`Pubkey::default()`,
    `[0u8; 32]`, `[0u8; 48]` fields serialized by `exit`). -/
@[noinline] def zeroBuf : SolanaM Ptr := do
  memset heapUser 0 64
  return heapUser

/-- `check_params`. -/
@[noinline] def checkParams (args : Ptr) : SolanaM Unit := do
  let g ← loadU64 args ParamsArgs.f_close_grace_secs
  let u ← loadU64 args ParamsArgs.f_unbond_secs
  let m ← loadU64 args ParamsArgs.f_min_deposit
  requireA (sLe 600 g && sLe g 604800) errBadParams
  requireA (sLe 3600 u && sLe u 2592000) errBadParams
  requireA (m > 0) errBadParams

/-- Every byte of `p[i..n)` is `is_ascii_graphic` (0x21..=0x7E). -/
def allGraphic (p i n : UInt64) (fuel : UInt64) : SolanaM Bool := do
  if h : fuel = 0 then return true
  else if i >= n then return true
  else
    let b ← loadU8 p i
    if b < 0x21 || b > 0x7E then return false
    else allGraphic p (i + 1) n (fuel - 1)
termination_by fuel.toNat
decreasing_by exact fuel_dec h

/-- `e.starts_with("https://") || e.starts_with("http://")`. -/
@[noinline] def httpPrefix (p n : UInt64) : SolanaM Bool := do
  if n < 7 then return false
  else
    let w ← loadU32 p 0
    if w != 0x70747468 then return false
    else
      let b4 ← loadU8 p 4
      let b5 ← loadU8 p 5
      let b6 ← loadU8 p 6
      if b4 == 0x73 then
        if n < 8 then return false
        else
          let b7 ← loadU8 p 7
          return b5 == 0x3a && b6 == 0x2f && b7 == 0x2f
      else
        return b4 == 0x3a && b5 == 0x2f && b6 == 0x2f

/-- `check_endpoint`. -/
@[noinline] def checkEndpoint (p n : UInt64) : SolanaM Unit := do
  requireA (n != 0 && n <= 120) errBadEndpoint
  requireA (← allGraphic p 0 n (n + 1)) errBadEndpoint
  requireA (← httpPrefix p n) errBadEndpoint

/-- `n` little-endian words at `a` and `b` are equal. -/
def eqWords (a b : Ptr) (n : UInt64) : SolanaM Bool := do
  if h : n = 0 then return true
  else
    let x ← loadU64 a 0
    let y ← loadU64 b 0
    if x != y then return false
    else eqWords (a + 8) (b + 8) (n - 1)
termination_by n.toNat
decreasing_by exact fuel_dec h

/-- voucher `read_u16(data, at)`: `InvalidAccountData` past the end. -/
@[noinline] def vRdU16 (dp len at_ : UInt64) : SolanaM UInt64 := do
  SolanaM.require (at_ + 2 <= len) Err.invalidAccountData
  return (← loadU16 dp at_).toUInt64

/-- voucher `ed25519_instruction_matches(data, signer, message)` for the 88-byte message. -/
@[noinline] def edMatches (d n signer msg : UInt64) : SolanaM Bool := do
  if n < 16 then return false
  else
    let tag ← loadU8 d 0
    if tag != 1 then return false
    else
      let sigOff := (← loadU16 d 2).toUInt64
      let sigIx := (← loadU16 d 4).toUInt64
      let pkOff := (← loadU16 d 6).toUInt64
      let pkIx := (← loadU16 d 8).toUInt64
      let msgOff := (← loadU16 d 10).toUInt64
      let msgSize := (← loadU16 d 12).toUInt64
      let msgIx := (← loadU16 d 14).toUInt64
      if sigIx != 0xFFFF || pkIx != 0xFFFF || msgIx != 0xFFFF then return false
      else if sigOff + 64 > n then return false
      else if pkOff + 32 > n || msgOff + msgSize > n then return false
      else if msgSize != 88 then return false
      else
        let pkEq ← pubkeyEq (d + pkOff) signer
        if !pkEq then return false
        else eqWords (d + msgOff) msg 11

/-- The loop of voucher `require_voucher` over the top-level instructions `index..count`. -/
def voucherScan (dp len signer msg index : UInt64) (fuel : UInt64) : SolanaM Bool := do
  if h : fuel = 0 then return false
  else
    let start ← vRdU16 dp len (2 + index * 2)
    let accounts ← vRdU16 dp len start
    let programAt := accounts * 33 + (start + 2)
    let programEnd := programAt + 32
    SolanaM.require (programEnd <= len) Err.invalidAccountData
    let ixLen ← vRdU16 dp len programEnd
    let dataAt := programEnd + 2
    SolanaM.require (dataAt + ixLen <= len) Err.invalidAccountData
    let isEd ← keyIs (dp + programAt) 0xbefb937cd6467d03 0xff408d838f42f912 0x648af42749747005 0x000000804470cafc
    if isEd then
      let ok ← edMatches (dp + dataAt) ixLen signer msg
      if ok then return true
      else voucherScan dp len signer msg (index + 1) (fuel - 1)
    else voucherScan dp len signer msg (index + 1) (fuel - 1)
termination_by fuel.toNat
decreasing_by all_goals exact fuel_dec h

/-- voucher `require_voucher(instructions, signer, message)`. -/
@[noinline] def requireVoucher (ixs : AccountView) (signer msg : Ptr) : SolanaM Unit := do
  let dp := AccountView.dataPtr ixs
  let len ← AccountView.dataLen ixs
  let count ← vRdU16 dp len 0
  let ok ← voucherScan dp len signer msg 0 count
  requireA ok errBadVoucher

/-! ### Admin -/

@[noinline] def handleInitialize (ctx progId : Ptr) : SolanaM Unit := do
  let args := ctx + CtxInitialize.arg_args
  checkParams args
  let z ← zeroBuf
  let c := ctx + CtxInitialize.configRec
  let admin ← loadU64 ctx CtxInitialize.admin
  let mint ← loadU64 ctx CtxInitialize.settle_mint
  let g ← loadU64 args ParamsArgs.f_close_grace_secs
  let u ← loadU64 args ParamsArgs.f_unbond_secs
  let m ← loadU64 args ParamsArgs.f_min_deposit
  storeU64 c Config.f_admin (AccountView.keyPtr admin)
  storeU64 c Config.f_pending_admin z
  storeU64 c Config.f_settle_mint (AccountView.keyPtr mint)
  storeU64 c Config.f_bond_mint z
  storeU64 c Config.f_close_grace_secs g
  storeU64 c Config.f_unbond_secs u
  storeU64 c Config.f_min_deposit m
  storeU64 c Config.f_providers 0
  storeU64 c Config.f_channels 0
  storeU64 c Config.f_settled 0
  storeU64 c Config.f_bump (← loadU64 ctx CtxInitialize.bump_config)
  let ev ← stackAlloc ParamsChanged.cells
  storeU64 ev ParamsChanged.f_close_grace_secs g
  storeU64 ev ParamsChanged.f_unbond_secs u
  storeU64 ev ParamsChanged.f_min_deposit m
  ParamsChanged.emit ev

@[noinline] def handleSetParams (ctx progId : Ptr) : SolanaM Unit := do
  let args := ctx + CtxSetParams.arg_args
  checkParams args
  let c := ctx + CtxSetParams.configRec
  let g ← loadU64 args ParamsArgs.f_close_grace_secs
  let u ← loadU64 args ParamsArgs.f_unbond_secs
  let m ← loadU64 args ParamsArgs.f_min_deposit
  storeU64 c Config.f_close_grace_secs g
  storeU64 c Config.f_unbond_secs u
  storeU64 c Config.f_min_deposit m
  let ev ← stackAlloc ParamsChanged.cells
  storeU64 ev ParamsChanged.f_close_grace_secs g
  storeU64 ev ParamsChanged.f_unbond_secs u
  storeU64 ev ParamsChanged.f_min_deposit m
  ParamsChanged.emit ev

@[noinline] def handleSetBondMint (ctx progId : Ptr) : SolanaM Unit := do
  let c := ctx + CtxSetBondMint.configRec
  let cur ← loadU64 c Config.f_bond_mint
  requireA (← isSystemKey cur) errBondMintSet
  let bm ← loadU64 ctx CtxSetBondMint.bond_mint
  storeU64 c Config.f_bond_mint (AccountView.keyPtr bm)
  let ev ← stackAlloc BondMintSet.cells
  storeU64 ev BondMintSet.f_bond_mint (AccountView.keyPtr bm)
  BondMintSet.emit ev

@[noinline] def handleProposeAdmin (ctx progId : Ptr) : SolanaM Unit := do
  let c := ctx + CtxProposeAdmin.configRec
  storeU64 c Config.f_pending_admin (← loadU64 ctx CtxProposeAdmin.arg_next)

@[noinline] def handleAcceptAdmin (ctx progId : Ptr) : SolanaM Unit := do
  let c := ctx + CtxAcceptAdmin.configRec
  let z ← zeroBuf
  storeU64 c Config.f_admin (← loadU64 c Config.f_pending_admin)
  storeU64 c Config.f_pending_admin z

/-! ### Providers -/

@[noinline] def handleRegisterProvider (ctx progId : Ptr) : SolanaM Unit := do
  let epPtr ← loadU64 ctx CtxRegisterProvider.arg_endpoint
  let epCnt ← loadU64 ctx (CtxRegisterProvider.arg_endpoint + 8)
  let epLen ← loadU64 ctx (CtxRegisterProvider.arg_endpoint + 16)
  checkEndpoint epPtr epLen
  let now ← clockUnixTimestamp
  let z ← zeroBuf
  let p := ctx + CtxRegisterProvider.providerRec
  let auth ← loadU64 ctx CtxRegisterProvider.authority
  let prov ← loadU64 ctx CtxRegisterProvider.provider
  let nodeKey ← loadU64 ctx CtxRegisterProvider.arg_node_key
  let mh ← loadU64 ctx CtxRegisterProvider.arg_manifest_hash
  storeU64 p Provider.f_authority (AccountView.keyPtr auth)
  storeU64 p Provider.f_node_key nodeKey
  storeU64 p Provider.f_endpoint epPtr
  storeU64 p (Provider.f_endpoint + 8) epCnt
  storeU64 p (Provider.f_endpoint + 16) epLen
  storeU64 p Provider.f_manifest_hash mh
  storeU64 p Provider.f_manifest_seq 1
  storeU64 p Provider.f_active 1
  storeU64 p Provider.f_tee_kind 0
  storeU64 p Provider.f_tee_measurement z
  storeU64 p Provider.f_tee_report_hash z
  storeU64 p Provider.f_tee_key z
  storeU64 p Provider.f_tee_expires_at 0
  storeU64 p Provider.f_bonded 0
  storeU64 p Provider.f_unbonding 0
  storeU64 p Provider.f_unbond_at 0
  storeU64 p Provider.f_settled 0
  storeU64 p Provider.f_redeems 0
  storeU64 p Provider.f_channels 0
  storeU64 p Provider.f_registered_at now
  storeU64 p Provider.f_last_settled_at 0
  storeU64 p Provider.f_bump (← loadU64 ctx CtxRegisterProvider.bump_provider)
  let c := ctx + CtxRegisterProvider.configRec
  storeU64 c Config.f_providers (← addChk (← loadU64 c Config.f_providers) 1)
  let ev ← stackAlloc ProviderRegistered.cells
  storeU64 ev ProviderRegistered.f_provider (AccountView.keyPtr prov)
  storeU64 ev ProviderRegistered.f_authority (AccountView.keyPtr auth)
  storeU64 ev ProviderRegistered.f_node_key nodeKey
  storeU64 ev ProviderRegistered.f_endpoint epPtr
  storeU64 ev (ProviderRegistered.f_endpoint + 8) epCnt
  storeU64 ev (ProviderRegistered.f_endpoint + 16) epLen
  storeU64 ev ProviderRegistered.f_manifest_hash mh
  ProviderRegistered.emit ev

@[noinline] def handleUpdateProvider (ctx progId : Ptr) : SolanaM Unit := do
  let a := ctx + CtxUpdateProvider.arg_args
  let p := ctx + CtxUpdateProvider.providerRec
  if (← loadU64 a UpdateProviderArgs.f_node_key) == 1 then
    storeU64 p Provider.f_node_key (← loadU64 a (UpdateProviderArgs.f_node_key + 8))
  if (← loadU64 a UpdateProviderArgs.f_endpoint) == 1 then
    let ep ← loadU64 a (UpdateProviderArgs.f_endpoint + 8)
    let cnt ← loadU64 a (UpdateProviderArgs.f_endpoint + 16)
    let bl ← loadU64 a (UpdateProviderArgs.f_endpoint + 24)
    checkEndpoint ep bl
    storeU64 p Provider.f_endpoint ep
    storeU64 p (Provider.f_endpoint + 8) cnt
    storeU64 p (Provider.f_endpoint + 16) bl
  if (← loadU64 a UpdateProviderArgs.f_manifest_hash) == 1 then
    let h ← loadU64 a (UpdateProviderArgs.f_manifest_hash + 8)
    let same ← pubkeyEq h (← loadU64 p Provider.f_manifest_hash)
    if !same then
      storeU64 p Provider.f_manifest_hash h
      let seq ← loadU64 p Provider.f_manifest_seq
      storeU64 p Provider.f_manifest_seq (if seq >= 0xFFFFFFFF then 0xFFFFFFFF else seq + 1)
  if (← loadU64 a UpdateProviderArgs.f_active) == 1 then
    storeU64 p Provider.f_active (← loadU64 a (UpdateProviderArgs.f_active + 8))
  let prov ← loadU64 ctx CtxUpdateProvider.provider
  let ev ← stackAlloc ProviderUpdated.cells
  storeU64 ev ProviderUpdated.f_provider (AccountView.keyPtr prov)
  storeU64 ev ProviderUpdated.f_node_key (← loadU64 p Provider.f_node_key)
  storeU64 ev ProviderUpdated.f_endpoint (← loadU64 p Provider.f_endpoint)
  storeU64 ev (ProviderUpdated.f_endpoint + 8) (← loadU64 p (Provider.f_endpoint + 8))
  storeU64 ev (ProviderUpdated.f_endpoint + 16) (← loadU64 p (Provider.f_endpoint + 16))
  storeU64 ev ProviderUpdated.f_manifest_hash (← loadU64 p Provider.f_manifest_hash)
  storeU64 ev ProviderUpdated.f_manifest_seq (← loadU64 p Provider.f_manifest_seq)
  storeU64 ev ProviderUpdated.f_active (← loadU64 p Provider.f_active)
  ProviderUpdated.emit ev

@[noinline] def handleAttest (ctx progId : Ptr) : SolanaM Unit := do
  let now ← clockUnixTimestamp
  let p := ctx + CtxAttest.providerRec
  let a := ctx + CtxAttest.arg_args
  let signer ← loadU64 ctx CtxAttest.signer
  let sk := AccountView.keyPtr signer
  let isAuth ← pubkeyEq sk (← loadU64 p Provider.f_authority)
  let isNode ← pubkeyEq sk (← loadU64 p Provider.f_node_key)
  requireA (isAuth || isNode) errNotProvider
  let kind ← loadU64 a AttestArgs.f_kind
  if kind == 0 then
    let z ← zeroBuf
    storeU64 p Provider.f_tee_kind 0
    storeU64 p Provider.f_tee_measurement z
    storeU64 p Provider.f_tee_report_hash z
    storeU64 p Provider.f_tee_key z
    storeU64 p Provider.f_tee_expires_at 0
  else
    requireA (kind <= 3) errBadAttestation
    let exp ← loadU64 a AttestArgs.f_expires_at
    requireA (sGt exp now) errBadAttestation
    let lim ← addChkI64 now 2592000
    requireA (sLe exp lim) errBadAttestation
    let rh ← loadU64 a AttestArgs.f_report_hash
    let tk ← loadU64 a AttestArgs.f_tee_key
    let rhZero ← isSystemKey rh
    requireA (!rhZero) errBadAttestation
    let tkZero ← isSystemKey tk
    requireA (!tkZero) errBadAttestation
    storeU64 p Provider.f_tee_kind kind
    storeU64 p Provider.f_tee_measurement (← loadU64 a AttestArgs.f_measurement)
    storeU64 p Provider.f_tee_report_hash rh
    storeU64 p Provider.f_tee_key tk
    storeU64 p Provider.f_tee_expires_at exp
  let prov ← loadU64 ctx CtxAttest.provider
  let ev ← stackAlloc Attested.cells
  storeU64 ev Attested.f_provider (AccountView.keyPtr prov)
  storeU64 ev Attested.f_kind (← loadU64 p Provider.f_tee_kind)
  storeU64 ev Attested.f_measurement (← loadU64 p Provider.f_tee_measurement)
  storeU64 ev Attested.f_report_hash (← loadU64 p Provider.f_tee_report_hash)
  storeU64 ev Attested.f_expires_at (← loadU64 p Provider.f_tee_expires_at)
  Attested.emit ev

/-! ### Bonds -/

@[noinline] def handleBond (ctx progId : Ptr) : SolanaM Unit := do
  let amount ← loadU64 ctx CtxBond.arg_amount
  requireA (amount > 0) errZeroAmount
  let auth ← loadU64 ctx CtxBond.authority
  let mint ← loadU64 ctx CtxBond.bond_mint
  let src ← loadU64 ctx CtxBond.authority_tokens
  let dst ← loadU64 ctx CtxBond.bond_vault
  let tok ← loadU64 ctx CtxBond.token_program
  let dec ← mintDecimals mint
  tokTransferChecked tok src mint dst auth amount dec 0 0
  let p := ctx + CtxBond.providerRec
  let b ← addOr (← loadU64 p Provider.f_bonded) amount (aerr errOverflow)
  storeU64 p Provider.f_bonded b
  let prov ← loadU64 ctx CtxBond.provider
  let ev ← stackAlloc Bonded.cells
  storeU64 ev Bonded.f_provider (AccountView.keyPtr prov)
  storeU64 ev Bonded.f_amount amount
  storeU64 ev Bonded.f_bonded b
  Bonded.emit ev

@[noinline] def handleUnbond (ctx progId : Ptr) : SolanaM Unit := do
  let amount ← loadU64 ctx CtxUnbond.arg_amount
  requireA (amount > 0) errZeroAmount
  let now ← clockUnixTimestamp
  let delay ← loadU64 (ctx + CtxUnbond.configRec) Config.f_unbond_secs
  let p := ctx + CtxUnbond.providerRec
  let bonded ← loadU64 p Provider.f_bonded
  requireA (amount <= bonded) errInsufficientBond
  let nb := bonded - amount
  let nu ← addOr (← loadU64 p Provider.f_unbonding) amount (aerr errOverflow)
  let at_ ← addChkI64 now delay
  storeU64 p Provider.f_bonded nb
  storeU64 p Provider.f_unbonding nu
  storeU64 p Provider.f_unbond_at at_
  let prov ← loadU64 ctx CtxUnbond.provider
  let ev ← stackAlloc Unbonding.cells
  storeU64 ev Unbonding.f_provider (AccountView.keyPtr prov)
  storeU64 ev Unbonding.f_amount amount
  storeU64 ev Unbonding.f_bonded nb
  storeU64 ev Unbonding.f_unbonding nu
  storeU64 ev Unbonding.f_unbond_at at_
  Unbonding.emit ev

@[noinline] def handleWithdrawBond (ctx progId : Ptr) : SolanaM Unit := do
  let now ← clockUnixTimestamp
  let p := ctx + CtxWithdrawBond.providerRec
  let amount ← loadU64 p Provider.f_unbonding
  let ready ← loadU64 p Provider.f_unbond_at
  requireA (amount > 0) errZeroAmount
  requireA (sGe now ready) errTooEarly
  let prov ← loadU64 ctx CtxWithdrawBond.provider
  let mint ← loadU64 ctx CtxWithdrawBond.bond_mint
  let dst ← loadU64 ctx CtxWithdrawBond.authority_tokens
  let src ← loadU64 ctx CtxWithdrawBond.bond_vault
  let tok ← loadU64 ctx CtxWithdrawBond.token_program
  let lit ← stackAlloc 16
  storeU64 lit 0 0x72656469766f7270
  storeU8 lit 8 (← loadU64 p Provider.f_bump).toUInt8
  let sd ← stackAlloc 48
  seedAt sd 0 lit 8
  seedAt sd 1 (← loadU64 p Provider.f_authority) 32
  seedAt sd 2 (lit + 8) 1
  let sg ← stackAlloc 16
  signerAt sg sd 3
  let dec ← mintDecimals mint
  tokTransferChecked tok src mint dst prov amount dec sg 1
  storeU64 p Provider.f_unbonding 0
  storeU64 p Provider.f_unbond_at 0
  let ev ← stackAlloc BondWithdrawn.cells
  storeU64 ev BondWithdrawn.f_provider (AccountView.keyPtr prov)
  storeU64 ev BondWithdrawn.f_amount amount
  BondWithdrawn.emit ev

/-! ### Channels -/

@[noinline] def handleOpenChannel (ctx progId : Ptr) : SolanaM Unit := do
  let p := ctx + CtxOpenChannel.providerRec
  let c := ctx + CtxOpenChannel.configRec
  requireA ((← loadU64 p Provider.f_active) != 0) errProviderInactive
  let deposit ← loadU64 ctx CtxOpenChannel.arg_deposit
  let minDep ← loadU64 c Config.f_min_deposit
  requireA (deposit >= minDep && deposit > 0) errDepositTooSmall
  let sk ← loadU64 ctx CtxOpenChannel.arg_session_key
  let skZero ← isSystemKey sk
  requireA (!skZero) errBadVoucher
  let payer ← loadU64 ctx CtxOpenChannel.payer
  let prov ← loadU64 ctx CtxOpenChannel.provider
  let chAcc ← loadU64 ctx CtxOpenChannel.channel
  let mint ← loadU64 ctx CtxOpenChannel.mint
  let src ← loadU64 ctx CtxOpenChannel.payer_tokens
  let vault ← loadU64 ctx CtxOpenChannel.vault
  let tok ← loadU64 ctx CtxOpenChannel.token_program
  let dec ← mintDecimals mint
  tokTransferChecked tok src mint vault payer deposit dec 0 0
  let now ← clockUnixTimestamp
  let z ← zeroBuf
  let ch := ctx + CtxOpenChannel.channelRec
  storeU64 ch Channel.f_payer (AccountView.keyPtr payer)
  storeU64 ch Channel.f_provider (AccountView.keyPtr prov)
  storeU64 ch Channel.f_session_key sk
  storeU64 ch Channel.f_mint (AccountView.keyPtr mint)
  storeU64 ch Channel.f_id (← loadU64 ctx CtxOpenChannel.arg_id)
  storeU64 ch Channel.f_deposit deposit
  storeU64 ch Channel.f_redeemed 0
  storeU64 ch Channel.f_usage_hash z
  storeU64 ch Channel.f_opened_at now
  storeU64 ch Channel.f_closing_at 0
  storeU64 ch Channel.f_bump (← loadU64 ctx CtxOpenChannel.bump_channel)
  storeU64 p Provider.f_channels (← addChk (← loadU64 p Provider.f_channels) 1)
  storeU64 c Config.f_channels (← addChk (← loadU64 c Config.f_channels) 1)
  let ev ← stackAlloc ChannelOpened.cells
  storeU64 ev ChannelOpened.f_channel (AccountView.keyPtr chAcc)
  storeU64 ev ChannelOpened.f_payer (AccountView.keyPtr payer)
  storeU64 ev ChannelOpened.f_provider (AccountView.keyPtr prov)
  storeU64 ev ChannelOpened.f_session_key sk
  storeU64 ev ChannelOpened.f_deposit deposit
  ChannelOpened.emit ev

@[noinline] def handleTopUp (ctx progId : Ptr) : SolanaM Unit := do
  let amount ← loadU64 ctx CtxTopUp.arg_amount
  requireA (amount > 0) errZeroAmount
  let ch := ctx + CtxTopUp.channelRec
  requireA ((← loadU64 ch Channel.f_closing_at) == 0) errChannelClosing
  let payer ← loadU64 ctx CtxTopUp.payer
  let chAcc ← loadU64 ctx CtxTopUp.channel
  let mint ← loadU64 ctx CtxTopUp.mint
  let src ← loadU64 ctx CtxTopUp.payer_tokens
  let vault ← loadU64 ctx CtxTopUp.vault
  let tok ← loadU64 ctx CtxTopUp.token_program
  let dec ← mintDecimals mint
  tokTransferChecked tok src mint vault payer amount dec 0 0
  let d ← addOr (← loadU64 ch Channel.f_deposit) amount (aerr errOverflow)
  storeU64 ch Channel.f_deposit d
  let ev ← stackAlloc ToppedUp.cells
  storeU64 ev ToppedUp.f_channel (AccountView.keyPtr chAcc)
  storeU64 ev ToppedUp.f_amount amount
  storeU64 ev ToppedUp.f_deposit d
  ToppedUp.emit ev

@[noinline] def handleRedeem (ctx progId : Ptr) : SolanaM Unit := do
  let ch := ctx + CtxRedeem.channelRec
  let chAcc ← loadU64 ctx CtxRedeem.channel
  let chKey := AccountView.keyPtr chAcc
  let sessionKey ← loadU64 ch Channel.f_session_key
  let deposit ← loadU64 ch Channel.f_deposit
  let redeemed ← loadU64 ch Channel.f_redeemed
  let payerK ← loadU64 ch Channel.f_payer
  let provK ← loadU64 ch Channel.f_provider
  let id ← loadU64 ch Channel.f_id
  let bump ← loadU64 ch Channel.f_bump
  let cumulative ← loadU64 ctx CtxRedeem.arg_cumulative
  let usage ← loadU64 ctx CtxRedeem.arg_usage_hash
  requireA (cumulative > redeemed) errNothingToRedeem
  -- voucher_message
  let msg ← stackAlloc 88
  storeU64 msg 0 0x762f79726572726f
  storeU64 msg 8 0x312f72656863756f
  memcpy (msg + 16) chKey 32
  storeU64 msg 48 cumulative
  memcpy (msg + 56) usage 32
  requireVoucher (← loadU64 ctx CtxRedeem.instructions) sessionKey msg
  let capped := minU cumulative deposit
  requireA (capped >= redeemed) errNothingToRedeem
  let pay := capped - redeemed
  requireA (pay > 0) errNothingToRedeem
  let lit ← stackAlloc 24
  storeU64 lit 0 0x006c656e6e616863
  storeU64 lit 8 id
  storeU8 lit 16 bump.toUInt8
  let sd ← stackAlloc 80
  seedAt sd 0 lit 7
  seedAt sd 1 payerK 32
  seedAt sd 2 provK 32
  seedAt sd 3 (lit + 8) 8
  seedAt sd 4 (lit + 16) 1
  let sg ← stackAlloc 16
  signerAt sg sd 5
  let mint ← loadU64 ctx CtxRedeem.mint
  let vault ← loadU64 ctx CtxRedeem.vault
  let payout ← loadU64 ctx CtxRedeem.payout
  let tok ← loadU64 ctx CtxRedeem.token_program
  let dec ← mintDecimals mint
  tokTransferChecked tok vault mint payout chAcc pay dec sg 1
  let now ← clockUnixTimestamp
  let newRed ← addChk redeemed pay
  storeU64 ch Channel.f_redeemed newRed
  storeU64 ch Channel.f_usage_hash usage
  let p := ctx + CtxRedeem.providerRec
  storeU64 p Provider.f_settled (← addOr (← loadU64 p Provider.f_settled) pay (aerr errOverflow))
  storeU64 p Provider.f_redeems (← addChk (← loadU64 p Provider.f_redeems) 1)
  storeU64 p Provider.f_last_settled_at now
  let c := ctx + CtxRedeem.configRec
  storeU64 c Config.f_settled (← addOr (← loadU64 c Config.f_settled) pay (aerr errOverflow))
  let ev ← stackAlloc Redeemed.cells
  storeU64 ev Redeemed.f_channel chKey
  storeU64 ev Redeemed.f_provider provK
  storeU64 ev Redeemed.f_payer payerK
  storeU64 ev Redeemed.f_cumulative cumulative
  storeU64 ev Redeemed.f_paid pay
  storeU64 ev Redeemed.f_redeemed newRed
  storeU64 ev Redeemed.f_usage_hash usage
  Redeemed.emit ev

@[noinline] def handleRequestClose (ctx progId : Ptr) : SolanaM Unit := do
  let grace ← loadU64 (ctx + CtxRequestClose.configRec) Config.f_close_grace_secs
  let ch := ctx + CtxRequestClose.channelRec
  requireA ((← loadU64 ch Channel.f_closing_at) == 0) errChannelClosing
  let now ← clockUnixTimestamp
  let at_ ← addChkI64 now grace
  storeU64 ch Channel.f_closing_at at_
  let chAcc ← loadU64 ctx CtxRequestClose.channel
  let ev ← stackAlloc CloseRequested.cells
  storeU64 ev CloseRequested.f_channel (AccountView.keyPtr chAcc)
  storeU64 ev CloseRequested.f_closing_at at_
  CloseRequested.emit ev

@[noinline] def handleCloseChannel (ctx progId : Ptr) : SolanaM Unit := do
  let now ← clockUnixTimestamp
  let closerAcc ← loadU64 ctx CtxCloseChannel.closer
  let closer := AccountView.keyPtr closerAcc
  let ch := ctx + CtxCloseChannel.channelRec
  let p := ctx + CtxCloseChannel.providerRec
  let payerK ← loadU64 ch Channel.f_payer
  let provK ← loadU64 ch Channel.f_provider
  let id ← loadU64 ch Channel.f_id
  let bump ← loadU64 ch Channel.f_bump
  let closingAt ← loadU64 ch Channel.f_closing_at
  let deposit ← loadU64 ch Channel.f_deposit
  let redeemed ← loadU64 ch Channel.f_redeemed
  let byAuth ← pubkeyEq closer (← loadU64 p Provider.f_authority)
  let byNode ← pubkeyEq closer (← loadU64 p Provider.f_node_key)
  let byProvider := byAuth || byNode
  if !byProvider then
    let isPayer ← pubkeyEq closer payerK
    requireA isPayer errNotPayer
    requireA (closingAt != 0 && sGe now closingAt) errTooEarly
  let chAcc ← loadU64 ctx CtxCloseChannel.channel
  let payerAcc ← loadU64 ctx CtxCloseChannel.payer
  let mint ← loadU64 ctx CtxCloseChannel.mint
  let vault ← loadU64 ctx CtxCloseChannel.vault
  let payerTokens ← loadU64 ctx CtxCloseChannel.payer_tokens
  let tok ← loadU64 ctx CtxCloseChannel.token_program
  let refund ← tokAmount vault
  let dec ← mintDecimals mint
  let lit ← stackAlloc 24
  storeU64 lit 0 0x006c656e6e616863
  storeU64 lit 8 id
  storeU8 lit 16 bump.toUInt8
  let sd ← stackAlloc 80
  seedAt sd 0 lit 7
  seedAt sd 1 payerK 32
  seedAt sd 2 provK 32
  seedAt sd 3 (lit + 8) 8
  seedAt sd 4 (lit + 16) 1
  let sg ← stackAlloc 16
  signerAt sg sd 5
  if refund > 0 then
    tokTransferChecked tok vault mint payerTokens chAcc refund dec sg 1
  tokCloseAccount tok vault payerAcc chAcc sg 1
  let ev ← stackAlloc ChannelClosed.cells
  storeU64 ev ChannelClosed.f_channel (AccountView.keyPtr chAcc)
  storeU64 ev ChannelClosed.f_payer payerK
  storeU64 ev ChannelClosed.f_provider provK
  storeU64 ev ChannelClosed.f_deposit deposit
  storeU64 ev ChannelClosed.f_redeemed redeemed
  storeU64 ev ChannelClosed.f_refund refund
  storeU64 ev ChannelClosed.f_by_provider (if byProvider then 1 else 0)
  ChannelClosed.emit ev

end Gen.Orrery
