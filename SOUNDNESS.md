# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Writing gives exactly the bytes of the number.** That holds for every `u64` and every `i64`, and for any writer: the
bytes are handed over one at a time, and the count is how many. If the writer fails, the contract says which bytes it
had taken before. The contracts are in [`leb128/src/write.rt`](leb128/src/write.rt), and the bytes are defined in
[`leb128/specs/Numbers.antt`](leb128/specs/Numbers.antt).

**Reading takes exactly the bytes of one number, and gives exactly its value or its error.** For any reader, the
contract says which bytes were taken, that they end the number, and whether it fits; or that the reader ended or failed
first. For a slice, `read::unsigned_from` and `read::signed_from` say what is left in it as well. The contracts are in
[`leb128/src/read.rt`](leb128/src/read.rt).

**Reading gives back what was written**, with any bytes after it left for the next read. These laws and more are in
[`leb128/specs/Lemmas.antt`](leb128/specs/Lemmas.antt), and [`example`](example) uses them on a `Vec`.

**Nothing panics** unless the reader or the writer does. Writing ends if the writer's calls do. The slice readers
always end. The readers over `std::io::Read` are `#[partial]`: the proof doesn't cover their end, since a reader that
gives bytes of 128 and more for ever keeps them going, as it does the Rust crate.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate has `unsafe` code, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does it behave as the Rust crate does? | 498,821 cases give the same results. The contracts say nothing of the crate |
| Is the error at the end of a slice of the kind `UnexpectedEof`? | Rattle's model of `io::Error` gives every kind but `NotFound` and `Interrupted` the same number, so the contract can't tell them apart. The tests compare the kind with that of the Rust crate |
| Is an error's message right? | The tests compare the text of `Overflow` with that of the Rust crate. It has no contract |
| Does a reader over `std::io::Read` stop? | Only if the reader runs out or gives a byte below 128. That is the crate's behaviour too |
| What does a reader or writer of your own do? | The contract speaks of what its `read_exact_gives` or `write_all_gives` allows. If you leave that out, it says little |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition of the bytes.** It is about 60 lines. [`leb128/proofs/Examples.antt`](leb128/proofs/Examples.antt)
  has the examples of the DWARF 5 standard, which the proof checker computes from it.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library, among them those of
  `Read` and `Write` for slices and `Vec`.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
