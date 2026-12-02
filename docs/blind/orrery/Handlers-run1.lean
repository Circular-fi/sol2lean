/- Handlers of `orrery`: the instruction bodies, over the context cells of
   Gen.Orrery.Types (accounts, decoded records, arguments). Template generated once. -/
import Gen.Orrery.Types

open LeanSVM
open Sol2Lean

set_option linter.unusedVariables false  -- generated code: contexts and records are passed whole
namespace Gen.Orrery

/-! ### Shared helpers -/

/-- A zeroed 64-byte buffer that outlives the handler (`[0u8; N]`, `Pubkey::default()`). -/
@[noinline] def zeroBuf : SolanaM Ptr := do
  memset heapUser 0 64
  return heapUser

/-- `check_params`. -/
@[noinline] def checkParams (args : Ptr) : SolanaM Unit := do
  let g ← loadU64 args ParamsArgs.f_close_grace_secs
  let u ← loadU64 args ParamsArgs.f_unbond_secs
  let m ← loadU64 args ParamsArgs.f_min_deposit
  requireA (sGe g 600 && sLe g 604800) errBadParams
  requireA (sGe u 3600 && sLe u 2592000) errBadParams
  requireA (m > 0) errBadParams

/-- Every byte of `p[i..n)` is `is_ascii_graphic` (0x21..=0x7E). -/
def allGraphic (p : Ptr) (i n : UInt64) (fuel : UInt64) : SolanaM Bool := do
  if h : fuel = 0 then return true
  else if i >= n then return true
  else
    let b ← loadU8 p i
    if b < 0x21 || b > 0x7E then return false
    else allGraphic p (i + 1) n (fuel - 1)
termination_by fuel.toNat
decreasing_by all_goals exact fuel_dec h

/-- `starts_with("https://") || starts_with("http://")`. -/
@[noinline] def httpPrefix (p n : UInt64) : SolanaM Bool := do
  if n >= 8 then
    let w ← loadU64 p 0
    if w == 0x2f2f3a7370747468 then return true
    else return (w &&& 0x00ffffffffffffff) == 0x2f2f3a70747468
  else if n == 7 then
    let w0 ← loadU32 p 0
    let w1 ← loadU16 p 4
    let w2 ← loadU8 p 6
    return w0.toUInt64 == 0x70747468 && w1.toUInt64 == 0x2f3a && w2.toUInt64 == 0x2f
  else return false

/-- `check_endpoint`. -/
@[noinline] def checkEndpoint (p n : UInt64) : SolanaM Unit := do
  requireA (n != 0 && n <= 120) errBadEndpoint
  requireA (← allGraphic p 0 n (n + 1)) errBadEndpoint
  requireA (← httpPrefix p n) errBadEndpoint

/-- Signer of the channel PDA: seeds `[b"channel", payer, provider, id LE, [bump]]`.
    `buf` holds 120 bytes; the signer is at `buf`. -/
@[noinline] def channelSigner (buf payer provider id bump : UInt64) : SolanaM Unit := do
  storeU64 buf 96 0x006c656e6e616863
  storeU64 buf 104 id
  storeU8 buf 112 bump.toUInt8
  let sd := buf + 16
  seedAt sd 0 (buf + 96) 7
  seedAt sd 1 payer 32
  seedAt sd 2 provider 32
  seedAt sd 3 (buf + 104) 8
  seedAt sd 4 (buf + 112) 1
  signerAt buf sd 5

/-- Signer of the provider PDA: seeds `[b"provider", authority, [bump]]`.
    `buf` holds 80 bytes; the signer is at `buf`. -/
@[noinline] def providerSigner (buf authority bump : UInt64) : SolanaM Unit := do
  storeU64 buf 64 0x72656469766f7270
  storeU8 buf 72 bump.toUInt8
  let sd := buf + 16
  seedAt sd 0 (buf + 64) 8
  seedAt sd 1 authority 32
  seedAt sd 2 (buf + 72) 1
  signerAt buf sd 3

/-! ### Voucher (ed25519 check in the Instructions sysvar) -/

/-- `read_u16(data, at)`: `InvalidAccountData` past the end. -/
@[noinline] def vRdU16 (dp len at_ : UInt64) : SolanaM UInt64 := do
  SolanaM.require (at_ + 2 <= len) Err.invalidAccountData
  return (← loadU16 dp at_).toUInt64

/-- 88 bytes at `a` equal 88 bytes at `b`. -/
@[noinline] def eq88 (a b : UInt64) : SolanaM Bool := do
  let e0 ← pubkeyEq a b
  let e1 ← pubkeyEq (a + 32) (b + 32)
  let x0 ← loadU64 a 64
  let y0 ← loadU64 b 64
  let x1 ← loadU64 a 72
  let y1 ← loadU64 b 72
  let x2 ← loadU64 a 80
  let y2 ← loadU64 b 80
  return e0 && e1 && x0 == y0 && x1 == y1 && x2 == y2

/-- `ed25519_instruction_matches(data, signer, message)` for the 88-byte `message`. -/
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
      else
        let pkEq ← pubkeyEq (d + pkOff) signer
        if !pkEq then return false
        else if msgSize != 88 then return false
        else eq88 (d + msgOff) msg

/-- The loop of `require_voucher` over the top-level instructions `i..`. -/
def vScan (dp len signer msg : UInt64) (i : UInt64) (fuel : UInt64) : SolanaM Bool := do
  if h : fuel = 0 then return false
  else
    let start ← vRdU16 dp len (2 + i * 2)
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
      else vScan dp len signer msg (i + 1) (fuel - 1)
    else vScan dp len signer msg (i + 1) (fuel - 1)
termination_by fuel.toNat
decreasing_by all_goals exact fuel_dec h

/-- `voucher::require_voucher(instructions, signer, message)`. -/
@[noinline] def requireVoucher (ixs : AccountView) (signer msg : UInt64) : SolanaM Unit := do
  requireA (← keyIs (AccountView.keyPtr ixs) 0x66d17b1817d5a706 0xc0c2fd5504d4da35 0xa57556218fc624c1 0x000000085fcbbadb) errBadVoucher
  let dp := AccountView.dataPtr ixs
  let len ← AccountView.dataLen ixs
  let count ← vRdU16 dp len 0
  let ok ← vScan dp len signer msg 0 count
  requireA ok errBadVoucher

/-! ### Handlers -/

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
  let c := ctx + CtxAcceptAdmin.configRec
  let z ← zeroBuf
  storeU64 c Config.f_admin (← loadU64 c Config.f_pending_admin)
  storeU64 c Config.f_pending_admin z

@[noinline] def handleRegisterProvider (ctx progId : Ptr) : SolanaM Unit := do
  let epPtr ← loadU64 ctx CtxRegisterProvider.arg_endpoint
  let epCnt ← loadU64 ctx (CtxRegisterProvider.arg_endpoint + 8)
  let epLen ← loadU64 ctx (CtxRegisterProvider.arg_endpoint + 16)
  checkEndpoint epPtr epLen
  let now ← clockUnixTimestamp
  let z ← zeroBuf
  let authority ← loadU64 ctx CtxRegisterProvider.authority
  let provAcc ← loadU64 ctx CtxRegisterProvider.provider
  let nodeKey ← loadU64 ctx CtxRegisterProvider.arg_node_key
  let mh ← loadU64 ctx CtxRegisterProvider.arg_manifest_hash
  let p := ctx + CtxRegisterProvider.providerRec
  storeU64 p Provider.f_authority (AccountView.keyPtr authority)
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
  storeU64 ev ProviderRegistered.f_provider (AccountView.keyPtr provAcc)
  storeU64 ev ProviderRegistered.f_authority (AccountView.keyPtr authority)
  storeU64 ev ProviderRegistered.f_node_key nodeKey
  storeU64 ev ProviderRegistered.f_endpoint epPtr
  storeU64 ev (ProviderRegistered.f_endpoint + 8) epCnt
  storeU64 ev (ProviderRegistered.f_endpoint + 16) epLen
  storeU64 ev ProviderRegistered.f_manifest_hash mh
  ProviderRegistered.emit ev

@[noinline] def handleUpdateProvider (ctx progId : Ptr) : SolanaM Unit := do
  let p := ctx + CtxUpdateProvider.providerRec
  let a := ctx + CtxUpdateProvider.arg_args
  if (← loadU64 a UpdateProviderArgs.f_node_key) == 1 then
    storeU64 p Provider.f_node_key (← loadU64 a (UpdateProviderArgs.f_node_key + 8))
  if (← loadU64 a UpdateProviderArgs.f_endpoint) == 1 then
    let ep ← loadU64 a (UpdateProviderArgs.f_endpoint + 8)
    let cnt ← loadU64 a (UpdateProviderArgs.f_endpoint + 16)
    let n ← loadU64 a (UpdateProviderArgs.f_endpoint + 24)
    checkEndpoint ep n
    storeU64 p Provider.f_endpoint ep
    storeU64 p (Provider.f_endpoint + 8) cnt
    storeU64 p (Provider.f_endpoint + 16) n
  if (← loadU64 a UpdateProviderArgs.f_manifest_hash) == 1 then
    let hp ← loadU64 a (UpdateProviderArgs.f_manifest_hash + 8)
    let same ← pubkeyEq hp (← loadU64 p Provider.f_manifest_hash)
    if !same then
      storeU64 p Provider.f_manifest_hash hp
      let s ← loadU64 p Provider.f_manifest_seq
      storeU64 p Provider.f_manifest_seq (if s >= 0xFFFFFFFF then 0xFFFFFFFF else s + 1)
  if (← loadU64 a UpdateProviderArgs.f_active) == 1 then
    storeU64 p Provider.f_active (← loadU64 a (UpdateProviderArgs.f_active + 8))
  let provAcc ← loadU64 ctx CtxUpdateProvider.provider
  let ev ← stackAlloc ProviderUpdated.cells
  storeU64 ev ProviderUpdated.f_provider (AccountView.keyPtr provAcc)
  storeU64 ev ProviderUpdated.f_node_key (← loadU64 p Provider.f_node_key)
  storeU64 ev ProviderUpdated.f_endpoint (← loadU64 p Provider.f_endpoint)
  storeU64 ev (ProviderUpdated.f_endpoint + 8) (← loadU64 p (Provider.f_endpoint + 8))
  storeU64 ev (ProviderUpdated.f_endpoint + 16) (← loadU64 p (Provider.f_endpoint + 16))
  storeU64 ev ProviderUpdated.f_manifest_hash (← loadU64 p Provider.f_manifest_hash)
  storeU64 ev ProviderUpdated.f_manifest_seq (← loadU64 p Provider.f_manifest_seq)
  storeU64 ev ProviderUpdated.f_active (← loadU64 p Provider.f_active)
  ProviderUpdated.emit ev

/-- `attest`, the non-zero kind: checks then the claim. -/
@[noinline] def attestClaim (p a now : UInt64) : SolanaM Unit := do
  let kind ← loadU64 a AttestArgs.f_kind
  requireA (kind <= 3) errBadAttestation
  let exp ← loadU64 a AttestArgs.f_expires_at
  if sGt exp now then
    let lim ← addChkI64 now 2592000
    requireA (sLe exp lim) errBadAttestation
  else
    SolanaM.fail (aerr errBadAttestation)
  let rh ← loadU64 a AttestArgs.f_report_hash
  let tk ← loadU64 a AttestArgs.f_tee_key
  let rz ← isSystemKey rh
  let tz ← isSystemKey tk
  requireA (!rz && !tz) errBadAttestation
  storeU64 p Provider.f_tee_kind kind
  storeU64 p Provider.f_tee_measurement (← loadU64 a AttestArgs.f_measurement)
  storeU64 p Provider.f_tee_report_hash rh
  storeU64 p Provider.f_tee_key tk
  storeU64 p Provider.f_tee_expires_at exp

@[noinline] def handleAttest (ctx progId : Ptr) : SolanaM Unit := do
  let now ← clockUnixTimestamp
  let p := ctx + CtxAttest.providerRec
  let sk := AccountView.keyPtr (← loadU64 ctx CtxAttest.signer)
  let isA ← pubkeyEq sk (← loadU64 p Provider.f_authority)
  let isN ← pubkeyEq sk (← loadU64 p Provider.f_node_key)
  requireA (isA || isN) errNotProvider
  let a := ctx + CtxAttest.arg_args
  if (← loadU64 a AttestArgs.f_kind) == 0 then
    let z ← zeroBuf
    storeU64 p Provider.f_tee_kind 0
    storeU64 p Provider.f_tee_measurement z
    storeU64 p Provider.f_tee_report_hash z
    storeU64 p Provider.f_tee_key z
    storeU64 p Provider.f_tee_expires_at 0
  else
    attestClaim p a now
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
  let tok ← loadU64 ctx CtxBond.token_program
  let src ← loadU64 ctx CtxBond.authority_tokens
  let mint ← loadU64 ctx CtxBond.bond_mint
  let dst ← loadU64 ctx CtxBond.bond_vault
  let auth ← loadU64 ctx CtxBond.authority
  let dec ← mintDecimals mint
  tokTransferChecked tok src mint dst auth amount dec 0 0
  let p := ctx + CtxBond.providerRec
  let b ← addOr (← loadU64 p Provider.f_bonded) amount (aerr errOverflow)
  storeU64 p Provider.f_bonded b
  let provAcc ← loadU64 ctx CtxBond.provider
  let ev ← stackAlloc Bonded.cells
  storeU64 ev Bonded.f_provider (AccountView.keyPtr provAcc)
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
  let bonded' := bonded - amount
  storeU64 p Provider.f_bonded bonded'
  let unb ← addOr (← loadU64 p Provider.f_unbonding) amount (aerr errOverflow)
  storeU64 p Provider.f_unbonding unb
  let at_ ← addChkI64 now delay
  storeU64 p Provider.f_unbond_at at_
  let provAcc ← loadU64 ctx CtxUnbond.provider
  let ev ← stackAlloc Unbonding.cells
  storeU64 ev Unbonding.f_provider (AccountView.keyPtr provAcc)
  storeU64 ev Unbonding.f_amount amount
  storeU64 ev Unbonding.f_bonded bonded'
  storeU64 ev Unbonding.f_unbonding unb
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
  let sg ← stackAlloc 80
  providerSigner sg authority bump
  let tok ← loadU64 ctx CtxWithdrawBond.token_program
  let src ← loadU64 ctx CtxWithdrawBond.bond_vault
  let mint ← loadU64 ctx CtxWithdrawBond.bond_mint
  let dst ← loadU64 ctx CtxWithdrawBond.authority_tokens
  let provAcc ← loadU64 ctx CtxWithdrawBond.provider
  let dec ← mintDecimals mint
  tokTransferChecked tok src mint dst provAcc amount dec sg 1
  storeU64 p Provider.f_unbonding 0
  storeU64 p Provider.f_unbond_at 0
  let ev ← stackAlloc BondWithdrawn.cells
  storeU64 ev BondWithdrawn.f_provider (AccountView.keyPtr provAcc)
  storeU64 ev BondWithdrawn.f_amount amount
  BondWithdrawn.emit ev

@[noinline] def handleOpenChannel (ctx progId : Ptr) : SolanaM Unit := do
  let p := ctx + CtxOpenChannel.providerRec
  let c := ctx + CtxOpenChannel.configRec
  let ch := ctx + CtxOpenChannel.channelRec
  requireA ((← loadU64 p Provider.f_active) != 0) errProviderInactive
  let deposit ← loadU64 ctx CtxOpenChannel.arg_deposit
  let minDep ← loadU64 c Config.f_min_deposit
  requireA (deposit >= minDep && deposit > 0) errDepositTooSmall
  let sk ← loadU64 ctx CtxOpenChannel.arg_session_key
  requireA (!(← isSystemKey sk)) errBadVoucher
  let tok ← loadU64 ctx CtxOpenChannel.token_program
  let src ← loadU64 ctx CtxOpenChannel.payer_tokens
  let mint ← loadU64 ctx CtxOpenChannel.mint
  let dst ← loadU64 ctx CtxOpenChannel.vault
  let payer ← loadU64 ctx CtxOpenChannel.payer
  let dec ← mintDecimals mint
  tokTransferChecked tok src mint dst payer deposit dec 0 0
  let now ← clockUnixTimestamp
  let z ← zeroBuf
  let provAcc ← loadU64 ctx CtxOpenChannel.provider
  let chAcc ← loadU64 ctx CtxOpenChannel.channel
  storeU64 ch Channel.f_payer (AccountView.keyPtr payer)
  storeU64 ch Channel.f_provider (AccountView.keyPtr provAcc)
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
  storeU64 ev ChannelOpened.f_provider (AccountView.keyPtr provAcc)
  storeU64 ev ChannelOpened.f_session_key sk
  storeU64 ev ChannelOpened.f_deposit deposit
  ChannelOpened.emit ev

@[noinline] def handleTopUp (ctx progId : Ptr) : SolanaM Unit := do
  let amount ← loadU64 ctx CtxTopUp.arg_amount
  requireA (amount > 0) errZeroAmount
  let ch := ctx + CtxTopUp.channelRec
  requireA ((← loadU64 ch Channel.f_closing_at) == 0) errChannelClosing
  let tok ← loadU64 ctx CtxTopUp.token_program
  let src ← loadU64 ctx CtxTopUp.payer_tokens
  let mint ← loadU64 ctx CtxTopUp.mint
  let dst ← loadU64 ctx CtxTopUp.vault
  let payer ← loadU64 ctx CtxTopUp.payer
  let dec ← mintDecimals mint
  tokTransferChecked tok src mint dst payer amount dec 0 0
  let d ← addOr (← loadU64 ch Channel.f_deposit) amount (aerr errOverflow)
  storeU64 ch Channel.f_deposit d
  let chAcc ← loadU64 ctx CtxTopUp.channel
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
  let payer ← loadU64 ch Channel.f_payer
  let provider ← loadU64 ch Channel.f_provider
  let id ← loadU64 ch Channel.f_id
  let bump ← loadU64 ch Channel.f_bump
  let cumulative ← loadU64 ctx CtxRedeem.arg_cumulative
  let usage ← loadU64 ctx CtxRedeem.arg_usage_hash
  requireA (cumulative > redeemed) errNothingToRedeem
  let msg ← stackAlloc 88
  storeU64 msg 0 0x762f79726572726f
  storeU64 msg 8 0x312f72656863756f
  memcpy (msg + 16) chKey 32
  storeU64 msg 48 cumulative
  memcpy (msg + 56) usage 32
  requireVoucher (← loadU64 ctx CtxRedeem.instructions) sessionKey msg
  let pay ← subOr (minU cumulative deposit) redeemed (aerr errNothingToRedeem)
  requireA (pay > 0) errNothingToRedeem
  let sg ← stackAlloc 120
  channelSigner sg payer provider id bump
  let tok ← loadU64 ctx CtxRedeem.token_program
  let src ← loadU64 ctx CtxRedeem.vault
  let mint ← loadU64 ctx CtxRedeem.mint
  let dst ← loadU64 ctx CtxRedeem.payout
  let dec ← mintDecimals mint
  tokTransferChecked tok src mint dst chAcc pay dec sg 1
  let now ← clockUnixTimestamp
  let red ← addChk redeemed pay
  storeU64 ch Channel.f_redeemed red
  storeU64 ch Channel.f_usage_hash usage
  let p := ctx + CtxRedeem.providerRec
  storeU64 p Provider.f_settled (← addOr (← loadU64 p Provider.f_settled) pay (aerr errOverflow))
  storeU64 p Provider.f_redeems (← addChk (← loadU64 p Provider.f_redeems) 1)
  storeU64 p Provider.f_last_settled_at now
  let c := ctx + CtxRedeem.configRec
  storeU64 c Config.f_settled (← addOr (← loadU64 c Config.f_settled) pay (aerr errOverflow))
  let ev ← stackAlloc Redeemed.cells
  storeU64 ev Redeemed.f_channel chKey
  storeU64 ev Redeemed.f_provider provider
  storeU64 ev Redeemed.f_payer payer
  storeU64 ev Redeemed.f_cumulative cumulative
  storeU64 ev Redeemed.f_paid pay
  storeU64 ev Redeemed.f_redeemed red
  storeU64 ev Redeemed.f_usage_hash usage
  Redeemed.emit ev

@[noinline] def handleRequestClose (ctx progId : Ptr) : SolanaM Unit := do
  let grace ← loadU64 (ctx + CtxRequestClose.configRec) Config.f_close_grace_secs
  let ch := ctx + CtxRequestClose.channelRec
  requireA ((← loadU64 ch Channel.f_closing_at) == 0) errChannelClosing
  let now ← clockUnixTimestamp
  let closing ← addChkI64 now grace
  storeU64 ch Channel.f_closing_at closing
  let chAcc ← loadU64 ctx CtxRequestClose.channel
  let ev ← stackAlloc CloseRequested.cells
  storeU64 ev CloseRequested.f_channel (AccountView.keyPtr chAcc)
  storeU64 ev CloseRequested.f_closing_at closing
  CloseRequested.emit ev

/-- `close_channel`: the payer's path (`!by_provider`). -/
@[noinline] def closeByPayer (closer payer closingAt now : UInt64) : SolanaM Unit := do
  requireA (← pubkeyEq closer payer) errNotPayer
  requireA (closingAt != 0 && sGe now closingAt) errTooEarly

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
  let isA ← pubkeyEq closer (← loadU64 p Provider.f_authority)
  let isN ← pubkeyEq closer (← loadU64 p Provider.f_node_key)
  let byProvider := isA || isN
  if !byProvider then
    closeByPayer closer payer closingAt now
  let vault ← loadU64 ctx CtxCloseChannel.vault
  let refund ← tokAmount vault
  let sg ← stackAlloc 120
  channelSigner sg payer provider id bump
  let tok ← loadU64 ctx CtxCloseChannel.token_program
  let mint ← loadU64 ctx CtxCloseChannel.mint
  let dst ← loadU64 ctx CtxCloseChannel.payer_tokens
  let chAcc ← loadU64 ctx CtxCloseChannel.channel
  let payerAcc ← loadU64 ctx CtxCloseChannel.payer
  let dec ← mintDecimals mint
  if refund > 0 then
    tokTransferChecked tok vault mint dst chAcc refund dec sg 1
  tokCloseAccount tok vault payerAcc chAcc sg 1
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
