# Upstreaming vendor/patches/0001 to lean-svm

`0001-Add-seven-syscalls-for-Anchor-compatible-programs.patch` is our local patch, rebased on
lean-svm `67fed83` (main at the time), as a pull request:

- the new lowering arms are moved into `tryLowerAnchorSyscall`, so upstream's
  `tryLowerPrimitive_redArg_rejects_dropped_param` proof keeps checking;
- `hardwareIntrinsicRuntimeArity_complete` is extended;
- `Examples/Syscalls.lean` is added, with its test in `svm-runner`;
- `scripts/build-and-test.sh` passes in full.

`PR.md` is the pull-request description (replace `LINK` with this repository's URL).

To open it, from a fork of https://github.com/aeyakovenko/lean-svm:

```sh
git clone https://github.com/<you>/lean-svm && cd lean-svm
git checkout -b sol2lean-syscalls 67fed83
git am /path/to/0001-Add-seven-syscalls-for-Anchor-compatible-programs.patch
git push -u origin sol2lean-syscalls      # then open the PR on GitHub with PR.md as its text
```

Once it is merged, sol2lean can move its pin to upstream and drop `vendor/patches/0001`.
