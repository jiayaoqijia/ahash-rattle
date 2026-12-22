---
name: ahash-rattle
description: "Use ahash-rattle, the hash function aHash (the fallback hasher of the crate ahash 0.8.17) with proofs, for Rattle. Use when Rattle code (.rt files) hashes bytes or numbers with aHash, uses `AHasher`, `RandomState::new` or `RandomState::with_seeds`, when porting Rust code that uses the `ahash` crate, or when a proof has to say which number a record hashes to."
license: GPL-3.0-only
---

# ahash-rattle

aHash's fallback hasher, with the interface of the Rust crate `ahash` 0.8.17: `AHasher` and `RandomState` with seeds
that the program gives, or with random keys from the system. Its contracts are proved from a definition, so your proofs
can build on them.

Before you use it, know what it doesn't give:

- **It is the fallback hasher only.** The crate builds its AES hasher instead when the target has AES instructions
  (`-C target-cpu=native`, `+aes`), and that one gives other numbers. Tell the user which numbers to expect.
- **aHash is not a cryptographic hash**, and nothing is proved about time or about collisions.
- **Random keys come from the system** through getrandom-rattle, as with the crate's default features:
  `RandomState::new`, `Default`, `with_seed`, `generate_with` and `AHasher::default`. Their contracts say only that
  the keys are the definition's mix of some keys, since no contract sees what the system gave. These functions are
  `#[unconfined]` and `#[partial]`: they ask the system, and end the program if it gives nothing.
- **The standard library's `Hasher` contracts say nothing about an `AHasher`**, because aHash doesn't write a number
  as its bytes. `AHasher`'s own methods have the contracts. `Hash` and `hash_one` give the same numbers with no
  contract on them.
- **Not here:** `AHashMap`, `AHashSet` (Rattle's map with contracts needs a hasher that the `Hasher` model
  describes, and aHash isn't one), `set_random_source`, `Debug`. This is research code that nobody has audited.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for checkouts of `ahash-rattle` and `getrandom-rattle`. If there are none, clone
   `https://github.com/jiayaoqijia/ahash-rattle.git` and `https://github.com/jiayaoqijia/getrandom-rattle.git` beside
   the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "getrandom_rattle")
   local_path_override(module_name = "getrandom_rattle", path = "../getrandom-rattle")

   bazel_dep(name = "ahash_rattle")
   local_path_override(module_name = "ahash_rattle", path = "../ahash-rattle")
   ```

3. Add `"@ahash_rattle//ahash"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts. Copy from it, since every build of the library checks it.

## Call it

```rattle
use ahash::{AHasher, RandomState};

let state = RandomState::with_seeds(1, 2, 3, 4);
let mut hasher = state.build_hasher();   // the method of RandomState, which has a contract
hasher.write(name);                      // each write takes its length too: two writes aren't one of both
hasher.write_u64(number);
let h: u64 = hasher.finish();            // the hasher stays as it is
let k: u64 = state.hash_one(key);        // through `Hash`: the same number, no contract on it
```

## Prove with it

A contract sees an `AHasher` as `specs.Hasher` (six words) and a `RandomState` as `specs.Keys`. `Rattle.ahash.specs`
has the words:

| After | The fact is |
|:--|:--|
| `RandomState::with_seeds(a, b, c, d)` | `result ≡ seeded a b c d` |
| `state.build_hasher()` | `result ≡ start state.now` |
| `RandomState::from_keys(&a, &b, c)` | `result ≡ mixed (keys_of a.now) (keys_of b.now) c` |
| `RandomState::new()` | `(a : Keys) × (b : Keys) × (c : ℕ) × (result ≡ mixed a b c)` |
| `AHasher::default()` | `(s : Keys) × (result ≡ start s)` |
| `h.write(b)` | `h.new ≡ write b.now h.old` |
| `h.write_u64(x)`, and `u8`, `u16`, `u32`, `usize` | `h.new ≡ update x h.old` |
| `h.write_u128(x)` | `h.new ≡ wide x h.old` |
| `h.finish()` | `result ≡ finish h.now` |

So a function has a contract such as this one, from the example, and Rattle's default tactic proves it:

```rattle
ghost { from Rattle.ahash.specs use finish, seeded, start, update, write };

#[total]
pub fn record_hash(seeds: (u64, u64, u64, u64), name: &[u8], number: u64) -> u64
    ensures { result ≡ finish (update number (write name.now (start (seeded seeds.0 seeds.1 seeds.2 seeds.3)))) }
{
    let state = RandomState::with_seeds(seeds.0, seeds.1, seeds.2, seeds.3);
    let mut hasher = state.build_hasher();
    hasher.write(name);
    hasher.write_u64(number);
    hasher.finish()
}
```

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
