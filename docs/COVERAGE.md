# What of Anchor the generator translates

`s2l-model` and `tools/s2l_gen.py` write the validation of a program from its Rust source: the instruction's arguments, the
accounts, their constraints, `init`, and what happens to the accounts at the end. The handlers stay to be written, and
with them what `#[access_control]` calls, which runs just before.

What the generator does not know it refuses, with the name of the construct. A `constraint = …` it cannot translate becomes
a hole instead: a function to write by hand in `Holes.lean`, which returns `false` until then.

## Constructs

Each has a small program in `gen/cases`, built with Anchor and translated. `scripts/gen-cases.sh` sends both the same
transactions and compares the results, the accounts, the events, the return data and the lines logged of an error: 69 programs, 4,075 transactions,
no difference. 6 other programs hold what the generator must refuse.

It then changes a transaction that Anchor accepts, for each instruction and each set of accounts, without knowing the program:
each account (not signing, read-only, another one, elsewhere, another owner, less rent, fewer bytes) and each byte of the
accounts and of the arguments. That makes 101,634 more transactions, with one known difference: where a length is so large
that Rust runs out of heap, the port says that the data is not valid (`rust-heap`, in the [phase-2 report](phase2/REPORT.md)).

| Construct | Translated | Refused |
| --- | --- | --- |
| Accounts | `Account`, `Signer`, `SystemAccount`, `UncheckedAccount`, `AccountInfo`, `Option<…>`; `InterfaceAccount` and `Interface` for SPL's token accounts, mints and programs; `Program<T>` of the crate, of a crate given by a path, and of the System, SPL, Memo and Metadata programs; structs of accounts in others | `LazyAccount`, `Migration`; an account type of a crate that is not read, but for SPL's `Mint` and `TokenAccount` and the loader's `ProgramData` |
| `AccountLoader` | zero-copy types, read in place | a packed type whose fields rustc reorders; `realloc` |
| Sysvars | `Rent`, `Clock`, `EpochSchedule`, `LastRestartSlot`, `SlotHashes` (which always fails, as in Anchor) | the others, `Instructions` among them |
| `init`, `init_if_needed` | accounts of the program, token accounts, associated ones, mints, accounts without a type | with `seeds::program`; an account of another program's type; `extensions::…` of a mint |
| `token::`, `mint::`, `associated_token::` | with Token and Token-2022 | `associated_token::token_program` in 0.28 |
| `seeds`, `bump`, `address`, `owner`, `has_one`, `signer`, `mut`, `executable`, `rent_exempt`, `zero`, `close`, `realloc` | yes, with the expressions below | `zero`, `close` or `realloc` of an account of another program's type |
| Data | integers, floats, booleans, keys, strings, vectors, arrays, options, tuples, structs, enums with values | maps; generic types; a type that reads its bytes itself; an array of elements of no fixed size; a float in an array, a vector or an enum where Borsh refuses a NaN |
| Expressions | functions, methods and traits of the program, `if`, `match`, `let`, closures, options, integers up to 128 bits and every `as` between them, parts of bytes, the iterators of vectors and arrays, `find_program_address`, SHA-256, Keccak-256 | a function with a loop, or with a variable that changes (but an array filled from slices); the raw data of an account; `try_from_slice` |
| Attributes | `#[instruction(..)]`, discriminators and error codes of the program's own, `#[event_cpi]`, `cfg` on features and targets | a macro of the program or of another crate that writes accounts or instructions |

In 0.14, `init`, `realloc`, `AccountLoader`, optional accounts, structs of accounts in others and every sysvar but `Rent` are
refused.

## On published programs

The sample starts from one in four of the 673 programs that `verify.osec.io` listed as verified on 26 December 2026. Their
source was still published for 131 repositories, 93 of them with Anchor crates: every crate in them that declares a
`#[program]` with an instruction counts, 261 in all, copies of a same program included. The generator accepts 195 (75 %).
It refuses the others for the first of these reasons it meets:

| Programs | Reason |
| --- | --- |
| 25 | a type, an id or a constant of a registry or git crate, which the model does not read |
| 12 | accounts, attributes or types written by a macro of another crate |
| 6 | no version of anchor-lang to be found, or no entry point |
| 4 | a name declared twice, or a module whose file is missing |
| 2 | a generic account type |
| 2 | `extensions::` of a mint |
| 15 | one reason each: a size, a method, a type or an attribute of the table above |

"Accepts" means that the generator writes the program, and that its Lean compiles to an ELF. 40 of the 195 were then
[compared with the deployed program](phase2/DEPLOYED.md): one showed a mistake of the generator, now corrected, and none
differs any more. 14 of the 195 programs have holes: 30, out of 2,182 `constraint = …`.
