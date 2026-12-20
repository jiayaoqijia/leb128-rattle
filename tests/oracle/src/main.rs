// Copyright 2026 The leb128-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `leb128` 0.2.7.
//!
//! A case is a line `KIND VALUE STATUS USED LENGTH`, with all numbers in base 10. LENGTH bytes follow it, and then a
//! line break. The kinds are:
//!
//! - `u` and `s`: `write::unsigned` and `write::signed` of VALUE give the bytes, and say that they wrote USED of them.
//!   STATUS is what `write::unsigned_len` or `write::signed_len` gives.
//! - `r` and `t`: `read::unsigned` and `read::signed` from a slice of the bytes. STATUS is 0 for `Ok(VALUE)`, 1 for
//!   `Overflow` and 2 for `IoError` with the kind `UnexpectedEof`. USED is how many bytes were taken from the slice.
//! - `m`: the bytes are the text of `Overflow`.

use std::io::Write;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }

    /// A number of a random width, so that each length of encoding comes up often.
    fn number(&mut self) -> u64 {
        let bits = self.below(65) as u32;
        if bits == 0 { 0 } else { self.next() >> (64 - bits) }
    }

    /// A byte that is often one that matters: with or without the continuation bit, the sign bit, or all bits.
    fn byte(&mut self) -> u8 {
        let near = [0x00, 0x01, 0x02, 0x3f, 0x40, 0x41, 0x7e, 0x7f, 0x80, 0x81, 0xbf, 0xc0, 0xfe, 0xff];
        if self.below(2) == 0 { near[self.below(near.len())] } else { self.next() as u8 }
    }
}

struct Cases {
    out: std::io::BufWriter<std::fs::File>,
}

impl Cases {
    fn line(&mut self, kind: char, value: &str, status: u64, used: usize, bytes: &[u8]) {
        write!(self.out, "{} {} {} {} {}\n", kind, value, status, used, bytes.len()).unwrap();
        self.out.write_all(bytes).unwrap();
        self.out.write_all(b"\n").unwrap();
    }

    fn write_unsigned(&mut self, n: u64) {
        let mut bytes = Vec::new();
        let used = leb128::write::unsigned(&mut bytes, n).unwrap();
        self.line('u', &n.to_string(), leb128::write::unsigned_len(n) as u64, used, &bytes);
    }

    fn write_signed(&mut self, n: i64) {
        let mut bytes = Vec::new();
        let used = leb128::write::signed(&mut bytes, n).unwrap();
        self.line('s', &n.to_string(), leb128::write::signed_len(n) as u64, used, &bytes);
    }

    fn status(error: &leb128::read::Error) -> u64 {
        match error {
            leb128::read::Error::Overflow => 1,
            leb128::read::Error::IoError(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => 2,
            leb128::read::Error::IoError(_) => 3,
        }
    }

    fn read(&mut self, bytes: &[u8]) {
        let mut slice = bytes;
        let (value, status) = match leb128::read::unsigned(&mut slice) {
            Ok(n) => (n.to_string(), 0),
            Err(error) => ("0".to_string(), Self::status(&error)),
        };
        self.line('r', &value, status, bytes.len() - slice.len(), bytes);
        let mut slice = bytes;
        let (value, status) = match leb128::read::signed(&mut slice) {
            Ok(n) => (n.to_string(), 0),
            Err(error) => ("0".to_string(), Self::status(&error)),
        };
        self.line('t', &value, status, bytes.len() - slice.len(), bytes);
    }

    /// Reads what was written, with other bytes after it.
    fn both(&mut self, n: u64, after: &[u8]) {
        self.write_unsigned(n);
        self.write_signed(n as i64);
        let mut bytes = Vec::new();
        leb128::write::unsigned(&mut bytes, n).unwrap();
        bytes.extend_from_slice(after);
        self.read(&bytes);
        let mut bytes = Vec::new();
        leb128::write::signed(&mut bytes, n as i64).unwrap();
        bytes.extend_from_slice(after);
        self.read(&bytes);
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let mut cases = Cases { out: std::io::BufWriter::new(std::fs::File::create(path).unwrap()) };
    let mut random = Random { state: 20261220 };

    let text = format!("{}", leb128::read::Error::Overflow);
    cases.line('m', "0", 0, 0, text.as_bytes());

    // Every input of up to two bytes, and none
    cases.read(&[]);
    for a in 0..=255u8 {
        cases.read(&[a]);
        for b in 0..=255u8 {
            cases.read(&[a, b]);
        }
    }

    // Numbers next to each power of two, and next to the edges of each length of encoding
    for k in 0..64 {
        for d in 0..3u64 {
            let p = 1u64 << k;
            let low = 0u64.wrapping_sub(p).wrapping_add(d);
            for n in [p.wrapping_sub(d), p.wrapping_add(d), (!p).wrapping_add(d), low] {
                cases.both(n, &[]);
            }
        }
    }
    for k in 1..=9 {
        let edge = 1u64 << (7 * k);
        let below = [0u64.wrapping_sub(edge / 2), 0u64.wrapping_sub(edge / 2 + 1)];
        for n in [edge - 1, edge, edge + 1, edge / 2 - 1, edge / 2, below[0], below[1]] {
            cases.both(n, &[0x2a, 0x80]);
        }
    }

    // Ten bytes and more: each last byte after nine full ones, and runs of continuation bytes
    for last in 0..=255u8 {
        for full in [0x80u8, 0xff] {
            let mut bytes = vec![full; 9];
            bytes.push(last);
            cases.read(&bytes);
            bytes.push(0x05);
            cases.read(&bytes);
        }
    }
    for len in 0..=24 {
        for end in [0x00, 0x01, 0x7f, 0x80] {
            let mut bytes = vec![0x80u8; len];
            bytes.push(end);
            cases.read(&bytes);
        }
    }

    for _ in 0..40000 {
        let n = random.number();
        let after: Vec<u8> = (0..random.below(3)).map(|_| random.byte()).collect();
        cases.both(n, &after);
    }
    for _ in 0..60000 {
        let len = 1 + random.below(14);
        let bytes: Vec<u8> = (0..len)
            .map(|i| if i + 1 < len && random.below(4) != 0 { random.byte() | 0x80 } else { random.byte() })
            .collect();
        cases.read(&bytes);
    }
    cases.out.flush().unwrap();
}
