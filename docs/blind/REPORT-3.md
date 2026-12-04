# Blind trial 3 — walien-pool

Trials 1 and 2 ([REPORT.md](REPORT.md), [REPORT-2.md](REPORT-2.md)) ported three deployed programs
blind. All nine runs passed, but each program's history ran only part of it. This trial takes a
harder program: a token sale priced by Orca Whirlpools' swap math, with 256-bit arithmetic,
Token-2022, and three instructions that close accounts in their handler. Its history runs 4 of its
12 instructions.

The protocol is unchanged:

- the only oracle is the program's own mainnet history, replayed with adversarial variants;
- three agents, each in an isolated workspace, write `Handlers.lean` and nothing else;
- one gate, `./check.sh`, which the agents run themselves;
- an independent re-check in a fresh workspace, then the final state of every account the program
  owns, compared with mainnet today.

This trial also tests the explorer ([docs/explore/REPORT.md](../explore/REPORT.md)) blind. Its
code was frozen at commit `7ebdc52` before this project looked at the program.

## Verdict

**3 / 3 agent runs produced a program equal to the deployed one on the whole history.** Runs 1
and 3 passed on their first gate run, run 2 on its fourth, after three compile errors. Each run:

- matches the original on 731 / 738 transactions and 28 070 / 28 070 variants. The other 7
  transactions are the documented `cu-budget` gap;
- passed the independent re-check in a fresh workspace;
- leaves the 1 272 accounts the program owns identical to mainnet today.

The history runs `buy` 721 times, and `initialize`, `set_sale_activity` and
`transfer_admin_authority` once each. The other 8 instructions never run in it, the gate does not
check them, and they include the three that pay out: `claim`, `withdraw_usdc` and
`rollback_position`.

- **A bug got through the gate.** Run 1's first passing version would have failed every
  successful `claim`, `withdraw_usdc` and `rollback_position`. The agent found it by reading the
  compiler, before handing back.
- **The frozen explorer reaches 1 of the 8** (`quote`) and does not see that bug. Each final port
  matches the original on its 2 389 calls.
- **The explorer improved on this program (v2), so not blind, reaches all 8.** Each final port
  matches the original on its 2 859 calls. On run 1's first version it finds the bug:
  43 divergences, on `withdraw_usdc`.
- **The bug came from a gap in the generated code.** Anchor's `exit` skips an account the handler
  closed, and the generated `exit` did not. All three agents found the gap from the Anchor source.
  It is now fixed.

## The program

| | walien-pool |
|---|---|
| Program | `HEBAUSMDyqBGbEr74ywsctAJJYiJpWarNWgRCyGgkffN` |
| Source | [alien-id/market-sol-contract](https://github.com/alien-id/market-sol-contract) @ `3c453b4`, MIT, with a module taken from Orca Whirlpools ([licence](#licence)) |
| Anchor | 0.32.1 (profile 0.32) |
| Instructions | 12 |
| Deployed ELF | 531 656 B |
| History | 739 transactions, 2026-01-15 → 2026-12-01 |

It was the third of the three candidates that trial 2's selection kept (REPORT-2, "The programs"),
held back as a harder target. The deployed ELF's hash equals OtterSec's verified build of the
commit above.

It sells the WALIEN token for USDC:

- **`buy`.** The price follows one range of a concentrated-liquidity curve. `initialize` sets the
  starting price, the range's upper tick, its liquidity and a fee. `buy` runs Whirlpools' swap step
  (`compute_swap`, exact input) from the current price, against a USDC cap.
- **Positions.** Each purchase is a position (`UserPosition`, a PDA by purchase index) and adds to
  the buyer's `UserSummary`.
- **`claim`.** Once the admin turns claims on, a buyer claims a position. The WALIEN, a Token-2022
  mint, goes to the buyer's associated token account, which `claim` creates if needed.
- **Refunds.** Before that, a buyer can take their USDC back (`withdraw_usdc`), and the admin can
  refund a position (`rollback_position`).
- **Closing.** `claim`, `withdraw_usdc` and `rollback_position` each close the position, and the
  summary once it is empty.
- **Admin.** The other instructions are:
  - `set_walien` (the WALIEN mint, 9 decimals);
  - `deposit_walien` and `withdraw_walien`;
  - the sale and claim switches;
  - `transfer_admin_authority`.

  `quote` returns, as return data, how much WALIEN an amount of USDC buys.

### Licence

The repository is MIT. Its `orca_math` module (bit, tick, token, swap and 256-bit math) is taken
from Orca Whirlpools at `8efab65`, a commit of 2025-12-04 (`orca_math/README.md`). Since
2025-02-27, Whirlpools' code is under the Orca License. That licence allows non-commercial use only
and asks for written consent otherwise.

Three things derive from that code:

- the deployed ELF;
- the program's model, which holds `orca_math`'s functions;
- the agents' handlers, which translate them.

Until that is settled, walien-pool is treated like the trials' unlicensed targets (NOTICE). Its
source, deployed ELF, model, generated code, the agents' handlers and `docs/blind/walien-pool/`
stay local. Versioned are this report and the mainnet capture (`phase1/corpus/walien-pool-*`,
public chain data).

## What the toolchain needed first

### The replay

Nothing new. A = A gives:

- 738 / 738 transactions (one more is the program's deployment);
- 28 070 / 28 070 variants;
- fidelity 738 / 738;
- final state 1 272 / 1 272.

Seven spam transactions call 31 programs, this one among them, with short data under a small
compute budget. They are the same kind as ncn-snapshot's, the `cu-budget` gap documented in
trial 2.

### The generator

The generator refused four constructs of this program. None of the changes was a silent error, as
five were in trial 2.

| Change | Effect on the programs generated before |
|---|---|
| `Sysvar<Rent>`: the sysvar's key, and 17 bytes of data (`AccountSysvarMismatch`) | identical |
| `size_of::<Self>()` in an associated constant (`UserPosition::SIZE`): the type's in-memory size on sBPF, where `u128` is aligned to 8 | identical |
| `init` of a token account with `token::mint`, `token::authority`, `token::token_program`, Anchor 0.30–0.32. The size comes from the mint's extensions (the account extensions Token-2022 requires). The account is created, or topped up, allocated and assigned, then `InitializeAccount3` runs | identical |
| A type imported under another name (`use … as Token2022TokenAccount`): `s2l-model` resolves each alias over the whole crate | identical |

The 11 programs generated before, and the agent ports of trials 1 and 2, compile to byte-identical
ELFs after these changes.

### The skeleton

The generated skeleton (237 checks, 0 holes, 61 960 B) passes the whole history:

- 731 / 738 transactions, plus the 7 `cu-budget` ones;
- 28 070 / 28 070 variants.

In 724 transactions it reaches its handler sentinel. In 14 it stops in validation, as the original
does.

## The agents

| Run | Gate runs | Agent time / tokens | Handler lines | CU / original, median | ELF |
|---|---|---|---|---|---|
| 1 | **1**, then 1 more after a fix ([below](#run-1s-first-version)) | 20.7 min / 328 k | 674 | 0.94 | 90 632 B |
| 2 | 4 (3 compile errors) | 15.6 min / 302 k | 781 | 0.91 | 89 584 B |
| 3 | **1** | 13.7 min / 275 k | 716 | 0.84 | 89 248 B |

Each run:

- matches the original on 731 / 738 transactions (plus 7 `cu-budget`) and 28 070 / 28 070
  variants;
- passed the independent re-check in a fresh workspace, with only `Handlers.lean` changed;
- leaves the 1 272 accounts the program owns identical to mainnet today.

From their reports, the hard parts were:

- **Whirlpools' math.** `buy`, `quote` and `initialize` need:
  - 128 × 128 → 256-bit products and 256-bit divisions (`U256Muldiv`), which the library lacks.
    Each agent wrote them:
    - run 1, an exact floor division, checked against a Python model of the Rust algorithm on
      300 000 random inputs. It noted that the two differ where the Rust panics
      ([Limits](#limits));
    - run 2, a long division aligned on the numerator's bit length;
    - run 3, four-limb helpers;
  - tick-to-price conversion over 36 constants. Run 1 cross-checked them against the Rust source
    with a script;
  - price-to-tick conversion, in signed 128-bit steps over two 64-bit words.

  Each agent kept the Rust's error codes and panics on every path.
- **Accounts closed in the handler.** `claim`, `withdraw_usdc` and `rollback_position` call
  `.close()` in their body. Anchor's `exit` then skips the closed account. The generated `exit`
  serialized it anyway and would fail with `AccountDidNotSerialize`. All three agents worked around
  it the same way: after the close, they point the account's context cell at a dummy account in
  `heapUser`, so the generated `exit` writes there.
- **`claim`'s check of the buyer's token account.** It calls Token-2022's
  `StateWithExtensions::unpack`, which the agents reproduced in spl's order.

### Run 1's first version

Run 1's first gate run passed with a version that ended the three closing handlers with:

1. its own `exit`, which skips closed accounts;
2. then `SolanaM.fail 0`, to keep the generated `exit` from running.

In Lean, `fail 0` takes the error path. But lean-svm compiles an error to `return code`, and 0 is
success: the helper returns normally, and the generated `exit` runs anyway. It then fails with
`AccountDidNotSerialize` (3004) on the closed account. So every successful `claim`,
`withdraw_usdc` and `rollback_position` would have failed. The history has none of them, so the
gate passed.

The agent then read lean-svm's lowering (`Compiler/Lower.lean`), saw the problem, fixed it and ran
the gate again. The version was rebuilt from the agent's transcript: its one `Write` of
`Handlers.lean` before its first gate run. It is kept locally, with the other handlers.

## Beyond the history: the explorer

The explorer's code was frozen at `7ebdc52` before this project looked at walien-pool. On walien's
original against itself, it reached only 4 of the 12 instructions. While the agents worked, it was
improved on that same run, without looking at any port (v2). Once the agents were done, both
versions ran on each port.

| | Frozen explorer (`7ebdc52`) | v2 |
|---|---|---|
| Instructions that succeeded | 4 / 12 | 11 / 12 |
| Of the 8 the history never runs | 1 (`quote`) | 8 |
| Calls compared, per port | 2 389 | 2 859 |
| Divergences, each final port | 0 | 0 |
| Divergences, run 1's first version | 0 | 43 |

The 12th instruction is `initialize`, which mainnet already ran: the account exists, and the call
fails on both sides.

v2 has no code specific to walien-pool. It changes four things:

- **The depth of an account error.** Anchor deserializes every account before it checks any
  constraint. A constraint error on the first account therefore goes deeper than a
  deserialization error on the last one.
- **Values the program's accounts hold.** Their keys are tried as signers and unchecked accounts,
  their integers as arguments, for example a position's index.
- **Token-2022 mints it makes.** It makes one, with 0 to 9 decimals, when an instruction takes the
  Token-2022 program and the state holds no Token-2022 mint.
- **Unknown accounts a CPI needs.** It also tries them in unchecked account fields.

On the earlier programs, v2 reaches all 12 of truth-net's instructions (8 before). The other
programs keep their coverage, every port still matches, and the mutants are still found
([docs/explore/REPORT.md](../explore/REPORT.md)).

On run 1's first version, v2's `withdraw_usdc` succeeds on the original. The port fails with
`AccountDidNotSerialize` (3004). That is 43 divergences:

- the call;
- 41 of its 49 state perturbations;
- the commit.

After the commit, the two sides no longer hold the same state. The explorer compares no further
call that reads a diverged account, so it stops there.

This is the trial's measure of the explorer: frozen, it misses the bug the gate missed. Improved
on this program, so no longer blind, it finds it.

## After the trial

### `exit` skips closed accounts

From Anchor 0.27, `Account::exit` and `AccountLoader::exit` serialize only an account that is not
closed. Closed means owned by the System program with no data (`common::is_closed`). Anchor 0.14
always serializes. The generated `exit<Ix>` now does the same, for the profiles 0.29, 0.32 and 1.2:

```lean
let a2 ← loadU64 ctx 48
if !(← anchorIsClosed a2) then UserPosition.exit a2 (ctx + 248)
```

With it, run 1's first approach works without a workaround. The first version, with its own exit
and `fail 0` removed, matches the original on all 2 859 calls of v2, 11 / 12 instructions.

Anchor 1.x has one more case that is not modeled: an account whose owner changed without being
closed (`exit_unowned`, which compares instead of writing).

### Token-2022 accounts: the base before the type byte

`InterfaceAccount<Mint>` and `InterfaceAccount<TokenAccount>` read Token-2022's account-type byte
before the base fields. `StateWithExtensions::unpack` reads it after them. Take an account of zeros
owned by Token-2022 and longer than its base. It is `UninitializedAccount` on chain, but the
library said `InvalidAccountData`. All three agents reported it. The library now follows spl's
order: length, base, then type byte. The mint's zero padding and the TLV area's minimum length
are still not checked. Only Token-2022 writes those bytes, after it has initialized the base.

### The brief

- `SolanaM.fail 0` is success once compiled. Never fail with 0.
- A handler that returns a value sets the return data itself (`setReturnData`). Anchor does it
  after the handler, before `exit`.
- A handler that closes an account calls `anchorClosePanic` / `anchorClose`, and needs nothing
  else.
- New pitfalls:
  - `calc` is a keyword;
  - mixed `Ptr` and numeral arithmetic needs a type annotation;
  - lean-svm refuses `~~~`.
- There is no 256-bit type.
- The library's API lists each definition under its namespace (`F64.mulHi`, `A014.chkMut`).

### Regression

Every check of the project was re-run on the fixed generator and library, with the same results:

| Check | Results |
|---|---|
| Phases 0 and 2, the Anchor 0.29 profile | identical, step for step |
| Phase 1 (the Serum multisig) | 7 838 / 7 838 |
| The skeletons of the seven blind targets | identical. lending-protocol, on its 76 cached Circular snapshots: 76 / 76, 8 380 / 8 380 variants |
| The versioned agent ports of trials 1 and 2 (truth-net round 2's run 1, orrery's and ncn-snapshot's three runs), and walien-pool's three | the same history, variants and final state. With the v2 explorer: the same calls, 0 divergences |
| The explorer's mutants | still found: orrery's M1 to M4, the multisig's SM2, SM8, SM11, SM13 and SM16 |

The ELFs change only where the fixes apply:

- **Byte-identical:**
  - the Anchor 0.14 program (the multisig's generated port and its skeleton);
  - the hand ports, except escrow's, which uses the Token-2022 checks;
  - 4 other skeletons: favorites, multisig, realloc and token-swap.
- **Changed:** every other generated program, the ports built on them, and the 10 other
  skeletons.

## What the agents reported missing

| Gap | Runs | Status |
|---|---|---|
| The generated `exit` serializes an account the handler closed | 1, 2, 3 | fixed in the generator (above) |
| `chkIfaceTokenAccount` / `chkIfaceMint` read the type byte before the base | 1, 2, 3 | fixed in the library (above) |
| `SolanaM.fail 0`: an error in Lean, success once compiled. lean-svm's `SvmStep` says codes are nonzero, but nothing checks it | 1 | brief. To propose upstream: a compile-time check |
| A `Result<u64>` handler must set its return data. The generated `exit` does not | 1 | brief |
| `mulHi` and `clz` are in `Sol2Lean.F64`; the brief listed them without it | 1, 3 | fixed: the brief's API carries namespaces |
| No 128 × 128 → 256-bit product, no 256-bit division | 1, 2, 3 | fixed before trial 4: `Sol2Lean.U256` ([REPORT-4](REPORT-4.md)) |
| `calc` keyword, `Ptr` / numeral elaboration, `~~~` refused | 2 | brief |
| `div128` always runs 128 steps | 3 | fixed before trial 4: `Sol2Lean.U256`'s `div128` runs Knuth's algorithm D ([REPORT-4](REPORT-4.md)) |

## Limits

- **The gate covers 4 of the 12 instructions.** Only the explorer checks the other 8, and the
  version of it that reaches them (v2) was improved on this program's original.
- **There is no chain truth for those calls, only A = B.** A port that fails the same way as the
  original passes.
- **The bug in run 1's first version was caught by the agent, not by the protocol.** The gate
  passed it. The explorer finds it only in its v2.
- **The ports' 256-bit division is not the original's.** The program's copy of Whirlpools predates
  Orca's fix `4aac511` (2026-10-06). In `U256Muldiv::div`, when the dividend fills four words and
  the top step must add the divisor back, the Rust reads a fifth word and panics. The ports divide
  exactly, so they would not panic. No random test reaches that case: run 1 put it at about 2⁻⁶⁴.
  Analysis shows that `buy` and `quote` cannot reach it, whatever the configuration:
  - their only 256-bit division is in `try_get_amount_delta_a`, and its dividend is
    (L × Δ√P) · 2⁶⁴;
  - `compute_swap` keeps L × Δ√P below 2¹²⁸ on both branches. A full step to the target needs the
    u128 product in `try_get_amount_delta_b` to succeed. A partial step has
    Δ√P = ⌊amount · 2⁶⁴ / L⌋;
  - so the dividend has at most three words. With the deployed configuration, it stays below 2¹⁷⁵.

  A Python model of the old and fixed division reproduces the panic on a constructed four-word
  input. Over 400 000 random configurations that `initialize` accepts, and 100 000 amounts on the
  deployed configuration, it never saw a four-word dividend. The model translates Whirlpools' code,
  so it stays local (`docs/blind/walien-pool/orca-div/`).
- **Licence.** The ports translate Whirlpools' math, so they stay local until the Orca License
  question is settled ([above](#licence)).
- **Blindness.** Nothing in this project had touched this program. Its repository is public, and
  Whirlpools' math is widely published, so the model may have seen both.
- **Compute cost is not equivalence.** The ports use 84 % to 94 % of the original's compute units
  (medians).
- **One operator.** One session ran the whole trial, and also improved the explorer.

## Reproduce

```sh
source scripts/env.sh
scripts/blind.sh setup walien-pool HEBAUSMDyqBGbEr74ywsctAJJYiJpWarNWgRCyGgkffN \
  https://github.com/alien-id/market-sol-contract 3c453b4b2ee076e4c2ed78103df049006071e474 \
  programs/walien-pool WalienPool
scripts/blind.sh capture walien-pool   # or: scripts/setup.sh expands the versioned capture
scripts/blind.sh replay walien-pool
scripts/blind.sh skeleton walien-pool
scripts/blind.sh prepare walien-pool 3 # then one agent per workspace
scripts/blind.sh evaluate walien-pool 3
EXPLORE_SELF=1 scripts/blind.sh explore walien-pool   # the original against itself
```

The explorer on a port: copy its `Handlers.lean` into `ports/Gen/WalienPool/`, then
`scripts/blind.sh explore walien-pool`. The frozen explorer is `harness/` at `7ebdc52`.
