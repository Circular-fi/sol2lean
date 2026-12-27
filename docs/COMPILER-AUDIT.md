# The compiler's fixes we do not have

lean-svm is pinned at `a49cc65` (2 December 2026). Between that commit and `f10591b` (26 December, 1 342
commits later) its authors fixed several bugs of the compiler. The new version works for us only with some of its
checks off ([below](#the-newer-version-tried)), so the pin stays for now. This page says whether those bugs reach
our programs.

**One did, and is fixed here.** The others do not reach the 31 programs checked: the 12 generated
programs, their skeletons and the 7 hand ports.

| Bug fixed upstream | Can it reach us? | How it was checked |
|---|---|---|
| `Err.custom 0` is `0`, a success | **Yes.** `#[error_code(offset = 0)]`: a failed constraint was accepted. No program ported so far has an error 0 | `aerr` now gives `Custom(0)` its own value; case `error_zero` of `gen/cases`, against Anchor's ELF |
| The peephole pass drops a write to a register that a caller reads after a call (`83a60f2`) | No | Liveness on the final machine code: no register `r1`–`r5` is read after any of the 10 267 internal calls. The check does see upstream's own example |
| Scratch register `r5` overwritten on an edge between blocks (`9731b50`) | No | It takes a value spilled to the stack, and the pinned allocator never gives `r5` out in a function that spills |
| A buffer of the stack outlives its function, or is read before it is written (`c9ebfe9`, `acf2e32`, `2d2d362`) | Not on anything our tests run | A compiler that fills every buffer with `0xAA` when it is taken and again when its function returns. The 12 programs behave the same on their scenarios, whole histories, variants and explorer calls. Two faulty programs written for the purpose do not |
| A tail call returns to the wrong place under mutual recursion (`c9ebfe9`) | No | No mutual recursion |
| Recovering from a failed system call (`c9ebfe9`, `9731b50`) | No | An error is caught only to log Anchor's lines, then fails again. A system call that ends the program logs none, as with Anchor |
| A definition named like a compiler primitive; `Nat` and `Fin` past 64 bits (`a245b26`, `9731b50`) | No | None of the compiler's 179 names is redefined; `Nat` appears only in proofs |

## The newer version, tried

On 27 December 2026 the 12 programs, their skeletons and the 0.29 vault were compiled with `f10591b`, outside
this repository. All 26 behave as with the pin: no divergence on the scenarios, the histories (16 022
transactions) and the explorer's calls. The update is not made, because it needs more than it brings today:

- **Two checks of the compiler relaxed, one off.** It refuses a handler of errors that logs, then fails again;
  it refuses a stack buffer passed to a function it does not inline, a rule older than its new stack; and its
  check of every write (`TraceSpillSafe`) refuses the 26 programs, since it does not know the heap.
- **At most seven words per call.** Ten functions of the library take their last arguments through memory.
- **Larger programs**: 10 to 32 % more bytes and, on the 6 programs with scenarios, up to 4 % more compute units
  for the median instruction.
- **No proof of our bytes.** Its new theorem about an ELF (`certify --kernel-proof`) does not cover a program
  that calls another one.

Look again when one of these changes: `TraceSpillSafe` accepts heap addresses, or the theorem covers calls.

## What this does not say

- The stack test is as good as the inputs: a path that no scenario, transaction, variant or explorer call takes
  is not covered.
- It covers the bugs their authors found and fixed by 26 December, in the commits whose message or code says so.
- A new port should go through the same checks before it is deployed with this pin.
