# Calls the history never made

A program's mainnet history runs only the instructions its users called:

| Program | Instructions | Never in the history |
|---|---|---|
| truth-net | 12 | 1: `create_voter_record` |
| orrery | 16 | 8: `set_params`, `propose_admin`, `accept_admin`, `update_provider`, `attest`, `bond`, `unbond`, `withdraw_bond` |
| ncn-snapshot | 13 | 4: `remove_vote`, `set_tie_breaker`, `reset_ballot_box`, `close_meta_merkle_proof` |
| walien-pool | 12 | 8: `set_walien`, `deposit_walien`, `set_claim_activity`, `quote`, `claim`, `withdraw_usdc`, `rollback_position`, `withdraw_walien` |
| bootstrap-bond | 10 | 2: `set_pause`, `claim_rewards`. `initialize_config` ran only on the program's first version, which the replay does not compare |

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

**The 13 agent ports of the blind trials, and the hand port of phase 1, match the original on every
call the explorer made: 0 divergences.**

| Program | Succeeded | Never-run instructions that succeeded | Calls compared, per port | Divergences |
|---|---|---|---|---|
| truth-net (round 2, run 1) | 12 / 12 | 1 / 1 | 3 246 | 0 |
| orrery (runs 1, 2, 3) | 13 / 16 | 8 / 8 | 3 228 | 0 |
| ncn-snapshot (runs 1, 2, 3) | 11 / 13 | 3 / 4 | 2 629 | 0 |
| walien-pool (trial 3, runs 1, 2, 3) | 11 / 12 | 8 / 8 | 2 859 | 0 |
| bootstrap-bond (trial 4, runs 1, 2, 3; blind) | 4 / 10 | 1 / 2 | 2 169 | 0 |
| Serum multisig (phase 1, Anchor 0.14) | 7 / 7 | none: its history runs all 7 | 1 266 | 0 |

- Every run also matches the whole history first, as in the trials (254 / 254, 214 / 214,
  4 462 / 4 473 + 11 `cu-budget`, 731 / 738 + 7 `cu-budget`, 117 / 129 + 12 `cu-budget`,
  7 838 / 7 838).
- The original against itself (`EXPLORE_SELF=1`) makes the same calls, in the same numbers. The
  explorer is deterministic.
- "Calls compared" counts:
  - the explorer's own calls;
  - every variant family on each successful call;
  - the state perturbations.
- Some calls end in a known gap (`rust-heap`: 2 on orrery, 6 on truth-net). They count as
  explained, as in the replay.
- These are the numbers of the explorer's second version (v2), frozen since trial 4. The first,
  frozen before trial 3:
  - reached 8 of truth-net's 12 instructions and 4 of walien-pool's 12;
  - compared 2 693, 3 001, 2 317, 2 389 and 1 243 calls per port, in the table's order.

  [Below](#blind-on-walien-pool) is what changed, and why v2 is not blind on walien-pool.

**It finds the bugs the history misses.** Four bugs went into an agent port of orrery (run 1).
Each is in an instruction the history never runs:

| Mutant | History | Explorer |
|---|---|---|
| M1: `unbond` refuses to unbond the whole bond (`<=` becomes `<`) | 214 / 214 | 4 divergences: A succeeds, B fails with `InsufficientBond` |
| M2: `withdraw_bond` refuses a withdrawal at the deadline itself | 214 / 214 | 2 divergences: a state perturbation puts the deadline at the clock; B fails with `TooEarly` |
| M3: `accept_admin` leaves the pending admin in place | 214 / 214 | 20 divergences (the config account) |
| M4: `withdraw_bond` leaves the unbonding deadline in place | 214 / 214 | 90 divergences (the provider account) |

`scripts/explore-mutants.sh` reruns it.

The Serum multisig's history runs every instruction, but 7 of the 16 phase-1 mutants of its port
still match all of it. The explorer finds 5 of the 7:

| Mutant | Explorer |
|---|---|
| SM2: `approve` does not check `owner_set_seqno` | 12 divergences |
| SM8: `create_multisig` does not check rent exemption | 2 divergences: the new account one lamport short |
| SM11: `change_threshold` has no upper bound | 11 divergences |
| SM13: `approve` does not check `has_one = multisig` | 2 divergences |
| SM16: `set_owners_and_change_threshold` does not check the threshold | 11 divergences |
| SM3: `execute_transaction` drops Anchor's write-back of its cached copy | none |
| SM9: `approve` has no bound check on the owner index | none |

The phase-1 variant families also leave SM3 and SM9. SM9 cannot be reached: the seqno check rules
out approving a transaction older than an owner change. SM3 needs a self-approval through CPI: a
transaction that approves itself when it is executed. `scripts/phase1.sh explore` reruns it.

### Blind on walien-pool

Blind trial 3 ([REPORT-3](../blind/REPORT-3.md)) tested the explorer on a program it had never
seen. Its code was frozen at `7ebdc52` before this project looked at walien-pool.

| | Frozen (`7ebdc52`) | v2 |
|---|---|---|
| Instructions that succeeded | 4 / 12 | 11 / 12 |
| Of the 8 the history never runs | 1 (`quote`) | 8 |
| Divergences, each final port | 0 | 0 |
| Divergences, run 1's first passing version | 0 | 43 |

Run 1's first passing version had a real bug, which the gate passed: every successful `claim`,
`withdraw_usdc` and `rollback_position` failed. The frozen explorer never reached those
instructions. v2 was improved on walien-pool's original against itself, without looking at any
port. It reaches them and finds the bug. Its four changes are generic, and appear in the next
section:

- the depth of an account error;
- what the program's accounts hold, tried as signers, unchecked accounts and arguments;
- Token-2022 mints it makes;
- unchecked accounts for a CPI's unknown account.

On the other programs, they raise truth-net from 8 to 12 instructions. The other programs keep
their coverage, with more calls compared, and every mutant found before is still found.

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
  passes that key in place of the account to create, or of an unchecked account (walien-pool's
  `claim` creates the buyer's token account in its handler). If no field fits, it passes the key
  after the struct's accounts, as a remaining account (the accounts the multisig's
  `execute_transaction` passes on).
- **The handler failed** (`AnchorError thrown in <file>:<line>`, or a program error code). This
  means validation passed.
  - The search then changes one thing at a time: an account, a signer, an argument or the clock.
  - It keeps a change when the call gets deeper: a later account in validation, a later line in
    the handler, success. Otherwise it keeps it when the call ends somewhere new.
  - Anchor deserializes every account before it checks any constraint. So a constraint error on
    the first account counts as deeper than a deserialization error on the last one.
- **Anchor 0.14 logs no error.** The result's code is all there is. A code from the program's own
  range (300 on 0.14, 6000 later, from the model) comes from the handler, so validation passed.

What it tries, in order:

- **Calls from the history**, whole, the most recent first. After that come accounts and values of
  the same name, then of the same type, then defaults (0, 1, the maximum, …).
- **What the program's accounts hold.**
  - Their keys are tried as signers. The replay does not verify signatures, so the explorer can
    act as the program's real admins and operators.
  - The same keys go in unchecked and system accounts.
  - Their integers are tried as arguments, for example the index of a walien-pool position, which
    `claim` takes to derive the position's address.
- **The clock** at each timestamp the state holds and one second later, which tests both sides of
  a deadline, and just after each slot it holds.
- **A token account it makes**, when a `token::` or `associated_token::` constraint asks for a mint
  and owner that no account of the state has. It gets a large balance and is made on both sides
  alike. Orrery's bonds need it: nobody ever held the bond mint on mainnet.
- **Token-2022 mints it makes**, when an instruction takes the Token-2022 program and the state
  holds no Token-2022 mint. There are ten, with 0 to 9 decimals, and the explorer's payer is their
  authority. walien-pool's `set_walien` needs one: its mint has 9 decimals, and WALIEN was never
  set on mainnet.
- **An account of zeroes it makes**, for a `zero` account (Anchor 0.14's `init`). The program owns
  it, and it is as large as the largest account of its type in the state and rent-exempt.
  The multisig's `create_multisig` and `create_transaction` need it.
- **Lamports** for the wallets that pay for an `init`.

Each successful call then runs:

- with every variant family (`variants.rs`);
- with the program's accounts perturbed, one integer or bool field at a time (0, 1, the maximum,
  ±1);
- with an account that must be rent-exempt (`zero`, `rent_exempt = enforce`) one lamport short.

It is then committed on both sides. Each instruction commits up to three successful calls per
round. The next instruction and the next round start from the state those calls made. For
example, a ballot box that `init_ballot_box` creates is open for `cast_vote`, then for
`set_tie_breaker` once its deadline passes.

The defaults are 2 rounds and at most 150 calls per instruction and round. The whole exploration
takes a few seconds after the replay.

### Blind on bootstrap-bond

Blind trial 4 ([REPORT-4](../blind/REPORT-4.md)) froze v2 at `8b2ac3f` before this project looked
at bootstrap-bond, and did not change it. It makes 4 of the 10 instructions succeed, among them
`set_pause`, which the history never runs. It never makes `claim_rewards` succeed, the instruction
that pays out ([below](#what-it-does-not-reach)). The three ports match the original on all 2 169
calls.

## What it does not reach

These instructions did not succeed. The deepest point each one reached is in the run's table.

- **One-time instructions already done on mainnet.** The account already exists and the call
  fails, as it would on chain: `initialize` and `set_bond_mint` (orrery), `init_program_config`
  (ncn-snapshot), `initialize` (walien-pool), `initialize_config` and
  `migrate_treasury_drip_rate` (bootstrap-bond).
- **orrery `redeem`.** The search reaches its handler with the history's vouchers. Those stop at
  `NothingToRedeem`, because each one is already redeemed. A new one needs a total above the
  channel's, signed with Ed25519 by the channel's session key. No account, argument or log holds
  that signature.
- **ncn-snapshot `reset_ballot_box`.** It needs a ballot box whose 64 tallies are full without
  consensus, which takes 64 operators voting 64 different ballots.

- **bootstrap-bond's days.** An epoch is a day of the clock. `flush_epoch` stops at
  `AccountingAlreadyCurrent` and `activate_bond` at `BondAlreadyRewardEligible`: both need a day
  later than the ones the state holds, and the explorer tries only those times and the second
  after each. `claim_rewards` and `settle_mature_bond` stop at `InvalidBondStatus`: no call gives
  them an active bond.

The first version also missed four truth-net instructions (`reveal_vote`,
`reclaim_commit_or_loser_rent`, `delete_expired_question`, `claim_reward`). v2 reaches all four.

The hand-written scenarios still reach `redeem` (orrery, 98 steps) and `reset_ballot_box`
(ncn-snapshot, 152 steps).

## Limits

- **There is no chain truth for these calls, only A = B.** A port that fails the same way as the
  original passes.
- **Coverage is what the search reaches.** The report gives, for each instruction:
  - the calls made;
  - the rounds in which one succeeded;
  - how far the deepest call got.
- **Some state is the explorer's own.** Wallet lamports, token accounts, Token-2022 mints and
  accounts of zeroes are its perturbations, made on both sides alike, and reported (`wallets
  funded`, `token accounts made`, `Token-2022 mints made`, `zero accounts made`).
- **After a divergent commit, it compares less.** The two sides then hold different states, and
  a call that reads an account that differs is not compared.
- **Anchor 0.14 gives fewer hints.** It logs no account name and no `Left:` / `Right:` keys, so a
  failed constraint only tells the search to try other candidates. On the Serum multisig, that was
  enough: its history's calls are many.
- **The explorer is not part of the agents' gate (`check.sh`) or of CI.** The blind trials'
  protocol stays as published.

## Reproduce

```sh
scripts/blind.sh explore <name>          # the port (ports/Gen/<Module>/Handlers.lean) vs the original
EXPLORE_SELF=1 scripts/blind.sh explore <name>    # the original on both sides
EXPLORE_ROUNDS=3 EXPLORE_BUDGET=300 scripts/blind.sh explore <name>
S2L_EXPLORE_DEBUG=<instruction>|'*' S2L_EXPLORE_DEBUG_LOGS=1 …     # every call, with the original's logs
scripts/explore-mutants.sh               # the four mutants of orrery run 1
scripts/phase1.sh explore                # the Serum multisig's port, then the phase-1 mutants it kept
```

For orrery and ncn-snapshot, the versioned `Handlers.lean` is the generator's template, and the
ports are `docs/blind/<name>/Handlers-run<i>.lean`. Copy one into `ports/Gen/<Module>/` first, as
`blind.sh check` needs too. The report is written to `docs/blind/<name>/explore.json`, which git
ignores.

Code: [`harness/src/explore.rs`](../../harness/src/explore.rs).
