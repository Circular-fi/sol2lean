## Seven syscalls for Anchor-compatible programs

This adds the syscalls that Rust/Anchor programs use and that lean-svm does not lower yet:

| Lean (`LeanSVM`) | sBPF syscall | Used for |
|---|---|---|
| `keccak256 slices n out` | `sol_keccak256` | `solana_program::keccak::hash` |
| `tryFindProgramAddress seeds n progId out bump` | `sol_try_find_program_address` | `Pubkey::find_program_address`, Anchor's `seeds = …, bump` |
| `createProgramAddress seeds n progId out` | `sol_create_program_address` | `Pubkey::create_program_address`, `seeds = …, bump = b` |
| `getRent out` | `sol_get_rent_sysvar` | `Rent::get()`, Anchor's rent-exemption checks |
| `logData slices n` | `sol_log_data` | `emit!` events (`Program data:` lines) |
| `logBuf ptr len` | `sol_log_` over a runtime buffer | `msg!` with arguments |
| `abort` | `abort` | Rust panics (`ProgramFailedToComplete`) |

Each one is:

- a `@[noinline] def sys… (…) (s : SvmState) : SvmStep …` model in `Runtime.lean`, transparent
  and axiom-free;
- a `SolanaM` wrapper;
- an entry in `hardwareIntrinsicRuntimeArity?`, `tryLowerPrimitive` and `containsSyscall`, the
  same pattern as `sysSha256`.

Models whose result depends on cryptography the model does not implement take it from pluggable
`SvmState` fields: `pdaHandler`, `findPdaHandler`, `keccakHandler`. They default to
"no address" / zeros, and a proof fixes them as hypotheses, as `invokeHandler` does for CPI.

### Notes

- `tryLowerPrimitive_redArg_rejects_dropped_param` reduces `tryLowerPrimitive` with `dsimp only`.
  Seven more arms inside its `match` made that exceed `dsimp`'s step budget. So the new arms live
  in `tryLowerAnchorSyscall`, reached from the default arm, and the proof is unchanged.
- On chain, `sol_get_rent_sysvar` refuses a destination that is not 8-byte aligned. The doc
  comment says so, and the example reads into a `stackAlloc` buffer.

### Tests

- `Examples/Syscalls.lean` exercises all seven. `svm-runner` checks them against Rust on LiteSVM:
  - Keccak-256 of the instruction data against `sha3`;
  - the PDA and bump against `Address::find_program_address`, and `create_program_address` of the
    same seeds plus the bump giving the same address;
  - the Rent sysvar bytes against LiteSVM's;
  - the `Program data:` and `Program log:` lines;
  - `abort` ending in `ProgramFailedToComplete`.
- `hardwareIntrinsicRuntimeArity_complete` (`LowerProofs.lean`) is extended to the new
  intrinsics. `lake build` kernel-checks everything, as before.
- `scripts/build-and-test.sh` passes in full (with `SOLANA_TOOLS` pointing at platform-tools
  v1.57 for the Rust baselines). Compiler output stays bit-for-bit reproducible.

### Context

These come from [sol2lean](LINK), which ports deployed Anchor programs to lean-svm and checks
each port against the deployed ELF on the program's whole mainnet history. With them, generated
ports of eight Anchor programs match their originals: the Serum multisig on its 7 838 mainnet
transactions, and a commit–reveal voting program ported blind by agents. They have been in use
there, as a local patch on `1f8b057`, through all of that work.
