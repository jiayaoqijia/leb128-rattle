// Copyright 2026 The leb128-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

use leb128::read::Error;

// The number at `from`, with its sign, and where the next one starts.
fn number(data: &[u8], from: usize) -> (bool, u64, usize) {
    let mut i = from;
    let mut negative = false;
    if i < data.len() && data[i] == b'-' {
        negative = true;
        i += 1;
    }
    let mut value: u64 = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as u64;
        i += 1;
    }
    (negative, value, i + 1)
}

fn signed(negative: bool, value: u64) -> i64 {
    if negative { (0u64.wrapping_sub(value)) as i64 } else { value as i64 }
}

fn status(error: &Error) -> u64 {
    match error {
        Error::Overflow => 1,
        Error::IoError(e) => {
            if e.kind() == std::io::ErrorKind::UnexpectedEof { 2 } else { 3 }
        }
    }
}

// Each way of reading, as (status, value, bytes used). The value is that of `u64` or of `i64` as bits.
fn reads(kind: u8, input: &[u8]) -> [(u64, u64, usize); 2] {
    let mut generic = input;
    let mut slice = input;
    if kind == b'r' {
        let a = match leb128::read::unsigned(&mut generic) {
            Ok(n) => (0, n),
            Err(error) => (status(&error), 0),
        };
        let b = match leb128::read::unsigned_from(&mut slice) {
            Ok(n) => (0, n),
            Err(error) => (status(&error), 0),
        };
        [(a.0, a.1, input.len() - generic.len()), (b.0, b.1, input.len() - slice.len())]
    } else {
        let a = match leb128::read::signed(&mut generic) {
            Ok(n) => (0, n as u64),
            Err(error) => (status(&error), 0),
        };
        let b = match leb128::read::signed_from(&mut slice) {
            Ok(n) => (0, n as u64),
            Err(error) => (status(&error), 0),
        };
        [(a.0, a.1, input.len() - generic.len()), (b.0, b.1, input.len() - slice.len())]
    }
}

// Whether this library gives the answer of the case.
fn check(kind: u8, value: (bool, u64), status: u64, used: u64, bytes: &[u8]) -> bool {
    if kind == b'm' {
        return format!("{}", Error::Overflow).as_bytes() == bytes;
    }
    if kind == b'u' || kind == b's' {
        let mut written = Vec::new();
        let (count, len) = if kind == b'u' {
            (leb128::write::unsigned(&mut written, value.1), leb128::write::unsigned_len(value.1))
        } else {
            let n = signed(value.0, value.1);
            (leb128::write::signed(&mut written, n), leb128::write::signed_len(n))
        };
        return match count {
            Ok(count) => count as u64 == used && len as u64 == status && written.as_slice() == bytes,
            Err(_) => false,
        };
    }
    let expected = if kind == b'r' { value.1 } else { signed(value.0, value.1) as u64 };
    for (s, v, u) in reads(kind, bytes) {
        if s != status || v != expected || u as u64 != used {
            return false;
        }
    }
    true
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut from = 0;
    while from < data.len() {
        let kind = data[from];
        let (negative, value, next) = number(&data, from + 2);
        let (_, status, next) = number(&data, next);
        let (_, used, next) = number(&data, next);
        let (_, len, start) = number(&data, next);
        let end = start + len as usize;
        if check(kind, (negative, value), status, used, &data[start..end]) {
            passed += 1;
        } else {
            failed += 1;
            println!("wrong: the case at byte {}", from);
        }
        from = end + 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
