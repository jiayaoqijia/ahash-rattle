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

The library depends on [getrandom-rattle](https://github.com/jiayaoqijia/getrandom-rattle), by the same author under
the GNU General Public License, version 3, for its random keys. It is a module of its own, and none of its files is
copied here.

## highway-rattle, subtle-rattle, sm3-rattle and sha1-rattle

By the same author, under the GNU General Public License, version 3. This repository started as a copy of
subtle-rattle, the read of a word follows highway-rattle, and the tests, the benchmark and the layout of the pages
are adapted from those ports, with their copyright lines.
