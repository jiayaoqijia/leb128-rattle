---
name: leb128-rattle
description: "Use leb128-rattle, proved LEB128 for Rattle. Use when Rattle code (.rt files) writes or reads integers in LEB128, as in DWARF, WebAssembly and other binary formats, when porting Rust code that uses the `leb128` crate, or when a proof has to say which number some bytes stand for and how many of them a read takes."
license: GPL-3.0-only
---

# leb128-rattle

Unsigned and signed LEB128, for `u64` and `i64`, with the interface of the Rust crate `leb128` 0.2.7. Its contracts
are proved, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `leb128-rattle`. If there is none, clone `https://github.com/jiayaoqijia/leb128-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "leb128_rattle")
   local_path_override(module_name = "leb128_rattle", path = "../leb128-rattle")
   ```

3. Add `"@leb128_rattle//leb128"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and their proofs. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use leb128::read::Error;

let mut buf = Vec::new();
let count = leb128::write::unsigned(&mut buf, 624485);    // Ok(3), and buf is [0xe5, 0x8e, 0x26]
let count = leb128::write::signed(&mut buf, -123456);     // Ok(3)
let len = leb128::write::unsigned_len(624485);            // 3, without writing

let mut readable: &[u8] = buf.as_slice();
let n = leb128::read::unsigned(&mut readable);            // Ok(624485), and readable has moved on
let mut bytes: &[u8] = buf.as_slice();
let n = leb128::read::unsigned_from(&mut bytes);          // the same for a slice, proved to end
```

- **Readers and writers** are any type with `std::io::Read` or `std::io::Write`, passed as `&mut`. `dyn Read` isn't
  accepted.
- **Prefer `read::unsigned_from` and `read::signed_from`** for a slice. They are total, and their contract says what
  is left in the slice. `read::unsigned` and `read::signed` are `#[partial]`, since a reader may never stop giving
  bytes of 128 and more, so a `#[total]` function can't call them.
- **`Overflow`** comes for more than ten bytes, also of a small number, and for ten bytes whose last one isn't 0 or 1
  (for `i64`, 0 or 127). The whole number has been read then.
- **`IoError`** comes if the input ends first. The slice is then empty. For a stream, the error is that of the reader.
- **`read::Error` has no `PartialEq`.** Use `match`.

## Prove with it

`Rattle.leb128.specs` has the definitions, on lists of bytes:

| Word | Meaning |
|:--|:--|
| `of_u64 n`, `of_i64 x` | The bytes that are written |
| `unsigned bytes`, `signed bytes` | What the bytes of one number stand for |
| `fits_u64 bytes`, `fits_i64 bytes` | At most ten bytes, and the value fits |
| `read fits value bytes` | `Ok` of the value of the first number, `Err Overflow`, or `Err (IoError 0)` at the end |
| `rest bytes` | What follows the first number, or `[]` |
| `IsNumber bytes` | The bytes are one whole number |

So `read::unsigned_from` promises `result ≡ read fits_u64 unsigned bytes.old.now` and
`bytes.new.now ≡ rest bytes.old.now`. A `u64` is `ℕ`, and an `i64` is `ℤ`, where `negsuc m` is -1 - m.

The writers promise `specs.streams.WritesBytes W-Write.write_all_gives (specs.of_u64 val) w.old result w.new`, and the
readers over `std::io` promise `specs.streams.ReadsNumber`, both in `Rattle.leb128.specs.Streams`. They say which
bytes each call of `write_all` took or of `read_exact` gave.

`Rattle.leb128.specs.Lemmas` has the laws that callers need:

| Lemma | Says |
|:--|:--|
| `of_u64-read n small after` | `read fits_u64 unsigned (of_u64 n ++ after) ≡ Ok n`, and `rest` of it is `after`, where `small : n < 2 ^ 64` |
| `of_i64-read x fits after` | The same for `i64`, where `fits : is_i64 x ≡ true` |
| `vec-written bytes before after result written` | For a `Vec`: `result ≡ Ok (length bytes)` and `after ≡ before ++ bytes` |
| `number-append bytes after is` | A whole number is read the same whatever follows it |
| `unsigned_bytes-number`, `signed_bytes-number` | What is written is one whole number |

[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) writes into a `Vec`, reads it back from a slice, and proves
`result ≡ Ok n` from `vec-written` and `of_u64-read`.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
