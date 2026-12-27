# Upgrading a program in place

[PLAN](../PLAN.md) promises that a deployed program can be upgraded to its port: same program id, same
accounts, same clients. This report tests it with the upgradeable loader's own instructions: twelve programs in
LiteSVM (Agave 4.3), then one on a local Agave 4.4.2 validator, under Anchor's TypeScript client. Not on devnet yet:
[what is left](#what-is-left).

**The accounts are kept.** Twelve programs were upgraded 1,104 times, at every step of a scenario or at ten points of
their mainnet history. From the upgrade on, the port gives the original's results and accounts, but for the known gaps.

**Two things are not kept:**

- [the way back](#there-is-no-way-back-to-an-old-elf): a cluster now refuses the original ELF if it is SBPF v0, v1 or v2;
- [errors, as Anchor's client reads them](#clients): the transaction fails with the same code, but the port does not log
  the `AnchorError` line, and the client then gives the application neither the name nor the number.

## In LiteSVM

Side A runs the original from start to end. Side B starts on the original too. At one point, the port's ELF goes
into a buffer, transaction by transaction, and `Upgrade` puts it in the original's place
([`upgrade.rs`](../../harness/src/upgrade.rs)). The rest runs on both sides, and every account is compared after each step.

| Programs | Where the upgrade happens | Upgrades | Divergences |
| --- | --- | --- | --- |
| anchor-vault, escrow, token-swap, favorites, realloc, multisig, orrery, ncn-snapshot | before each of the 522 steps of their scenarios, with two rents | 1,044 | 0 |
| Serum multisig, orrery, ncn-snapshot, truth-net, bootstrap-bond, holderscan-dca | at ten points of the whole mainnet history (214 to 7,838 transactions) | 60 | 0 |

Known gaps (`rust-heap`, `cu-budget`, and those that a scenario documents) are not counted as divergences, as elsewhere in this repository.

A port is smaller than its original, and `ProgramData` keeps its length: the loader fills the rest with zeros.
The port loads and runs with them. A port larger than its original would need `ExtendProgram` first.

## There is no way back to an old ELF

The ports are SBPF v3. The originals in this repository are v0, and v2 for orrery. Two features decide what a cluster accepts.
Their state on 2026-12-27, read from each cluster's public RPC:

| Feature | devnet | testnet | mainnet |
| --- | --- | --- | --- |
| SBPF v3 can be deployed (`5cC3foj7…`) | active | active | active |
| SBPF v0, v1 and v2 can no longer be deployed (SIMD-0500, `B8JJXCy5…`) | active | active | active |

- A port can be deployed on the three clusters.
- **Once a program is upgraded to its port, its former v0 ELF cannot be put back.** The loader refuses it with
  `InvalidAccountData`. This is not specific to the ports: any upgrade of such a program is one-way.
- Before an upgrade, build the original's source as SBPF v3 (`cargo build-sbf --arch v3`) and test that ELF: it is the only way back.

[`tests/upgrade.rs`](../../harness/tests/upgrade.rs) checks both: refused with the feature, accepted without it.
LiteSVM 0.18.2 does not list SIMD-0500 among mainnet's features, so the test turns it on. The validator below has it, and
refuses the v0 original too.

## On a validator

[`upgrade-cluster.sh`](../../scripts/upgrade-cluster.sh) starts a local Agave 4.4.2 validator. The program is anchor-vault, built again as
SBPF v3 with an id of ours, and its port with the same id. Solana's command line deploys the original, then the port over it, then the
original again. One Anchor client (0.32.1) stays open throughout.

Three users go through the same twelve calls, seven of which fail: one on the original, one across the upgrade, one on the port.
Results, error codes, decoded accounts, balances and events are the same for the three, and the client's event listener, opened before the
upgrade, hears all 16 events. The vaults that the port wrote are then used by the original again.

| Call | Original, SBPF v3 | Port |
| --- | --- | --- |
| `deposit` | 7,259 CU | 4,471 CU |
| `withdraw` | 7,302 CU | 4,505 CU |
| `initialize` | 25,738 CU | 28,218 CU |

`initialize` varies with the bumps of its addresses, which are the user's.

## Clients

Instructions, accounts, events, return data and error codes do not change. What a client makes of an error does.

On the eight scenarios, 213 of the original's 256 failing steps log a line such as

```
Program log: AnchorError caused by account: vault. Error Code: ConstraintSeeds. Error Number: 2006. Error Message: A seeds constraint was violated.
```

The port logs none of them. Anchor's client builds its `AnchorError` from that line. Without it, it looks for the code in the text of the
error; but `@solana/web3.js` (1.99.0 here) puts the last logs in that text, where the code appears again, and the client gives up when it finds two.
On the validator, for the same failure:

| | Original | Port |
| --- | --- | --- |
| The transaction | `Custom(2006)` | `Custom(2006)` |
| What the application receives | `AnchorError`, `ConstraintSeeds`, 2006 | `SendTransactionError`, no name, no number |

The original has the same weakness for errors that come from another program, such as the Token program's. **An application that tests
Anchor's errors would no longer recognize them after an upgrade to a port**, until the generator writes these lines.

## What is left

- **The `AnchorError` lines**, for the generator to write. Before any upgrade that has clients.
- **Devnet**: `scripts/upgrade-cluster.sh devnet`, with 4 SOL of devnet. Not run yet.

Solana's tools must be recent: the 1.18 command line and its test validator do not know SBPF v3 and refuse the ports.

## Reproduce

```sh
scripts/phase2.sh     # builds six of the ports
scripts/upgrade.sh    # LiteSVM: 76 runs, two at a time (JOBS=2)
scripts/upgrade-cluster.sh    # a local validator, with node and Solana's tools ≥ 4
s2l-diff <scenario> <original.so> <port.so> --upgrade-at <step>|each
s2l-replay … --a <original.so> --b <port.so> --upgrade-at <number of transactions>
```
