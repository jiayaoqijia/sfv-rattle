# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each parser gives exactly what the algorithm of RFC 9651 gives, for every input.** That is the same value, or an error
where the algorithm fails. The contracts are in [`src/lib.rt`](sfv/src/lib.rt), and the algorithms of section 4.2, as
functions over lists of bytes, in [`specs/Parsing.antt`](sfv/specs/Parsing.antt).

**Each serializer gives exactly the text of the algorithm in section 4.1**, or an error where that fails. These
algorithms are in [`specs/Serializing.antt`](sfv/specs/Serializing.antt).

**What was serialized parses to the same value**, for each Item, List and Dictionary in which no key comes twice in one
map. `insert` keeps it so, and a value that was parsed has none twice. Each text that is written is ASCII. These laws
are in [`RoundTrip.antt`](sfv/specs/Laws/RoundTrip.antt), [`Parsed.antt`](sfv/specs/Laws/Parsed.antt) and
[`Ascii.antt`](sfv/specs/Laws/Ascii.antt), in `sfv/specs/Laws`.

**`Decimal::rounded` rounds as section 4.1.5 says**, to the even neighbour in the middle. The definition is in
[`specs/Rounding.antt`](sfv/specs/Rounding.antt).

**`insert` and `get` do what the RFC says of an ordered map**: a key that is there keeps its place and gets the new
value, and another one comes last.

**No function here panics, and each call ends.** `Decimal::rounded` requires at most 18 places. No other function asks
anything of its caller.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has an `unsafe` block, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Do the definitions say what RFC 9651 says? | They follow it step by step, so that you can compare them. 2,162 cases of the HTTP working group's tests agree |
| Does it behave as the Rust crate does? | 571,590 cases, with those of the working group, give the same results. The contracts say nothing of the crate |
| Does a parsed value always have a text? | The tests serialize each value that they parse, and that never fails. There is no law that says so |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does the time of a call depend on the data? | Yes |
| How much memory does a field take? | Nothing is proved. A server has to limit the size of what it reads |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definitions.** [`specs/Examples.antt`](sfv/specs/Examples.antt) has examples of the RFC and edge cases that the
  proof checker computes from them.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **Rattle's own definitions**: what that form means, the logic, and the contracts of the standard library, such as
  those of `Vec`, `BTreeMap` and `String::from_utf8`.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check was a build from a clean clone, without a cache from earlier builds. A later build may use one.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
