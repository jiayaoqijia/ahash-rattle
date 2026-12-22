// Copyright 2026 The ahash-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The Rust crate, by the names that `cases.rs` calls, built without a source of random numbers.

pub use ahash::{AHasher, RandomState};

pub fn fixed_hasher() -> AHasher {
    AHasher::default()
}

pub fn with_seed(key: usize) -> RandomState {
    RandomState::with_seed(key)
}
