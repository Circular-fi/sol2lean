# Phase 2 report — generated skeletons

Phase 2 builds the generator the plan calls for. It reads an Anchor program's source and writes
the lean-svm code Anchor would generate:

- discriminators and error codes;
- account validation in the exact order of the program's Anchor version;
- Borsh layouts of every stored type;
- argument decoding;
- `exit` (re-serialization, `close`);
- events.

It also writes theorems on the generated checks. The handlers, the instruction bodies, stay
hand-written: they are phase 3.

Go / no-go (PLAN): **generated skeletons pass the differential on all validation error paths.**

## Verdict

**Go.** The generator handles every construct of the seven programs ported so far:

- three Anchor versions (0.14, 0.32, 1.2);
- 325 checks;
- 0 constraint left to hand translation.

Every generated skeleton matches its original Anchor ELF:

- on the phase-0 scenarios;
- on 2 773 mainnet transactions of the Serum multisig;
- on every adversarial variant of those transactions and steps.

The same skeletons with the handlers added reproduce the hand ports' phase-0 results exactly,
including the same documented gaps.

Every check is also removed in turn, to see whether the differential notices: 271 / 325 such
mutants are caught. Each of the 54 survivors is a check that no transaction can make fail, for a
reason the table below names.

| | Result |
|---|---|
| Programs, Anchor versions | 7 (Serum multisig mainnet 0.14, anchor-vault 0.32, multisig, favorites, realloc, escrow, token-swap 1.2) |
| Checks generated / constraints left to hand translation | 325 / 0 |
| Skeleton differential (generated validation, sentinel handlers) | all scenario steps and all mainnet transactions match, with 3 831 scenario variants and 58 525 mainnet variants |
| Skeleton + handlers (the whole program) | the hand ports' phase-0 results, gap for gap, under both rent configurations |
| Check-removal mutants caught | 271 / 325; every one of the 54 survivors is a check no transaction can make fail (classified below) |
| Field constraint functions with a machine-checked theorem | 34 / 94 (the read-only ones) |
| Hand-written Lean per program (whole program → handlers only) | 2 089 → 663 lines over the seven programs |

Since then, the blind trial added Anchor's IDL instructions (0.30–0.32), and a profile for Anchor
0.27–0.29 was derived from anchor-syn 0.29.0 and validated on a deployed 0.29 program's whole
history ("Anchor 0.29 and 0.2x profiles" below).

## The generator

```
Anchor crate ──s2l-model──▶ model.json ──s2l_gen.py──▶ Gen/<P>/{Types, Validate, Proofs, Holes,
 (Rust)       (anchor-syn of                            Handlers, Program, Skeleton}.lean,
              the version)                              Report.json
```

### `s2l-model` (`gen/`, Rust)

It parses the program with **Anchor's own parser for its version**:

- `anchor-syn` 1.2.2, which also reads 0.27–0.32 sources (see "Anchor 0.29 and 0.2x profiles");
- `anchor-syn` 0.14.0, vendored with `vendor/patches/0002`, which makes `ConstraintGroup`'s fields
  public.

It writes a version-independent model:

- instructions and their arguments;
- each accounts struct, with each field's type and its constraints in the order that version's
  `linearize` checks them;
- the Borsh types, with `#[max_len]` and `InitSpace`;
- errors and constants;
- single-expression functions, such as `Message::required_space`.

Reusing Anchor's parser means attribute shorthands, implied constraints and version quirks read
exactly as Anchor reads them. One example: 0.14 adds `rent_exempt = enforce` to `zero` and `init`
fields.

### `s2l_gen.py` (`tools/`)

It emits Lean through a **profile per Anchor version**. A profile fixes:

- the library calls for each construct;
- the error table (`AErr014` / `AErr`);
- the duplicate-mutable check (1.x only);
- the `Instruction:` log;
- how `init` funds an account (transfer/allocate/assign up to 1.2.1, `CreateAccountAllowPrefund` from 1.2.2);
- the IDL branch;
- the error for instruction data under 8 bytes;
- `&accounts[0]` panics (0.14).

The profiles are `0.14`, `0.29` (0.27–0.29), `0.32` (0.30–0.32) and `1.2` (1.0–1.2.2). Differences
between the versions one profile covers are flags (`quirks_of`). The version is the one the
program's `Cargo.lock` pins, which is the one compiled ("Anchor 1.0–1.2.1" below).

`try_accounts` is reproduced as Anchor generates it:

1. arguments;
2. deserialization of every field in order;
3. the `init` fields' constraints;
4. the duplicate-mutable check;
5. the other fields' constraints.

Each field's constraints form a function, `con<Ix>_<field>`.

Rust expressions in constraints, seeds and spaces are translated:

- field accesses on decoded records;
- `key()`, `to_le_bytes()`, byte literals, constants, `T::INIT_SPACE`;
- the program's single-expression functions, inlined.

Anything else becomes a *hole*: a function in `Holes.lean`, to write by hand. None was needed for
these seven programs.

### Generated modules

| Module | Content |
|---|---|
| `Types` | program id, discriminators, errors; each Borsh type as a **cell record** (load, size, store, `detach`, `exit`, in-place check), events (`emit`); the context layout of each instruction (accounts, decoded records, arguments, bumps) |
| `Validate` | `validate<Ix>` (arguments + `try_accounts`), `con<Ix>_<field>`, `exit<Ix>` |
| `Proofs` | one theorem per read-only `con<Ix>_<field>` |
| `Handlers` | written by hand over the context cells; template generated once |
| `Program` | dispatch → validate → handler → exit |
| `Skeleton` | the same, every handler replaced by a sentinel failure `Custom(999999)` |
| `Report.json` | every check (id, account, constraint, error), every hole, proof coverage |

### Two Anchor semantics the generated code keeps

- **Cached copies.** A decoded record points into the account data (zero-copy). `T.detach rec`
  copies its borrowed fields aside, which is Anchor's deserialized copy. The multisig's
  `execute_transaction` calls it before its CPI, so that `exit` writes back the pre-CPI state,
  as Rust does. Gate 0c's snapshot is now one generated call.
- **`exit`.** Every `mut` / `init` record is re-serialized in field order; a `close` field is
  closed instead. From Anchor 0.27, an account the handler closed (System-owned, no data) is
  skipped, as `Account::exit` does; this came after blind trial 3 (docs/blind/REPORT-3.md). Serialization is **in place** when every borrowed field is already at its final
  offset, which is the common case (unchanged fields are not copied at all). It goes through a
  scratch buffer only when fields move. An earlier version always used the scratch buffer and
  failed on 16–32 KB accounts that Rust serializes fine. The multisig's large-account probes
  caught it.

## The skeleton differential

The skeleton runs the generated validation, then fails with the sentinel where the handler
would start. The rule (`replay::Skeleton`):

- **B stops before its handler:** compared in full with A (result, accounts, events).
- **B reaches its sentinel at instruction `i`:** A must not have failed *validation* at `i`. Then
  B takes A's state for the accounts involved, so the next transaction starts equal.
- **What counts as a validation failure of A:**
  - an Anchor framework code of that version (handler-only codes excluded: `AccountDidNotSerialize`,
    `require!`);
  - a runtime `InvalidArgument` (a `Sysvar<T>` that does not deserialize), when A made no more
    CPIs than B.

  Other runtime errors are also what a handler's CPI raises before the callee logs anything
  (`MissingAccount`, `PrivilegeEscalation`). Panics can be a handler's too. Neither is counted.

A handler can raise a framework code itself (`T::try_deserialize`, `err!`): the log tells whose it is.
Validation names the account's field, but not in every error: the dispatch, the arguments and the
`token::` (1.1.2 and before; 1.2.2 names it) and `mint::` constraints log `AnchorError occurred`, without a name. The rule
first took those for the handler's, so a skeleton without its `token::mint` / `token::authority` checks
passed: four check removals of `checks-anchor-vault.json` recorded as caught no longer were. They are
again (`Skeleton::UNNAMED`).

The same rule compares the validation generated for 40 published programs with their deployed ELF
([report](DEPLOYED.md)), with [calls their history never made](../explore/REPORT.md#against-a-generated-skeleton).

Known blind spot: a validation that fails only through a panic. This is Anchor's Rust heap
exhaustion during deserialization (gate 0c), and the skeleton rule cannot see it.

### Variants (`harness/src/variants.rs`)

The phase-1 variants (`swap`, `underfund`, `replay`) cover few validation paths. Phase 2 adds
program-agnostic families aimed at each kind of check:

| Family | Change | Check it reaches |
|---|---|---|
| `absent:i` | an account → an address that holds nothing | owner, initialized, deserialization |
| `foreign:i` | a program-owned account → another of a different type | discriminators |
| `other-program:i` | a program account → the program under test | `Program<T>` / `Interface<T>` |
| `readonly:i`, `readonly-payer:i` | a writable account → read-only (another payer pays) | `mut` |
| `unsigned:i`, `unsigned-payer:i` | a signer → not a signer (another payer pays) | `Signer`, `signer` |
| `dup:i` | another writable account → this one | duplicate-mutable |
| `drop-last`, `short-data`, `bad-disc` | the instruction's last account, data byte, discriminator | not-enough-keys, argument decoding, fallback |
| `split-*` | the program's instruction alone, after the instructions before it ran as a setup | accounts created in the same transaction (otherwise the System program fails first) |
| `swap-any:i` | (split) an account the setup created → an existing account of the program | `zero` |
| `cpi-*` | an instruction the program made **to itself through CPI**, called directly, then varied | instructions no client calls (`set_owners`, `change_threshold` behind `execute_transaction`) |

Each variant runs on both sides from the same state, is compared, and is undone. On the original
ELF against itself (A = A), every variant agrees, so no variant reports a false divergence.

The new families found **a real defect of the phase-1 hand port**, in the IDL code shared by
every 0.14 port (`Sol2Lean.Anchor014.idlCreate`). Its `CreateAccountWithSeed` CPI took the program
id from the account in the System program's slot. Given another program there, it invoked that
program with the IDL base PDA's signature, where Rust's constant `system_program::ID` makes the
runtime refuse (`MissingAccount`). It is fixed, and both the hand port and the generated program
replay the history unchanged.

They also reach **the Rust heap gap through arguments**. With `args-ff`, a `String` argument whose
length prefix is `0xffffffff` makes Borsh allocate up to 1 MiB on Rust's 32 KiB heap. The original
aborts (`ProgramFailedToComplete`) where the zero-copy code reports `InstructionDidNotDeserialize`.
Both fail and change nothing; only the error code differs. The harness recognizes exactly this
pair (`variants::known_gap`, label `rust-heap`) and reports it apart. Modelling the heap would
remove the gap: abort when a decoded length exceeds the heap left at that point, with constants
calibrated by bisection as in gate 0c.

Making this work surfaced three harness bugs:

- a split variant reused the blockhash its setup had expired;
- B's state was not synced to A's after a sentinel setup;
- found later, on the full history: the `cpi-*` variants lost the signature of the PDA the
  program signs for (`invoke_signed`), since the chain's inner instructions carry no signer flags.
  Every such variant then stopped at the signer check, on both sides, and never reached the
  handler. Off-curve accounts of a promoted instruction now stay signers (`cpi-unsigned` removes
  the signature). With that fix, the two phase-1 mutants that needed an argument out of range
  (SM11, SM16: the threshold checks of `change_threshold` and `set_owners_and_change_threshold`)
  are killed by `cpi-args-ff` / `cpi-args-tail-ff`.

It also surfaced one generator bug: dropping the `init-seeds` check removed the PDA derivation
the CPI needs.

## Results

### Skeletons (generated validation only)

| Program | Profile | Checks | Scenario / history | Variants | B stopped in validation (compared in full) |
|---|---|---|---|---|---|
| Serum multisig (mainnet) | 0.14 | 34 | 2 773 / 2 773 mainnet transactions | 58 525 / 58 525 | 4 transactions (IDL) |
| multisig | 1.2 | 26 | 76 / 76 | 1 004 / 1 004 | 9 steps |
| favorites | 1.2 | 10 | 39 / 39 | 246 / 246 | 23 |
| realloc | 1.2 | 13 | 29 / 29 | 197 / 197 | 16 |
| anchor-vault | 0.32 | 41 (+42 IDL since the blind trial) | 39 / 40 (the phase-0 IDL gap); 40 / 40 with the generated IDL instructions | 466 / 466 | 26 |
| escrow | 1.2 | 67 | 40 / 40 | 614 / 614 | 27 |
| token-swap | 1.2 | 134 | 48 / 48 | 1 304 / 1 304 | 19 |

Scenario counts hold under both rent configurations. Variant counts predate the
`other-program` family, which adds 28–48 A = B variants per program.

### Skeleton + handlers (the whole program)

| Program | Result (both rents, all variants) | Hand port, phase 0 | ELF: Anchor → hand port → generated | CU / Anchor, median: hand port → generated |
|---|---|---|---|---|
| Serum multisig | 2 773 / 2 773 mainnet transactions, 58 525 variants | same | 244 448 → 19 496 → 26 488 B | 0.17–0.31 → 0.23–0.36 |
| multisig | 63 / 76 + 13 heap probes (known gap) | same | 146 200 → 13 736 → 19 472 B | 0.38 → 0.47 |
| favorites | 39 / 39 (1 known log gap with `--strict-logs`) | same | 157 904 → 14 232 → 15 888 B | 0.61 → 0.62 |
| realloc | 29 / 29 | same | 152 528 → 10 160 → 11 624 B | 0.46 → 0.47 |
| anchor-vault | 39 / 40 + IDL (known gap) | same | 222 488 → 13 248 → 18 416 B | 0.54 → 0.61 |
| escrow | 40 / 40 | same | 225 640 → 19 776 → 24 848 B | 0.82 → 0.83 |
| token-swap | 48 / 48 | same | 308 744 → 32 456 → 43 168 B | 0.91 → 0.92 |

The generated code costs up to 0.09 more of Anchor's CU than the hand ports. It decodes whole
records and re-serializes them at exit, where a hand port touches only the bytes it changes.
Both remain 7–17× smaller than Anchor's ELF.

The handlers are the instruction bodies only (663 lines for the seven programs). token-swap's
reuse the hand port's AMM arithmetic and `msg!` formatter. favorites' copy its `{:?}` formatter.

## What every validation error path means here: check-removal mutants

`tools/check_mutants.py` takes each check of `Report.json` in turn and:

1. regenerates the skeleton without it (`s2l_gen.py --drop <id>`);
2. compiles it;
3. runs it through the oracle: the scenario, or the mainnet history, with every variant family,
   in skeleton mode.

A check is covered when its removal is noticed: some transaction then makes the original fail at
that check while the mutant goes on. The campaign runs in a private copy of the Lake project, on
frozen copies of the generator and the harness.

Oracle for each program:

- the multisig mainnet: 4 178 mainnet transactions;
- the six others: their scenario.

Every variant family is on. Program error codes raised by constraints (`@ MyError`, listed by
the generator in `Report.json` as `validation_codes`) count as validation failures.

| Program | Checks | Removal caught | Survivors |
|---|---|---|---|
| multisig | 26 | 26 | — |
| serum-multisig | 34 | 34 | — |
| favorites | 10 | 8 | `SetFavorites.favorites.init-owner`; `SetFavorites.favorites.rent_exempt` |
| realloc | 13 | 10 | `Initialize.message_account.mut`; `Initialize.message_account.signer`; `Initialize.message_account.rent_exempt` |
| anchor-vault | 41 | 33 | `Initialize.vault.mut`; `Initialize.vault.rent_exempt`; `Initialize.vault_tokens.mut`; `Initialize.vault_tokens.rent_exempt`; `Initialize.owner.mut`; `Deposit.vault.has_one:owner`; `Withdraw.vault.has_one:owner`; `Withdraw.vault.has_one:mint` |
| escrow | 67 | 53 | `MakeOffer.offer.mut`; `MakeOffer.offer.rent_exempt`; `MakeOffer.vault.mut`; `MakeOffer.vault.rent_exempt`; `MakeOffer.maker.mut`; `MakeOffer.token_mint_a.mint`; `TakeOffer.taker_token_account_a.rent_exempt`; `TakeOffer.maker_token_account_b.rent_exempt`; `TakeOffer.offer.has_one:maker`; `TakeOffer.offer.has_one:token_mint_a`; `TakeOffer.offer.close`; `RefundOffer.offer.has_one:maker`; `RefundOffer.offer.has_one:token_mint_a`; `RefundOffer.offer.close` |
| token-swap | 134 | 107 | `CreateAmm.amm.mut`; `CreateAmm.amm.rent_exempt`; `CreateAmm.payer.mut`; `CreatePool.pool.mut`; `CreatePool.pool.rent_exempt`; `CreatePool.mint_liquidity.mut`; `CreatePool.mint_liquidity.rent_exempt`; `CreatePool.pool_account_a.mut`; `CreatePool.pool_account_a.rent_exempt`; `CreatePool.pool_account_b.mut`; `CreatePool.pool_account_b.rent_exempt`; `CreatePool.amm.seeds`; `CreatePool.pool_authority.seeds`; `CreatePool.payer.mut`; `DepositLiquidity.depositor_account_liquidity.rent_exempt`; `DepositLiquidity.pool.seeds`; `DepositLiquidity.mint_liquidity.seeds`; `WithdrawLiquidity.depositor_account_a.rent_exempt`; `WithdrawLiquidity.depositor_account_b.rent_exempt`; `WithdrawLiquidity.amm.seeds`; `WithdrawLiquidity.pool.seeds`; `WithdrawLiquidity.pool.has_one:mint_a`; `SwapExactTokensForTokens.trader_account_a.rent_exempt`; `SwapExactTokensForTokens.trader_account_b.rent_exempt`; `SwapExactTokensForTokens.amm.seeds`; `SwapExactTokensForTokens.pool.seeds`; `SwapExactTokensForTokens.pool.has_one:mint_a` |

**Total: 271 / 325 caught** (312 / 367 since, with the IDL instructions: "The IDL instructions,
exercised"). Survivors by reason:

- 21 × after `init`: the System program requires a writable signer and `init` funds the account
- 9 × after `init_if_needed`: the checked deserialization / `init-space` / `init-rent` came first
- 6 × masked: an associated token account checked or created before derives from it
- 6 × seeds over the account's own stored fields: every account the program creates satisfies them
- 5 × `has_one` on an account whose seeds contain the target: the seeds check comes first
- 4 × payer of an `init` / `realloc` of the same instruction: the System CPI needs it writable first
- 2 × `close`: the destination is a System account or a signer, the closed account a PDA of the program
- 1 × masked: the associated token accounts `init` creates first derive their address from it

`tools/classify_checks.py` attributes each survivor to a rule. Each rule is an argument from
Anchor's check order, not a proof, and several were confirmed by reproducing the mutant.
**No survivor is left unexplained.**

- **The multisig programs (60/60):** every generated check is exercised and compared.
- **The token programs:** most survivors follow `init`. The System program's create needs a
  writable signer and `init` funds the account, so the `mut` / `signer` / rent checks that come
  after it cannot fail.
- **The rest are masked by an earlier check:**
  - seeds over the account's own stored fields;
  - `has_one` to a key that is also a seed;
  - an associated token account derived from the same mint, checked first.

Covering these needs proofs or forged states, not transactions.

Getting to 271 changed the oracle, not the generated code:

- two harness bugs were fixed (the split blockhash, the skeleton setup sync);
- six variant families were added (`readonly-payer`, `other-program`, `swap-ext`,
  `swap-ext-owner`, `args-*`);
- the `validation_codes` rule was added. Without it, the fee bound of token-swap
  (`constraint = fee < 10000 @ InvalidFee`) looked like a handler error.

## Theorems (`Sol2Lean.Spec`, `Gen.<P>.Proofs`)

The library proves, for each read-only check, that success leaves the state unchanged and
implies the check's predicate. Examples:

- `chkMut_ok`: `isWritable`;
- `chkHasOne_ok`: the stored key `keyEq` the target's key;
- `chkTokenMintAuthority_ok`: the owner and mint fields of the token account;
- `chkMintTokenProgram_ok`;
- `pubkeyEq_ok`: an *iff*, used for `close`;
- the 0.14 variants of the above.

For every `con<Ix>_<field>` made only of such checks, the generator also emits the statement and
an explicit proof. It decomposes each `bind` and applies the matching lemma, which works because
the generator knows the exact sequence of actions.

```lean
theorem conApprove_transaction_spec (ctx progId : Ptr) (s s' : SvmState) (v : Unit)
    (h : conApprove_transaction ctx progId s = .ok v s') :
    s' = s ∧
    isWritable s (s.readU64 (ctx + 8)) ∧
    keyEq s (s.readU64 (ctx + (72 + 0))) (AccountView.keyPtr (s.readU64 (ctx + 0)))
```

That is: if the constraints of `transaction` in the mainnet multisig's `approve` succeed, the
account is writable and its stored `multisig` key is the `multisig` account's key.

**Coverage: 34 of 94 field constraint functions.** The rest are not covered, for two reasons:

- They write memory, which the "state unchanged" form cannot express: seeds (PDA derivation
  buffers), associated-token checks (they derive the ATA address), `zero` (decoding),
  `init` / `realloc` / ATA creation (CPIs), the duplicate-mutable loop. They need frame lemmas on
  memory regions (stack, heap, input).
- The theorems are about the field functions, not about `validate<Ix>` as a whole. Composing them
  needs the same frame lemmas: the walker and the records write the stack and heap while account
  headers stay unchanged.

**Since this report**, a theorem says when the function succeeds, not only what follows (`↔`): a check that is too strict
fails the proof too. Functions that derive an address have theirs (`Sol2Lean.Pda`), about the state they start from:

```lean
theorem conDeposit_vault_accepts … (h : Pda s create find) (at_ : Placed s ctx) (ps : Points s ctx [0, 8, 16, 48, 56]) … :
    Accepts (conDeposit_vault ctx progId) s ↔
    create [text "vault", <key of mint>, <key of owner>, [<bump>]] <program id> = some <key of vault> ∧
    isWritable s <vault> ∧ keyEq s <vault.owner> <key of owner> ∧ keyEq s <vault.mint> <key of mint>
```

They take as given that the stack, the context and the accounts are apart in memory, and that the two address syscalls are functions
of the seeds and of the program (`create`, `find`). 317 of the 373 field constraint functions of the 12 ports have a theorem. The other
56: 46 create an account (`init`), 8 decode a new one (`zero`), one reallocates and one reads an upgradeable program's state.

An instruction whose constraints all have a theorem has one too (`Sol2Lean.Holds`): 75 of the 114. `S` is the state its handler starts in:

```lean
theorem validateDeposit_holds … (h : Pda s create find) (l : Laid s ctx)
    (vs : Views S ctx [0, 8, 16, 24, 32, 40]) (ip : Beyond S ctx [0, 8, 16, 24, 32, 40] progId)
    (ok : validateDeposit input progId ixPtr ixLen ctx s = .ok v S) :
    -- owner: Signer
    isSigner S <owner> ∧
    -- mint: Account<Mint>
    Mint S <mint> ∧
    -- vault: Account<Vault>
    ProgramAccount S <vault> progId acctVault 0 ∧
    -- vault: its record
    Vault.Read S (AccountView.dataPtr <vault> + 8) (ctx + 48) ∧
    -- vault_tokens: Account<TokenAccount>
    TokenAccount S <vault_tokens> ∧
    …
    -- vault
    (create [text "vault", <key of mint>, <key of owner>, [<bump>]] <program id> = some <key of vault> ∧ …) ∧
    …
```

A check speaks of the state it runs in, and what comes after it writes: the walk through the next accounts, the records, the seeds, the
bumps. The proof shows that none of these writes touches what the check read (`Sol2Lean.Frame`), so the check still holds in `S`.

`T.Read s p rec` says that the record `rec` is the `T` encoded at `p`: where a key, bytes or a list are, the value of the rest. A field
after an `Option`, a list or a string is where these end:

```lean
def ProgramConfig.Read (s : SvmState) (p rec : Ptr) : Prop :=
  let q1 := if s.readU8 (p + 32) == 1 then p + 65 else p + 33
  let q2 := q1 + 4 + 32 * (s.readU32 q1).toUInt64
  -- authority: Pubkey
  s.readU64 (rec + 0) = p ∧
  …
  -- tie_breaker_admin: Pubkey
  s.readU64 (rec + 56) = q2 + 2 ∧
```

It is proven once for each type (`Sol2Lean.Record`), by running through its `load`. So `keyEq S (S.readU64 (ctx + (48 + 0))) <key of owner>`,
the `has_one` of a vault, speaks of the first 32 bytes of the vault's data after its discriminator. After a list of elements that
are checked one by one (`Vec<TransactionAccount>`), the place of the next field is given by the length the record holds.

What it takes as given: the stack, the context, the heap and the input are apart (`Laid`); the cells of the context hold accounts of the
input, each with its data and its room to grow, any two of them the same or one after the other (`Views`), and the program's id is after
them (`Beyond`). One of the 75, whose constraint derives an address and then compares the key in an `Option`, also takes as given that this
key is in the input (`Points`).
`ports/Checks` runs an instruction on a serialized input, and the decoding of an account with an `Option` and a list: what is taken as
given holds there, with the conclusion, and one change to the input makes each check fail with its own error.

What it does not say yet: that two `mut` accounts are not the same one; what the elements of a list are. Of the other 39 instructions,
37 have a field without a theorem and 2 an optional account.

That the generated validation *matches Anchor* is not proven. It is tested by the differential
above, and the check-removal mutants measure how much of it the tests exercise.

## After phase 2: what the blind trial added to the generator

The blind trial (`docs/blind/`) ran the generator on a deployed program nobody had ported
(truth-net, Anchor 0.30.1). Its skeleton passed the program's whole history only after these
additions, all generic:

- **Anchor's IDL instructions for 0.30–0.32, generated.** Every program built without `no-idl`
  carries seven of them (`IDL_IX_TAG`). The profile assumed them compiled out
  (`IdlInstructionStub`), which was the phase-0 anchor-vault gap. Their accounts structs, copied
  verbatim from anchor-syn 0.30.1 into `gen/anchor-idl/v030`, go through the generator like a
  program's (42 checks: `signer`, `executable`, `seeds = []`, `zero`, `has_one`, `close`, the
  `ERASED_AUTHORITY` constraint). The seven bodies are in `Sol2Lean.AnchorIdl` (`create_with_seed`
  + signed CPI, `resize`, `write`, `set_buffer` with Rust's panics). Each program gets a generated
  `Idl.lean` and a dispatch on the `IdlInstruction` variant; the skeleton runs them in full. They
  are not the agents' work. anchor-vault's generated program now passes **40 / 40** (was 39 / 40).
  `--no-idl` keeps the stub.
- **`address = …` and `executable` constraints**, and constant `Pubkey`s in constraint
  expressions (`Pubkey::new_from_array([..])`, `pubkey!`, `ID`).
- **`#[account(zero)]` in 0.30–0.32 panics under 8 bytes** (`&data[..8]`), where 1.x returns
  `AccountDidNotDeserialize`; 0.31 and 0.32 also refuse the key of an earlier `zero` / `init`
  field.
- **`#[account("ns")]`** namespaces in the model (Anchor's own `IdlAccount` is `internal:`).
- **`sol_keccak256`** in the lean-svm patch (`Sol2Lean.keccakHash`), checked against Rust's
  Keccak-256 by `harness/tests/keccak_probe.rs`.

The token-state validation program (protected-reserve, Anchor 1.1.2, Token-2022; phase-1 report,
"Token state") added, again generically:

- **`owner = <constant>`** (`ConstraintOwner`, or its `@` error);
- **`address = <field of an account>`** (`address = config.game_verifier`), compared with the key
  the record holds;
- **`[u8; N]`** instruction arguments and record fields as seeds (`&reserve_id`);
- a fix: `<program>::ID` in a constraint (`system_program::ID`, `token_2022::ID`) named the
  program's own id; it now names that program. None of the eight programs before used one.

Its skeleton (69 checks, no hole) then passed the whole history: 268 / 268 transactions, 16 150
variants. The token constraints it uses (`associated_token::…` with `token_program`,
`InterfaceAccount<Mint>` / `<TokenAccount>`, `Interface<TokenInterface>`, `init` through the
associated-token program) were already generated. The seven programs above and truth-net generate
the same files as before. Its proofs cover none of its 21 field functions: each starts with a check
`Proofs` has no pattern for yet (`keyIs` on an owner or key, a seed buffer, `ataCreate`).

## The IDL instructions, exercised

Nothing ran the seven IDL instructions past their first check: removing any of their 42 checks went
unseen. The `anchor-idl` scenario (`harness/src/scenarios/anchor_idl.rs`) goes through the life of an
IDL account and of a buffer, then through each validation path and each limit of the bodies: 83 steps,
1 131 variants. It needs nothing of the program (`s2l-diff anchor-idl … --program <id>`).

| Program | Anchor | Steps | Variants (17 more: `rust-heap`) |
|---|---|---|---|
| anchor-vault, built with 0.29 | 0.29.0 | 83 / 83 | 1 114 / 1 114 |
| truth-net (deployed) | 0.30.1 | 83 / 83 | 1 114 / 1 114 |
| ncn-snapshot, bootstrap-bond (deployed) | 0.31.1 | 83 / 83 | 1 114 / 1 114 |
| anchor-vault | 0.32.3 | 83 / 83 | 1 114 / 1 114 |

Same figures under both rents. 41 of the 42 removals are now caught. The last check cannot fail: the
erased authority is the System program's address, which is never writable, so `mut` comes first.

It found two errors:

- **No account could be resized past 10 240 bytes in all.** `resize` limits what one instruction adds
  to the account's *original* length. Rust's entrypoint notes that length in the account's header;
  nothing did here, so it read 0. An IDL over 10 KB could not be written, and a plain `realloc = …`
  failed the same way (`InvalidRealloc`). `nextAccE` now notes it (at most 16 more bytes per program). The case
  `realloc_large` of `gen/cases` covers the constraint.
- **`Create` with a `data_len` near `u64::MAX`** panicked in every port. Without `overflow-checks`,
  Anchor wraps and fails with another error.

## Anchor 0.29 and 0.2x profiles

The generator refused 0.15–0.29. This section derives a profile for 0.29 from the sources of
anchor-syn 0.29.0 and anchor-lang 0.29.0 (crates.io), validates it on a deployed 0.29 program and
on a 0.29 build of anchor-vault, and decides which older 0.2x versions it covers.

### 0.29 against 0.30.1, part by part

Every part the generator emits was diffed: anchor-syn `codegen/` and `parser/`; anchor-lang
`error.rs`, `idl.rs`, `common.rs`, `event.rs`, `accounts/`; `anchor-attribute-account` and
`anchor-attribute-event`.

| Part | 0.29.0 against 0.30.1 | Generator |
|---|---|---|
| Entry | the same: declared-id check (`DeclaredProgramIdMismatch`), then `data.len() < 8` → `InstructionMissing` (100) | new flag `short_ix`. The `0.32` profile answered `InstructionFallbackNotFound` (101), which is 0.31 and later: they have no length check and the dispatch falls through. **Wrong for 0.30 too**, fixed (below) |
| Dispatch | the same `match` on the 8-byte sighash; `IDL_IX_TAG` → `__idl_dispatch` (`IdlInstructionStub` under `no-idl`); `EVENT_IX_TAG` → `EventInstructionStub` without `event-cpi`; fallback `InstructionFallbackNotFound` | unchanged |
| `Instruction:` log, arguments | the same: the log, then `deserialize` of the arguments (`InstructionDidNotDeserialize`). Return data: the same bytes (0.30 only preallocates the buffer) | unchanged |
| `ErrorCode` | 0.29 is 0.30.1 without 2024–2039 (Token-2022 extension constraints) and 4102 (`InvalidNumericConversion`). Every code 0.29 has keeps its number | `AErr` and the skeleton rule's ranges as they are |
| `try_accounts` | identical: `#[instruction]` arguments, deserialization in field order, the `init` fields' constraints, the others; no duplicate-mutable check | unchanged |
| Constraints | `linearize` order identical. Code identical but for the Token-2022 extension constraints (`extensions::…`, which 0.29 does not have) and the bumps of optional accounts. `zero` panics under 8 bytes; `close` panics on a lamport overflow (`common.rs` identical); `init` funds with `create_account`, or transfer + allocate + assign (`generate_create_account` identical) | the `0.32` profile's choices, now flags of the profile (`zero`, `init_fn`, `close_fn`) |
| Account types | `accounts/*.rs` identical but for imports | unchanged |
| IDL instructions | `IdlInstruction` (7 variants) and `IdlAccount { authority, data_len }` (`internal`) identical; the codegen differs by one `.clone()` | `gen/anchor-idl/v030` and `Sol2Lean.AnchorIdl` reused |
| Events | `sha256("event:Name")[..8]` + Borsh in `sol_log_data`: the same bytes. Event CPI (`event-cpi` feature): the same handler | unchanged (the event-CPI handler is not generated, in any profile: the tag answers `EventInstructionStub`) |
| Parser | 0.29's is 0.30.1's but the extension constraints. The implied constraints (`init` ⇒ `mut`, `rent_exempt`, `signer` without seeds) are 1.2.2's | `s2l-model` reads 0.27 and later with anchor-syn 1.2.2 |

Outside the generated code, two things differ, and neither is the generator's:

- `Lamports::add_lamports` / `sub_lamports` use `+=` in 0.29, a panic under overflow checks, and
  `checked_*` → `ArithmeticOverflow` in 0.30. This concerns handlers.
- 0.29 programs build against solana-program 1.16–1.18 and borsh 0.9 or 0.10. The replay checks
  what that changes.

**The `0.29` profile** is therefore the `0.32` profile's flags with
`short_ix = instructionMissing`. The tests on the profile name that 0.29 must share (`zero`,
`init`, `close`) became flags. Differences between the versions of one profile are
`quirks_of(anchor)`. Two refusals came with it:

- optional accounts (`Option<Account<..>>`, 0.27 and later), which the generator would have
  treated as plain accounts;
- the 0.28 `associated_token::token_program` (below).

**0.30's short instructions.** 0.30.x still has the `data.len() < 8` check; 0.31.0 removed it.
The `0.32` profile, used for 0.30, answered 101 where 0.30 answers 100. No variant family sends
fewer than 8 bytes (`short-data` only shortens longer data), so truth-net's validation could not
see it. A temporary family that cuts the data to 4 bytes shows it:

- truth-net's skeleton generated with the old rule: 386 variant divergences, `Custom(100)` against
  `Custom(101)`;
- with `short_ix = instructionMissing` for 0.30: 427 / 427 such variants A = B (231 direct,
  175 split, 21 CPI);
- the 0.29 anchor-vault below: 36 / 36, against 37 divergences when the skeleton answers 101;
- the deployed 0.29 program below: 418 / 418 on its first 216 transactions.

The family was not kept, because it would change every report's variant counts. It is the next
family to add.

### Validation

**A deployed 0.29 program: the Aquadoge presale.**

- `AquaFurRSVeVin1wJPmf7bvP6fCEKBqQbdpq6fr3aPy5`, teamaquadoge/presale-solana @`6245d85`, crate
  `programs/presale`.
- anchor-lang 0.29.0, solana-program 1.18, borsh 0.10; non-upgradeable since its deployment
  (slot 293 649 788). OtterSec lists a verified build of the repository with the deployed ELF's
  hash, without a commit; `6245d85` is the repository's head, dated the day of the deployment.
- 8 instructions over one account type: `init` of a keypair account (`payer`, `space`), `mut`,
  `signer` on a `Signer`, `Program<System>`, an unchecked `AccountInfo`; `String` arguments;
  System transfers by CPI; direct lamport moves; the IDL instructions.
- 1 207 transactions, 2024-10-04 to 2026-01-05, all signatures verified: the deployment,
  `claim_evm` 723, `buy_tokens` 401, `stake_tokens` 76, `change_rate` 4, `initialize` 1, and
  OtterSec's verification, which names the program without calling it. 11 `buy_tokens` failed on
  chain: 10 System transfers short of lamports (`Custom(1)`), 1 `InsufficientFundsForRent`.
  `withdraw_sol`, `change_payment_wallet` and `pause_presale` never ran.

| | Result |
|---|---|
| `blind.sh replay` (A = A): the chain's success or failure | 1 206 / 1 206 (the deployment is skipped) |
| A = A, every variant family | 35 647 / 35 647 |
| lamports as on chain, every account | 1 205 / 1 206; the other is OtterSec's verification, whose stubbed program funds its record (explained by the stub) |
| final state of the program's accounts against mainnet now | 1 / 1 identical (the presale has one account) |
| `blind.sh skeleton`: generated skeleton (80 checks, 42 of them the IDL instructions'), whole history | **1 206 / 1 206**: 1 205 reach the handler's sentinel; the verification transaction, which does not call the program, is compared in full |
| … every variant family (26) | **31 873 A = B + 3 774 known gaps = 35 647**, no divergence |

The known gaps are all `rust-heap`, the documented pair: `args-ff` / `args-tail-ff` set the length
prefix of the `evm_address: String` argument to `0xff…`; Rust's 32 KiB heap aborts the allocation
(`ProgramFailedToComplete`) where the generated decoder reports `InstructionDidNotDeserialize`.
The `foreign`, `swap` and `swap-any` families do not apply: they need a second account of the
program, and the presale has one.

**anchor-vault built with 0.29** (`programs/anchor-vault-029`, `scripts/anchor029.sh`). The
deployed program uses few constraint kinds. anchor-vault's source compiles unchanged with
anchor-lang 0.29.0 (`cargo build-sbf`, platform tools v1.57, `--arch v0`; solana-program and
`ahash` pinned for today's compiler; the build is reproducible byte for byte). It adds `init` with
seeds, an associated token account `init`, `token::mint` / `token::authority`, `has_one`, `seeds`
with a stored bump, events and the IDL instructions.

| | Default rent | Mainnet rent |
|---|---|---|
| Skeleton (83 checks) against the 0.29 ELF | 40 / 40 steps, 694 / 694 variants | 40 / 40, 694 / 694 |
| Skeleton + the phase-2 handlers (namespace renamed) | 40 / 40, 694 / 694 | 40 / 40, 694 / 694 |

Check-removal mutants of this skeleton (`tools/check_mutants.py`,
`docs/phase2/checks-anchor-vault-029.json`): 33 / 41 program checks caught, with the same verdict
as the 0.32 build for every check. The 42 IDL checks are not reached: the scenario's one IDL step
stops at decoding the `IdlInstruction`. The campaign needed a fix. `check_mutants.py` ran its
frozen copy of the generator where the IDL instructions' model could not be found, so every
profile with generated IDL instructions, 0.32 included, had failed there since the blind trial
added them. (The `anchor-idl` scenario reaches them since: see "The IDL instructions, exercised".)

**A second deployed 0.29 program.** The OtterSec registry's verified programs were scanned for
their `anchor-lang` version (690 programs, 506 with a lockfile that names it): 81 build with 0.29,
7 with 0.28, 2 with 0.26, none with 0.20–0.25 or 0.27. Most are token or cross-program
protocols (LayerZero OFTs, Kamino, metaDAO, Squads, Chainlink CCIP, …), whose state the replay
cannot reconstruct. Of the others, only two have no SPL token crate in their lockfile:

- the Aquadoge presale;
- atomiq's btc-relay (`btc2WHkr…`), which keeps its state in zero-copy `AccountLoader`s; the
  generator does not support them.

Keyring Network's credential program (0.29; spl-token in its lockfile, but no anchor-spl) has 36
and 26 transactions on its two deployments, and its seeds call a trait method of the program
(`key.to_hash()`), which the generator does not translate. The 0.29 build of anchor-vault stands
in for the constraint kinds the presale lacks.

### Older 0.2x versions

Each version's anchor-syn and anchor-lang were diffed against 0.29.0 the same way.

| Version | Against 0.29, in what the generator emits | Decision |
|---|---|---|
| 0.28 | Bumps in a `BTreeMap` (heap only) and `AccountInfo` clones instead of references: no observable difference. `associated_token::token_program` derives the address with `get_associated_token_address`, the classic Token program's, whatever the token program (in the `associated_token` check and in `init_if_needed`); 0.29 uses `…_with_program_id`. `signer` on a `Signer` field does not compile | **mapped** (`0.29`); `associated_token::token_program` refused (`Unsupported`) |
| 0.27 | 0.28 without event CPI: no `EVENT_IX_TAG` arm, so the tag reaches the fallback (101 instead of 1500); no `token::` / `mint::` / `associated_token::token_program` (parse level). IDL instructions identical (`IdlAccount { authority, data_len }`, 7 variants; `prev_len + len` instead of `checked_add`, the same panic) | **mapped** (`0.29`), event tag → fallback |
| 0.22–0.26 | Other IDL instructions (as from 0.15): 5 variants (no `Close`, `Resize`) and `IdlAccount { authority, data: Vec<u8> }` behind `ProgramAccount`. `#[state]` dispatch and constraints (`CpiState`), `literal` constraints, deprecated account types. `IdlAccountNotEmpty`, `EventInstructionStub` and the token-program errors do not exist | refused |
| 0.19–0.21 | as 0.22–0.26 (old IDL instructions, `#[state]`), and no declared-id check | refused |
| 0.15–0.18 | 0.14's error numbering (constraints from 140, user errors from 300) with the old IDL instructions; not diffed further | refused |

Error numbering is not what separates them: from 0.19 to 0.29 every code keeps its number, and
later versions only add codes (0.19's `AccountNotProgramOwned` is 0.29's
`AccountOwnedByWrongProgram`, 3007). `quirks_of` carries the 0.27 and 0.28 differences.

Neither version has a validation target. No deployed 0.27 program is verified; the seven 0.28 ones
use tokens or other programs' state; and anchor-vault built with 0.28 is no reference.
solana-program 1.16 pins an `ahash` that today's compiler rejects; patched, the build warns that
`Move::try_accounts` overwrites its stack frame, and at run time `initialize` fails with "Access
violation in stack frame". The 0.27 and 0.28 mappings rest on the source diffs.

The refusal names the supported versions:
`Anchor 0.26.0: no codegen profile (supported: 0.14, 0.27–0.29, 0.30–0.32, 1.0–1.2.2)`.

### Licensing

The presale's repository has no license. Its source, model (`gen/models/aquadoge.json`), generated
port (`ports/Gen/AquadogePresale`), target file (`blind/aquadoge.json`), deployed ELF and run
outputs (`docs/blind/aquadoge/`) stay local, as truth-net's do (`.gitignore`). The capture is
public chain data, versioned compressed like the others; the ELF's hash is recorded in
`programs/elf/deployed.json`.

### Reproduce

```sh
scripts/blind.sh setup aquadoge AquaFurRSVeVin1wJPmf7bvP6fCEKBqQbdpq6fr3aPy5 \
  https://github.com/teamaquadoge/presale-solana 6245d8539957864c74a25ca890bcf3ea7db33bad \
  programs/presale AquadogePresale
scripts/blind.sh capture aquadoge    # the deployed ELF (the transactions are versioned)
scripts/blind.sh replay aquadoge     # A = A, fidelity, final state vs mainnet now
scripts/blind.sh skeleton aquadoge   # generated skeleton vs the history
scripts/anchor029.sh                 # anchor-vault built with anchor-lang 0.29
```

## Anchor 1.0–1.2.1

Blind trial 5's target (HolderScan DCA) was compiled with anchor-lang 1.0.0. The `1.2` profile
had been derived from 1.2.2, the version this project compiles with, and applied to every 1.x.
The sources of 1.0.0, 1.0.3, 1.1.2, 1.2.0, 1.2.1 and 1.2.2 were compared, function by function,
for what the generator emits (`constraints.rs`, `try_accounts.rs`, `handlers.rs`, the dispatch, the
entry, the error table, `common.rs` and the account types):

| What | 1.0.x | 1.1.x | 1.2.0–1.2.1 | 1.2.2 |
|---|---|---|---|---|
| `init` of an account that already holds lamports (program, token and mint accounts) | transfer + allocate + assign | same | same | `CreateAccountAllowPrefund` |
| `zero` under 8 bytes | panic (`&data[..8]`) | panic | `AccountDidNotDeserialize` | same |
| `zero` key equal to an earlier `zero` / `init` field | `ConstraintZero` | same | same | same |
| `realloc`: payer credited on a shrink | `checked_add(..).unwrap()` (panic) | panic | `add_lamports` (`ArithmeticOverflow`) | same |
| `realloc` with the payer as the account | allowed | allowed | allowed | `InvalidArgument` |
| `close` (constraint at exit, and `.close()` in a handler) | panic on a lamport overflow | `ArithmeticOverflow` | same | same, and `ConstraintClose` for a handler's `.close()` into the account itself |
| An `Account` whose owner changed during the instruction, at exit | written | written | written | compared: `AccountOwnedByWrongProgram` if it differs |
| `Program<System>`: the account's key | not checked in 1.0.0–1.0.1, checked from 1.0.2 | checked | checked | checked |

Everything else the generator emits is the same in the six versions: the dispatch and entry (1.2
adds an optional legacy IDL), the duplicate-mutable check (from 1.0.0), the argument
deserialization, the token-account `init` (the same as 0.32.3), the constraint order, and the error
numbers (1.2 adds Pausable and IDL ones). Token-constraint errors carry the account name from 1.2.0:
a log difference, which no port emits.

What changed:

- **The version is the `Cargo.lock`'s.** `s2l-model` records it as `anchor_lock`, next to the
  `Cargo.toml` requirement (`anchor`). Without a lock, cargo resolves a caret requirement to the
  newest release: for 1.x the generator takes 1.2.2. orrery's `Cargo.toml` asks for 1.2.0 and its
  lock pins 1.2.2; the phase-0 examples ask for 1.2.1 and compile with 1.2.2.
- **Flags for 1.0–1.2.1** (`quirks_of`): `init_fn = anchorInitAccount`; the token `init`, refused
  in `1.2` before, now emitted for 0.29–1.2.1 (`anchorInitTokenAccount`, the same codegen); the
  mint `init` with the version's `init_fn`; `zero = panic` before 1.2.0; `close_fn =
  anchorClosePanic` before 1.1.0; `realloc_fn` (below); `program_default_id_unchecked` before
  1.0.2 (below). Other 1.x versions (1.3, …) are refused
  until compared.
- **Two bugs in profiles that existed.** `realloc` called `anchorRealloc`, which is 1.2.2's, for
  0.29–0.32 too: the `payer == acc` check and the overflow error are new in 1.2.x. Those versions
  now call `anchorReallocPanic`, and 1.2.0–1.2.1 `anchorReallocV12`. And `zero` in the `1.2`
  profile did not refuse the key of an earlier `zero` / `init` field, which every 1.x does. No
  program here has either case: every generated file is unchanged.
- **`Program<System>` in 1.0.0 and 1.0.1.** `Program<T>::try_from` skipped the key check when
  `T::id() == Pubkey::default()`, a test meant for `Program<()>` ("any program"). The System
  program's id is `Pubkey::default()`, so a `Program<System>` field accepts any executable
  account. 1.0.2 split the two cases; its changelog does not say so. A function-by-function pass
  had missed it; trial 5's skeleton found it, on the `other-program` variant of `create_order`.
  For those two versions the generator checks only that the account is executable, and its System
  CPIs (`init`) use a zeroed view whose key is the System id, as Rust's `system_instruction`
  does, not the account passed.
- **Not reproduced**, for 1.2.2: the exit of an account whose owner changed during the
  instruction, and `ConstraintClose` for a handler's `.close()` into the account itself.

lending-protocol and protected-reserve (local only, unlicensed) pin 1.1.2: their `init` changed
from `CreateAccountAllowPrefund` to transfer + allocate + assign. Their skeletons still pass their
histories (76/76 from Circular's snapshots, 268/268); no transaction pre-funds an account.

## What a failure logs

Anchor writes a line for every error that its code returns, and its clients read the error's name and number from it
([why it matters](../upgrade/REPORT.md#clients)):

```
Program log: AnchorError caused by account: vault. Error Code: ConstraintSeeds. Error Number: 2006. Error Message: A seeds constraint was violated.
Program log: Left:
Program log: 7iMETCcFQpfpZPPVx7Sf9C4KMqP79gD2xUDf9HHDNNTV
Program log: Right:
Program log: 2iAXcc71Uz9fgoNZaBpsTBqXZHioL5vNVRMXSgmC6P6z
```

The generated programs write the same lines, to the byte. They say where the error comes from, which depends on the
construct and on Anchor's version:

| Origin | Errors |
|---|---|
| `caused by account: <field>` | an account that does not deserialize, its constraints, `exit`. A field of a struct in another gives its own name, but in `exit` that of the struct |
| `caused by account: <address>` | an account of a struct in another, given twice and mutable (from 1.0) |
| `thrown in <file>:<line>` | `require!`, `err!`, `error!`, in a handler or in a function that a constraint calls; an `init` whose payer is the account itself, at the line of `#[derive(Accounts)]` |
| `occurred` | the dispatch, the arguments, `mint::…`, `token::…` before 1.2, `associated_token::token_program`, a missing account that `init` creates, and `?` on an error made without a macro |

`Left:` and `Right:` follow for the constraints that compare two keys, and on one line each for two numbers (a bump,
decimals, a space). `require_keys_eq!`, `require_eq!` and the like do the same. Anchor 0.14 logs the number alone, `Custom program error: 0x92`.

**How.** A failure of lean-svm is a 64-bit word, of which the program's result takes 38 bits. The others hold the origin: the
account's index, or the file and the line ([`Errors.lean`](../../ports/Sol2Lean/Errors.lean)). The two compared
values wait at the end of the heap. The entrypoint alone writes the line, then takes the origin off
([`ErrorLog.lean`](../../ports/Sol2Lean/ErrorLog.lean)). Its texts are only those of the errors that the program
can return, found by following its definitions when Lean compiles it. `s2l-model` gives the names, the files and the lines.
In a handler, whoever writes it gives the line: `errAt errTooMuch Src.lib 50`.

**The check.** `--errors exact`, for `s2l-diff` and `s2l-replay`, makes these lines part of what must not differ, on
every step, variant and call of the explorer. The scripts of this phase use it, and `gen/cases` too.
The blind trials' handlers were written before, without the lines of their errors: `--errors text` compares the rest of the line.

**The cost**, in the scenarios:

| Program | ELF before → with the lines | CU / Anchor, median, when it succeeds |
|---|---|---|
| anchor-vault | 32 280 → 51 408 B | 0.616 → 0.624 |
| escrow | 24 944 → 41 784 B | 0.832 → 0.833 |
| token-swap | 48 480 → 70 016 B | 0.748 → 0.750 |
| favorites | 16 232 → 25 744 B | 0.622 → 0.624 |
| realloc | 12 072 → 22 664 B | 0.481 → 0.487 |
| multisig | 20 136 → 31 712 B | 0.474 → 0.479 |

A failure costs more than before, and still about 1 000 CU less than Anchor's at least.

**Not reproduced:**

- the line of a panic (`panicked at src/lib.rs:…`), whose text is Rust's;
- the line of a `require!` in a function whose name another of the crate has too, and the values of a `require_eq!` that are
  not integers of 64 bits or less, nor keys: the generator says so in its notes;
- the hand ports of `ports/Ports`, which log no line.

1.2.0 and 1.2.1 were not at hand: they are taken to name the account of `token::…` as 1.2.2 does.

## Lessons for phase 3

1. **The parser of the program's Anchor version is the spec reader.** No hand parser; one adapter
   per version (about 250 lines). The codegen order comes from that version's `anchor-syn`.
2. **Some generated checks can never fail**, and a differential cannot cover them. The mutants
   name them:
   - `mut` / `signer` / `rent_exempt` after `init`: the System program already requires them, and
     `init` funds the account;
   - `init_if_needed`'s owner and rent checks: the checked deserialization and `init-rent` came
     first.

   Proofs can discharge them later. Tests cannot.
3. **Handlers see records, not bytes.** A handler writes record cells, and `exit` encodes them.
   This removed every hand-computed layout, where the phase-1 bugs were. Hand-written handlers
   still build CPI buffers and signer seeds; phase 3 should generate those from the CPI calls of
   the Rust handler (`CpiContext`).
4. **The skeleton is a usable target for agents:** a failing differential points at one instruction
   and one check. Writing the handlers for all seven programs on the generated interface took a
   few dozen lines each, and every program passed on its first or second build.

## Reproduce

```sh
scripts/phase2.sh          # models → Lean → proofs → ELFs → skeleton and full differentials (≈1 min)
scripts/phase2.sh checks   # + check-removal mutants of every skeleton (≈1 h)
scripts/anchor029.sh       # the 0.29 profile on anchor-vault built with anchor-lang 0.29 (≈1 min)
```

The deployed 0.29 program: "Anchor 0.29 and 0.2x profiles", Reproduce.
