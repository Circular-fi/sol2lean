# sol2lean

Move deployed Solana programs (Rust / Anchor) to Lean 4 compiled to sBPF with
[lean-svm](https://github.com/aeyakovenko/lean-svm), and check that the result behaves like the
original.

sol2lean is not a transpiler. It generates the Anchor layer of a program from its source:
dispatch, argument decoding, account validation, Borsh records, `exit`, events and Anchor's IDL
instructions. Part of the generated checks come with machine-checked theorems on what they
enforce. The instruction bodies are left to write, by hand or by an agent, with the few constraints
the generator cannot translate, which it lists. A port is accepted when its ELF does what the
original ELF does on the same transactions, compared byte for byte:

- results and errors;
- every account;
- lamports;
- events and return data.

The transactions are the program's own mainnet history, plus adversarial variants of each one,
or hand-written scenarios.

```
Anchor crate ──s2l-model──▶ model.json ──s2l_gen.py──▶ Lean: Types · Validate · Proofs · Idl · Skeleton
                                                             + Handlers.lean (the instruction bodies)
                                                                  │ lean-svm
mainnet history ──capture.py──▶ corpus ──s2l-replay──▶ original ELF  vs  Lean ELF
                                         (A = A first: the replay context reproduces the chain)
```

## Results

| Phase | What | Result |
|---|---|---|
| 0 | Hand-port three Anchor programs; catalogue Anchor → lean-svm | 127/128 scenario steps match (1 known gap), 28/32 mutants killed ([report](docs/phase0/REPORT.md), [catalogue](docs/phase0/CATALOG.md)) |
| 0b, 0c | Gates: dynamic Borsh data without a heap; collections mutated in place, dynamic CPI | passed ([dynamic data](docs/phase0/GATE-DYNAMIC.md), [mutation](docs/phase0/GATE-MUTATION.md)) |
| 1 | Replay a deployed program's whole mainnet history on its ELF and on the port | Serum multisig (Anchor 0.14): 7 838/7 838 transactions equal; final state of its 2 913 accounts identical to mainnet; 21 969 variants equal; 14/16 mutants killed ([report](docs/phase1/REPORT.md)) |
| 1b | Replay a program with SPL token state: real token programs, token accounts and mints rebuilt from the chain's token balances | protected-reserve (Anchor 1.1.2, Token-2022): 268/268 transactions reproduced, token balances as on chain on all 268, final state of its 265 accounts identical to mainnet; its generated skeleton equal on 268/268 and 16 150 variants ([report](docs/phase1/REPORT.md#token-state-rules-19-to-23)) |
| 1c | Optional backend: recent transactions on their exact mainnet state ([Circular Replay](https://docs.circular.fi/v2/replay)), no history and no replay-context rule | a lending protocol (Anchor 1.1.2): its 76 most recent transactions, every snapshot checked against the chain (signatures, balances, clock, bytecode); 76/76 reproduced, with every loaded account ending as recorded; its generated skeleton equal on 76/76 and 8 380 variants ([report](docs/circular/REPORT.md)) |
| 2 | Generate the Anchor layer from the source, with proofs | 7 programs, 3 Anchor versions, no hand-written constraint; 312 of 367 check removals are caught by the differential, the other 55 checks cannot fail; theorems for 34 of 94 field-constraint functions ([report](docs/phase2/REPORT.md)) |
| 2b | A codegen profile for Anchor 0.27–0.29, from anchor-syn 0.29's sources | Aquadoge presale (deployed, Anchor 0.29.0): the generated skeleton matches the deployed ELF on all 1 206 mainnet transactions and 31 873 variants, no divergence (3 774 known `rust-heap` gaps); anchor-vault built with 0.29: 40/40 steps, 694 variants, skeleton and whole program. Also fixes 0.30's short-instruction error ([report](docs/phase2/REPORT.md#anchor-029-and-02x-profiles)) |
| 2c | Translate what published programs use, or refuse it by name; a small program for each construct, built with Anchor and compared | of 261 published Anchor programs, 195 are accepted and compile to an ELF; 69 small programs equal on 4 075 transactions and 101 634 variants, but for known `rust-heap` gaps, and 6 refused as expected ([coverage](docs/COVERAGE.md)) |
| 2d | Compare the generated validation of accepted programs with the deployed ones: history, variants, invented calls | 40 programs, 0 divergence on 3 930 transactions, 350 607 variants and 130 687 invented calls, the log lines of the errors included, but for known gaps; one program had shown a mistake of the generator, since corrected; 80 of 100 generated checks removed at random are noticed ([report](docs/phase2/DEPLOYED.md)) |
| 2e | Upgrade a program in place with the loader's own instructions: the port goes on from the original's accounts | 12 programs, 1 104 upgrades, at every step of a scenario or at ten points of a mainnet history, 0 divergence but for known gaps, in LiteSVM; one of them on a local validator and on devnet too, under Anchor's client, which reads the port's errors as the original's. An SBPF v0 original cannot be put back ([report](docs/upgrade/REPORT.md)) |
| 3 | Agents write the handlers, gated by lean-svm and the differential | 5/5 programs accepted with no human edit ([report](docs/phase3/REPORT.md)) |
| 3b | Blind trial: a deployed program nobody had ported, its history as the only oracle | truth-net (Anchor 0.30.1): 6/6 agent runs equal to the deployed ELF, each leaving the program's 152 accounts identical to mainnet; the 3 isolated runs passed on their first gate run, ~7 min each ([report](docs/blind/REPORT.md)). Trial 2, orrery (Anchor 1.2.0) and ncn-snapshot (0.31.1): 6/6 runs equal on 214/214 and 4 462/4 473 transactions (11 `cu-budget` spam), every owned account identical to mainnet ([report](docs/blind/REPORT-2.md)). Trial 3, walien-pool (Anchor 0.32.1, Orca Whirlpools math, Token-2022): 3/3 runs equal on 731/738 transactions (7 `cu-budget`), 1 272 accounts identical to mainnet; its history runs 4 of its 12 instructions, and one run's first passing version had a bug in the other 8 ([report](docs/blind/REPORT-3.md)). Trial 4, bootstrap-bond (Anchor 0.31.1, upgraded during its history, its first version rebuilt from the loader's writes): 3/3 runs equal on 117/129 transactions (12 `cu-budget`) on their first gate run, 113 accounts identical to mainnet; the new 256-bit library (`Sol2Lean.U256`) used by all three ([report](docs/blind/REPORT-4.md)). Trial 5, holderscan-dca (Anchor 1.0.0, in use during the trial): the 1.x profile first corrected for 1.0–1.2.1, including a `Program<System>` difference no changelog mentions; 3/3 runs equal on 3 101/3 114 transactions (13 `cu-budget`) on their first gate run, 146 accounts identical to the mainnet snapshot ([report](docs/blind/REPORT-5.md)) |
| 3c | Calls the history never made: built from the model and the replayed state, steered by the original's own errors, no code per program | the 16 blind-trial ports equal to the deployed ELF on every call (1 764 to 3 475 per port), and the Serum multisig's port (Anchor 0.14, 1 305); 25 of the 26 instructions the trials' histories never run succeed; 9 of the 11 bugs put in those instructions are found, though each passes the whole history, and 5 of the 7 phase-1 mutants the multisig's history misses. Frozen before trial 3, it reached 1 of walien-pool's 8; improved on that program, it reaches all 8 and finds the bug the gate missed. Frozen before trial 4, it made `set_pause` succeed on bootstrap-bond, not `claim_rewards`; improved on that program, it runs `claim_rewards` and finds the 3 bugs put into it. Frozen before trial 5, it made holderscan-dca's 3 never-run instructions succeed, and found 2 of the 4 bugs put into them blind ([report](docs/explore/REPORT.md)) |
| 4 | Proofs: handler properties, and equivalence with the original through a formal runtime model (see Related work) | research |

## Requirements

- Linux or macOS, `git`, Python ≥ 3.12, bash ≥ 4.4 (macOS ships 3.2: `brew install bash`).
- [elan](https://github.com/leanprover/elan). The Lean toolchain pinned in `ports/lean-toolchain`
  is installed on first build.
- Rust (stable) with `cargo`.
- Optional:
  - on Linux, bubblewrap (`bwrap`), only to evaluate agents' handlers; macOS has its own sandbox;
  - Solana's platform tools (`cargo build-sbf`), only to rebuild the original ELFs
    (`scripts/phase0.sh originals`); the built ELFs are versioned in `programs/elf/v0`;
  - an RPC endpoint (`RPC_URL`) for new captures. The public mainnet endpoint works but is slow
    (≈0.5 `getTransaction`/s);
  - a Circular Pro key with Replay access (`CIRCULAR_API_KEY`), only for the Circular backend;
  - the Python package `cryptography`, only for `scripts/verify.sh`.

## Setup

```sh
git clone --recurse-submodules https://github.com/Circular-fi/sol2lean sol2lean && cd sol2lean
./sol2lean setup            # = scripts/setup.sh
```

`setup.sh` does four things:

1. checks out lean-svm (`vendor/lean-svm`, a submodule) at its pinned commit and applies
   `vendor/patches/0001`;
2. fetches the third-party programs the reproducible experiments port (`scripts/fetch.sh`: one
   commit each, no history);
3. expands the compressed mainnet captures;
4. builds the Lean library and ports, the harness and the model builder.

Builds go to `S2L_WORK` (default `~/.cache/sol2lean`); see `scripts/env.sh`.

## Usage

Port a deployed Anchor program (the blind-trial workflow, `docs/blind/REPORT.md`):

```sh
./sol2lean port <program id> --generate-only    # can it be translated? every construct that cannot, in a minute
./sol2lean port <program id>         # source → generated Anchor layer → capture → replay check → comparison
# write ports/Gen/<Module>/Handlers.lean (the Rust handlers are the specification), then:
./sol2lean check <name>              # your program vs the deployed ELF: whole history, variants, final state
```

`port` does five things:

1. finds the source in OtterSec's verified-build registry, or takes `--repo URL --commit SHA`;
2. finds the crate that declares the program id, or takes `--crate PATH`;
3. generates the Anchor layer, or stops with everything it refuses and where; a constraint it leaves
   to you is a function to write in `Holes.lean`;
4. captures the history (`$RPC_URL`, else the public endpoint) and checks that the replay reproduces
   the chain (the deployed ELF against itself, with the final state compared to mainnet);
5. compares the generated layer with the deployed ELF on the whole history.

`--features`, `--event-cpi` and `--missing-optionals` say how the deployed program was built, when it
is not the crate's default or the generator asks.

With `--agents K` it also prepares K isolated workspaces for agents:
`./sol2lean evaluate <name> K` then checks their handlers, and exits 1 unless all of them pass. The steps are also available one by
one: `scripts/blind.sh setup|generate|capture|replay|skeleton|check|explore|prepare|evaluate`.

Two replay backends:

- **history** (default): the program's whole mainnet history in LiteSVM. The state is rebuilt
  from the history with the replay-context rules, and other programs are stubbed. It needs only
  an RPC.
- **Circular** (`--backend circular --recent N`, on `port` and `check`): the N most recent
  transactions, about 7 days at most. Each one runs on the exact state it ran against, as recorded
  by [Circular Replay](https://docs.circular.fi/v2/replay), with every program it calls running as
  deployed. Before it runs, `tools/circular.py verify` checks each snapshot against the chain. It
  needs `CIRCULAR_API_KEY` and costs 25 000 credits per transaction (cached, cost shown first,
  `--yes` above 50). See [the report](docs/circular/REPORT.md).

```sh
export CIRCULAR_API_KEY=…            # keep it out of the repository and of shell history
./sol2lean port <program id> --backend circular --recent 20
./sol2lean check <name> --backend circular --recent 20
```

Supported programs, today ([construct by construct](docs/COVERAGE.md)):

- Anchor 0.14, 0.27–0.29, 0.30–0.32 and 1.0–1.2.2 (the version the `Cargo.lock` pins); 0.15–0.26
  and later 1.x are refused until compared, and so is a lock that pairs `anchor-lang` with an
  `anchor-syn` that generates other code;
- with the history backend: programs whose state is their own accounts, wallets, and SPL Token /
  Token-2022 accounts and mints (rebuilt from the chain's token balances; Token-2022 extensions
  other than `ImmutableOwner` are not). The replay cannot know other programs' state (oracles,
  AMMs): they run as stubs. The Circular backend has no such limit on its recent transactions.

Reproduce the reports:

```sh
scripts/blind.sh fetch truth-net   # the first blind trial's target (Apache-2.0; its source is fetched);
                                   # then `blind.sh replay|skeleton|prepare|evaluate truth-net`
# protected-reserve (token state; no license, so no versioned config): `blind.sh setup` with the
# command in docs/phase1/REPORT.md ("Token state"), then `blind.sh replay|skeleton protected-reserve`
scripts/blind.sh setup aquadoge AquaFurRSVeVin1wJPmf7bvP6fCEKBqQbdpq6fr3aPy5 \
  https://github.com/teamaquadoge/presale-solana 6245d8539957864c74a25ca890bcf3ea7db33bad \
  programs/presale AquadogePresale  # the Anchor 0.29 target (no license); then capture|replay|skeleton
scripts/phase0.sh            # hand ports: build and run the differentials (2 rent configurations)
scripts/phase1.sh            # replay the Serum multisig's history: A = A, A = B, variants
scripts/phase1.sh final      # … and compare the final state with mainnet now (needs RPC)
scripts/phase1.sh mutants    # mutants of the port against the replay
scripts/phase1.sh explore    # calls built from the model after the history: the port, then each mutant
scripts/explore-mutants.sh   # the same, on bugs put into three blind-trial ports
scripts/phase2.sh            # generate the 7 skeletons, prove, compile, run every differential
scripts/phase2.sh checks     # + check-removal mutants of every generated check (≈1 h)
scripts/anchor029.sh         # the Anchor 0.29 profile on anchor-vault built with anchor-lang 0.29
scripts/gen-cases.sh         # one small program per construct (gen/cases): translated, refused, or a known gap; and variants
scripts/phase3.sh prepare    # agent workspaces; then `scripts/phase3.sh evaluate`
scripts/blind-ports.sh       # the agents' ports of the blind trials: whole history, variants, explorer
scripts/upgrade.sh           # programs upgraded in place, at every step of the scenarios and ten points of the histories
scripts/upgrade-cluster.sh   # one of them on a local validator or devnet, under Anchor's TypeScript client (node, Solana's tools ≥ 4)
# each blind trial's report (docs/blind/REPORT*.md) ends with the commands that reproduce it
```

`cargo test --test keccak_probe` (in `harness/`) checks the Keccak syscall of the lean-svm patch
against Rust. Build the probe first, as its header says. `cargo test --test token_state` checks
the token state the replay synthesizes against the token programs. `.github/workflows/ci.yml`
runs setup, `verify.sh`, phases 0–2, the generator's cases, the evaluator's tests, the blind trials'
ports, the explorer and these tests on every push, offline: the captures are versioned.

## Layout

| Path | What |
|---|---|
| `gen/` | `s2l-model`: Anchor crate → JSON model, with Anchor's own parsers (`anchor-syn` 1.2.2 for 0.27 and later; 0.14.0 vendored). `gen/anchor-idl/` holds Anchor's IDL instructions (0.27–0.32) as a model; `gen/cases/`, one small Anchor program per construct, with its ELF |
| `tools/s2l_gen.py` | model → Lean: types, validation, proofs, IDL instructions, skeleton, program; per-version profiles (0.14, 0.27–0.29, 0.30–0.32, 1.0–1.2.2; 0.15–0.26 are refused) |
| `ports/Sol2Lean/` | the Lean library: Anchor checks and errors, Borsh, CPIs, PDAs, rent, integer arithmetic up to 256 bits, IEEE `f64`, `msg!` formatting |
| `ports/Gen/` | generated ports, with their `Handlers.lean` |
| `ports/Ports/` | phase-0 hand ports |
| `harness/` | LiteSVM differential runners: `s2l-diff` (scenarios), `s2l-replay` (mainnet history, replay-context rules, token state, adversarial variants, skeleton mode, final state), `s2l-circular` (Circular Replay snapshots: exact state, post state of every loaded account) |
| `tools/` | capture from RPC, Circular Replay snapshots and their verification (`circular.py`), mutation testing, check classification, agent workspaces (`tools/phase3/`) |
| `sol2lean` | the command line: `setup`, `port`, `check`, `evaluate`, `verify` |
| `scripts/` | setup, verification, one script per phase, the porting workflow (`blind.sh`) |
| `programs/` | the ported programs (small copies; others fetched) and their ELFs |
| `phase1/corpus/` | mainnet captures, compressed |
| `blind/` | blind-trial targets (repository, commit, program id) |
| `docs/` | plan, catalogue, what the generator translates, one report per phase |
| `vendor/` | lean-svm (submodule) and its patch; anchor-syn 0.14.0 |

## Trust model

What the results rest on, and how to check it: `scripts/verify.sh` (offline), and
`scripts/verify.sh --online`, which also re-reads the chain and asks OtterSec.

| Link | Checked by | Still rests on |
|---|---|---|
| The fetched sources are the ones the reports used | git checks every object against the pinned commit hash (`fetch_at`) | GitHub keeping the commit available |
| The deployed ELFs are the programs on chain | sha256 recorded in `programs/elf/deployed.json`; a fetch with another hash is refused; `--online` reads them again | the RPC of the first capture (trust on first use); set `RPC_URL` to confirm with another provider |
| A program's source builds to its deployed ELF | every deployed program the reports use except the Serum multisig (truth-net, orrery, ncn-snapshot, walien-pool, bootstrap-bond, holderscan-dca, protected-reserve, the lending protocol, aquadoge): OtterSec verified builds with the same hash (`programs/elf/deployed.json` names each source) | OtterSec's build (reproducible with `solana-verify`) |
| | Serum multisig: no verified build | the replay: a port written from the v0.7.0 source matches the deployed ELF on 7 838 transactions |
| The captured transactions are real | Ed25519: every signature over the rebuilt message (`capture.py verify`). Every capture since truth-net's is stored with its signatures, and all verify: 10 568 transactions, from 153 (bootstrap-bond) to 4 477 (ncn-snapshot). Serum multisig: captured before signatures were stored; 300 of its 7 841 re-fetched at random all verify and equal the stored records (`--sample`) | — |
| Results, logs, balances and token balances in the captures (unsigned) | the replay re-executes every transaction on the deployed ELF and must reproduce them: fidelity, lamports, token balances, and the final state of every program account against a fresh snapshot | the replay-context rules (`docs/phase1/REPORT.md`) |
| The token programs behave as mainnet's | associated-token: LiteSVM's ELF is mainnet's (same sha256). Token (p-token) and Token-2022: LiteSVM's builds differ from mainnet's; with mainnet's current ELFs on side B (`--token-elf-b`), protected-reserve's history gives A = B on its 268 transactions and 16 150 variants | LiteSVM's builds for history before mainnet's current deployments (Token-2022 was redeployed at slot 460 497 271) |
| Token state the history does not show (accounts and mints created elsewhere, outside transfers) | rebuilt from the chain's token balances before each transaction, then checked against them after it | the replay-context rules 19 to 22; authorities and delegations, absent from the balances, are inferred from the chain's own instructions; Token-2022 extensions other than `ImmutableOwner` are not rebuilt |
| Circular backend: the recorded state of each transaction | `circular.py verify`, against the RPC and the recorded ELF hash: every signature; lamports before and after for every loaded account; token balances; slot; clock (the parent block's time); the program's bytecode. Then the deployed ELF, run on the recorded pre-state, must end in the recorded post state of every loaded account with the chain's result | Circular, for the data of accounts other than token accounts (consistent with all of the above on every transaction); Circular's loader (`circular-replay-api-usage`, pinned by commit) |
| A port behaves like the original | the differential: same inputs on both ELFs, results and every account compared | LiteSVM (Agave 4.3) behaving like mainnet's runtime |

Code you do not control:

- **Third-party programs** are parsed, never built, by the default scripts, and run only as their
  ELFs inside LiteSVM. `scripts/phase0.sh originals` builds them with `cargo build-sbf`, which
  runs their and their dependencies' build scripts: use a container.
- **Agents** (phase 3, blind trials) read third-party source with a shell at hand. A repository
  can carry text aimed at them (prompt injection). The evaluator's verdict does not depend on
  anything an agent says: it checks integrity against the manifest, refuses handlers that hold more
  than definitions (`sorry`, `axiom`, macros, `#eval`, …) and re-runs the gate in a fresh workspace.
  Compiling a Lean file can run any code, so `evaluate` compiles the handlers in a sandbox
  (`tools/phase3/sandbox.py`: `sandbox-exec` on macOS, bubblewrap on Linux): no network, no
  credentials, neither the original program nor its history. One file comes out, the `.so`, and the
  comparison runs on it outside. That `.so` is what the verdict is about: code meant to get past the
  reading could still make it differ from what Handlers.lean says. `./sol2lean check` and the agents'
  own `check.sh` compile with your rights: read the handlers first.
  Nothing stops an agent from acting elsewhere, though. For programs nobody has audited, run agents
  in a container with no network, no credentials, and their workspace as the only mount.
- **The Circular API key** is read from the environment and sent only to `pro.circular.fi`.
  Nothing writes it to disk, logs or reports.

## Limits

Research code; nothing produced here is audited.

- "Compiled from Lean" does not mean "proven safe". lean-svm proves parts of its compiler:
  - scalar lowering;
  - CFG translation validation;
  - its sBPF v3 encoding, against Asymmetric Research's runtime model.

  It can transfer a property to the compiled program *given* a refinement hypothesis. No theorem
  yet says that every compiled ELF behaves like its Lean program: the differential checks the ELF
  itself. A proof covers only what it states.
  The pinned version lacks compiler bug fixes made since: [what they are, and whether they reach our
  programs](docs/COMPILER-AUDIT.md).
- The generator translates a subset of Anchor. What it does not know it refuses (an error that names
  the construct) or, inside a `constraint = …`, leaves as a hole to write by hand; `gen/cases` holds
  one program per construct. [What it translates, and how many published programs it accepts](docs/COVERAGE.md).
  It can still translate something wrongly without refusing: [the comparison with 40 deployed
  programs](docs/phase2/DEPLOYED.md) found one such mistake. Compare a port before trusting it.
- The model describes one build of the crate: its default features, or those of `s2l-model`'s
  `--features` and `--no-default-features`. Give the ones the compared ELF was built with. Whether
  anchor-lang has its features `event-cpi` and `allow-missing-optionals` can depend on another crate:
  the generator then asks for `--event-cpi on` or `off`, `--missing-optionals on` or `off`.
- The model reads the crate and those it depends on by a path, with the features this crate asks of
  them. It does not read those of a registry or a git repository: a type or a constant of theirs is
  refused, but for the few of `anchor-spl` and Solana the generator knows.
- The differential tests what its transactions reach.
- [An upgrade to a port cannot be undone with the former ELF](docs/upgrade/REPORT.md) when that ELF is SBPF v0,
  v1 or v2: clusters no longer accept them.
- The generated programs [log errors as Anchor does](docs/phase2/REPORT.md#what-a-failure-logs), which its clients read. Whoever
  writes a handler gives the lines of its `require!`s. The line of a Rust panic is not reproduced.
- The replay runs the real Token, Token-2022 and associated-token programs, and rebuilds the token
  accounts and mints its history does not create from the chain's token balances (rules 19 to 22
  of the phase-1 report). It needs a corpus captured with token balances; older corpora keep the
  token programs stubbed. Every other program is stubbed: programs that read other programs'
  state (oracles, AMM pools, lending markets) are not supported, and neither is Token-2022
  extension data beyond `ImmutableOwner` (mints are rebuilt without extensions). The Circular
  backend lifts these limits for the recent transactions (≈7 days), where every program runs
  as deployed on the recorded state; no oracle- or AMM-reading program has been validated with
  it yet.

## Next

1. Compare more of the 195 accepted programs with the deployed ones: 40 are, those with the shortest histories.
2. A newer lean-svm. It works, with two of its checks relaxed and one off: [what the trial says](docs/COMPILER-AUDIT.md#the-newer-version-tried).
3. More proofs: 317 of the 373 field-constraint functions of the ports have a theorem that says exactly when they accept, seeds and
   derived addresses included, and 75 of the 114 instructions have one on the whole: when the handler starts, every account is of its
   type, its record is what its data encodes and every constraint holds ([what they say](docs/phase2/REPORT.md#theorems-sol2leanspec-genpproofs)). The other instructions
   create or decode an account, or have optional ones. No handler has a theorem yet.

## Related work

- **[lean-svm](https://github.com/aeyakovenko/lean-svm)** (Anatoly Yakovenko): the Lean 4 → sBPF
  compiler sol2lean targets, pinned as a submodule (`a49cc65`). sol2lean carries a patch adding seven
  syscalls (Keccak, PDAs, `sol_log_data`, logs over buffers, `sol_log_pubkey`, `abort`) and text constants copied to
  a buffer. Upstream has since added
  Keccak and the PDAs; the Rent sysvar was already there.
- **[percolator-lean](https://github.com/aeyakovenko/percolator-lean)**: a perpetuals DEX written
  directly in Lean on lean-svm, with machine-checked invariants. It writes *new* programs in Lean;
  sol2lean moves programs *already deployed* in Rust/Anchor, and checks them against the
  deployed ELF.
- **[lean-svm-jit](https://github.com/aeyakovenko/lean-svm-jit)**: a verified sBPF → x86-64 JIT and
  drop-in LiteSVM replacement, a candidate for faster replays. Not used yet.
- **[asymmetric-research/lean-svm](https://github.com/asymmetric-research/lean-svm)**: an executable
  Lean model of the Solana runtime, checked against Firedancer's conformance vectors. It aims at
  proofs that two sBPF binaries are equivalent. sol2lean *tests* that equivalence on a program's
  whole history; proving it with such a model is the natural next step.
- **[Circular Replay](https://docs.circular.fi/v2/replay)**: the exact pre- and post-state of
  recent mainnet transactions, and the
  [library](https://github.com/Circular-fi/circular-replay-api-usage) that loads them into
  LiteSVM. Both are the optional backend's source.
- **OtterSec verified builds**: the source ↔ deployed ELF link `sol2lean port` relies on.

## License

Apache-2.0 (`LICENSE`). Third-party code and data: `NOTICE`.
