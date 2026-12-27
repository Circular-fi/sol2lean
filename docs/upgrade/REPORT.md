# Upgrading a program in place

[PLAN](../PLAN.md) promises that a deployed program can be upgraded to its port: same program id, same
accounts, same clients. This report tests it in LiteSVM (Agave 4.3), with the upgradeable loader's own
instructions. It has not been done on a cluster yet: [what is left](#what-is-left).

**The accounts are kept.** Twelve programs were upgraded 1,104 times, at every step of a scenario or at ten points of
their mainnet history. From the upgrade on, the port gives the original's results and accounts, but for the known gaps.

**Two things are not kept:**

- [the way back](#there-is-no-way-back-to-an-old-elf): a cluster now refuses the original ELF if it is SBPF v0, v1 or v2;
- [the names of errors in the logs](#clients): the codes are the same, the `AnchorError` lines are missing.

## The test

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
LiteSVM 0.18.2 does not list SIMD-0500 among mainnet's features, so the test turns it on.

## Clients

A client that sends instructions, reads accounts, events, return data and error codes sees no difference: the comparison covers all of these.

A client that reads the logs does. On the eight scenarios, 213 of the original's 256 failing steps log a line such as

```
Program log: AnchorError caused by account: vault. Error Code: ConstraintSeeds. Error Number: 2006. Error Message: A seeds constraint was violated.
```

and the port logs none of them. The error code of the transaction (`Custom(2006)`) is the same. Anchor's TypeScript client
builds its `AnchorError` from that line: code that tests `err.error.errorCode.code` should then stop recognizing the error,
while code that tests the number keeps working. This was not run with that client.

## What is left

- **On a cluster.** The original has to be built again: with an id of ours, since nobody else can deploy at a mainnet
  program's address, and as SBPF v3, since v0 is refused. Then the same steps: create accounts, upgrade, go on, and go back to the v3 original.
  Solana's tools must be recent: the 1.18 CLI and its test validator do not know SBPF v3 and refuse the ports.
- **With Anchor's own client**, before and after the upgrade.
- **The `AnchorError` lines**, for the generator to write.

## Reproduce

```sh
scripts/phase2.sh     # builds six of the ports
scripts/upgrade.sh    # 76 runs, two at a time (JOBS=2)
s2l-diff <scenario> <original.so> <port.so> --upgrade-at <step>|each
s2l-replay … --a <original.so> --b <port.so> --upgrade-at <number of transactions>
```
