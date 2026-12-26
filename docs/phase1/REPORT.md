# Phase 1 report — the differential on real mainnet traffic

Phase 0 ported example programs that have no mainnet traffic. Phase 1 replays the history of a
deployed program on two ELFs and compares them, transaction by transaction:

- **A** is the program as it runs on mainnet, its ELF dumped from the chain;
- **B** is the Lean port.

The target is the **Serum multisig** deployed at `msigmtwzgXJHj2ext4XJjCDmpbcMuufFb5cHuwg6Xdt`:
coral-xyz/multisig tag v0.7.0, Anchor **0.14.0**, non-upgradeable since slot 96 098 730. Its
history has 7 841 transactions, from 2021-09-11 to 2026-11-26 (slots 96 098 730 → 474 166 549).
The port, `ports/Ports/SerumMultisig.lean`, targets the deployed ELF's behaviour and Anchor 0.14
codegen (`Sol2Lean.Anchor014`); it is not the Anchor-1.2 multisig of gate 0c.

> **Corpus.** The numbers below cover the **whole history**, 7 841 transactions (2021-09-11 →
> 2026-11-26), replayed on lean-svm `1f8b057`, and again on `67fed83` and `a49cc65` with identical results. The first edition of this report covered the first
> 1 084 transactions; the longer history added rules 12 to 15 below.

## Verdict

**Go.** The phase-1 criterion ("phase-0 ports pass on real traffic, or every gap is explained") is
met on the whole history:

| Check | Result |
|---|---|
| A = B (result, every account, events) | **7 838 / 7 838** (3 deployments of the program itself skipped) |
| Fidelity: A reproduces the chain's success or failure | **7 815 / 7 838**; the other 23 are explained: a stubbed callee failed on chain (rule 12) |
| Lamports moved as on chain, every account, fee-corrected | 7 452 / 7 838; the other 386 are explained (384 accounts given to a stubbed program, 2 rent collections) |
| **Final state: every account the program owns, replayed vs mainnet today** | **2 913 / 2 913 identical** (data, lamports, owner) |
| Adversarial variants (A vs B, no chain truth) | **21 969 / 21 969** A = B (7 340 `replay`, 11 722 `swap`, 2 907 `underfund`) |
| Mutants of the port killed | 9 / 16 by the real traffic alone, 12 / 16 with the phase-1 variants, **14 / 16** with every variant family; the 2 survivors are explained |
| ELF size, deployed → Lean | 244 448 → 19 528 B (12.5×) |
| CU Lean / deployed, successful transactions, median | 0.18 (`approve`) to 0.28 (`execute_transaction`) |

Before the replay passed, it found **two bugs in the port**, and it needed **fifteen
replay-context rules** (three more, 16 to 18, came from the blind trial's program, and five, 19
to 23, from a program with token state: see [Token state](#token-state-rules-19-to-23)). The
port bugs were both in the IDL instructions:

- a CPI buffer sized too small;
- an overlapping `memcpy`.

The context rules are below. None of the remaining gaps is a port defect.

## The tool

```sh
tools/capture.py signatures <program> sigs.json      # all signatures (getSignaturesForAddress)
tools/capture.py transactions sigs.json txs.jsonl 4  # every transaction, resumable, with its token balances
tools/capture.py transactions sigs.json txs.jsonl 4 --token-balances  # … re-fetching older records without them
tools/capture.py elf <program> orig.so               # the deployed ELF (upgradeable loader)
tools/capture.py accounts keys.txt now.json          # current state of accounts, for --final
tools/capture.py external sigs.json txs.jsonl <program> ext.json   # accounts created outside the history (rule 14), and the mints of rule 25
tools/capture.py clock txs.jsonl clock.json          # parent block times, from Alpenglow's activation (rule 23)
tools/capture.py programdata <program> pd.json       # the ProgramData header today: slot, upgrade authority (rule 24)
s2l-replay --program … --corpus txs.jsonl --signatures sigs.json --a orig.so --b port.so \
           --stub noop.so [--names …] [--limit N] [--variants] [--external ext.json] [--final now.json] [--json out.json]
           [--token-programs auto|real|stub] [--token-elf[-b] <program id>=<elf> …] [--clock clock.json]
           [--program-data pd.json]
scripts/phase1.sh [capture | final | mutants]        # the whole phase
```

Each record keeps `meta.preTokenBalances` and `postTokenBalances` (account, mint, owner, token
program, amount, decimals). Records captured before they were stored have neither key: the
Serum multisig's and truth-net's corpora. `--token-balances` re-fetches those records, the
readers (`capture.py records`, `load_corpus`) keep the most complete copy of a transaction, and
`verify --sample` compares the token balances only when the stored record has them.

`s2l-replay` (`harness/src/replay.rs`, LiteSVM 0.18.2, Agave 4.3.2 runtime) works through the
history in chain order. For each transaction it:

1. rebuilds the message;
2. runs it on A and on B from the same state;
3. compares the two sides:
   - the result;
   - every account the transaction references (lamports, data, owner);
   - the events (`Program data:` logs).

More checks need no B, because the chain is the oracle:

- **fidelity:** A must succeed or fail as the chain did;
- **lamports:** for every account, the lamports moved must be the chain's
  (`postBalances − preBalances`, with the fee payer corrected by each side's fee);
- **token balances** (corpora with token balances): after the transaction, every token account
  of `postTokenBalances` must hold on A the chain's mint, owner and amount, and an account of
  `preTokenBalances` missing from `postTokenBalances` must be closed on A. A miss is labelled
  `stub` (the account was given to a stubbed program), `fidelity` (A did not succeed or fail as
  the chain did) or `unexplained`. Amounts are set to `preTokenBalances` before each transaction
  (rule 22; the target's own token accounts are only credited), so the check measures what the
  transaction itself moved.

`--final` closes the loop. At the end of the history, it compares the data of every account the
program owns with its current state on mainnet.

### Adversarial variants (`--variants`)

The real traffic exercises almost only success paths. In the first 1 084 transactions, a single one
failed on chain (`AlreadyExecuted`); in the whole history, 75 did, most of them inside a callee. Each real transaction is therefore also run as **variants** that need no
knowledge of the program. Each variant runs on both sides from the same state, is compared A vs B,
then undone.

| Variant | What it does | Exercises |
|---|---|---|
| `swap:<i>` | replaces a program-owned account of the target instruction, everywhere in the transaction, by the most recently seen other account with the same 8-byte discriminator | `has_one`, PDA seeds, cross-account constraints |
| `underfund` | a System `CreateAccount` that creates an account for the program gets one lamport less than the rent-exempt minimum | rent-exemption checks |
| `replay` | the transaction runs again right after itself | idempotence, `AlreadyExecuted`, `zero` |

### Authenticity of the corpus

The capture predates storing every signature, so the corpus cannot be verified offline. Instead,
`capture.py verify --sample 300` re-fetched 300 of the 7 841 transactions at random. Every one
verifies: each signature is valid Ed25519 over the rebuilt message. Every one is also identical,
field by field, to the stored record. The deployed ELF's sha256 is recorded in
`programs/elf/deployed.json`. It is not an OtterSec verified build, so its link to the v0.7.0
source rests on this replay. The results, logs and balances are not signed. The replay checks
them: it re-executes every transaction and must reproduce them (fidelity, lamports, token
balances when the corpus has them, final state).

## Replay-context rules

The replay runs a 2021 history on a 2026 runtime. Rules 3 to 18 were each found by a fidelity
or lamport miss; rules 19, 20, 22 and 23 by fidelity, token-balance and final-state misses on
protected-reserve ([Token state](#token-state-rules-19-to-23)), and rule 21 was written ahead
of any miss. Rules 24 and 25 were found by fidelity and final-state misses on orrery, the second
blind trial's first program, rules 26 and 27 by fidelity and final-state misses on its second, ncn-snapshot
(`docs/blind/`), rule 28 by counting which of ncn-snapshot's transactions the replay ran, rule 29 by
fidelity, token-balance and final-state misses on bootstrap-bond, the fourth trial's program, rule 30 by fidelity
misses on published programs whose generated validation was compared with the deployed one. Every such miss occurred on A = A as much as on A = B, so none of them is about the
port. Rules 19 to 22 apply only to corpora captured with
token balances, rule 23 only with `capture.py clock`'s file; the Serum multisig's and
truth-net's corpora have neither, and replay as before. Rule 29 applies only with `capture.py earlier-elf`'s file
(`<name>-earlier.json`), which only bootstrap-bond's corpus has, and rule 30 only with `capture.py others`'s
(`<name>-others.json`), which none of these corpora has: their results are those of the replay without it.

Version 1 transactions (SIMD-0385, active on mainnet from slot 447 120 000) carry their compute budget in the message instead of
ComputeBudget instructions. The capture stores it, `capture.py verify` rebuilds that message layout for the signatures,
and the replay and its variants run such a transaction as version 1 with the same budget. None of the corpora below has one.

| # | Rule | Why | Found by |
|---|---|---|---|
| 1 | Chain order: slot, then position in the signature list | the capture is parallel | — |
| 2 | Messages rebuilt from the header and keys (loaded addresses included); signature verification and blockhash checks off; signatures derived from the real one | no private keys | — |
| 3 | Programs other than the target and the builtins are **stubbed** with a no-op ELF (lean-svm `Examples.Noop`, 352 B); their effects are not replayed | the replay only knows the target's accounts | lamport misses, reason `stub` |
| 4 | Lamports of accounts the program does not own are set to the chain's `preBalances` before each transaction (on both sides) | deposits and top-ups happen outside the program's history | first run: `AccountAlreadyInUse` when signers were funded blindly |
| 5 | **Clock.** LiteSVM starts at the latest feature-activation slot (today's mainnet); the clock is set back to the first slot of the history before any program is loaded, then follows the chain | the loader refuses a second upgrade in the "same" slot | 36 × `Program was deployed in this block already` |
| 6 | **Rent.** The `Rent` sysvar is the one mainnet had at the transaction's slot (`rent_at`, from LiteSVM's table of activation slots): 3 480 lamports/byte-year × 2.0 until SIMD-0194, then SIMD-0437's steps (6 333, 5 080, …) | the program, the runtime and the builtins compute minimum balances from it | the IDL account created with 7 924 800 lamports instead of 10 857 600 |
| 7 | Loader accounts are synthesized for `Upgrade` / `SetAuthority` CPIs (the multisig is the upgrade authority of other programs); the programdata is sized from its chain lamports | today's loader re-funds programdata to its minimum on `Upgrade` and spills the excess | the spill received 17.39 SOL that the chain never moved |
| 8 | Loader accounts the replay created when it stubbed a program (`add_program`: no upgrade authority, sized to the stub) are replaced once if the chain later upgrades that program | they are the replay's artefact, not the chain's state | `AccountDataTooSmall` on an upgrade |
| 9 | Accounts under today's rent minimum, before or after the transaction, get that minimum on top of their chain balance, on both sides (the replay compares lamport deltas, not balances) | today's rent-state rules (SIMD-0392) forbid what the 2021 runtime allowed, e.g. a fee payer ending below the minimum | 2 × `InsufficientFundsForRent { account_index: 0 }` |
| 10 | Lamport misses on rent-paying accounts that lost lamports on chain and none here are labelled `rent-collection` | the 2021 runtime collected rent each epoch; today's collects none | −2 439 lamports on a signer PDA |
| 11 | The program's own deployment is skipped; a transient `null` from the RPC is retried, and a real record wins over a `missing` marker | — | 2 cascades of `AccountNotInitialized` (167) |
| 12 | When the chain failed a transaction inside a stubbed program and the replay ran it to success, the transaction is **rolled back** on both sides (every account it references, executables excepted) | the chain reverted it; the replay keeping its effects changes what the next transactions see | `AlreadyExecuted` (305) on the retry of an `execute_transaction` whose CPI had failed on chain |
| 13 | A loader **`Close`** of a buffer the history never created synthesizes that buffer (authority from the instruction, size from the chain lamports), as rule 7 does for `Upgrade` | the buffer was written by transactions that do not call the multisig | `InvalidAccountData` |
| 14 | **Accounts created outside the history.** Some `Transaction` accounts were created by a bare System `CreateAccount` in a transaction that does not call the multisig, then filled by `create_transaction` (in Anchor 0.14, `#[account(init)]` takes an account already created for the program, rent-exempt, with a zero discriminator). `capture.py external` lists the accounts a program instruction receives already funded that no System instruction of the history created, and asks the chain for today's owner and size; those the program owns are created zeroed, with the chain's `preBalances`, at their first appearance | the replay sees only the program's transactions | a panic in `create_transaction` (the account did not exist), then cascades of `AccountNotInitialized` (167) |
| 15 | A buffer synthesized for an `Upgrade` the chain's loader refused (log `Buffer and upgrade authority don't match`) gets another authority, and stays replaceable by a later `Upgrade` | the buffer's authority was fixed outside the history between the refusal and the retry | an upgrade that succeeded here and failed on chain (`IncorrectAuthority`), then `AlreadyExecuted` on the retry |
| 16 | The `Clock` sysvar's `unix_timestamp` is the transaction's block time (the bank's own clock; from Alpenglow's activation, rule 23) | programs that compare times | found on the blind-trial program (commit/reveal deadlines); the multisig never reads it |
| 17 | A top-level instruction of a stubbed program that called the target, or a builtin on one of the target's accounts (stack height 2), is replaced by those direct calls, in order. Writable flags come from the message; an off-curve account that the target does not own signs (the caller's PDA, signed by `invoke_signed`) | the stub makes no call, so the target's state would miss them | blind trial: 85 transactions in which another program (a betting app) calls the target |
| 18 | Lamports credited to the target's accounts from outside are applied on both sides: after a transaction the target did not run in (another program's direct credit), and before each transaction when the chain's `preBalances` exceed the replay's. Never debits: only the target debits its accounts, and every transaction it runs in is in the history | transfers into its vaults that do not mention the program | blind trial: 67 accounts different at the end, then 4, then 0 |
| 19 | **Token programs run.** Token, Token-2022 and the associated-token program are LiteSVM 0.18.2's ELFs, loaded again at the history's first slot (rule 5), instead of stubs; rule 3 still stubs every other program. Only for a corpus whose every record carries token balances (`--token-programs auto`) | the program reads what its token CPIs did: an account it creates through the associated-token program, an amount it moved | protected-reserve with the associated-token program stubbed: `initialize` fails `AccountNotInitialized` (3012) on the reserve account it creates through that program, then every later instruction fails on the missing config (3007): fidelity 3/268 |
| 20 | **Token accounts and mints created outside the history** are synthesized on both sides at their first appearance, when the replay does not hold them. A token account from its `preTokenBalances` entry: mint, owner, amount, token program, lamports from `preBalances`; a Token-2022 associated token account also gets its `ImmutableOwner` extension, as the associated-token program creates it. A mint (an account the corpus's balances name as a mint, existing on chain before the transaction): its decimals, no mint or freeze authority, no extension, and a supply of at least the sum of its accounts the replay holds | wallets' token accounts and mints are created by other programs (a launchpad, wallets) | protected-reserve with stubs only (before rules 19 to 22): `initialize` fails `AccountOwnedByWrongProgram` (3007) on its mint, a pump.fun mint; fidelity 3/268. With the mint but no token accounts: 84 `register_player` fail `IncorrectProgramId` in the wallet's own `TransferChecked`, the 132 `claim` fail 3007 on the player's token account; fidelity 52/268 |
| 21 | **What token balances do not carry**, inferred on synthesized state from the chain's own successful instructions: a mint authority from a `MintTo(Checked)`; a delegate, for what the transaction moves, from a `Transfer(Checked)` or `Burn(Checked)` signed by someone other than the owner; a close authority from a `CloseAccount` signed likewise; wrapped SOL's `is_native` reserve, as lamports − amount | balances give mint, owner and amount only | no miss: protected-reserve's history has no `MintTo`, no delegated transfer, no close and no wrapped SOL (nothing inferred). Written from the token programs' rules; `harness/tests/token_state.rs` checks that the programs honour each inferred field |
| 22 | **Token amounts changed outside the history**: before each transaction, on both sides, every token account of `preTokenBalances` gets the chain's amount and owner, as rule 4 does for lamports; a token account the chain no longer has (no balance, no lamports) is removed. The target's own token accounts, owned by an off-curve address that signs a token CPI of the target (one of its PDAs), are only credited, as rule 18 does: only the target moves tokens out of them | purchases, wallet-to-wallet transfers and deposits do not mention the program | protected-reserve without it: 111 `claim` fail `BackingRequired` (6010), the reserve being funded by transfers that do not mention the program. With the credits but not the other accounts: 2 `claim` fail `HoldingRequired` (6008), 96 transactions miss token balances |
| 23 | **Clock after Alpenglow.** From Alpenglow's activation on mainnet (slot 459 648 000, in LiteSVM's feature table), the `Clock`'s `unix_timestamp` is the block time of the transaction's **parent** block, not of its own (rule 16 before). `capture.py clock` records each later slot's parent and the parent's block time; the replay takes them with `--clock`, else keeps rule 16 and counts the transactions concerned | on chain, every time the program stored after the activation (137) equals the parent block's time; 33 are one second before the block's own | protected-reserve: final state 232/265, 33 accounts one second off in a stored time (`registered_at`, `settled_at`), all written after slot 459 648 000; with the parent's time, 265/265 |
| 24 | **The target's `ProgramData`.** LiteSVM deploys the target with no upgrade authority. Its header (slot, upgrade authority) starts as on chain today (`capture.py programdata`, `--program-data`; the slot only when not after the replay's first slot); each deployment or upgrade of the target in the history (the loader's `DeployWithMaxDataLen` or `Upgrade`, top level or through CPI, e.g. from a Squads vault) then sets the authority and slot it names, on both sides, ELF bytes untouched | a program that checks its own upgrade authority (`program_data.upgrade_authority_address == Some(admin)`, `Account<ProgramData>`) | orrery: `initialize` failed with `NotUpgradeAuthority` (6000), and every later transaction with it: fidelity 1 / 214, 68 / 214 with the rule. The rest: LiteSVM was built without its precompiles, so the 142 `redeem` carrying an Ed25519 instruction failed before reaching the program; the harness now enables them (`litesvm/precompiles`), and with rule 25, 214 / 214 |
| 25 | **Mints no token balance shows.** A Token / Token-2022 mint that a top-level instruction of the target receives, that no System instruction of the history created and that no `pre`/`postTokenBalances` mentions (so rules 20–22 cannot rebuild it) is created at its first appearance with today's data, owner and the chain's `preBalances` lamports (`capture.py external` records it) | a program that reads a mint it never moves tokens of (`set_bond_mint` stores it after `InterfaceAccount<Mint>` checks it) | orrery: `set_bond_mint` failed with `AccountOwnedByWrongProgram` (3007: the replay held the key as a System account): fidelity 213 / 214, final state 29 / 30, then 214 / 214 and 30 / 30 |
| 26 | **Durable nonces.** A transaction whose first instruction is the System program's `AdvanceNonceAccount` finds its nonce account as an initialized nonce, on both sides: when the replay does not hold it so (created or re-authorized outside the history), it becomes `Versions::Current(Initialized)` with the instruction's authority and the transaction's `recentBlockhash` (a durable-nonce transaction carries the stored nonce there) as its nonce, lamports from rule 4. Signatures and blockhashes are not checked (rule 2): the advance is all that runs | a wallet or multisig that signs offline (durable nonce) | ncn-snapshot: 3 transactions (an `init_meta_merkle_proof`, two votes through CPI) failed at instruction 0 with `InvalidAccountData`, before the program ran; with the rule, 0 unexplained misses |
| 27 | **Clock epoch.** After warping to a transaction's slot, the `Clock`'s `epoch` is `slot / 432 000` (mainnet's epochs have been 432 000 slots since genesis) and `leader_schedule_epoch` is `epoch + 1`, on both sides. LiteSVM's warp moves `slot` only, so `epoch` stayed at today's | a program that stores `Clock::get()?.epoch` | ncn-snapshot: final state 539 / 540, one `BallotBox` whose stored `epoch` was today's, not its creation's; with the rule, 540 / 540 |
| 28 | **Calls at any depth.** Rule 17 replaced a stubbed top-level instruction with its direct calls only (stack height 2). The calls that stubbed programs make deeper, to the target or to builtins, are now made too, in order; not those under a call to the target, which the target makes itself | a program reached through a chain of programs (a vault, then a governance program, then the target) | ncn-snapshot: 882 `verify_merkle_proof` at stack height 3 (`jtogvBNH…` → `svmgov` → ncn-snapshot) never ran, counted as `cpi-only`; with the rule they run: A = A 4 473 / 4 473, final state 540 / 540; truth-net, protected-reserve, aquadoge, orrery and phase 1 unchanged |
| 29 | **Earlier versions of the target.** The replay ran today's ELF on the whole history. When the history deploys the target more than once, the transactions before its last deployment ran another version. `capture.py earlier-elf` rebuilds each one from its loader buffer: the buffer's `CreateAccount` gives its size, and its `Write` instructions, applied in order up to the deployment that consumed it, give its bytes. The replay (`--earlier`) runs those transactions on that version, on both sides, without variants or skeleton: they rebuild the state and are counted apart, not compared. At each deployment in the history the next version takes over, before rule 24 sets the header | a program upgraded during its history (a fix shipped after launch) | bootstrap-bond: its first version (deployed at slot 420 180 449; 602 writes, 550 848 bytes) ran 21 transactions before the upgrade at 420 471 288. On today's ELF, 3 `withdraw_bond` of them failed (3012) where they had succeeded, and the state they left drifted: fidelity 146 / 150, token balances 49 / 150, final state 12 / 113. With the rule: 21 / 21 on the first version (fidelity, lamports, token balances), then fidelity 129 / 129, token balances 129 / 129, final state 113 / 113 |
| 30 | **Accounts of other programs.** The programs the target calls are stubs, and the replay held nothing of the accounts they own: an account the target reads was empty. `capture.py others` lists the accounts of other programs that an instruction of the target receives, at the top level or through CPI, with their owner and bytes today (up to 256 KiB), and the programs among them. The replay (`--others`) creates each at its first appearance with lamports, on both sides, unless an instruction it ran gave the account a state; a program the target only receives as an account is a stub too, hence executable. Token accounts and mints keep rules 20 to 22 and 25. The bytes are today's, not those of the time: fidelity says when that matters, and A = B compares two programs that read the same | a program that reads a pool, a config or a feed of another one | the comparison of generated programs with deployed ones: holdnow, fidelity 12 / 14 → 14 / 14; cbob-vault-gov, 1 / 2 → 2 / 2; aggregator-prover, 1 → 9 of 12 transactions reach the handler |

## Results by instruction

| Instruction(s) | Transactions | A = B | Fidelity | CU Lean / deployed, median [min..max] |
|---|---|---|---|---|
| `create_multisig` | 155 | 155 | 155 | 0.20 [0.14..0.28] |
| `create_transaction` | 2 763 | 2 763 | 2 763 | 0.20 [0.15..0.23] |
| `approve` | 2 419 | 2 419 | 2 419 | 0.18 [0.14..0.20] |
| `execute_transaction` | 2 483 | 2 483 | 2 460 (+ 23 explained) | 0.28 [0.19..0.82] |
| `approve` + `execute_transaction` | 16 | 16 | 16 | 0.26 [0.25..0.34] |
| `idl:Create`, `idl:Write` | 2 | 2 | 2 | 0.25, 0.09 |

The `execute_transaction` calls cover several kinds of CPI:

- the multisig's signer PDA upgrading programs through the BPF loader;
- token and associated-token instructions;
- transfers from the PDA.

## What the real traffic found in the port

- **The IDL instructions are part of real traffic.** Anchor generates them, and they do not
  appear in the program's source. 517 and 524 slots after the deployment, the deploying key sent
  `idl:Create` then `idl:Write`. A port without them fails those transactions, so the port
  implements Anchor 0.14's IDL dispatch (`Sol2Lean.Anchor014.idlDispatch`).
- **Bug 1: `idl:Create`.** The CPI buffer for `CreateAccountWithSeed` was laid out by hand, and
  the four 56-byte `AccountInfo` entries were miscounted. The instruction data therefore
  overlapped them, and the runtime read an account key from the wrong bytes (program-id bytes at a
  10-byte offset): `MissingAccount`. Fixed: a 416-byte buffer, with data at offset 312.
- **Bug 2: `idl:Write`.** It copied the buffer onto itself (`memcpy` with `src == dst`, an
  overlap the syscall refuses). Fixed: the copy is skipped when the source is already in place.

Neither bug was reachable from the phase-0 scenarios: they never sent IDL instructions.

**Addendum (phase 2): a third bug, security-relevant, found by the adversarial variants.** In
`idl:Create`, the port built its `CreateAccountWithSeed` CPI with the program id taken from the
account passed in the System program's slot. Rust uses the constant `system_program::ID`, so the
runtime refuses the call (`MissingAccount`) when that account is something else. The port instead
**called whatever program the caller put there, with the IDL base PDA's signature**.

No transaction of the history did this. The phase-2 variant `other-program` (a program account
replaced by another) found it. Fixed in `Sol2Lean.Anchor014.idlCreate`; the port was rebuilt and
replays the history unchanged.

## What the real traffic does not test: mutants

The 16 mutants are in [mutants-serum-multisig.json](mutants-serum-multisig.json). They were run
against the replay of the whole history (7 838 transactions): first the traffic alone, then the
survivors with the phase-1 variants, then those still alive with every variant family of phase 2
(`--variants-all`; `scripts/phase1.sh mutants`). The results are in
[mutants-serum-multisig.result.json](mutants-serum-multisig.result.json) and
[mutants-serum-multisig.variants.result.json](mutants-serum-multisig.variants.result.json). The
mutant ELFs are kept in `phase1/mutants/`.

| Mutant | Traffic | + variants | + all families | Killed by |
|---|---|---|---|---|
| SM1 set_owners: threshold not lowered when the owners shrink | killed | killed | killed | a later `execute` (301) |
| SM2 approve: `owner_set_seqno` not checked | survived | **killed** | killed | `swap` of the transaction (143 vs 141) |
| SM3 execute: no cached-copy write-back | survived | survived | survived | needs a self-approval through CPI (gate 0c's scenario kills it) |
| SM4 execute: signer made read-only (the Anchor 1.x behaviour) | killed | killed | killed | `ReadonlyLamportChange` on CPIs that move the PDA's lamports |
| SM5 execute: signer not made a signer | killed | killed | killed | `MissingRequiredSignature` |
| SM6 create_transaction: proposer's approval not recorded | killed | killed | killed | account data |
| SM7 set_owners: seqno not incremented | killed | killed | killed | account data |
| SM8 create_multisig: rent exemption not checked | survived | **killed** | killed | `underfund` (145 vs the runtime's `InsufficientFundsForRent`) |
| SM9 approve: no bound check on the owner index | survived | survived | survived | **unreachable**: the seqno check rules out approving a transaction older than an owner change |
| SM10 execute: `>` instead of `>=` | killed | killed | killed | `NotEnoughSigners` |
| SM11 change_threshold: no upper bound | survived | survived | **killed** | `cpi-args-ff`: `change_threshold(u64::MAX)` called directly (306 vs ok) |
| SM12 execute: already-executed check removed | killed | killed | killed | a transaction that failed on chain (305), and `replay` |
| SM13 approve: `has_one` not checked | survived | **killed** | killed | `swap` of the transaction |
| SM14 create_multisig: nonce stored as 0 | killed | killed | killed | account data |
| SM15 execute: CPI data one byte short | killed | killed | killed | `InvalidInstructionData` |
| SM16 set_owners_and_change_threshold: threshold not checked | survived | survived | **killed** | `cpi-args-tail-ff`: the threshold argument set to `0xff…` (306 vs ok) |

**Seven times more traffic killed no more mutants.** The first edition of this report ran them on
1 084 transactions: the same 9 by the traffic, the same 12 with the variants. Real traffic checks
the success paths and the shape of the state. On its own it catches none of the defensive checks
the chain never saw fail, however long the history. The phase-1 variants catch the
constraints on accounts. SM11 and SM16 need **arguments** out of range, in instructions no client
calls: the multisig reaches `change_threshold` and `set_owners_and_change_threshold` only through
`execute_transaction`, by a CPI to itself. Phase 2's `cpi-*` families call those instructions
directly and vary their arguments; they kill both. They needed one fix first: the chain's inner
instructions carry no signer flags, so the promoted call had lost the signature of the PDA the
CPI signs for, and every variant stopped at the signer check. The two survivors left are SM9,
unreachable, and SM3, which only a self-approval through CPI exercises.

## Explained gaps

- **Effects of stubbed programs (384 transactions).** Lamport misses on accounts given to the
  Token or associated-token program (accounts created through an ATA, token transfers) or to the
  programs the multisig upgrades. They are by design: the replay does not reproduce other
  programs. A = B is unaffected, since both sides see the same stub.
- **Failures of stubbed programs (23 `execute_transaction`).** The callee failed on chain (Anchor
  errors 2000, 2001, 101, 102, 143, 167, `InvalidAccountData` and program errors 6002 to 6062,
  propagated by the multisig); its stub succeeds. The replay labels them `stub` and rolls them back (rule 12), so
  that the next transactions see the chain's state.
- **Rent collection (2 transactions).** The 2021 runtime charged rent on a rent-paying account.
  Today's runtime does not.

## Token state (rules 19 to 23)

Rules 3 and 4 make the replay blind to SPL tokens: every program but the target is a stub, and an
account the target does not own is only its lamports. That is enough for a program whose state is
its own accounts. Most deployed Anchor programs also hold or move tokens (vaults, staking, escrow,
lockers). Their instructions read token accounts and mints created elsewhere, a wallet's associated
token account or a mint launched on another platform, and the next instruction reads what their
token CPIs did. The blind trial's selection had to exclude them.

The captures now keep the chain's token balances. With them, the replay runs the real token
programs, rebuilds the token state its history does not show (rules 19 to 22,
`harness/src/replay/tokens.rs`), and checks every transaction's token balances against the
chain's. Corpora captured before keep the stubs (`--token-programs auto`). The program they were
validated on also exposed a change of mainnet's clock (rule 23).

### The validation program: protected-reserve

`Aw3675He2MqACz3zkKi2hVEFpSdoYK5H8UG95kRoMD8k`, heatwave-dev/heatwave-protected-reserve @9d13377:

- Anchor 1.1.2; an OtterSec verified build (sha256 `6c0890c4…`, recorded in
  `programs/elf/deployed.json`), deployed at slot 457 190 386 and never upgraded;
- 269 transactions, 2026-10-15 → 2026-10-27, none failed; every signature verifies
  (`capture.py verify`);
- a game's token reserve. `initialize` creates a config and, through the associated-token
  program, the reserve: a Token-2022 account owned by a PDA. `register_player` records a player.
  `claim` checks the player's holding (at least 2 500 tokens), the reserve's backing and daily
  caps, then moves tokens from the reserve to the player and to a fee wallet (two Token-2022
  `TransferChecked` signed by the PDA). The mint is a pump.fun Token-2022 mint with metadata
  extensions; the program inspects its extension list. No oracle, no other program's state.

It was the only one of the eight candidates that met every criterion. The others' histories:
lockedin 14 transactions (and it buys through pump.fun), crytles-lock 24, deposit_gateway 13,
vicecards_vault 5, juice-lock 17, sol-cookie 8 232, dusd_burn 328 (its buybacks swap through
Jupiter and the pump AMM, whose effects a stub cannot give). The repository has no license: its
source, the blind-trial config, the model and the generated `ports/Gen/ProtectedReserve` stay local
(`.gitignore`); the corpus, public chain data, is versioned. To reproduce:

```sh
scripts/blind.sh setup protected-reserve Aw3675He2MqACz3zkKi2hVEFpSdoYK5H8UG95kRoMD8k \
  https://github.com/heatwave-dev/heatwave-protected-reserve 9d133770662a1d0746b3644bd952291eb5089d87 \
  programs/protected-reserve ProtectedReserve
# the corpus is versioned (scripts/setup.sh expands it): the deployed ELF is enough, else
# `scripts/blind.sh capture protected-reserve` captures everything again
python3 -I tools/capture.py elf Aw3675He2MqACz3zkKi2hVEFpSdoYK5H8UG95kRoMD8k programs/elf/v0/protected-reserve.so \
  --expect 6c0890c4b9865d15295b30100e1534f65b29f8a5351d168ffc15f0ba6728b00c
scripts/blind.sh replay protected-reserve     # A = A, fidelity, lamports, token balances, final state
scripts/blind.sh skeleton protected-reserve   # the generated Anchor layer against the history
```

| Check (the deployed ELF against itself, then the skeleton) | Result |
|---|---|
| A = B | **268 / 268** transactions (the deployment skipped); **16 150 / 16 150** variants, every family |
| Fidelity: A reproduces the chain's success or failure | **268 / 268** |
| Lamports moved as on chain | 267 / 268; the miss is OtterSec's verify program creating its PDA (`stub`) |
| **Token balances as on chain** (`postTokenBalances`) | **268 / 268**: 348 transfers, 118 token accounts |
| **Final state: the program's accounts vs mainnet now** | **265 / 265 identical** |
| Generated skeleton (`blind.sh skeleton`): 69 checks, no hole | 268 / 268, 16 150 / 16 150 variants; the 265 that call the program pass validation and reach the handler sentinel; the 3 that do not are compared in full |
| LiteSVM's token programs vs mainnet's (`--token-elf-b`: mainnet's ELFs on side B) | A = B 268 / 268, 16 150 / 16 150 variants |

The skeleton needed four small generic additions to the generator (`owner = …`, an `address`
held by another account, `[u8; N]` seeds, and a fix for `<program>::ID`; phase-2 report, "After
phase 2"). The token constraints the program uses were already generated: `associated_token::…`
with `token_program`, `InterfaceAccount<Mint>` / `<TokenAccount>`, `Interface<TokenInterface>`,
`init` through the associated-token program.

What the rules did: 117 of the 118 token accounts already existed at their first appearance and
were synthesized, with the mint (the reserve is the one account the history creates); 53 wallets'
accounts were set to the chain's amounts 75 times, after purchases or transfers outside the
history; the reserve, owned by the program's `authority` PDA (its one token authority), was
credited by deposits that do not mention the program; nothing was closed outside the history and
nothing had to be inferred (rule 21); 137 transactions ran with their parent block's time (rule
23).

Without each rule, on the same history (the "Found by" column above):

| Without | Fidelity | Token balances | Final state |
|---|---|---|---|
| — (rules 19 to 23) | 268 / 268 | 268 / 268 | 265 / 265 |
| the token programs (stubs, as before) | 3 / 268 | — | 0 accounts created |
| the associated-token program (stubbed) | 3 / 268 | 51 / 268 | 0 accounts created |
| synthesized mints | 3 / 268 | 51 / 268 | 0 accounts created |
| synthesized token accounts | 52 / 268 | 51 / 268 | 16 / 49 |
| the credits to the reserve | 157 / 268 | 52 / 268 | 92 / 154 |
| the sync of the other token accounts | 266 / 268 | 172 / 268 | 260 / 263 |
| the parent block's time (rule 16 only) | 268 / 268 | 268 / 268 | 232 / 265 |

### The token programs

| Program | LiteSVM 0.18.2 runs | Mainnet |
|---|---|---|
| Token | p-token, 100 312 B: LiteSVM loads it because `replace_spl_token_with_p_token` is in its mainnet feature set (spl-token 3.5.0 otherwise) | p-token since slot 419 472 000 (SIMD-0266), 108 600 B: another build |
| Token-2022 | 11.0.0, 615 936 B | redeployed at slot 460 497 271, inside this history: today 611 056 B, another build; the earlier one cannot be fetched |
| Associated token | 1.1.1, 105 032 B | the same ELF (sha256 `e93ab1ff…`) |

The history calls Token-2022 348 times with `TransferChecked` (125 before the redeployment, 223
after), and once each with `GetAccountDataSize`, `InitializeImmutableOwner` and
`InitializeAccount3` (inside the associated-token program's `Create`); the associated-token
program twice (`Create`, `CreateIdempotent`); the classic Token program never. Replayed with
mainnet's current Token and Token-2022 on side B, every transaction and variant is equal to
LiteSVM's (`--token-elf-b`, above). `harness/tests/token_state.rs` checks that the bytes the
replay synthesizes (a mint, a token account, wrapped SOL, a Token-2022 associated token account
with `ImmutableOwner`) are those the programs write themselves, and that the programs honour each
inferred field.

### Remaining gaps

- **Token-2022 extensions are out of scope, except `ImmutableOwner`.** A synthesized mint is the
  82-byte base: protected-reserve's mint carries `MetadataPointer` and `TokenMetadata` on chain,
  and the program only checks that it has no other extension, so it cannot tell. A synthesized
  token account gets `ImmutableOwner` when it is a Token-2022 associated token account, nothing
  else. Extensions that change what an instruction does are not rebuilt: transfer fees, transfer
  hooks, permanent delegate, default account state, CPI guard, required memos, non-transferable,
  pausable, interest-bearing or scaled amounts, confidential transfers. Their state is not in the
  token balances. A history that relies on them will miss, and the token check will show where.
- **Not in the balances, not inferred:** freeze authorities and frozen accounts (synthesized
  accounts are initialized, mints have no freeze authority); a synthesized mint's supply is a
  lower bound (the sum of its accounts the replay holds), not the chain's.
- **Rule 21 has met no history yet.** No transaction of protected-reserve needed it; the
  inferences rest on the token programs' rules and on the tests.
- **Token accounts are checked per transaction, not at the end.** Amounts are reset to the
  chain's before each transaction (rule 22), so a miss cannot carry over, except on the target's
  own token accounts, which are only credited.
- **Other programs still stub.** Token flows through a program the replay stubs (an AMM swap, a
  router) miss: the stub moves nothing, which is why dusd_burn was not chosen.
- **Token-2022's version before slot 460 497 271** (125 of the 348 transfers) is LiteSVM's 11.0.0,
  not the deployment mainnet ran then.
- **The Serum multisig and truth-net corpora have no token balances.** Re-captured with
  `capture.py transactions … --token-balances`, the multisig would run its token and
  associated-token CPIs for real (they are 384 lamport misses labelled `stub` today).

## Limits

- One program, frozen since 2021: an old Anchor (0.14) and a small instruction set.
- Stubbed programs: an `execute_transaction` whose CPI fails on chain inside a callee succeeds
  here. It happened 23 times; each is detected (the chain's logs show the callee failing), and
  rolled back. A failing CPI aborts the whole transaction, so the multisig has no failure path
  of its own to test there.
- Rule 14 uses the accounts' owner and size **today**: an account created outside the history and
  closed since would be missed (none was: every fidelity miss is explained).
- The variants are compared A vs B only: there is no chain truth for them.
- The replay uses today's runtime with context rules, not the 2021 runtime. A rule can hide a
  difference only for accounts the program does not own: their lamports, and, with token
  balances, the token accounts and mints it does not control (rules 20 to 22; its own token
  accounts are only credited).
- The final-state check compares the program's accounts only. Token accounts are checked
  transaction by transaction instead (`postTokenBalances`), when the corpus has token balances;
  the multisig's corpus has none, so its token CPIs still go to stubs. Upgraded programs are
  stubbed.

## Consequences for phase 2

1. **Target the deployed codegen, not today's Anchor.** The program on chain runs Anchor 0.14:
   - its error numbers;
   - its panics on missing `zero` accounts;
   - no `Instruction:` log;
   - `is_writable` kept on the signer in `execute`.

   The generator takes the Anchor version of the deployed ELF as an input, and the expansion of
   that exact version is the specification.
2. **Generate the IDL instructions.** They are in real traffic.
3. **Generate buffer layouts.** Both port bugs were hand-computed offsets in CPI buffers.
4. **Vary the arguments.** Done in phase 2 at the byte level, without the IDL (`args-*`,
   `cpi-args-*`): these are the variants that kill SM11 and SM16.
5. **Run the differential as three layers:** real traffic (chain-truth fidelity), program-agnostic
   variants, and scenarios for structural cases (self-CPI, unreachable states).
