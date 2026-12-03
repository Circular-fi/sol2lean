# Calls the history never made

A program's mainnet history runs only the instructions its users called:

| Program | Instructions | Never in the history |
|---|---|---|
| truth-net | 12 | 1: `create_voter_record` |
| orrery | 16 | 8: `set_params`, `propose_admin`, `accept_admin`, `update_provider`, `attest`, `bond`, `unbond`, `withdraw_bond` |
| ncn-snapshot | 13 | 4: `remove_vote`, `set_tie_breaker`, `reset_ballot_box`, `close_meta_merkle_proof` |

A port can be wrong in those instructions and still match the whole history.

Blind trial 2 covered them with a hand-written scenario per program ([REPORT-2](../blind/REPORT-2.md)).
The scenarios were written by the model that ran the trial, so they are not blind.

`s2l-replay --explore` covers them with no code specific to a program. After the replay, both
sides hold the program's real state. The explorer builds calls to every instruction from what the
pipeline already has:

- **the program's model** (`gen/models/<name>.json`, from `s2l-model`): each instruction's
  accounts with their constraints, and its argument types;
- **the history's calls**: their arguments and accounts, by name;
- **the program's accounts now**: their fields, decoded with the model's types.

Each call runs on both sides from the same state, like a variant. The two sides are compared on
the result, every account and the events, then the call is undone.

## Verdict

**The 7 agent ports of the blind trials match the original on every call the explorer made:
0 divergences.**

| Program | Succeeded | Never-run instructions that succeeded | Calls compared, per port | Divergences |
|---|---|---|---|---|
| truth-net (round 2, run 1) | 8 / 12 | 1 / 1 | 2 691 | 0 |
| orrery (runs 1, 2, 3) | 13 / 16 | 8 / 8 | 2 998 | 0 |
| ncn-snapshot (runs 1, 2, 3) | 11 / 13 | 3 / 4 | 2 317 | 0 |

- Every run also matches the whole history first, as in the trials (254 / 254, 214 / 214,
  4 462 / 4 473 + 11 `cu-budget`).
- The original against itself (`EXPLORE_SELF=1`) makes the same calls, in the same numbers. The
  explorer is deterministic.
- "Calls compared" counts:
  - the explorer's own calls;
  - every variant family on each successful call;
  - the state perturbations.
- Some calls end in a known gap (`rust-heap`: 2 on orrery, 2 on truth-net). They count as
  explained, as in the replay.

**It finds the bugs the history misses.** Four bugs went into an agent port of orrery (run 1).
Each is in an instruction the history never runs:

| Mutant | History | Explorer |
|---|---|---|
| M1: `unbond` refuses to unbond the whole bond (`<=` becomes `<`) | 214 / 214 | 47 divergences: A succeeds, B fails with `InsufficientBond` |
| M2: `withdraw_bond` refuses a withdrawal at the deadline itself | 214 / 214 | 2 divergences: a state perturbation puts the deadline at the clock; B fails with `TooEarly` |
| M3: `accept_admin` leaves the pending admin in place | 214 / 214 | 20 divergences (the config account) |
| M4: `withdraw_bond` leaves the unbonding deadline in place | 214 / 214 | 90 divergences (the provider account) |

`scripts/explore-mutants.sh` reruns it.

## How a call gets through

The original program steers the search. It says why each call failed.

- **A constraint on a named account failed** (`AnchorError caused by account: <name>`).
  - For key constraints, Anchor logs both keys (`Left:` / `Right:`): `seeds`, `has_one`,
    `address`, `token::…`, `associated_token::…` and `require_keys_eq!`.
  - The explorer puts one key in place of the other: the PDA the original derived, or the
    authority an account stores.
  - Without the keys, it tries that account's other candidates first.
  - When the failed account carries a `token::` or `associated_token::` constraint, it first tries
    the token account the model derives from the call's other accounts. That includes the
    associated token account an `init_if_needed` creates (orrery's `close_channel`).
- **A CPI needed an account the call did not pass** (`Instruction references an unknown account
  <key>`), such as the associated token account that an `init_if_needed` creates. The explorer
  passes that key in place of the account to create.
- **The handler failed** (`AnchorError thrown in <file>:<line>`, or a program error code). This
  means validation passed.
  - The search then changes one thing at a time: an account, a signer, an argument or the clock.
  - It keeps a change when the call gets deeper: a later account in validation, a later line in
    the handler, success. Otherwise it keeps it when the call ends somewhere new.

What it tries, in order:

- **Calls from the history**, whole, the most recent first. After that come accounts and values of
  the same name, then of the same type, then defaults (0, 1, the maximum, …).
- **Any key the program's accounts hold, as a signer.** The replay does not verify signatures, so
  the explorer can act as the program's real admins and operators.
- **The clock** at each timestamp the state holds and one second later, which tests both sides of
  a deadline, and just after each slot it holds.
- **A token account it makes**, when a `token::` or `associated_token::` constraint asks for a mint
  and owner that no account of the state has. It gets a large balance and is made on both sides
  alike. Orrery's bonds need it: nobody ever held the bond mint on mainnet.
- **Lamports** for the wallets that pay for an `init`.

Each successful call then runs:

- with every variant family (`variants.rs`);
- with the program's accounts perturbed, one integer or bool field at a time (0, 1, the maximum,
  ±1).

It is then committed on both sides. Each instruction commits up to three successful calls per
round. The next instruction and the next round start from the state those calls made. For
example, a ballot box that `init_ballot_box` creates is open for `cast_vote`, then for
`set_tie_breaker` once its deadline passes.

The defaults are 2 rounds and at most 150 calls per instruction and round. The whole exploration
takes a few seconds after the replay.

## What it does not reach

These instructions did not succeed. The deepest point each one reached is in the run's table.

- **One-time instructions already done on mainnet.** The account already exists and the call
  fails, as it would on chain: `initialize` and `set_bond_mint` (orrery), `init_program_config`
  (ncn-snapshot).
- **orrery `redeem`.** The search reaches its handler with the history's vouchers. Those stop at
  `NothingToRedeem`, because each one is already redeemed. A new one needs a total above the
  channel's, signed with Ed25519 by the channel's session key. No account, argument or log holds
  that signature.
- **ncn-snapshot `reset_ballot_box`.** It needs a ballot box whose 64 tallies are full without
  consensus, which takes 64 operators voting 64 different ballots.
- **truth-net**: four instructions, each stopping at a different point.
  - `reveal_vote` and `reclaim_commit_or_loser_rent` stop at an account that does not exist
    (`AccountNotInitialized`).
  - `delete_expired_question` stops at its vault.
  - `claim_reward` reaches its handler and stops at `NoEligibleVoters`. A reward needs revealed
    votes, so the reveals come first.

The hand-written scenarios still reach `redeem` (orrery, 98 steps) and `reset_ballot_box`
(ncn-snapshot, 152 steps).

## Limits

- **There is no chain truth for these calls, only A = B.** A port that fails the same way as the
  original passes.
- **Coverage is what the search reaches.** The report gives, for each instruction:
  - the calls made;
  - the rounds in which one succeeded;
  - how far the deepest call got.
- **Some state is the explorer's own.** Wallet lamports and token accounts are its perturbations,
  made on both sides alike, and reported (`wallets funded`, `token accounts made`).
- **The account names and `Left:` / `Right:` lines need Anchor 0.2x or later.** On Anchor 0.14
  (the Serum multisig of phase 1), the search would only try candidates. It has not been run there.
- **The explorer is not part of the agents' gate (`check.sh`) or of CI.** The blind trials'
  protocol stays as published.

## Reproduce

```sh
scripts/blind.sh explore <name>          # the port (ports/Gen/<Module>/Handlers.lean) vs the original
EXPLORE_SELF=1 scripts/blind.sh explore <name>    # the original on both sides
EXPLORE_ROUNDS=3 EXPLORE_BUDGET=300 scripts/blind.sh explore <name>
S2L_EXPLORE_DEBUG=<instruction>|'*' S2L_EXPLORE_DEBUG_LOGS=1 …     # every call, with the original's logs
scripts/explore-mutants.sh               # the four mutants of orrery run 1
```

For orrery and ncn-snapshot, the versioned `Handlers.lean` is the generator's template, and the
ports are `docs/blind/<name>/Handlers-run<i>.lean`. Copy one into `ports/Gen/<Module>/` first, as
`blind.sh check` needs too. The report is written to `docs/blind/<name>/explore.json`, which git
ignores.

Code: [`harness/src/explore.rs`](../../harness/src/explore.rs).
