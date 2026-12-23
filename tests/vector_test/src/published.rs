// Copyright 2026 The ahash-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The crate publishes no fixed results, since they may change between versions. These are the checks of its own tests
// that the public interface can make: `test_non_zero` of `lib.rs`, with seeds of zeros for the crate's keys of zeros,
// and that the same seeds give the same hash.

use ahash::{AHasher, RandomState};
use std::hash::{Hash, Hasher};

/// How many checks failed, and how many there are
pub fn check() -> (u32, u32) {
    let mut wrong = 0;
    let mut all = 0;
    let mut see = |right: bool| {
        all += 1;
        if !right {
            wrong += 1;
            println!("wrong: check {}", all);
        }
    };
    let state = RandomState::with_seeds(0, 0, 0, 0);
    let mut hasher1 = state.build_hasher();
    let mut hasher2 = state.build_hasher();
    "foo".hash(&mut hasher1);
    "bar".hash(&mut hasher2);
    see(hasher1.finish() != 0);
    see(hasher2.finish() != 0);
    see(hasher1.finish() != hasher2.finish());
    let mut hasher1 = state.build_hasher();
    let mut hasher2 = state.build_hasher();
    3_u64.hash(&mut hasher1);
    4_u64.hash(&mut hasher2);
    see(hasher1.finish() != 0);
    see(hasher2.finish() != 0);
    see(hasher1.finish() != hasher2.finish());
    // test_hash: 1 << 32 and 1 give different buffers
    let mut hasher1 = state.build_hasher();
    let mut hasher2 = state.build_hasher();
    hasher1.write_u64(1 << 32);
    hasher2.write_u64(1);
    see(hasher1.finish() != hasher2.finish());
    // The same seeds, and the default hasher. A number goes into the buffer only, so the first two seeds change its
    // hash, and the last two don't: they are the keys of the blocks of a write.
    see(RandomState::with_seeds(1, 2, 3, 4).hash_one(5u64) == RandomState::with_seeds(1, 2, 3, 4).hash_one(5u64));
    see(RandomState::with_seeds(1, 2, 3, 4).hash_one(5u64) != RandomState::with_seeds(0, 2, 3, 4).hash_one(5u64));
    see(RandomState::with_seeds(1, 2, 3, 4).hash_one(5u64) == RandomState::with_seeds(1, 2, 3, 5).hash_one(5u64));
    see(RandomState::with_seeds(1, 2, 3, 4).hash_one(&b"x"[..]) != RandomState::with_seeds(1, 2, 3, 5).hash_one(&b"x"[..]));
    let mut hasher1 = AHasher::default();
    let mut hasher2 = AHasher::default();
    hasher1.write(b"aHash");
    hasher2.write(b"aHash");
    see(hasher1.finish() == hasher2.finish());
    // Random keys, as with the crate's default features: `new` and `generate_with` give new keys at each call,
    // `with_seed` and `AHasher::default` the same keys in one process. (`test_unique` and `test_conversion` of
    // `random_state.rs`)
    see(RandomState::new().hash_one(5u64) != RandomState::new().hash_one(5u64));
    see(RandomState::default().hash_one("x") != RandomState::default().hash_one("x"));
    see(RandomState::generate_with(1, 2, 3, 4).hash_one(5u64) != RandomState::generate_with(1, 2, 3, 4).hash_one(5u64));
    see(RandomState::with_seed(7).hash_one(5u64) == RandomState::with_seed(7).hash_one(5u64));
    see(RandomState::with_seed(7).hash_one(5u64) != RandomState::with_seed(8).hash_one(5u64));
    see(RandomState::with_seed(7).hash_one(5u64) != crate::api::with_seed(7).hash_one(5u64));
    // A map of the standard library with this `RandomState`
    let mut map = std::collections::HashMap::with_hasher(RandomState::new());
    map.insert(String::from("lamp"), 7u32);
    map.insert(String::from("desk"), 9u32);
    see(map.get("lamp") == Some(&7) && map.get("desk") == Some(&9) && map.get("door").is_none());
    (wrong, all)
}
