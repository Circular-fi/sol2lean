# Upstreaming vendor/patches/0001 to lean-svm

`0001-Add-six-syscalls-for-Anchor-compatible-programs.patch` is our local patch as a pull request
on lean-svm `a49cc65` (main at the time):

- `sol_get_rent_sysvar` is no longer in it: lean-svm added it upstream (#12), and sol2lean uses
  that one;
- the new lowering arms are in `tryLowerAnchorSyscall`, reached from the default arm of
  `tryLowerPrimitiveBody`;
- the three pluggable handlers are mirrored in `SvmMeta` (`CompileProofs.lean`), so that the
  `SvmState` ↔ `(mem, SvmMeta)` isomorphism still holds;
- `hardwareIntrinsicRuntimeArity_complete` is extended;
- `Examples/Syscalls.lean` is added, with its test in `svm-runner`;
- `scripts/build-and-test.sh` passes in full.

`vendor/patches/0001` is the `LeanSVM/` part of this patch, byte for byte.

`PR.md` is the pull-request description.

To open it, from a fork of https://github.com/aeyakovenko/lean-svm:

```sh
git clone https://github.com/<you>/lean-svm && cd lean-svm
git checkout -b sol2lean-syscalls a49cc65
git am /path/to/0001-Add-six-syscalls-for-Anchor-compatible-programs.patch
git push -u origin sol2lean-syscalls      # then open the PR on GitHub with PR.md as its text
```

Once it is merged, sol2lean can move its pin to upstream and drop `vendor/patches/0001`.
