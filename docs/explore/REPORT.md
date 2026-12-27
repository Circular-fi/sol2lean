# Calls the history never made

A program's mainnet history runs only the instructions its users called:

| Program | Instructions | Never in the history |
|---|---|---|
| truth-net | 12 | 1: `create_voter_record` |
| orrery | 16 | 8: `set_params`, `propose_admin`, `accept_admin`, `update_provider`, `attest`, `bond`, `unbond`, `withdraw_bond` |
| ncn-snapshot | 13 | 4: `remove_vote`, `set_tie_breaker`, `reset_ballot_box`, `close_meta_merkle_proof` |
| walien-pool | 12 | 8: `set_walien`, `deposit_walien`, `set_claim_activity`, `quote`, `claim`, `withdraw_usdc`, `rollback_position`, `withdraw_walien` |
| bootstrap-bond | 10 | 2: `set_pause`, `claim_rewards`. `initialize_config` ran only on the program's first version, which the replay does not compare |
| holderscan-dca | 8 | 3: `update_config`, `propose_admin`, `accept_admin`. `initialize_config` ran only on the program's first version |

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

**The 16 agent ports of the blind trials, and the hand port of phase 1, match the original on every
call the explorer made: 0 divergences.**

| Program | Succeeded | Never-run instructions that succeeded | Calls compared, per port | Divergences |
|---|---|---|---|---|
| truth-net (round 2, run 1) | 12 / 12 | 1 / 1 | 3 475 | 0 |
| orrery (runs 1, 2, 3) | 13 / 16 | 8 / 8 | 3 300 | 0 |
| ncn-snapshot (runs 1, 2, 3) | 11 / 13 | 3 / 4 | 2 564 | 0 |
| walien-pool (trial 3, runs 1, 2, 3) | 11 / 12 | 8 / 8 | 2 907 | 0 |
| bootstrap-bond (trial 4, runs 1, 2, 3) | 7 / 10 | 2 / 2 | 2 992 | 0 |
| holderscan-dca (trial 5, runs 1, 2, 3; v3 frozen, blind) | 6 / 8 | 3 / 3 | 1 764 | 0 |
| Serum multisig (phase 1, Anchor 0.14) | 7 / 7 | none: its history runs all 7 | 1 305 | 0 |

- Every run also matches the whole history first, as in the trials (254 / 254, 214 / 214,
  4 462 / 4 473 + 11 `cu-budget`, 731 / 738 + 7 `cu-budget`, 117 / 129 + 12 `cu-budget`,
  3 101 / 3 114 + 13 `cu-budget`, 7 838 / 7 838).
- The original against itself (`EXPLORE_SELF=1`) makes the same calls, in the same numbers. The
  explorer is deterministic.
- "Calls compared" counts:
  - the explorer's own calls;
  - every variant family on each successful call;
  - the state perturbations.
- Some calls end in a known gap (`rust-heap`: 2 on orrery, 6 on truth-net). They count as
  explained, as in the replay.
- These are the numbers of the explorer's third version (v3), made on bootstrap-bond after
  trial 4 ([below](#v3-on-bootstrap-bond-not-blind)). The earlier versions:
  - v2, frozen for trial 4, reached 4 of bootstrap-bond's 10 instructions, not `claim_rewards`.
    It compared 3 246, 3 228, 2 629, 2 859, 2 169 and 1 266 calls per port, in the table's
    order.
  - v1, frozen before trial 3, reached 8 of truth-net's 12 instructions and 4 of walien-pool's
    12. It compared 2 693, 3 001, 2 317, 2 389 and 1 243 calls per port.

  [Below](#blind-on-walien-pool) is what v2 changed, and why it is not blind on walien-pool.

**It finds the bugs the history misses.** Four bugs went into an agent port of orrery (run 1).
Each is in an instruction the history never runs:

| Mutant | History | Explorer |
|---|---|---|
| M1: `unbond` refuses to unbond the whole bond (`<=` becomes `<`) | 214 / 214 | 4 divergences: A succeeds, B fails with `InsufficientBond` |
| M2: `withdraw_bond` refuses a withdrawal at the deadline itself | 214 / 214 | 2 divergences: a state perturbation puts the deadline at the clock; B fails with `TooEarly` |
| M3: `accept_admin` leaves the pending admin in place | 214 / 214 | 20 divergences (the config account) |
| M4: `withdraw_bond` leaves the unbonding deadline in place | 214 / 214 | 91 divergences (the provider account) |

Three more went into bootstrap-bond's run 1, in `claim_rewards`, the instruction that pays out,
once v3 reached it. The history never runs it either:

| Mutant | History | Explorer |
|---|---|---|
| B1: a matured bond is paid at the live accumulator, not at the one of its maturity | 117 / 129 + 12 `cu-budget` | 4 divergences: a state perturbation puts the bond's maturity at epoch 0; A fails with `EpochBucketMismatch` (the maturity bucket passed is not that epoch's), B pays |
| B2: a bond withdrawn at maturity is accepted | 117 / 129 + 12 `cu-budget` | 11 divergences: A fails with `InvalidBondStatus`, B goes on to `EpochBucketMismatch` |
| B3: the activation-epoch check is skipped | 117 / 129 + 12 `cu-budget` | 6 divergences: A fails with `BondNotRewardEligible`, B goes on to `EpochBucketMismatch` |

Four more went into holderscan-dca's run 1 (trial 5), in its admin instructions, which the
history never runs. This time v3 was frozen before the program was looked at, and the bugs were
written before any run on them: a blind measure. It finds two of the four:

| Mutant | History | Explorer |
|---|---|---|
| H1: `update_config` drops its last check, `min_total_in_amount >= default_num_cycles` | 3 101 / 3 114 + 13 `cu-budget` | none: no call makes the original fail on that check. One change from a successful call would; the search ends its round at its third success first |
| H2: `update_config` ignores a new `min_fee_lamports` given without a new `fee_bps` | 3 101 / 3 114 + 13 `cu-budget` | none: it takes two argument changes from the successful calls, and the search makes one at a time |
| H3: `accept_admin` leaves the pending admin in place | 3 101 / 3 114 + 13 `cu-budget` | 18 divergences (the config account) |
| H4: `update_config` ignores `paused` | 3 101 / 3 114 + 13 `cu-budget` | 2 divergences: a state perturbation pauses the program, the call unpauses it |

`scripts/explore-mutants.sh` reruns all eleven, and expects H1 and H2 to stay unseen.

The Serum multisig's history runs every instruction, but 7 of the 16 phase-1 mutants of its port
still match all of it. The explorer finds 5 of the 7:

| Mutant | Explorer |
|---|---|
| SM2: `approve` does not check `owner_set_seqno` | 12 divergences |
| SM8: `create_multisig` does not check rent exemption | 2 divergences: the new account one lamport short |
| SM11: `change_threshold` has no upper bound | 12 divergences |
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
  - The first time an error is the deepest, it tries a later instant first: the second after
    each time the state holds that is still to come, and the later days, nearest first. A phase
    not over yet is the commonest cause. Then it tries the program's other accounts of the same
    type, whole (below): an account in the wrong state is the next one. Then the rest.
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
  a deadline, and just after each slot it holds. Also 1, 7, 30 and 365 days after the state's
  clock, for what only time unlocks: bootstrap-bond's epochs are days.
- **Another account of the same type, whole**: another bond, position or vote record, with what
  it implies, in one move.
  - The keys and integers the call took from the old account (its owner as a signer, its id as
    an argument) come from the new one.
  - A program account holding a key that changes becomes the one of its type that holds the new
    key: the new owner's user state.
  - The token accounts of an owner that changes become the new owner's: the state's, or one the
    explorer makes.
  - An account that another account of the call names (the question a vote record names) is not
    swapped alone. Its holder's swap moves it.
- **The token program** the history passed for a `TokenInterface` comes first: Token-2022 for a
  Token-2022 mint.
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

The program's accounts are decoded with the model's types, Borsh enums included (bootstrap-bond's
bond status). A state perturbation of an enum changes its variant.

The defaults are 2 rounds and at most 150 calls per instruction and round. The whole exploration
takes a few seconds after the replay.

### Blind on bootstrap-bond

Blind trial 4 ([REPORT-4](../blind/REPORT-4.md)) froze v2 at `8b2ac3f` before this project looked
at bootstrap-bond, and did not change it. It makes 4 of the 10 instructions succeed, among them
`set_pause`, which the history never runs. It never makes `claim_rewards` succeed, the instruction
that pays out: no call gives it an active bond at the right day. The three ports match the
original on all 2 169 calls.

### Blind on holderscan-dca

Blind trial 5 ([REPORT-5](../blind/REPORT-5.md)) froze v3 at `7a79d7b` before this project looked
at holderscan-dca, and did not change it. It makes 6 of the 8 instructions succeed, among them all
3 the history never runs (`update_config`, `propose_admin`, `accept_admin`). The three ports match
the original on all 1 764 calls. Of the four bugs above, it finds H3 and H4.

### v3, on bootstrap-bond (not blind)

After the trial, v3 was made on bootstrap-bond's original against itself, without looking at any
port. Its changes are generic and appear in the previous section:

- another account of the same type, whole, with the accounts that follow it;
- the later days;
- after a handler's error, a later instant first, then those swaps;
- the token program the history passed;
- Borsh enums in the program's accounts.

| | v2 (frozen, `8b2ac3f`) | v3 |
|---|---|---|
| Instructions that succeeded | 4 / 10 | 7 / 10: also `flush_epoch`, `settle_mature_bond`, `claim_rewards` |
| Of the 2 the history never runs | 1 (`set_pause`) | 2 |
| `claim_rewards` | 300 calls, `InvalidBondStatus` | succeeds after 75 calls, 3 times a round |
| Calls compared, each port | 2 169 | 2 992 |
| Divergences, each port | 0 | 0 |

On the other programs, every instruction v2 reached is still reached, and every mutant found
before is still found. Two orderings tried on the way each lost an instruction elsewhere. Swaps
before the clock lost truth-net's `reclaim_commit_or_loser_rent`: a swap reached a deeper error
in a vote record that cannot reclaim. Every later instant first lost ncn-snapshot's
`init_ballot_box` and the five instructions that need its ballot box: v2 makes it succeed only
after 129 of its 150 calls.

## Against a generated skeleton

`--explore` also runs with `--skeleton`: side B is then the validation the generator writes, with a
sentinel where the handler would start ([the rule](../phase2/REPORT.md#the-skeleton-differential)).
After a commit, B takes A's state.

Only the validation is judged, so a call does not have to succeed. When no call of an instruction
does, two more steps look for one that its validation accepts:

- **A call the handler refuses** will do: the deepest one is varied and perturbed like a successful
  one, without a commit.
- **The accounts it lacks are made up** (`explore/forge.rs`). An `initialize` fails because its account
  exists; a `cancel` because the listing was closed long ago. The first account is taken away, the
  second is written with the type its field declares and the keys the call passes. It is then changed
  one value at a time, as the original's errors ask: the address the seeds give, the bump, the target
  of a `has_one`, the mint of a token account. Mints, token accounts and the accounts of another
  program whose type the model knows are made the same way. On the escrow, from an empty chain, this
  gets `take_offer` and its 12 accounts through to the end of the swap
  (`explore::forge::tests::accounts_made_up`).

From the accepted call, `explore/targeted.rs` then writes what each constraint of the model exists to refuse:
the same account at another address, another key in each field that holds one, each value of a token account
or a mint, the account of an `init_if_needed` that is there already (read-only, another owner, another
size, a lamport short of the rent). Last, calls that are no instruction of the model: short data, an
unknown discriminator, Anchor's IDL and event instructions.

Everything made up is on both sides, and is put back after the instruction. A state no chain ever held
can only tell whether the two validations agree on it, which is the question here.

[The comparison with deployed programs](../phase2/DEPLOYED.md) gives what this reaches, and how many
removed checks it notices.

## What it does not reach

These instructions did not succeed. The deepest point each one reached is in the run's table.

- **One-time instructions already done on mainnet.** The account already exists and the call
  fails, as it would on chain: `initialize` and `set_bond_mint` (orrery), `init_program_config`
  (ncn-snapshot), `initialize` (walien-pool), `initialize_config` and
  `migrate_treasury_drip_rate` (bootstrap-bond), `initialize_config` (holderscan-dca).
- **holderscan-dca `create_order`.** Its `created_at` argument must be within 60 seconds of the
  clock. The explorer sets the clock to the state's times and later days, and never derives an
  argument from the clock it sets: its deepest calls stop at `InvalidCreatedAt`. The history runs
  it 139 times.
- **orrery `redeem`.** The search reaches its handler with the history's vouchers. Those stop at
  `NothingToRedeem`, because each one is already redeemed. A new one needs a total above the
  channel's, signed with Ed25519 by the channel's session key. No account, argument or log holds
  that signature.
- **ncn-snapshot `reset_ballot_box`.** It needs a ballot box whose 64 tallies are full without
  consensus, which takes 64 operators voting 64 different ballots.

- **bootstrap-bond `activate_bond`.** It stops at `BondAlreadyRewardEligible`: every bond of the
  state is already eligible. A bond the explorer creates is not, but it needs a day after its
  activation epoch and an accounting `flush_epoch` brought that far. On it, the call stops
  earlier, at `BondNotRewardEligible` (line 33 against 41), so the search, which follows the
  deepest error, does not take it.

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
- **v3 is not blind on bootstrap-bond, nor v2 on walien-pool.** Each was improved on that
  program. v1 on walien-pool, v2 on bootstrap-bond and v3 on holderscan-dca were measured blind.
- **One change at a time, three successes a round.** The search changes one argument or one
  account per call, and ends an instruction's round at its third successful call. A bug that takes
  two changes to show, or a failure next to a success that the search has not tried by then, stays
  unseen (holderscan-dca's H2 and H1).
- **The explorer is not part of the agents' gate (`check.sh`) or of CI.** The blind trials'
  protocol stays as published.

## Reproduce

```sh
scripts/blind.sh explore <name>          # the port (ports/Gen/<Module>/Handlers.lean) vs the original
EXPLORE_SELF=1 scripts/blind.sh explore <name>    # the original on both sides
EXPLORE_ROUNDS=3 EXPLORE_BUDGET=300 scripts/blind.sh explore <name>
S2L_EXPLORE_DEBUG=<instruction>|'*' S2L_EXPLORE_DEBUG_LOGS=1 …     # every call, with the original's logs
scripts/explore-mutants.sh               # the mutants of orrery, bootstrap-bond and holderscan-dca run 1
scripts/phase1.sh explore                # the Serum multisig's port, then the phase-1 mutants it kept
```

For orrery, ncn-snapshot, walien-pool, bootstrap-bond and holderscan-dca, the versioned `Handlers.lean` is the generator's template, and the
ports are `docs/blind/<name>/Handlers-run<i>.lean`. Copy one into `ports/Gen/<Module>/` first, as
`blind.sh check` needs too. The report is written to `docs/blind/<name>/explore.json`, which git
ignores.

Code: [`harness/src/explore.rs`](../../harness/src/explore.rs), and `harness/src/explore/` for the skeletons.
