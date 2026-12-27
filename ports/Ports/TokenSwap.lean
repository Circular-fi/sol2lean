/-
  Ports.TokenSwap — hand port of solana-developers/program-examples tokens/token-swap/anchor
  (Anchor 1.2.1, classic SPL Token) to lean-svm.

  Same ABI: program id, instruction discriminators and arguments, account order, `Amm` / `Pool`
  layouts and discriminators, error codes, the `Traded …` log line. Check order follows
  docs/phase0/expanded/token-swap.rs. The `u128` arithmetic reproduces Rust's results exactly
  (Sol2Lean.U128: wide quotients, `as u64` truncation, `isqrt`, checked overflow).
  Not reproduced: `AnchorError …` log lines.
-/
import Sol2Lean

open LeanSVM
open Sol2Lean

namespace Ports.TokenSwap

/-- `UPxp2moQFWsGqfFd3ynqG2W9mj9CTjH68NN2bYUAqV1` -/
abbrev programW0 : UInt64 := 0x54b324bb35a50407
abbrev programW1 : UInt64 := 0x1c69a0dc76f32bcd
abbrev programW2 : UInt64 := 0x6bf82e32b609460e
abbrev programW3 : UInt64 := 0x9081f6b01acf9bd4
abbrev discIxCreateAmm         : UInt64 := 0x407d4405aa155bf2
abbrev discIxCreatePool        : UInt64 := 0xbc4068cf8ed192e9
abbrev discIxDepositLiquidity  : UInt64 := 0xf9e94797193b63f5
abbrev discIxWithdrawLiquidity : UInt64 := 0x1ffdf32fb9219e95
abbrev discIxSwap              : UInt64 := 0xa249ddb132fd56f9
abbrev discAcctAmm  : UInt64 := 0x87c4d64a11c8f58f
abbrev discAcctPool : UInt64 := 0xbc6db111046d9af1

/-- `TutorialError` (from 6000). -/
abbrev errInvalidFee        : UInt32 := 6000
abbrev errDepositTooSmall   : UInt32 := 6002
abbrev errOutputTooSmall    : UInt32 := 6003
abbrev errInvariantViolated : UInt32 := 6004
abbrev errMathOverflow      : UInt32 := 6005
abbrev errInvalidPoolState  : UInt32 := 6006

abbrev minimumLiquidity : UInt64 := 100

/-! ### Accounts: `Amm` = disc · id · admin · fee u16 (74 B); `Pool` = disc · amm · mint_a · mint_b (104 B) -/
abbrev ammSpace : UInt64 := 74
abbrev ammBody  : UInt64 := 66
abbrev poolSpace : UInt64 := 104
abbrev poolBody  : UInt64 := 96

@[inline] def poolAmmPtr (pool : AccountView) : Ptr := AccountView.dataPtr pool + 8
@[inline] def poolMintAPtr (pool : AccountView) : Ptr := AccountView.dataPtr pool + 40
@[inline] def poolMintBPtr (pool : AccountView) : Ptr := AccountView.dataPtr pool + 72

/-! ### Seeds -/

/-- Pool-family seeds in a 128-byte buffer `sb`:
    `[0..9] literal · [16] bump · [24..104] SolSignerSeedC×5 · [104..120] signer`.
    `kind` 0: `[amm, mint_a, mint_b]`; 1: `+ "authority"`; 2: `+ "liquidity"`.
    Returns the number of seeds before the bump. -/
@[noinline] def writePoolSeeds (sb ammPtr mintAPtr mintBPtr : Ptr) (kind : UInt64) (bump : UInt8) :
    SolanaM UInt64 := do
  if kind == 1 then
    storeU64 sb 0 0x7469726f68747561   -- "authorit"
    storeU8 sb 8 0x79                  -- "y"
  else if kind == 2 then
    storeU64 sb 0 0x746964697571696c   -- "liquidit"
    storeU8 sb 8 0x79
  storeU8 sb 16 bump
  let a := sb + 24
  seedAt a 0 ammPtr 32
  seedAt a 1 mintAPtr 32
  seedAt a 2 mintBPtr 32
  if kind == 0 then
    seedAt a 3 (sb + 16) 1
    signerAt (sb + 104) a 4
    return 3
  else
    seedAt a 3 sb 9
    seedAt a 4 (sb + 16) 1
    signerAt (sb + 104) a 5
    return 4

/-- `seeds = …, bump`: `find_program_address`, `ConstraintSeeds` unless `acc` is the address;
    returns the bump. -/
@[noinline] def findAndCheck (seeds n progId : Ptr) (acc : AccountView) : SolanaM UInt8 := do
  let pda ← stackAlloc 32
  let bump ← findPda seeds n progId pda
  requireA (← pubkeyEq (AccountView.keyPtr acc) pda) AErr.constraintSeeds
  return bump

/-- Pool-family PDA check; the bump is stored in `sb` so the buffer can sign afterwards. -/
@[noinline] def poolPda (sb ammPtr mintAPtr mintBPtr : Ptr) (kind : UInt64) (progId : Ptr)
    (acc : AccountView) : SolanaM UInt8 := do
  let n ← writePoolSeeds sb ammPtr mintAPtr mintBPtr kind 0
  let bump ← findAndCheck (sb + 24) n progId acc
  storeU8 sb 16 bump
  return bump

/-- `seeds = [amm.id]` (or the instruction's `id`): buffer `sa` (56 B) =
    `[0] bump · [8..40] seeds×2 · [40..56] signer`. -/
@[noinline] def ammPda (sa idPtr progId : Ptr) (amm : AccountView) : SolanaM Unit := do
  seedAt (sa + 8) 0 idPtr 32
  let bump ← findAndCheck (sa + 8) 1 progId amm
  storeU8 sa 0 bump
  seedAt (sa + 8) 1 sa 1
  signerAt (sa + 40) (sa + 8) 2

/-! ### `create_amm(id: Pubkey, fee: u16)` -/

@[noinline] def handleCreateAmm (input progId ixPtr ixLen : Ptr) : SolanaM Unit := do
  LeanSVM.log "Instruction: CreateAmm"
  requireA (ixLen >= 42) AErr.instructionDidNotDeserialize
  let idPtr := ixPtr + 8
  let fee ← loadU16 ixPtr 40
  let w ← stackAlloc walkBytes
  walkInit w input
  let amm ← nextAcc w
  let admin ← nextAcc w
  let payer ← nextAcc w
  chkSigner payer
  let sys ← nextAcc w
  chkProgram sys Ids.systemW0 Ids.systemW1 Ids.systemW2 Ids.systemW3
  let sa ← stackAlloc 56
  ammPda sa idPtr progId amm
  anchorInitAccountV1 sys payer amm ammSpace progId (sa + 40)
  chkProgramAccount amm progId discAcctAmm ammBody false
  chkMut amm
  requireA (fee < 10000) errInvalidFee
  chkRentExempt amm
  chkMut payer
  let dp := AccountView.dataPtr amm
  storeU64 dp 0 discAcctAmm
  memcpy (dp + 8) idPtr 32
  pubkeyCopy (dp + 40) (AccountView.keyPtr admin)
  storeU16 dp 72 fee

/-! ### `create_pool` -/

@[noinline] def handleCreatePool (input progId : Ptr) : SolanaM Unit := do
  LeanSVM.log "Instruction: CreatePool"
  let w ← stackAlloc walkBytes
  walkInit w input
  let amm ← nextAcc w
  chkProgramAccount amm progId discAcctAmm ammBody true
  let pool ← nextAcc w
  let auth ← nextAcc w
  let lpMint ← nextAcc w
  let mintA ← nextAcc w
  chkSplMint mintA
  let mintB ← nextAcc w
  chkSplMint mintB
  let poolA ← nextAcc w
  let poolB ← nextAcc w
  let payer ← nextAcc w
  chkSigner payer
  let tok ← nextAcc w
  chkProgram tok Ids.tokenW0 Ids.tokenW1 Ids.tokenW2 Ids.tokenW3
  let ataProg ← nextAcc w
  chkProgram ataProg Ids.ataW0 Ids.ataW1 Ids.ataW2 Ids.ataW3
  let sys ← nextAcc w
  chkProgram sys Ids.systemW0 Ids.systemW1 Ids.systemW2 Ids.systemW3
  let ammKey := AccountView.keyPtr amm
  let ka := AccountView.keyPtr mintA
  let kb := AccountView.keyPtr mintB
  -- pool: init
  let sp ← stackAlloc 128
  let _ ← poolPda sp ammKey ka kb 0 progId pool
  anchorInitAccountV1 sys payer pool poolSpace progId (sp + 104)
  chkProgramAccount pool progId discAcctPool poolBody false
  chkMut pool
  chkRentExempt pool
  -- mint_liquidity: init mint, decimals 6, authority = pool_authority
  let sl ← stackAlloc 128
  let _ ← poolPda sl ammKey ka kb 2 progId lpMint
  initMintPda sys tok payer lpMint 6 (AccountView.keyPtr auth) (sl + 104)
  -- pool token accounts: init associated token accounts of the pool authority
  ataCreate ataProg payer poolA auth mintA sys tok 0 0 0
  chkSplTokenAccount poolA
  chkMut poolA
  chkRentExempt poolA
  ataCreate ataProg payer poolB auth mintB sys tok 0 0 0
  chkSplTokenAccount poolB
  chkMut poolB
  chkRentExempt poolB
  -- non-init constraints
  let sa ← stackAlloc 56
  ammPda sa (AccountView.dataPtr amm + 8) progId amm
  let sx ← stackAlloc 128
  let _ ← poolPda sx ammKey ka kb 1 progId auth
  chkMut payer
  -- handler + exit
  let dp := AccountView.dataPtr pool
  storeU64 dp 0 discAcctPool
  pubkeyCopy (dp + 8) ammKey
  pubkeyCopy (dp + 40) ka
  pubkeyCopy (dp + 72) kb

/-! ### `deposit_liquidity(amount_a, amount_b)` -/

/-- Accounts of `DepositLiquidity` after `try_accounts`, stored at `out` (15 × 8 bytes);
    the pool-authority signer is left in `sx`. -/
@[noinline] def depositAccounts (input progId out sx : Ptr) : SolanaM Unit := do
  let w ← stackAlloc walkBytes
  walkInit w input
  let pool ← nextAcc w
  chkProgramAccount pool progId discAcctPool poolBody true
  let auth ← nextAcc w
  let depositor ← nextAcc w
  chkSigner depositor
  let lpMint ← nextAcc w
  chkSplMint lpMint
  let mintA ← nextAcc w
  chkSplMint mintA
  let mintB ← nextAcc w
  chkSplMint mintB
  let poolA ← nextAcc w
  chkSplTokenAccount poolA
  let poolB ← nextAcc w
  chkSplTokenAccount poolB
  let depLp ← nextAcc w
  let depA ← nextAcc w
  chkSplTokenAccount depA
  let depB ← nextAcc w
  chkSplTokenAccount depB
  let payer ← nextAcc w
  chkSigner payer
  let tok ← nextAcc w
  chkProgram tok Ids.tokenW0 Ids.tokenW1 Ids.tokenW2 Ids.tokenW3
  let ataProg ← nextAcc w
  chkProgram ataProg Ids.ataW0 Ids.ataW1 Ids.ataW2 Ids.ataW3
  let sys ← nextAcc w
  chkProgram sys Ids.systemW0 Ids.systemW1 Ids.systemW2 Ids.systemW3
  initIfNeededAtaSpl ataProg payer depLp depositor lpMint sys tok
  let d ← stackAlloc 48
  storeU64 d 0 lpMint
  storeU64 d 8 poolA
  storeU64 d 16 poolB
  storeU64 d 24 depLp
  storeU64 d 32 depA
  storeU64 d 40 depB
  chkNoDupMutArr d 6
  let sp ← stackAlloc 128
  let _ ← poolPda sp (poolAmmPtr pool) (poolMintAPtr pool) (poolMintBPtr pool) 0 progId pool
  chkHasOne (poolMintAPtr pool) mintA
  chkHasOne (poolMintBPtr pool) mintB
  let _ ← poolPda sx (poolAmmPtr pool) (AccountView.keyPtr mintA) (AccountView.keyPtr mintB) 1 progId auth
  let sl ← stackAlloc 128
  let _ ← poolPda sl (poolAmmPtr pool) (AccountView.keyPtr mintA) (AccountView.keyPtr mintB) 2 progId lpMint
  chkMut lpMint
  chkAssociatedClassic poolA auth mintA
  chkMut poolA
  chkAssociatedClassic poolB auth mintB
  chkMut poolB
  chkAssociatedClassic depA depositor mintA
  chkMut depA
  chkAssociatedClassic depB depositor mintB
  chkMut depB
  chkMut payer
  storeU64 out 0 depositor
  storeU64 out 8 lpMint
  storeU64 out 16 poolA
  storeU64 out 24 poolB
  storeU64 out 32 depLp
  storeU64 out 40 depA
  storeU64 out 48 depB
  storeU64 out 56 tok
  storeU64 out 64 auth

/-- The deposit amounts and shares, exactly as the Rust handler computes them (cells at `c`:
    `[0] amount_a · [8] amount_b · [16] liquidity`); `file`: `deposit_liquidity.rs`, for `require!`. -/
@[noinline] def depositMath (reqA reqB balA balB pa pb supply c file : UInt64) : SolanaM Unit := do
  let a0 := if reqA > balA then balA else reqA
  let b0 := if reqB > balB then balB else reqB
  storeU64 c 0 a0
  storeU64 c 8 b0
  let t ← stackAlloc 32
  let creation := pa == 0 && pb == 0
  if !creation then
    SolanaM.require (pa > 0 && pb > 0) (errAt errInvalidPoolState file 35)
    mulDiv128 a0 pb 0 pa t
    let bqLo ← loadU64 t 0
    let bqHi ← loadU64 t 8
    if bqHi == 0 && bqLo <= b0 then
      storeU64 c 8 bqLo
    else
      mulDiv128 b0 pa 0 pb t
      storeU64 c 0 (← loadU64 t 0)   -- `as u64`
  let amtA ← loadU64 c 0
  let amtB ← loadU64 c 8
  if creation then
    mul64x64 amtA amtB t
    let initial ← isqrt128 (← loadU64 t 8) (← loadU64 t 0)
    requireA (initial >= minimumLiquidity) errDepositTooSmall
    storeU64 c 16 (initial - minimumLiquidity)
  else
    let sLo := supply + minimumLiquidity
    let sHi : UInt64 := if sLo < supply then 1 else 0
    requireA (← mul64x128Checked amtA sHi sLo t) errMathOverflow
    div128 (← loadU64 t 8) (← loadU64 t 0) 0 pa t
    let shA_lo ← loadU64 t 0
    let shA_hi ← loadU64 t 8
    requireA (← mul64x128Checked amtB sHi sLo (t + 16)) errMathOverflow
    div128 (← loadU64 t 24) (← loadU64 t 16) 0 pb (t + 16)
    let shB_lo ← loadU64 t 16
    let shB_hi ← loadU64 t 24
    let useA := lt128 shA_hi shA_lo shB_hi shB_lo || (shA_hi == shB_hi && shA_lo == shB_lo)
    let mHi := if useA then shA_hi else shB_hi
    let mLo := if useA then shA_lo else shB_lo
    requireA (mHi == 0) errMathOverflow
    storeU64 c 16 mLo
  SolanaM.require ((← loadU64 c 16) > 0) (errAt errDepositTooSmall file 83)

@[noinline] def handleDeposit (input progId ixPtr ixLen : Ptr) : SolanaM Unit := do
  LeanSVM.log "Instruction: DepositLiquidity"
  requireA (ixLen >= 24) AErr.instructionDidNotDeserialize
  let reqA ← loadU64 ixPtr 8
  let reqB ← loadU64 ixPtr 16
  let a ← stackAlloc 72
  let sx ← stackAlloc 128
  depositAccounts input progId a sx
  let depositor ← loadU64 a 0
  let lpMint ← loadU64 a 8
  let poolA ← loadU64 a 16
  let poolB ← loadU64 a 24
  let depLp ← loadU64 a 32
  let depA ← loadU64 a 40
  let depB ← loadU64 a 48
  let tok ← loadU64 a 56
  let auth ← loadU64 a 64
  let c ← stackAlloc 24
  depositMath reqA reqB (← tokAmount depA) (← tokAmount depB) (← tokAmount poolA) (← tokAmount poolB)
    (← mintSupply lpMint) c 0
  tokTransfer tok depA poolA depositor (← loadU64 c 0) 0 0
  tokTransfer tok depB poolB depositor (← loadU64 c 8) 0 0
  tokMintTo tok lpMint depLp auth (← loadU64 c 16) (sx + 104) 1

/-! ### `withdraw_liquidity(amount)` -/

@[noinline] def withdrawAccounts (input progId out sx : Ptr) : SolanaM Unit := do
  let w ← stackAlloc walkBytes
  walkInit w input
  let amm ← nextAcc w
  chkProgramAccount amm progId discAcctAmm ammBody true
  let pool ← nextAcc w
  chkProgramAccount pool progId discAcctPool poolBody true
  let auth ← nextAcc w
  let depositor ← nextAcc w
  chkSigner depositor
  let lpMint ← nextAcc w
  chkSplMint lpMint
  let mintA ← nextAcc w
  chkSplMint mintA
  let mintB ← nextAcc w
  chkSplMint mintB
  let poolA ← nextAcc w
  chkSplTokenAccount poolA
  let poolB ← nextAcc w
  chkSplTokenAccount poolB
  let depLp ← nextAcc w
  chkSplTokenAccount depLp
  let depA ← nextAcc w
  let depB ← nextAcc w
  let payer ← nextAcc w
  chkSigner payer
  let tok ← nextAcc w
  chkProgram tok Ids.tokenW0 Ids.tokenW1 Ids.tokenW2 Ids.tokenW3
  let ataProg ← nextAcc w
  chkProgram ataProg Ids.ataW0 Ids.ataW1 Ids.ataW2 Ids.ataW3
  let sys ← nextAcc w
  chkProgram sys Ids.systemW0 Ids.systemW1 Ids.systemW2 Ids.systemW3
  initIfNeededAtaSpl ataProg payer depA depositor mintA sys tok
  initIfNeededAtaSpl ataProg payer depB depositor mintB sys tok
  let d ← stackAlloc 64
  storeU64 d 0 lpMint
  storeU64 d 8 mintA
  storeU64 d 16 mintB
  storeU64 d 24 poolA
  storeU64 d 32 poolB
  storeU64 d 40 depLp
  storeU64 d 48 depA
  storeU64 d 56 depB
  chkNoDupMutArr d 8
  let sa ← stackAlloc 56
  ammPda sa (AccountView.dataPtr amm + 8) progId amm
  let sp ← stackAlloc 128
  let _ ← poolPda sp (poolAmmPtr pool) (poolMintAPtr pool) (poolMintBPtr pool) 0 progId pool
  chkHasOne (poolMintAPtr pool) mintA
  chkHasOne (poolMintBPtr pool) mintB
  let _ ← poolPda sx (poolAmmPtr pool) (AccountView.keyPtr mintA) (AccountView.keyPtr mintB) 1 progId auth
  let sl ← stackAlloc 128
  let _ ← poolPda sl (poolAmmPtr pool) (AccountView.keyPtr mintA) (AccountView.keyPtr mintB) 2 progId lpMint
  chkMut lpMint
  chkMut mintA
  chkMut mintB
  chkAssociatedClassic poolA auth mintA
  chkMut poolA
  chkAssociatedClassic poolB auth mintB
  chkMut poolB
  chkAssociatedClassic depLp depositor lpMint
  chkMut depLp
  chkMut payer
  storeU64 out 0 depositor
  storeU64 out 8 lpMint
  storeU64 out 16 poolA
  storeU64 out 24 poolB
  storeU64 out 32 depLp
  storeU64 out 40 depA
  storeU64 out 48 depB
  storeU64 out 56 tok
  storeU64 out 64 auth

@[noinline] def handleWithdraw (input progId ixPtr ixLen : Ptr) : SolanaM Unit := do
  LeanSVM.log "Instruction: WithdrawLiquidity"
  requireA (ixLen >= 16) AErr.instructionDidNotDeserialize
  let amount ← loadU64 ixPtr 8
  let a ← stackAlloc 72
  let sx ← stackAlloc 128
  withdrawAccounts input progId a sx
  let depositor ← loadU64 a 0
  let lpMint ← loadU64 a 8
  let poolA ← loadU64 a 16
  let poolB ← loadU64 a 24
  let depLp ← loadU64 a 32
  let depA ← loadU64 a 40
  let depB ← loadU64 a 48
  let tok ← loadU64 a 56
  let auth ← loadU64 a 64
  let supply ← mintSupply lpMint
  let sLo := supply + minimumLiquidity
  let sHi : UInt64 := if sLo < supply then 1 else 0
  let t ← stackAlloc 16
  mulDiv128 amount (← tokAmount poolA) sHi sLo t
  tokTransfer tok poolA depA auth (← loadU64 t 0) (sx + 104) 1
  mulDiv128 amount (← tokAmount poolB) sHi sLo t
  tokTransfer tok poolB depB auth (← loadU64 t 0) (sx + 104) 1
  tokBurn tok depLp lpMint depositor amount 0 0

/-! ### `swap_exact_tokens_for_tokens(swap_a: bool, input_amount, min_output_amount)` -/

@[noinline] def swapAccounts (input progId out sx : Ptr) : SolanaM Unit := do
  let w ← stackAlloc walkBytes
  walkInit w input
  let amm ← nextAcc w
  chkProgramAccount amm progId discAcctAmm ammBody true
  let pool ← nextAcc w
  chkProgramAccount pool progId discAcctPool poolBody true
  let auth ← nextAcc w
  let trader ← nextAcc w
  chkSigner trader
  let mintA ← nextAcc w
  chkSplMint mintA
  let mintB ← nextAcc w
  chkSplMint mintB
  let poolA ← nextAcc w
  chkSplTokenAccount poolA
  let poolB ← nextAcc w
  chkSplTokenAccount poolB
  let trA ← nextAcc w
  let trB ← nextAcc w
  let payer ← nextAcc w
  chkSigner payer
  let tok ← nextAcc w
  chkProgram tok Ids.tokenW0 Ids.tokenW1 Ids.tokenW2 Ids.tokenW3
  let ataProg ← nextAcc w
  chkProgram ataProg Ids.ataW0 Ids.ataW1 Ids.ataW2 Ids.ataW3
  let sys ← nextAcc w
  chkProgram sys Ids.systemW0 Ids.systemW1 Ids.systemW2 Ids.systemW3
  initIfNeededAtaSpl ataProg payer trA trader mintA sys tok
  initIfNeededAtaSpl ataProg payer trB trader mintB sys tok
  let d ← stackAlloc 32
  storeU64 d 0 poolA
  storeU64 d 8 poolB
  storeU64 d 16 trA
  storeU64 d 24 trB
  chkNoDupMutArr d 4
  let sa ← stackAlloc 56
  ammPda sa (AccountView.dataPtr amm + 8) progId amm
  let sp ← stackAlloc 128
  let _ ← poolPda sp (poolAmmPtr pool) (poolMintAPtr pool) (poolMintBPtr pool) 0 progId pool
  chkHasOne (poolAmmPtr pool) amm
  chkHasOne (poolMintAPtr pool) mintA
  chkHasOne (poolMintBPtr pool) mintB
  let _ ← poolPda sx (poolAmmPtr pool) (AccountView.keyPtr mintA) (AccountView.keyPtr mintB) 1 progId auth
  chkAssociatedClassic poolA auth mintA
  chkMut poolA
  chkAssociatedClassic poolB auth mintB
  chkMut poolB
  chkMut payer
  storeU64 out 0 amm
  storeU64 out 8 trader
  storeU64 out 16 poolA
  storeU64 out 24 poolB
  storeU64 out 32 trA
  storeU64 out 40 trB
  storeU64 out 48 tok
  storeU64 out 56 auth

/-- `msg!("Traded {} tokens ({} after fees) for {}", input, taxed_input, output)`. -/
@[noinline] def logTraded (input taxed output : UInt64) : SolanaM Unit := do
  let b ← stackAlloc 136
  storeU64 b 0 0x20646564617254          -- "Traded "
  let o1 ← fmtU64 b 7 input
  storeU64 b o1 0x20736e656b6f7420       -- " tokens "
  storeU8 b (o1 + 8) 0x28                -- "("
  let o2 ← fmtU64 b (o1 + 9) taxed
  storeU64 b o2 0x6620726574666120       -- " after f"
  storeU64 b (o2 + 8) 0x726f662029736565 -- "ees) for"
  storeU8 b (o2 + 16) 0x20               -- " "
  let o3 ← fmtU64 b (o2 + 17) output
  logBuf b o3

@[noinline] def handleSwap (input progId ixPtr ixLen : Ptr) : SolanaM Unit := do
  LeanSVM.log "Instruction: SwapExactTokensForTokens"
  requireA (ixLen >= 25) AErr.instructionDidNotDeserialize
  let swapByte ← loadU8 ixPtr 8
  requireA (swapByte <= 1) AErr.instructionDidNotDeserialize   -- Borsh `bool`
  let swapA := swapByte == 1
  let inAmt ← loadU64 ixPtr 9
  let minOut ← loadU64 ixPtr 17
  let a ← stackAlloc 64
  let sx ← stackAlloc 128
  swapAccounts input progId a sx
  let amm ← loadU64 a 0
  let trader ← loadU64 a 8
  let poolA ← loadU64 a 16
  let poolB ← loadU64 a 24
  let trA ← loadU64 a 32
  let trB ← loadU64 a 40
  let tok ← loadU64 a 48
  let auth ← loadU64 a 56
  let balA ← tokAmount trA
  let balB ← tokAmount trB
  let inp :=
    if swapA && inAmt > balA then balA
    else if !swapA && inAmt > balB then balB
    else inAmt
  let fee ← loadU16 (AccountView.dataPtr amm) 72
  let t ← stackAlloc 32
  mulDiv128 inp fee.toUInt64 0 10000 t
  let feeAmt ← loadU64 t 0
  requireA (feeAmt <= inp) errMathOverflow
  let taxed := inp - feeAmt
  let pa ← tokAmount poolA
  let pb ← tokAmount poolB
  let resIn := if swapA then pa else pb
  let resOut := if swapA then pb else pa
  let dLo := resIn + taxed
  let dHi : UInt64 := if dLo < resIn then 1 else 0
  requireA (dHi != 0 || dLo != 0) errMathOverflow
  mulDiv128 taxed resOut dHi dLo t
  let output ← loadU64 t 0
  requireA (output >= minOut) errOutputTooSmall
  mul64x64 pa pb (t + 16)   -- invariant before the trade
  if swapA then
    tokTransfer tok trA poolA trader inp 0 0
    tokTransfer tok poolB trB auth output (sx + 104) 1
  else
    tokTransfer tok poolA trA auth output (sx + 104) 1
    tokTransfer tok trB poolB trader inp 0 0
  logTraded inp taxed output
  mul64x64 (← tokAmount poolA) (← tokAmount poolB) t
  let invHi ← loadU64 t 24
  let invLo ← loadU64 t 16
  requireA (!(lt128 (← loadU64 t 8) (← loadU64 t 0) invHi invLo)) errInvariantViolated

/-! ### Entrypoint -/

@[inline] def dispatch (input : Ptr) : SolanaM Unit := do
  let (ix, progId) ← Input.parse0 input
  requireA (← keyIs progId programW0 programW1 programW2 programW3) AErr.declaredProgramIdMismatch
  requireA (ix.len >= 8) AErr.instructionFallbackNotFound
  let d ← ixDisc ix
  if d == discIxCreateAmm then
    handleCreateAmm input progId ix.ptr ix.len
  else if d == discIxCreatePool then
    handleCreatePool input progId
  else if d == discIxDepositLiquidity then
    handleDeposit input progId ix.ptr ix.len
  else if d == discIxWithdrawLiquidity then
    handleWithdraw input progId ix.ptr ix.len
  else if d == discIxSwap then
    handleSwap input progId ix.ptr ix.len
  else if d == eventIxTag then
    SolanaM.fail (aerr AErr.eventInstructionStub)
  else
    SolanaM.fail (aerr AErr.instructionFallbackNotFound)

def entrypoint (input : Ptr) : SolanaM Unit := unreported (dispatch input)

end Ports.TokenSwap
