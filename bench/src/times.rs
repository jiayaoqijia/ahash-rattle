// Copyright 2026 The sha1-rattle Authors
// Copyright 2026 The sm3-rattle Authors
// Copyright 2026 The highway-rattle Authors
// Copyright 2026 The ahash-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the hasher. This file also compiles against the Rust crate `ahash`, through another `api`, with which it
// compares: see README.md.

use crate::api::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::hint::black_box;
use std::time::Instant;

fn line(name: &str, best: u64, rounds: u64) {
    let hundredths = best * 100 / rounds;
    println!("{:<34} {:>8}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

// The best of 9 runs of `rounds` calls.
macro_rules! time {
    ($name:expr, $rounds:expr, $body:expr) => {{
        let rounds: u64 = $rounds;
        let mut best = u64::MAX;
        for _ in 0..9 {
            let start = Instant::now();
            for _ in 0..rounds {
                $body;
            }
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        line($name, best, rounds);
    }};
}

pub fn all() {
    let data = black_box(vec![7u8; 1 << 20]);
    let state = black_box(RandomState::with_seeds(1, 2, 3, 4));

    println!("write and finish");
    for (name, len, rounds) in [
        ("  0 bytes", 0, 1_000_000),
        ("  8 bytes", 8, 1_000_000),
        ("  16 bytes", 16, 1_000_000),
        ("  32 bytes", 32, 1_000_000),
        ("  64 bytes", 64, 500_000),
        ("  256 bytes", 256, 200_000),
        ("  1024 bytes", 1024, 50_000),
        ("  1048576 bytes", 1 << 20, 50),
    ] {
        time!(name, rounds, {
            let mut hasher = state.build_hasher();
            hasher.write(black_box(&data[..len]));
            black_box(hasher.finish());
        });
    }
    time!("hash_one of a u64", 1_000_000, {
        black_box(state.hash_one(black_box(12345u64)));
    });
    time!("hash_one of a str of 10 bytes", 1_000_000, {
        black_box(state.hash_one(black_box("aHash-text")));
    });
    time!("RandomState::new and hash_one of a u64", 1_000_000, {
        black_box(RandomState::new().hash_one(black_box(12345u64)));
    });
    time!("write_u64 four times, finish", 1_000_000, {
        let mut hasher = state.build_hasher();
        hasher.write_u64(black_box(1));
        hasher.write_u64(black_box(2));
        hasher.write_u64(black_box(3));
        hasher.write_u64(black_box(4));
        black_box(hasher.finish());
    });
}
