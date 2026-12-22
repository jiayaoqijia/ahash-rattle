// Copyright 2026 The sha1-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The numbers that a line of the test file names. tests/oracle compiles this file too.

/// SplitMix64, by Sebastiano Vigna (public domain).
pub struct Random {
    pub state: u64,
}

impl Random {
    pub fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }

    /// 128 random bits
    pub fn wide(&mut self) -> u128 {
        let high = self.next() as u128;
        let low = self.next() as u128;
        (high << 64) | low
    }
}
