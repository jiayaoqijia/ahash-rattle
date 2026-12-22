// Copyright 2026 The ahash-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The library, by the names that `cases.rs` calls. The oracle's `api.rs` has the same names over the Rust crate,
// built without a source of random numbers, where its first keys are PI_U64X4 and its second PI2.

pub use ahash::{AHasher, RandomState};

const PI: [u64; 4] = [0x243f_6a88_85a3_08d3, 0x1319_8a2e_0370_7344, 0xa409_3822_299f_31d0, 0x082e_fa98_ec4e_6c89];
const PI2: [u64; 4] = [0x4528_21e6_38d0_1377, 0xbe54_66cf_34e9_0c6c, 0xc0ac_29b7_c97c_50dd, 0x3f84_d5b5_b547_0917];

/// The crate's `AHasher::default` without random numbers: the keys PI
pub fn fixed_hasher() -> AHasher {
    RandomState::with_seeds(PI[0] ^ PI2[0], PI[1] ^ PI2[1], PI[2] ^ PI2[2], PI[3] ^ PI2[3]).build_hasher()
}

/// The crate's `RandomState::with_seed` without random numbers
pub fn with_seed(key: usize) -> RandomState {
    RandomState::from_keys(&PI, &PI2, key)
}
