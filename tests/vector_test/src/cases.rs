// Copyright 2026 The ahash-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The results of one line of the test file, as bytes, one after the other. tests/oracle compiles this file too, with
// an `api` over the Rust crate, so both programs make the same calls.

use crate::api::{RandomState, fixed_hasher, with_seed};
use crate::bytes::Random;
use std::hash::{BuildHasher, Hash, Hasher};

pub fn digests(kind: u8, seed: u64, len: usize) -> Vec<u8> {
    let mut random = Random { state: seed };
    let mut out: Vec<u8> = Vec::new();
    let state = if kind == b's' { with_seed(random.next() as usize) } else { seeds(&mut random) };
    match kind {
        b's' => {
            writes(&mut random, &mut out, &state, len);
            numbers(&mut random, &mut out, &state);
        }
        b'w' => writes(&mut random, &mut out, &state, len),
        b'n' => numbers(&mut random, &mut out, &state),
        b'h' => values(&mut random, &mut out, &state, len),
        _ => fixed(&mut random, &mut out, len),
    }
    out
}

fn put(out: &mut Vec<u8>, word: u64) {
    out.extend_from_slice(&word.to_le_bytes());
}

/// Seeds, with some of zeros and of ones
fn seeds(random: &mut Random) -> RandomState {
    match random.next() % 8 {
        0 => RandomState::with_seeds(0, 0, 0, 0),
        1 => RandomState::with_seeds(u64::MAX, u64::MAX, u64::MAX, u64::MAX),
        _ => RandomState::with_seeds(random.next(), random.next(), random.next(), random.next()),
    }
}

/// `len` bytes of one of five kinds
fn bytes(random: &mut Random, len: usize) -> Vec<u8> {
    let kind = random.next() % 5;
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < len {
        let byte = match kind {
            0 => 0,
            1 => 255,
            2 => i as u64 & 255,
            _ => random.next() >> 56,
        };
        out.push(byte as u8);
        i += 1;
    }
    out
}

/// One write, then another of another length, with `finish` after each
fn writes(random: &mut Random, out: &mut Vec<u8>, state: &RandomState, len: usize) {
    let data = bytes(random, len);
    let mut hasher = state.build_hasher();
    hasher.write(&data);
    put(out, hasher.finish());
    let other = (random.next() % 80) as usize;
    let more = bytes(random, other);
    hasher.write(&more);
    put(out, hasher.finish());
    let mut copy = hasher.clone();
    copy.write(&data[..len / 2]);
    put(out, copy.finish());
    put(out, hasher.finish());
}

/// Numbers of each width, with `finish` after each
fn numbers(random: &mut Random, out: &mut Vec<u8>, state: &RandomState) {
    let mut hasher = state.build_hasher();
    let mut i = 0;
    while i < 12 {
        let x = random.next();
        match random.next() % 12 {
            0 => hasher.write_u8((x >> 56) as u8),
            1 => hasher.write_u16((x >> 48) as u16),
            2 => hasher.write_u32((x >> 32) as u32),
            3 => hasher.write_u64(x),
            4 => hasher.write_u128(((x as u128) << 64) | random.next() as u128),
            5 => hasher.write_usize(x as usize),
            6 => hasher.write_i8(((x >> 56) as u8).cast_signed()),
            7 => hasher.write_i16(((x >> 48) as u16).cast_signed()),
            8 => hasher.write_i32(((x >> 32) as u32).cast_signed()),
            9 => hasher.write_i64(x.cast_signed()),
            10 => hasher.write_i128((((x as u128) << 64) | random.next() as u128).cast_signed()),
            _ => hasher.write_isize(x.cast_signed() as isize),
        }
        put(out, hasher.finish());
        i += 1;
    }
}

/// `hash_one` and `Hash` of values of several types
fn values(random: &mut Random, out: &mut Vec<u8>, state: &RandomState, len: usize) {
    let data = bytes(random, len);
    let x = random.next();
    put(out, state.hash_one(x));
    put(out, state.hash_one((x >> 32) as u32));
    put(out, state.hash_one(&data[..]));
    put(out, state.hash_one((x, (x >> 8) as u16)));
    let mut hasher = state.build_hasher();
    data.hash(&mut hasher);
    x.hash(&mut hasher);
    put(out, hasher.finish());
    let other = state.clone();
    put(out, other.hash_one(x ^ 1));
    let mut text = String::new();
    let mut i = 0;
    while i < len % 40 {
        text.push((b'a' + (data[i] % 26)) as char);
        i += 1;
    }
    put(out, state.hash_one(text.as_str()));
}

/// The hasher of the crate's first fixed keys
fn fixed(random: &mut Random, out: &mut Vec<u8>, len: usize) {
    let data = bytes(random, len);
    let mut hasher = fixed_hasher();
    put(out, hasher.finish());
    hasher.write(&data);
    put(out, hasher.finish());
    hasher.write_u64(random.next());
    put(out, hasher.finish());
}
