// Copyright 2026 The sha1-rattle Authors
// Copyright 2026 The highway-rattle Authors
// Copyright 2026 The ahash-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with what the Rust crate `ahash` 0.8.17 gives.
//!
//! A line is `KIND SEED LENGTH` in base 10, and then the bytes of `cases.rs` in hexadecimal. The kinds are:
//!
//! - `w`: a write of LENGTH bytes, another write, and a copy of the hasher
//! - `n`: numbers of each width
//! - `h`: `hash_one` and `Hash` of values of several types
//! - `d`: the hasher of the first fixed keys, which `AHasher::default` has without random numbers
//! - `s`: `RandomState::with_seed`, with writes and numbers

mod api;
#[path = "../../vector_test/src/bytes.rs"]
mod bytes;
#[path = "../../vector_test/src/cases.rs"]
mod cases;

use std::io::Write;

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    if let Some(folder) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(folder).unwrap();
    }
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = bytes::Random { state: 20261223 };
    let mut lengths: Vec<usize> = (0..=600).collect();
    lengths.extend([1000, 1023, 1024, 1025, 4095, 4096, 65_536, 1 << 20]);
    for _ in 0..200 {
        lengths.push((600 + random.next() % 10_000) as usize);
    }
    for len in lengths {
        for kind in [b'w', b'n', b'h', b'd', b's'] {
            for _ in 0..4 {
                let seed = random.next();
                write!(out, "{} {seed} {len} ", kind as char).unwrap();
                for byte in cases::digests(kind, seed, len) {
                    write!(out, "{byte:02x}").unwrap();
                }
                writeln!(out).unwrap();
            }
        }
    }
}
