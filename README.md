<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">leb128-rattle</h1>

<p align="center">
  <strong>LEB128 numbers, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/gimli-rs/leb128"><code>leb128</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20leb128%200.2.7-498%2C821%20cases-blue" alt="tested against leb128 0.2.7: 498,821 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/gimli-rs/leb128"><img src="https://img.shields.io/badge/port%20of-leb128-dea584?logo=rust&amp;logoColor=white" alt="port of: leb128" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

LEB128 writes an integer in as few bytes as it needs, seven bits to a byte, and the high bit of each byte says whether
another one follows. DWARF debugging information, WebAssembly and many file formats use it. This library writes such
numbers and reads them back, for `u64` and `i64`. Here it is proved which number the bytes stand for, how many bytes a
call reads or writes, when reading fails and what it has taken from the input then.

```rust
use leb128::read::Error;

// Write to anything that implements `std::io::Write`.
let mut buf = Vec::new();
assert!(leb128::write::unsigned(&mut buf, 624485).unwrap() == 3);
assert!(buf == vec![0xe5, 0x8e, 0x26]);
assert!(leb128::write::signed(&mut buf, -123456).unwrap() == 3);
assert!(buf == vec![0xe5, 0x8e, 0x26, 0xc0, 0xbb, 0x78]);

// Read from anything that implements `std::io::Read`.
let mut readable: &[u8] = buf.as_slice();
assert!(leb128::read::unsigned(&mut readable).unwrap() == 624485);
assert!(leb128::read::signed(&mut readable).unwrap() == -123456);
```

| Claim | Basis |
|:--|:--|
| Each function writes exactly the bytes of the number, or reads exactly one number and gives its value or the error that the definition says, and nothing reads or writes memory that it shouldn't | **Proved**, for every number and every input |
| Reading gives back what was written | **Proved**, for every `u64` and `i64` |
| It gives the same results as the Rust crate, in 498,821 cases | **Tested** |
| It takes 0.8 to 1.6 times as long as the Rust crate | **Measured**, on one machine |

**Related work.** Others have LEB128 in Rattle too:

- [telotonet/rattle-varint](https://github.com/telotonet/rattle-varint/tree/5940c5e9ac4b28f43f51878b8f2dae71297a8204)
  has LEB128 and ZigZag with an interface of its own, and proves that decoding undoes encoding.
- [saggl/rattle-wasm-runtime](https://github.com/saggl/rattle-wasm-runtime/tree/cf6831098d016edad55e935f3594190cc6c4b9f7)
  and [gersh/hognose](https://github.com/gersh/hognose/tree/1d0f576e2f90d90718b3347a956bc02f32a80dbb) read it in their
  WebAssembly decoders.
- [RattleSolana/Rattle-Solana-Client](https://github.com/RattleSolana/Rattle-Solana-Client/tree/3527d4f10bc48b5024f413d5d74911910d9c6e9a)
  has a variable length integer of this kind in `lib/Solana/Wire.rt`.
- Rattle itself has one in its tools and its tests of the dialect.

This one has the interface of the Rust crate, readers and writers over `std::io`, exact contracts for errors and for
what a stream has given or taken, and was tested against the crate.

## Features

- **Proved from the definition**, for every `u64` and `i64`, and for every input to a reader.
- **Errors are proved too**: `Overflow` exactly when the number has more than ten bytes or doesn't fit, and an
  `IoError` exactly when the input ends first, with what was taken in each case.
- **Readers and writers over `std::io`**, with contracts that hold for any type whose `Read` or `Write` has one, such as
  slices, `Vec`, files and standard input.
- **Readers of a slice** that are proved to end, and say what is left.
- **Proved laws for callers**: reading gives back what was written, with what follows left over, and a `Vec` gets
  exactly the bytes of the number.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/leb128-rattle.git
cd leb128-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/leb128.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/leb128.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a minute more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "leb128_rattle")
local_path_override(module_name = "leb128_rattle", path = "../leb128-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@leb128_rattle//leb128",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. This is the definition that the
contracts rest on, from [`leb128/specs/Numbers.antt`](leb128/specs/Numbers.antt). Bytes are lists of numbers, `∷` puts
one in front of a list, and `negsuc m` is the integer -1 - m:

```
ends [] = false                                    -- whether a byte below 128 ends the number
ends (byte ∷ rest) = cond (ltb byte 128) true (ends rest)

number [] = []                                     -- the bytes up to that one
number (byte ∷ rest) = byte ∷ cond (ltb byte 128) [] (number rest)

unsigned [] = 0
unsigned (byte ∷ rest) = byte % 128 + 128 * unsigned rest

signed bytes = twos_complement (unsigned bytes) (length bytes)     -- negative if the highest of its bits is set

fits_u64 bytes = leb (length bytes) 10 && ltb (unsigned bytes) (2 ^ 64)
fits_i64 bytes = leb (length bytes) 10 && is_i64 (signed bytes)

read fits value bytes =
    cond (ends bytes)
      (cond (fits (number bytes)) (Ok (value (number bytes))) (Err Overflow))
      (Err (IoError 0))                            -- 0 is the end of the input

unsigned_bytes zero n = [ n ]                      -- what is written, with room for `more` bytes before the last
unsigned_bytes (suc more) n = cond (ltb n 128) [ n ] ((128 + n % 128) ∷ unsigned_bytes more (n / 128))

signed_bytes zero n = [ low_bits n ]
signed_bytes (suc more) n =
    cond (is_short n) [ low_bits n ] ((128 + low_bits n) ∷ signed_bytes more (floor_div n 128))

of_u64 = unsigned_bytes 9
of_i64 = signed_bytes 9
```

```mermaid
flowchart LR
    src["<b>leb128/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>leb128/specs</b><br/>what the bytes stand for"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>leb128/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

The readers and writers over `std::io` speak of the stream through the contract of its `Read` or `Write`, as
[`leb128/specs/Streams.antt`](leb128/specs/Streams.antt) says: which bytes each call of `read_exact` gave, or each call
of `write_all` took, one at a time.

| Function | Promise |
|:--|:--|
| `write::unsigned`, `write::signed` | The writer took `of_u64 val` or `of_i64 val`, one byte at a time, and the result is how many. If a call fails, it took the bytes before that one, and the error is the writer's |
| `write::unsigned_len`, `write::signed_len` | The length of those bytes |
| `read::unsigned`, `read::signed` | The reader gave the bytes of one number, one at a time, and the result is its value, or `Overflow` if `fits_u64` or `fits_i64` is false. Or the reader failed or ended before a byte below 128, and the result is its error |
| `read::unsigned_from`, `read::signed_from` | For a slice: the result is `read fits_u64 unsigned` or `read fits_i64 signed` of it, and what is left is what follows the number. At the end of the slice, the slice is empty |
| `low_bits_of_byte`, `low_bits_of_u64` | The lowest seven bits |

Nothing panics unless the reader or the writer does. The slice readers and the writers always end, if the writer does.
[`leb128/specs/Lemmas.antt`](leb128/specs/Lemmas.antt) has laws for callers:

| Lemma | Says |
|:--|:--|
| `of_u64-read`, `of_i64-read` | Reading what was written gives the number, and leaves what follows it |
| `vec-written` | Writing into a `Vec` appends exactly those bytes, and gives their count |
| `unsigned_bytes-number`, `signed_bytes-number` | What is written is one whole number |
| `number-append` | A number is read the same whatever follows it |
| `unsigned-small`, `length-unsigned_bytes` | Bounds on the value and the length |

[`example`](example) uses the first two for functions that write a number into a `Vec`, read it back from a slice, and
are proved to give the number again.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones in [`leb128/src`](leb128/src), and the definition above. The proof checker
  also computes the [examples of the DWARF standard](leb128/proofs/Examples.antt) from it.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes. Rattle's model of `io::Error` has one number for most kinds, so
the contracts say that the end of a slice gives an `IoError`, but not that its kind is `UnexpectedEof`; the tests check
that. The readers over `std::io` are `#[partial]`, so it isn't proved
that they end: a reader that gives bytes of 128 and more for ever keeps them going, as it does the Rust crate. A program
can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 191 | 168 | 1,163 |

That is about six lines of proof for each line of code. Most are about the bits: that seven bits shifted into a word
are the sum that the definition has, and that the sign fills the bits above them, for each of the ten places. The
rest says what a stream has given or taken after each turn of a loop.

## Design

**Writing** goes as in the Rust crate, which follows the pseudocode of the DWARF standard: take seven bits, shift them
off, and set the high bit if anything is left. A signed number stops once it is between -64 and 63.

**Reading** takes one byte at a time, and keeps the bits, how many bytes there were, and the last one:

```mermaid
flowchart LR
    in["next byte"] --> bits["<b>add its seven bits</b><br/>while fewer than ten"]
    bits --> test{"below 128?"}
    test -- "no" --> in
    test -- "yes" --> fit{"fits?"}
    fit -- "yes" --> out["the number"]
    fit -- "no" --> err["Overflow"]
    in -- "input ends" --> eof["IoError"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class bits step
    class out done
    class err,eof bad
```

Only at the end does it decide whether the number fits: in up to nine bytes it always does, and in ten only if the last
byte is 0 or 1, or for a signed number 0 or 127. The Rust crate decides at each byte and then reads on to the end, which
gives the same answers.

## API

| Part | Available |
|:--|:--|
| Writing | `write::unsigned`, `write::signed`, `write::unsigned_len`, `write::signed_len` |
| Reading | `read::unsigned`, `read::signed`, and for a slice `read::unsigned_from` and `read::signed_from` |
| `read::Error` | `IoError(io::Error)`, `Overflow`, with `Debug`, `Display`, `From<io::Error>` and `std::error::Error` |
| The rest | `CONTINUATION_BIT`, `SIGN_BIT`, `low_bits_of_byte`, `low_bits_of_u64` |

### What is missing

- `?Sized` readers and writers, such as `dyn Read`, since Rattle has no unsized type parameters. Pass the reader itself.
- `source()` of `read::Error`, which gives the `io::Error` in the Rust crate.
- The program `leb128-repl`, and the crate's `nightly` benchmarks.

### Where it differs from the Rust crate

`read::unsigned_from` and `read::signed_from` are new. The rest behaves as the crate does, which in some places differs
from its documentation:

- **More than ten bytes are always `Overflow`**, also if they stand for a small number, such as ten bytes of 128 and a
  0. The documentation says that `Overflow` means a number too large to represent.
- **Ten bytes are taken only if the last one is 0 or 1**, or for `i64` 0 or 127. Longer encodings than needed are
  otherwise taken, such as `[0x85, 0x00]` for 5.
- **After `Overflow`, the whole number has been read**, so the next one can follow. If the input ends first, the error
  is an `IoError`, not `Overflow`.
- **A reader that never gives a byte below 128** keeps the readers over `std::io` going for ever, in both.
- **At the end of a slice**, `read::unsigned_from` and `read::signed_from` give an `IoError` of the kind
  `UnexpectedEof`, as the crate does, but its text is `unexpected end of file`, where that of the crate is `failed to
  fill whole buffer`.

## Use it with an AI model

[`skills/leb128-rattle`](skills/leb128-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/leb128-rattle
/plugin install leb128-rattle@leb128-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/leb128-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Read the length of each record in a file as an unsigned LEB128 number, and prove that a record is never read past
> the end of the file.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`leb128/src`](leb128/src) | The code, with its contracts |
| [`leb128/specs`](leb128/specs) | The definition of the bytes, what streams do, and laws for callers |
| [`leb128/proofs`](leb128/proofs) | The proofs |
| [`example`](example) | A small program with contracts and their proofs, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 498,821 cases, and compares each with what the Rust crate 0.2.7 gave: the bytes that are
written and their count, the length that `unsigned_len` and `signed_len` give, the number or the error that is read,
and how many bytes were taken from the slice, both by the readers over `std::io` and by those of a slice. Among them
are every input of up to two bytes, numbers next to each power of two and to each length of encoding, ten bytes with
each possible last byte, runs of up to 24 bytes of 128, and random numbers and bytes. The [quickstart](#quickstart)
has the commands.

<details>
<summary><b>Fourteen planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `low_bits_of_byte` clears the sign bit, and not the continuation bit
- `low_bits_of_u64` takes the bits one place up
- a byte's seven bits go one place too far up
- `read::unsigned` and `read::signed` count two bytes for each
- the slice readers count at most ten bytes, so that numbers of twelve bytes are taken
- `read::unsigned` sets the lowest bit of every number
- `read::signed` flips the lowest bit of numbers of ten bytes
- the sign of a negative number leaves one bit out
- `write::unsigned` writes half the number
- `write::unsigned` marks a byte with the sign bit, and not the continuation bit
- `write::unsigned_len` shifts by eight bits
- `write::signed` shifts by six bits
- `write::signed` marks a byte with the sign bit, and not the continuation bit
- `write::signed_len` takes -64 for two bytes

One more wasn't refused: the slice readers give an `IoError` of the kind `InvalidData` at the end, and not
`UnexpectedEof`. Rattle's model of `io::Error` gives both the same number, so no contract can tell them apart. The
tests catch it.

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

The time for one number, and the lower the better: 1,000 numbers are written into a `Vec` or read from a slice. `Rust`
is `leb128` 0.2.7, compiled by rustc 1.97 with LTO. Rattle always assumes a processor with AVX2, and the last column
lets rustc assume it too.

| Call | Number | This crate | Rust | Rust with AVX2 |
|:--|:--|--:|--:|--:|
| `write::unsigned` | 7 bits | **1.9 ns** | 2.3 ns | 2.3 ns |
|  | 21 bits | 5.1 ns | **4.1 ns** | **4.1 ns** |
|  | 64 bits | 15.9 ns | **10.2 ns** | **10.2 ns** |
|  | mixed | 9.3 ns | **6.9 ns** | 15.0 ns |
| `read::unsigned` | 7 bits | 2.9 ns | **1.8 ns** | **1.8 ns** |
|  | 21 bits | 5.6 ns | 4.6 ns | **4.1 ns** |
|  | 64 bits | 15.7 ns | **10.7 ns** | 15.1 ns |
|  | mixed | 11.5 ns | **10.5 ns** | 12.7 ns |
| `write::signed` | 7 bits | 4.1 ns | **3.8 ns** | **3.8 ns** |
|  | 21 bits | 10.7 ns | **8.0 ns** | **8.0 ns** |
|  | 64 bits | 33.6 ns | **22.5 ns** | **22.5 ns** |
|  | mixed | 18.4 ns | 14.1 ns | **14.0 ns** |
| `read::signed` | 7 bits | 2.9 ns | **2.6 ns** | **2.6 ns** |
|  | 21 bits | 5.9 ns | **4.7 ns** | **4.7 ns** |
|  | 64 bits | 16.2 ns | **12.1 ns** | **12.1 ns** |
|  | mixed | **10.5 ns** | **10.5 ns** | 11.3 ns |

These are the best of 27 runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little. A
`mixed` number has a random width of 1 to 64 bits, and a signed number has about as many bits as an unsigned one, with
either sign. Both work on a byte at a time, and this code takes up to 1.6 times as long. `bazel run //bench` and
`cargo run --release` in `bench/rust` time the same source.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `leb128` there.

### Why are there readers of a slice?

The readers over `std::io` can't be proved to end, since a reader may never stop giving bytes. Those of a slice always
end, and their contract says what is left in the slice, which a parser of a file or a WebAssembly module needs.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //leb128:leb128.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/leb128-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

leb128-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface follows [`leb128`](https://github.com/gimli-rs/leb128) by Nick Fitzgerald and Philip Craig, copyright (c)
2015 The Rust Project Developers, which is under the MIT or Apache-2.0 license, as you choose. Its authors have no part
in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
