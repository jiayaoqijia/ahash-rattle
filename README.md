<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">ahash-rattle</h1>

<p align="center">
  <strong>The hash function aHash, proved equal to a written definition</strong>
  <br />
  The fallback hasher of the Rust crate <a href="https://github.com/tkaitchuck/aHash"><code>ahash</code></a> rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20ahash%200.8.17-16%2C180%20cases-blue" alt="tested against ahash 0.8.17: 16,180 cases" /></a>
  <a href="#what-the-proofs-rest-on"><img src="https://img.shields.io/badge/constant%20time-not%20proved-red" alt="constant time: not proved" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/tkaitchuck/aHash"><img src="https://img.shields.io/badge/port%20of-ahash-dea584?logo=rust&amp;logoColor=white" alt="port of: ahash" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!CAUTION]
> **aHash is not a cryptographic hash, and nothing is proved about time.** It is meant to keep the keys of a map from
> being chosen to collide, while its seeds are secret. Nothing here proves how well it does that. The code branches on
> the number of bytes only, but the time of the compiled code is neither proved nor measured.

> [!IMPORTANT]
> **This is one of the crate's two hashers: the fallback.** `ahash` picks one when it is compiled: the AES hasher if
> the target has AES instructions (as with `-C target-cpu=native` on most x86-64 machines), and else the fallback,
> which a plain `cargo build` for x86-64 gives. The two give different numbers. **Proved:** every write and `finish`
> give what the definition here says, for every seed and input, and random keys are the definition's mix of keys
> that the process drew from the system. **Only tested:** that the definition is the crate's fallback hasher, in
> 16,180 cases. **Missing:** the AES hasher, `set_random_source`, and `AHashMap` and `AHashSet`, because Rattle's
> hash maps promise nothing for a hasher like aHash (see [What is missing](#what-is-missing)). **Limits:** the
> standard library's `Hasher` contracts say nothing about an `AHasher`; nothing is proved about which keys the system
> gave, or about time; and **it is about 1.5 times slower than the crate**; see [Benchmarks](#benchmarks).

aHash is a fast keyed hash for hash maps, by Tom Kaitchuck. Its fallback hasher keeps a buffer of two words and two
keys, and each block of 16 bytes goes in through a product of 64 by 64 bits whose halves are folded into the buffer.
This library has the crate's `AHasher` and `RandomState`, with seeds that the program gives.

```rust
use ahash::RandomState;

let state = RandomState::with_seeds(1, 2, 3, 4);
let mut hasher = state.build_hasher();
hasher.write(b"lamp");
hasher.write_u64(7);
assert!(hasher.finish() == 0x261c_7646_a61b_e462);
```

| Claim | Basis |
|:--|:--|
| `write`, `write_u8` to `write_u128`, `write_usize` and `finish` give the definition's values, for every seed and input | **Proved** |
| `with_seeds`, `from_keys` and `build_hasher` give the definition's keys | **Proved** |
| `RandomState::new`, `with_seed`, `generate_with` and `AHasher::default` give the definition's mix of some keys | **Proved**; which keys, only **tested** |
| Nothing reads or writes memory that it shouldn't, and no call panics | **Proved**, for every input |
| It gives the same results as the crate's fallback hasher, in 16,180 cases | **Tested** |
| The standard library's `Hasher` contracts say what an `AHasher` gives | **No**: see [What is proved](#what-is-proved) |
| It takes the same time for every seed | **No claim** |
| It is as fast as the Rust crate | **No**: about 1.5 times slower on long writes |

**Related work.** The crate's [README](https://github.com/tkaitchuck/aHash) compares aHash with other hashes for maps.
This port proves that the code computes its definition, and says nothing of its quality.

## Features

- **The fallback hasher of `ahash` 0.8.17**, as the crate builds it on x86-64 without AES: `AHasher` with `write`,
  the writes of numbers and `finish`, `Default` and `Clone`, and `RandomState` with `new`, `Default`, `with_seed`,
  `generate_with`, `with_seeds`, `build_hasher`, `hash_one` and `BuildHasher`.
- **Random keys from the system**, through [getrandom-rattle](https://github.com/jiayaoqijia/getrandom-rattle), as
  the crate draws them with its default features.
- **Proved from a definition** of about 80 lines, whose parts have the names of the crate's.
- **No `unsafe`.**

## Quickstart

You need x86-64 Linux, gcc, Python 3, Rust and [Bazelisk](https://bazel.build/install/bazelisk), installed as `bazel`.
Rattle has no package manager and no binary release, so build its compiler from source first. That takes four to six
hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more. Then, from a folder that has the checkout `rattle` built in it:

```bash
git clone https://github.com/jiayaoqijia/getrandom-rattle.git
git clone https://github.com/jiayaoqijia/ahash-rattle.git
cd ahash-rattle

# Check every proof, and run the example
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
(cd tests/oracle && cargo run --release -- ../vectors/ahash.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/ahash.txt

# Time it, here and in Rust
bazel run //bench
(cd bench/rust && cargo run --release)
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a few minutes more. Don't build the oracle with `-C target-cpu=native` or `+aes`: then the
crate uses its AES hasher, and every case fails.

### In your own project

Add the three modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "getrandom_rattle")
local_path_override(module_name = "getrandom_rattle", path = "../getrandom-rattle")

bazel_dep(name = "ahash_rattle")
local_path_override(module_name = "ahash_rattle", path = "../ahash-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@ahash_rattle//ahash",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition of the fallback hasher on numbers and lists of bytes, [`ahash/specs/Lib.antt`](ahash/specs/Lib.antt).
These are its main parts:

```
-- A block of two words: xor the keys, a product of 128 bits, and its halves into the buffer; the keys go up
absorb low high it = let p = product (bit_xor low it.k0) (bit_xor high it.k1) in
    record it { b0 = (it.b1 + p / 2 ^ 64) % 2 ^ 64; b1 = bit_xor (rotate_left 64 it.b0 25) (bit_and p (2 ^ 64 - 1));
                k0 = (it.k0 + it.i0) % 2 ^ 64; k1 = (it.k1 + it.i1) % 2 ^ 64 }

-- A write: the length into the buffer, then one block, two, or the last 32 bytes and each 32 from the start
write bytes it = ...

-- A number: folded into the buffer's first word
update x it = record it { b0 = folded (bit_xor x it.b0) multiple }

finish it = rotate_left 64 (folded it.b0 it.b1) (bit_and it.b0 63)
```

```mermaid
flowchart LR
    src["<b>ahash/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>ahash/specs</b><br/>aHash as a definition"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>ahash/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

A contract sees an `AHasher` as `specs.Hasher`, its six words, and a `RandomState` as `specs.Keys`, its four.

| Function | Promise |
|:--|:--|
| `RandomState::with_seeds` | `seeded`: each seed xor a word of pi |
| `RandomState::build_hasher` | `start`: the buffer, the keys and their odd increments from the four keys |
| `RandomState::from_keys(a, b, c)` | `mixed`: a hasher of the keys `a` with `c` written hashes each two words of `b` into a key |
| `RandomState::new`, `Default` | `mixed a b c`, for some keys `a` and `b` and number `c` |
| `RandomState::with_seed(c)` | `mixed a b c`, for some keys `a` and `b` |
| `RandomState::generate_with(k0, k1, k2, k3)` | `mixed a (keys k0 k1 k2 k3) c`, for some keys `a` and number `c` |
| `AHasher::default` | `start` of some keys |
| `AHasher::write` | `write` of the definition |
| `write_u8`, `write_u16`, `write_u32`, `write_u64`, `write_usize` | `update` of the number |
| `write_u128` | `wide`: the number as one block |
| `finish` | `finish` of the definition, and the hasher stays as it is |
| `Clone` | An equal hasher |

**The standard library's traits.** Rattle's `Hasher` trait says that a number is written as its bytes, the lowest
first. aHash doesn't do that: `write_u64(x)` folds `x` into the buffer, and isn't `write` of its eight bytes. So the
impl of `Hasher` keeps the trait's default, which promises nothing, and `AHasher` has methods of its own with the same
names and the contracts above. A call such as `hasher.write_u64(x)` takes them. A call through the trait, as `Hash`
makes and `hash_one` does, gets the same numbers but no contract on them.

**Random keys.** The process draws 80 bytes from the system once, at the first call that needs them: two sets of four
keys, and two numbers for the count of `new`. A contract can't see what the system gave, so the promises of `new`,
`with_seed`, `generate_with` and `AHasher::default` say only that their keys are the definition's mix of some keys.
They don't say that the keys are random, or that `with_seed` gives the same keys twice in one process; the tests
check that.

The [example](example/src/main.rt) proves that the hash of a record of a name and a number, with given seeds, is
`finish (update number (write name (start (seeded …))))`.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. Compare [`Lib.antt`](ahash/specs/Lib.antt) with the crate's `src/fallback_hash.rs`. No standard defines aHash,
  and the crate publishes no fixed results: the vector test compares the code with the crate.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

**Nothing is proved about time.** A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 366 | 134 | 30 |

The proofs are one loop invariant, the pairs of 32 bytes from the start so far went in after the last 32 bytes, and
three answers that name the keys that the process drew.
Rattle's default tactic proves the rest, since the definition follows the code step by step: the product of 128 bits
and its halves, the reads of words in little-endian order, and the three lengths of a write.

## Design

A hasher is six words: the buffer `b0`, `b1`, the keys `k0`, `k1` and their increments `i0`, `i1`, which are odd so
that the keys never stop changing. A write first adds its length into `b0`, then each block of 16 bytes is two words:
each xor a key, multiplied in 128 bits, the upper half added to `b1` to make the new `b0`, and the lower half xor `b0`
turned by 25 to make the new `b1`. The keys then go up by their increments. A number is folded into `b0` alone, and
`finish` folds the product of `b0` and `b1` and turns it by the six lowest bits of `b0`.

### What differs from the crate

- The crate keeps the keys of a long write in a vector register, and has a path of its own for 33 to 64 bytes. Here
  the hasher's fields stay where they are, and 33 to 64 bytes take the loop of longer writes, which reads them in the
  same order, as the crate's comment says.
- The crate counts the calls of `new` from the address of a constant, and adds the address of a static each time.
  Here the start and the step of the count come from the system, with the keys. Both make a new number at each call.
- `RandomState::from_keys`, which the crate keeps private, is public here, so that its keys can be compared with the
  crate's.
- The methods of `Hasher` are also methods of `AHasher` itself, so that they can have contracts. Code that calls them
  is the same.

## API

| Part | Available |
|:--|:--|
| `AHasher` | `write`, `write_u8`, `write_u16`, `write_u32`, `write_u64`, `write_u128`, `write_usize`, `finish`, `Default`, `Clone`, `Hasher` |
| `RandomState` | `new`, `Default`, `with_seed`, `generate_with`, `with_seeds`, `from_keys`, `build_hasher`, `hash_one`, `Clone`, `BuildHasher` |

### What is missing

- The AES hasher, and the choice between the two.
- `set_random_source`, which takes a `dyn` source of numbers, and the crate's features that pick its source.
- **`AHashMap` and `AHashSet`.** Rattle's hash map that has contracts promises a lookup only if its hasher gives each
  key one number through the `Hasher` trait's model, where a number is written as its bytes. aHash writes a number
  otherwise, so no model of an `AHasher` can say what it gives, and every promise of such a map would hold for no key.
  Rattle's map for code in the Rust dialect, which promises nothing but memory safety, works with this
  `RandomState`, as [`published.rs`](tests/vector_test/src/published.rs) shows:
  `HashMap::with_hasher(RandomState::new())`.
- The specialised hashers of nightly Rust, and `Debug`.

## Use it with an AI model

[`skills/ahash-rattle`](skills/ahash-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, what the library doesn't promise, and how to use the contracts in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/ahash-rattle
/plugin install ahash-rattle@ahash-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/ahash-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Give each record a 64-bit hash with aHash and fixed seeds, and prove which number it is from the definition.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`ahash/src`](ahash/src) | The code, with its contracts |
| [`ahash/specs`](ahash/specs) | aHash's fallback hasher as a definition |
| [`ahash/proofs`](ahash/proofs) | The proofs |
| [`example`](example) | A small program with contracts, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program computes 16,180 cases, and compares each with what the Rust crate 0.8.17 gives, built without its
random seeds and without AES. They write every length up to 600 bytes and some longer ones up to 1 MiB, each four times
in five kinds: `with_seed`, whose keys the crate then mixes from two sets of words of pi, as `from_keys` does here; a
write, then another, and a copy of the hasher that goes on in another way; numbers of every width, signed and unsigned,
with `finish` after each; `hash_one` and `Hash` of numbers, slices, strings and tuples; and the hasher of the crate's
fixed keys. The bytes are random, all 0, all 255 or counting up, and the seeds random, all zeros or all ones.

The crate publishes no fixed results, since they may change between versions. The same program makes the checks of the
crate's own tests that the public interface allows, 18 in all, with those of random keys: `new` and `generate_with` give
new keys at each call, and `with_seed` the same keys for the same seed. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Twenty-five planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time. For each,
the build's log shows a goal that stays open, not only a name that went missing:

- a number is folded into `b0` with `b1` in place of `b0`
- `hash_in` turns `b0` by 24, not 25
- `hash_in` gives the second key the first increment
- `hash_in` adds the lower half of the product to make `b0`
- `folded_multiply` multiplies by the other operand xor 1
- a long write takes one pair of blocks too few
- a long write reads its pairs one byte late
- a write of 16 bytes takes the path of 32
- a write of 8 bytes is read as two words
- a write of 17 to 32 bytes reads its first word twice
- `read_small` takes the first byte for the last
- `read_small` takes the first four bytes for the last
- the length goes into the buffer without the multiply
- `finish` turns by five bits of `b0`, not six
- `write_u128` swaps the halves of the number
- `with_seeds` has a word of pi one off
- `build_hasher` makes an even increment
- the fixed keys of `Default` have a word one off
- `write_u16` folds only the low byte
- `from_keys` makes the first key from the first and the second word, not the first and the third
- `from_keys` leaves out the number `c`
- `from_keys` swaps the hasher's first two keys
- `mix` writes the second word first
- `with_seed` takes a new number in place of its seed
- `generate_with` takes the drawn keys in place of its four seeds

For the first 23, a goal stays open, and no proof written by hand had to be removed. For the last two, the proof by
hand of the contract no longer fits, and the build names the value in which the two sides differ: the seed, and the
four words.

</details>

## Benchmarks

The lower the better. `Rust` is `ahash` 0.8.17 with its default features, by rustc 1.97 with LTO, and the last column
has AVX2 for the whole program, which still gives the fallback hasher.

| What | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `build_hasher`, `write` and `finish`, 0 bytes | 6.42 ns | 5.25 ns | 10.4 ns |
| the same, 8 bytes | 6.15 ns | 5.25 ns | 7.47 ns |
| the same, 32 bytes | 7.88 ns | 6.54 ns | 7.17 ns |
| the same, 64 bytes | 14.0 ns | 9.80 ns | 9.86 ns |
| the same, 1 KiB | 136 ns | 93.1 ns | 149 ns |
| the same, 1 MiB | 135 µs | 92.2 µs | 117 µs |
| `hash_one` of a `u64` | 2.03 ns | 1.81 ns | 2.69 ns |
| `hash_one` of a `str` of 10 bytes | 6.60 ns | 4.43 ns | 7.98 ns |
| `RandomState::new` and `hash_one` of a `u64` | 13.7 ns | 21.1 ns | 22.2 ns |
| `write_u64` four times and `finish` | 4.83 ns | 4.70 ns | 6.63 ns |

**This port is about 1.5 times slower than the crate on long writes, and up to 1.5 times on short ones.** Both do
one product of 128 bits for each 16 bytes. The crate keeps the keys of a long write in a vector register, and has
written its paths so that the compiler keeps the hasher in registers; this port keeps the fields of the struct. Where
the time goes isn't measured. `RandomState::new` is faster here, where the count is one atomic add of 1 and the
keys are read from a `OnceLock`; why the crate takes longer isn't measured either.

These are the best of 5 runs, on a shared cloud machine that was busy (Intel Xeon at 2.2 GHz), so small
differences mean little. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Which hasher do I get from `ahash` in Rust?

The one that its build script picks for the target: the AES hasher if the target's features have `aes`, and else the
fallback. `cargo build` for x86-64 has no `aes` unless you ask for it with `-C target-cpu` or `-C target-feature`, so it
gives the fallback, which is this one.

### Can I use it for a hash map whose keys come from strangers?

That is what aHash is for, with secret random keys, which `RandomState::new` draws from the system. Nothing here
proves how hard the hash is to attack, or that the keys are random, and nobody has audited this code.

### Why do numbers not depend on the last two seeds?

`write_u64` and the others fold a number into the buffer, which comes from the first two seeds, and `finish` reads the
buffer alone. The last two seeds are the keys of the blocks of `write`. The crate does the same.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `ahash` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definition in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //ahash:ahash.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug in it, please report it
[privately](https://github.com/jiayaoqijia/ahash-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

ahash-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with
its source.

The interface and the definition follow [`ahash`](https://github.com/tkaitchuck/aHash) by Tom Kaitchuck, under the MIT
license or the Apache License 2.0, whose texts are in [`licenses/ahash`](licenses/ahash). He has no part in this port.
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
