# Circular Replay backend: recent transactions on their exact mainnet state

The default backend (`s2l-replay`, phase 1) rebuilds a program's state from its whole mainnet
history. It needs the complete history since deployment and 23 replay-context rules for what the
history does not show (clock, rent, token state, other programs' accounts), and it stubs every
program it cannot rebuild.

The Circular backend (`s2l-circular`) takes the opposite trade-off. For each recent transaction,
[Circular Replay](https://docs.circular.fi/v2/replay) gives:

- the state of every account the transaction loaded, before and after it;
- the slot's sysvars;
- the bytecode of every program it called.

Each transaction then runs on the exact state it ran against. It needs no history and no rule,
and every program runs as deployed. The price: only the last ~1.5 million slots (about 7 days)
can be queried, each transaction costs 25 000 credits, and the data comes from a third party.
`tools/circular.py verify` therefore checks it against the chain (below).

| | history (`s2l-replay`, default) | Circular (`s2l-circular`, optional) |
|---|---|---|
| Transactions | the whole history | the recent ones (≈7 days) |
| State | rebuilt from the history, replay-context rules | recorded, exact, before and after each transaction |
| Other programs | stubbed (Token, Token-2022 and associated-token run for real) | all run as deployed then |
| Final-state check | the program's accounts now, against a fresh snapshot | after every transaction, every loaded account |
| Cost | an RPC (free with the public endpoint, slow) | `CIRCULAR_API_KEY`, 25 000 credits per transaction, cached |

## How it works

1. **Fetch.** `tools/circular.py fetch <program> <dir> --recent N` lists the program's most recent
   signatures inside the queryable window from the RPC. For each one it writes:
   - `<sig>.replay.json.gz`, Circular's snapshot (`GET /v2/replay/tx/:sig?program_details=true`);
   - `<sig>.tx.json`, the signed transaction and its chain record, read from the RPC.

   Fetched signatures are cached. The command prints the cost first and refuses more than 50 new
   transactions without `--yes`. The key is read from the environment and sent only to
   `pro.circular.fi`.
2. **Verify** (free). `tools/circular.py verify <dir> --elf <deployed.so> --program <id>` checks
   each snapshot against sources independent of Circular:
   - every Ed25519 signature of the transaction;
   - the lamports the RPC records before and after it for every loaded account;
   - the token balances (mint, owner, amount);
   - the slot;
   - the clock: since Alpenglow, the parent block's time (phase-1 report, rule 23);
   - the program's bytecode, against the deployed ELF's recorded hash
     (`programs/elf/deployed.json`).

   `scripts/blind.sh circular` stops if any check fails.
3. **Differential.** `s2l-circular` loads each snapshot with Circular's own library
   ([circular-replay-api-usage](https://github.com/Circular-fi/circular-replay-api-usage), pinned
   by commit, MIT OR Apache-2.0) into two LiteSVMs:
   - A runs the snapshot's bytecode;
   - B is the same state with the port's ELF.

   The library's loader sets up the state, sysvars, address lookup tables and programs.
   `REPLAY_PROGRAMS_DIR` replaces the programs LiteSVM bundles (Token, Token-2022, Memo, Stake)
   with mainnet's builds. For each transaction:
   - **A = B**: result, every loaded account, events;
   - **fidelity**: A ends as the chain did, with the same result and the post state Circular
     recorded for every loaded account (lamports, owner, data). An account the transaction closed
     counts as gone on both sides: Circular records it with 0 lamports, LiteSVM drops it;
   - **variants**: the program-agnostic families of `variants.rs`, from the exact pre-state;
   - **skeleton** mode: B is the generated Anchor layer with its handlers replaced by a sentinel,
     judged as in phase 2.

## Validation: a lending protocol

The target was the lending protocol `LendVMybdnkGL9yX9VFJamrtCSzL3izpUoB9JDhSU6M`
(FDR-3/lending_protocol @1f2386a, Anchor 1.1.2, 27 instructions). It is an OtterSec verified
build, and the hash is recorded in `deployed.json`. The repository has no license, so its source,
model, generated port, deployed ELF and per-transaction results stay local, like truth-net's.

Its 76 most recent transactions ran from slot 474 717 435 to slot 476 040 005, between 27 November
and 1 December 2026. 13 of them failed on chain. By instruction:

| Instruction | Transactions |
|---|---|
| `create_temp_oracle_price_data` | 30 |
| `refresh_user_health_chunk_and_token_reserves` + `borrow_tokens` | 23 |
| `close_temp_oracle_price_data` | 15 |
| `refresh_user_health_chunk_and_token_reserves` | 4 |
| `deposit_tokens` | 2 |
| `refresh_user_health_chunk_and_token_reserves` + `withdraw_tokens` | 1 |
| `update_current_statement_month_and_year` | 1 |

48 of them also call Lighthouse (`L2TExMF…`, a wallet assertion program), which runs as deployed.
The history backend would have stubbed it.

| Check | Result |
|---|---|
| `verify`: signatures, lamports before/after, token balances, slot and clock, bytecode | 76/76 on each |
| Deployed ELF against itself (A = A) | 76/76 equal |
| Fidelity: result as on chain, post state of every loaded account as recorded | 76/76 and 76/76 |
| Variants, A = A | 8 380 in 25 families, all equal; CU ratio 1.00 |
| Generated skeleton against the deployed ELF | 76/76 equal, all 76 reaching their handler |
| Variants, skeleton | 8 380, all equal; no divergence, no known gap |

### What the program needed

The program used Rust and Anchor patterns none of the earlier targets had. These fixes are in
the generator and the harness, so they apply to both backends. Phase 2's seven programs
regenerate byte for byte, and the truth-net, protected-reserve and Aquadoge skeletons give the
same numbers as before.

- **Module-qualified types** (`Structs::TokenReserve`): paths are stripped to the type name.
- **`size_of::<T>()` in `space`**: computed with Rust's layout rules:
  - `repr(Rust)`: the sum of the field sizes, rounded up to the largest alignment;
  - `zero_copy`: `repr(C)`;
  - `Option` niches;
  - `Vec`/`String`: 24 bytes;
  - `u128` aligned to 8 on sBPF.

  The 9 account types sized this way match their accounts' lengths on chain.
- **`to_le_bytes()` in seeds**: as wide as the integer's type. A `u8` index written as 8 bytes
  gave `ConstraintSeeds` on every refresh.
- **`.len()` of a `Vec` field** of an instruction argument, in constraints.
- **The skeleton's verdict**: some account errors are raised by the handler, not by the
  validation. The handlers deserialize remaining accounts themselves (`T::try_deserialize`).
  Anchor's validation names the *field* of every error it raises
  (`caused by account: lending_user_account`). The handler's `try_deserialize` names the account
  *type* (`caused by account: TokenReserve`), or no account at all. Such errors count as
  reaching the handler.

## Cost

The validation fetched 76 snapshots, about 1.9 million credits. Only 5 had been asked for: the
first version of `fetch` let whole pages of signatures through. It now stops at `--recent N`,
prints the cost before fetching, and asks for `--yes` above 50 new transactions. Re-running any
mode on cached snapshots costs nothing.

## Limits

- Only the window Circular indexes (`circular.py status`): about 7 days.
- A program upgraded inside the window: `verify` refuses the snapshots whose bytecode is not the
  deployed ELF. Pass the signatures from after the upgrade (`fetch --signatures`).
- What `verify` cannot check: the data of accounts other than token accounts. That data comes
  from Circular alone. A wrong pre-state would still have to lead the deployed ELF to exactly the
  post state Circular recorded, and to the RPC's balances and result, on every transaction.
- `check` mode (a complete port as B) shares skeleton mode's code path, but has not run on this
  program: nobody wrote its handlers.
- Programs that read oracles or AMM pools are within reach by construction, since their state is
  exact, but none has been validated yet.

## Reproduce

```sh
export CIRCULAR_API_KEY=…   # a Circular Pro key with Replay access
scripts/blind.sh setup lending-protocol LendVMybdnkGL9yX9VFJamrtCSzL3izpUoB9JDhSU6M \
  https://github.com/FDR-3/lending_protocol 1f2386a35c6516858671788f8dcbfe867db937db \
  programs/lending_protocol LendingProtocol
scripts/blind.sh circular lending-protocol replay 76     # deployed ELF against itself (A = A)
scripts/blind.sh circular lending-protocol skeleton 76   # the generated Anchor layer
# or, for any program: ./sol2lean port <program id> --backend circular --recent N
```

The 76 most recent transactions differ from day to day, and older ones leave the window. To
fetch the same set as this report, the snapshots must still be in the window: pass their
signatures with `circular.py fetch --signatures`.
