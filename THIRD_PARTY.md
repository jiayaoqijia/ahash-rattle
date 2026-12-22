# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## ahash

The interface, the hash function and the order of its steps come from the Rust crate
[`ahash`](https://github.com/tkaitchuck/aHash) 0.8.17, by Tom Kaitchuck, under the MIT license or the Apache License,
version 2.0, at your choice. Both texts are in [`licenses/ahash`](licenses/ahash), and their terms still hold for what
was taken.

| Files | Follow |
|:--|:--|
| `ahash/src/hasher.rt`, `ahash/specs/Lib.antt` | `fallback_hash.rs`: `AHasher`, `update`, `hash_in`, `hash_in_long`, `add_length`, `write`, `finish` |
| `ahash/src/operations.rt` | `operations.rs`: `MULTIPLE`, `folded_multiply`, `multiply_halves`, `read_small` |
| `ahash/src/random_state.rt` | `random_state.rs`: `new`, `generate_with`, `from_keys`, `with_seed`, `with_seeds`, the keys drawn once, `BuildHasher` |

## getrandom-rattle

The package `getrandom`, with its specification and proofs, is a copy of the one in
[getrandom-rattle](https://github.com/jiayaoqijia/getrandom-rattle/tree/5a11e8b94711c11a9ac114ee1e27a3f9c3dd82d0) at
commit `5a11e8b94711c11a9ac114ee1e27a3f9c3dd82d0`, by the same author under the GNU General Public License, version 3,
without changes. It draws the random keys. getrandom-rattle follows the Rust crate
[`getrandom`](https://github.com/rust-random/getrandom) 0.4.4, copyright (c) 2018-2026 The rust-random Project
Developers and (c) 2014 The Rust Project Developers, under the [MIT](licenses/getrandom/LICENSE-MIT) or
[Apache-2.0](licenses/getrandom/LICENSE-APACHE) license: the names, the signatures, the error codes and the loop of
`fill_inner`.

## highway-rattle, subtle-rattle, sm3-rattle and sha1-rattle

By the same author, under the GNU General Public License, version 3. This repository started as a copy of
subtle-rattle, the read of a word follows highway-rattle, and the tests, the benchmark and the layout of the pages
are adapted from those ports, with their copyright lines.
