# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `leb128`

By Nick Fitzgerald and Philip Craig, copyright (c) 2015 The Rust Project Developers, under the
[MIT](licenses/leb128/LICENSE-MIT) or [Apache-2.0](licenses/leb128/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `leb128/src/lib.rt`, `leb128/src/read.rt`, `leb128/src/write.rt` | The interface of version 0.2.7, in its `src/lib.rs`: the names, the signatures, the constants, what each function does and the text of `Overflow`. `write.rt` follows its loops closely |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository. The
readers here put the bits together in another way.

## LEB128 elsewhere in Rattle

The [README](README.md) names other projects that have it. Nothing here comes from them.

## The definition

`leb128/specs/Numbers.antt` follows section 7.6 of the [DWARF 5 standard](https://dwarfstd.org/dwarf5std.html), and
copies no text from there. The examples of its tables are in `leb128/proofs/Examples.antt`.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
