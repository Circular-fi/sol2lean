## Six syscalls for Anchor-compatible programs

This adds the syscalls that Rust/Anchor programs use and that lean-svm does not lower yet:

| Lean (`LeanSVM`) | sBPF syscall | Used for |
|---|---|---|
| `keccak256 slices n out` | `sol_keccak256` | `solana_program::keccak::hash` |
| `tryFindProgramAddress seeds n progId out bump` | `sol_try_find_program_address` | `Pubkey::find_program_address`, Anchor's `seeds = …, bump` |
| `createProgramAddress seeds n progId out` | `sol_create_program_address` | `Pubkey::create_program_address`, `seeds = …, bump = b` |
| `logData slices n` | `sol_log_data` | `emit!` events (`Program data:` lines) |
| `logBuf ptr len` | `sol_log_` over a runtime buffer | `msg!` with arguments |
| `abort` | `abort` | Rust panics (`ProgramFailedToComplete`) |

Each one has:

- a `@[noinline] def sys… (…) (s : SvmState) : SvmStep …` model in `Runtime.lean`, transparent
  and axiom-free;
- a `SolanaM` wrapper;
- an entry in `hardwareIntrinsicRuntimeArity?`, the lowering and `containsSyscall`, the same
  pattern as `sysSha256`.

Some results depend on cryptography that the model does not implement. Those models take the
result from pluggable `SvmState` fields: `pdaHandler`, `findPdaHandler` and `keccakHandler`.

- By default they return "no address" and zeros.
- A proof fixes them as hypotheses, as `cpiHandler` does for CPI.
- `SvmMeta` carries them too, so the `SvmState` ↔ `(mem, SvmMeta)` isomorphism in
  `CompileProofs.lean` still holds by `rfl`.

### Notes

- The lowering arms are in `tryLowerAnchorSyscall`, reached from the default arm of
  `tryLowerPrimitiveBody`. They can move into its main match if you prefer.
- Not in this PR: arms in `solanaSyscallSem` and `_spec` theorems like `sysGetRent_spec`. Adding
  the arms also means extending `knownSyscallNames` in `equiv-asymmetric-svm`. I can add both
  here or in a follow-up.
- An earlier version of this patch also had `sol_get_rent_sysvar`. #12 added it upstream, and we
  now use yours. One difference we noticed: on chain, Agave refuses a sysvar destination that is
  not 8-byte aligned, and the program fails. `sysGetRent` accepts any non-null pointer.
  `stackAlloc` buffers are aligned, so this matters only for pointers computed by hand.

### Tests

- `Examples/Syscalls.lean` exercises all six. `svm-runner` checks them against Rust on LiteSVM:
  - Keccak-256 of the instruction data against `sha3`;
  - the PDA and bump against `Address::find_program_address`, and `create_program_address` of the
    same seeds plus the bump giving the same address;
  - the `Program data:` and `Program log:` lines;
  - `abort` ending in `ProgramFailedToComplete`.
- `hardwareIntrinsicRuntimeArity_complete` (`LowerProofs.lean`) covers the new intrinsics.
  `lake build` kernel-checks everything, as before.
- `scripts/build-and-test.sh` passes in full, with `SOLANA_TOOLS` pointing at platform-tools v1.57
  for the Rust baselines. Compiler output stays bit-for-bit reproducible.

### Context

These syscalls come from [sol2lean](https://github.com/Circular-fi/sol2lean). It ports deployed
Anchor programs to lean-svm and checks each port against the deployed ELF on the program's whole
mainnet history, replayed on LiteSVM. Its ports use these syscalls through a local patch, which is
the `LeanSVM/` part of this PR, on `a49cc65`.

- **Serum multisig:** 7 838 / 7 838 mainnet transactions equal.
- **Three programs ported blind by agents,** with the program's mainnet history as the only
  oracle:
  - truth-net: 254 / 254 transactions;
  - orrery: 214 / 214;
  - ncn-snapshot: 4 462 / 4 473. The other 11 are spam that never reaches the program on chain.
    In the replay, the original runs out of compute units and the cheaper port fails with its own
    error.

  Every agent run (12 / 12) produced a port equal to the deployed program. Each leaves every
  account the program owns identical to mainnet today.

On `a49cc65`, the multisig and the 7 agent runs that can still be rebuilt give the same results.
