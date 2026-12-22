# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Every function computes what [`ahash/specs/Lib.antt`](ahash/specs/Lib.antt) defines**, for every seed and input:

- `RandomState::with_seeds` gives the seeds xor four words of pi, and `build_hasher` a hasher whose buffer is the
  first two keys, whose keys are the last two, and whose increments are their odd sums.
- `RandomState::from_keys(a, b, c)` gives the keys that a hasher of the keys `a`, with `c` written, makes from each
  two words of `b`. `new`, `Default`, `with_seed` and `generate_with` give such keys, from keys that the process
  drew from the system, and `AHasher::default` the hasher of some keys.
- `write` adds the length into the buffer and then takes the blocks that `write` of the definition names: one for up
  to 16 bytes, read as `read_small` reads them; the first and the last 16 for up to 32; and for more, the last 32 and
  then each 32 from the start while more than 32 are left.
- `write_u8`, `write_u16`, `write_u32`, `write_u64` and `write_usize` fold the number into the buffer's first word,
  `write_u128` takes the number as one block, and `finish` gives the folded product of the buffer turned by its six
  lowest bits. The hasher stays as it is.

**The functions never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate of this repository uses `unsafe` or calls foreign code; the package `getrandom`, copied from
  getrandom-rattle, asks the kernel for bytes through Rattle's system call. None sets `proved = False`, lists modules
  as `unproved` or adds an axiom.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is the definition aHash's fallback hasher? | Tested only. It is written from the crate's `fallback_hash.rs`, and 16,180 cases give the same results as the crate. No standard defines aHash, and the crate publishes no fixed results |
| What do the standard library's `Hasher` and `BuildHasher` say? | Nothing about an `AHasher`. Their contracts take every number as written as its bytes, and aHash doesn't do that. `AHasher`'s own methods of the same names have the contracts, and a call `hasher.write_u8(x)` takes them. `hash_one` and `Hash` have no contract on the number |
| Is the hash good, or hard to attack? | No claim. aHash is not a cryptographic hash |
| Does the time depend on the seeds or the message? | Nothing is proved about time |
| Which keys the system gave, whether they are random, and that `with_seed` gives the same keys twice | Tested only. A contract can't see what the system answered |
| The AES hasher, `set_random_source`, `AHashMap`, `AHashSet` | Not here. Rattle's hash map with contracts needs a hasher that its `Hasher` model describes, and aHash isn't one: see the [README](README.md#what-is-missing) |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition.** If it copied the crate wrongly, the code would compute something else, and the proofs would
  hold. Against that, the vector test compares the code with the Rust crate.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of the language**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
