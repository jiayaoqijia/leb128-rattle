// Copyright 2026 The leb128-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times writing and reading 1,000 numbers. This file also compiles against the Rust crate `leb128`, with which it
// compares: see README.md.

use std::hint::black_box;
use std::time::Instant;

const COUNT: usize = 1000;
const RUNS: usize = 27;
const ROUNDS: usize = 200;

// Numbers of `bits` bits, or of a random width up to 64 if `bits` is 0.
fn numbers(bits: u32) -> Vec<u64> {
    let mut list: Vec<u64> = Vec::new();
    let mut state: u64 = 20261220;
    for _ in 0..COUNT {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let width = if bits == 0 { 1 + (state >> 58) as u32 } else { bits };
        let top = state | (1u64 << 63);
        list.push(top >> (64 - width));
    }
    list
}

// A signed number of about the same width, of either sign.
fn signed_of(n: u64) -> i64 {
    let half = (n >> 1) as i64;
    if n & 1 == 1 { -half - 1 } else { half }
}

fn report(name: &str, size: &str, best: u64) {
    let tenths = best * 10 / (ROUNDS * COUNT) as u64;
    println!("{:<16} {:<10} {:>5}.{} ns per number", name, size, tenths / 10, tenths % 10);
}

fn one(size: &str, bits: u32) {
    let list = numbers(bits);
    let mut bytes: Vec<u8> = Vec::new();
    let mut signed_bytes: Vec<u8> = Vec::new();
    for &n in list.iter() {
        let _ = leb128::write::unsigned(&mut bytes, n);
        let _ = leb128::write::signed(&mut signed_bytes, signed_of(n));
    }
    let mut out: Vec<u8> = Vec::new();
    out.reserve(bytes.len() + signed_bytes.len());

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..ROUNDS {
            out.clear();
            for &n in list.iter() {
                let _ = leb128::write::unsigned(&mut out, black_box(n));
            }
            black_box(&out);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("write::unsigned", size, best);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..ROUNDS {
            let mut readable: &[u8] = black_box(bytes.as_slice());
            for _ in 0..COUNT {
                let _ = black_box(leb128::read::unsigned(&mut readable));
            }
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("read::unsigned", size, best);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..ROUNDS {
            out.clear();
            for &n in list.iter() {
                let _ = leb128::write::signed(&mut out, black_box(signed_of(n)));
            }
            black_box(&out);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("write::signed", size, best);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..ROUNDS {
            let mut readable: &[u8] = black_box(signed_bytes.as_slice());
            for _ in 0..COUNT {
                let _ = black_box(leb128::read::signed(&mut readable));
            }
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("read::signed", size, best);
}

pub fn all() {
    one("7 bits", 7);
    one("21 bits", 21);
    one("64 bits", 64);
    one("mixed", 0);
}
