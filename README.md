<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">sfv-rattle</h1>

<p align="center">
  <strong>Structured Field Values for HTTP, parsed and serialized, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/undef1nd/sfv"><code>sfv</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20sfv%200.17.0-571%2C590%20cases-blue" alt="tested against sfv 0.17.0: 571,590 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/undef1nd/sfv"><img src="https://img.shields.io/badge/port%20of-sfv-dea584?logo=rust&amp;logoColor=white" alt="port of: sfv" /></a>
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

> [!IMPORTANT]
> - **Proved**: for every input, each parser and serializer gives the result of the algorithm in RFC 9651.
> - **Only tested**: that this agrees with the Rust crate, and with the HTTP working group's own test cases.
> - **Missing**: the visitor interface of the crate, its mode for the older RFC 8941, its types that rule out values
>   without a text, and the place and reason of an error. [More below](#what-is-missing).

Newer header fields of HTTP, such as `Priority`, `Permissions-Policy` and `Signature-Input`, share one format:
Structured Field Values, [RFC 9651](https://www.rfc-editor.org/rfc/rfc9651). A field is an Item, a List or a Dictionary,
and the RFC gives the algorithms for reading and writing them. A browser reads such fields from any site that it visits.
Here it is proved for every input which value it has, or that it has none, and that a value is written with exactly the
characters that the RFC says.

```rust
// Read an Item with a parameter, change it, and write it.
let Ok(mut item) = parse_item(b"\"abc\"; size=1024;weak") else { panic!("not an Item") };
match get(item.params.as_slice(), "size") {
    Some(BareItem::Integer(size)) => println!("{} bytes", size),
    _ => panic!("no size"),
}
insert(&mut item.params, String::from("size"), BareItem::Integer(2048));
println!("{}", serialize_item(&item).unwrap());

// A List of two members
let hello = Item { bare_item: BareItem::ByteSequence(Vec::from(b"hello")), params: Vec::new() };
let name = Item { bare_item: BareItem::DisplayString(String::from("Zoë")), params: Vec::new() };
println!("{}", serialize_list(&[ListEntry::Item(hello), ListEntry::Item(name)]).unwrap());
```

```
1024 bytes
"abc";size=2048;weak
:aGVsbG8=:, %"Zo%c3%ab"
```

| Claim | Basis |
|:--|:--|
| Parsing gives the value of the algorithm in RFC 9651, section 4.2, or an error exactly where that fails | **Proved** |
| Serializing gives the text of the algorithm in section 4.1, or an error exactly where that fails | **Proved** |
| What was serialized parses to the same value, if no key is in one map twice. A parsed value never has one twice | **Proved** |
| No call panics, and each one ends | **Proved** |
| It gives the same results as the Rust crate and the HTTP working group's tests, in 571,590 cases | **Tested** |
| It parses short fields faster than the Rust crate, and is slower at long ones and at most serializing | **Measured**, on one machine |

**Related work.** A search of GitHub for structured fields in Rattle found no other port. That may only mean that the
search didn't find it.

## Features

- **All of RFC 9651's types**: Integers, Decimals, Strings, Tokens, Byte Sequences, Booleans, Dates and Display Strings,
  with parameters, in Inner Lists, Lists and Dictionaries.
- **Proved from the RFC's algorithms**, written as functions that follow it step by step.
- **The limits are exact**: 15 digits for an Integer, 12 and 3 for a Decimal, and rounding to the even digit in the
  middle.
- **A proved law for callers**: what was written reads back as the same value.
- **Many keys don't make it slow.** From 32 keys on, a map of places finds a key that comes again.
- **No `unsafe`**, and no dependencies but Rattle's standard library.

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
git clone https://github.com/jiayaoqijia/sfv-rattle.git
cd sfv-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../structured-field-tests ../vectors/sfv.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/sfv.txt
```

The last command prints `vector_test: 571590 passed, 0 failed`. The first build also checks the proofs of Rattle's
standard library, which took about half an hour on 8 cores. This library's own proofs take a few minutes more. The Rust
crate needs Rust 1.95 or newer.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "sfv_rattle")
local_path_override(module_name = "sfv_rattle", path = "../sfv-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@sfv_rattle//sfv",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on the
algorithms of RFC 9651, written as functions over lists of bytes. A reader can hold them against the RFC line by line.
This is the parsing of Parameters, section 4.2.3.2, from [`sfv/specs/Parsing.antt`](sfv/specs/Parsing.antt), with the
steps of the RFC beside it:

```
parameters_body again input parameters =
    cond (starts (eqb 59) input)                                   -- 2.1  if the first character isn't ";", exit
      (and_then (key (skip_sp (without_first input))) λ key.       -- 2.2 to 2.4
        and_then (parameter_value key.1) λ value.                  -- 2.5 and 2.6
          again value.1 (put key.0 value.0 parameters))            -- 2.7 and 2.8
      (some (parameters, input))                                   -- 3
```

`and_then` fails if its first step does. `put` gives a key that is there the new value and appends another one.
[`sfv/specs/Serializing.antt`](sfv/specs/Serializing.antt) has section 4.1 in the same way, such as 4.1.4 for Integers:

```
integer_text value =
    cond (ltb (magnitude value) (10 ^ 15)) (some (sign_text value ++ of_natural (magnitude value))) none
```

```mermaid
flowchart LR
    src["<b>sfv/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>sfv/specs</b><br/>the algorithms of RFC 9651"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>sfv/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `parse_item`, `parse_list`, `parse_dictionary` | `Ok` with the value that the algorithm of section 4.2 gives, and `Err` exactly if it fails |
| `serialize_item`, `serialize_list`, `serialize_dictionary` | `Ok` with the text that the algorithm of section 4.1 gives, and `Err` exactly if it fails |
| `insert` | A key that is there keeps its place and gets the new value. Another one comes last |
| `get` | The value of the key, or `None` if it isn't there |
| `Decimal::rounded` | `value / 10^places` to three digits after the point, the nearest or in the middle the even one. `None` if that has more than 12 digits before the point |

No function here panics, and each call ends. `Decimal::rounded` requires `places` to be at most 18, and nothing else
asks anything of its caller. `Error`'s texts, for `Display` and `Debug`, are not in a contract.

There are laws for callers in [`sfv/specs/Laws`](sfv/specs/Laws):

| Law | Says |
|:--|:--|
| `RoundTrip.item-round-trip`, `list-round-trip`, `dictionary-round-trip` | If a value has a text and no key is in one map twice, then that text parses to the value |
| `RoundTrip.insert-distinct` | `insert` never makes a key come twice |
| `Parsed.item-parsed`, `list-parsed`, `dictionary-parsed` | In a value that was parsed, no key is in one map twice |
| `Parsed.item-passed-on`, `list-passed-on`, `dictionary-passed-on` | If a program parses a field and serializes the value, the new text has the same value |
| `Ascii.item-ascii`, `list-ascii`, `dictionary-ascii` | Every text that is written is ASCII |

[`sfv/specs/Examples.antt`](sfv/specs/Examples.antt) has examples of the RFC and edge cases, which the proof checker
computes from the definitions.

This is from [`example`](example). `urgency` reads the field `Priority` of RFC 9218, and the proof is that a server
reads the urgency that a client wrote:

```rust
#[total]
fn after_a_trip(value: i64) -> i64
    requires { specs.IsUrgency value }
    ensures { result ≡ value }
{
    let mut members: Dictionary = Vec::new();
    let item = Item { bare_item: BareItem::Integer(value), params: Vec::new() };
    insert(&mut members, String::from("u"), ListEntry::Item(item));
    match serialize_dictionary(members.as_slice()) {
        Ok(field) => urgency(field.as_bytes()),
        Err(_) => unreachable!(),
    }
}
```

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what the RFC
  means. They are the part to review: the contracts in [`sfv/src/lib.rt`](sfv/src/lib.rt), and `Parsing.antt`,
  `Serializing.antt`, `Rounding.antt`, `Base64.antt`, `Characters.antt` and `Common.antt` in
  [`sfv/specs`](sfv/specs).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes, how much memory it needs or what can be learnt from its timing. A
program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 955 | 745 | 7,784 |

That is about eight lines of proof for each line of code. Most of them tie loops that take a whole run of characters
to an algorithm that takes one at a time, and show that what was written reads back.

## Design

**Reading.** Each function gets a slice and gives a value with the slice that is left, as the RFC's algorithms consume
their `input_string`. The first character of a bare item tells its type. Nothing is recursive: an Inner List has only
Items, so that a field can't be nested deeply.

```mermaid
flowchart LR
    text["bytes of a field"] --> member["a member"]
    member -- "(" --> inner["Inner List"]
    member -- "other" --> item["Item"]
    inner -- "each" --> item
    item --> first{"first<br/>character"}
    first -- "- or digit" --> num["Integer<br/>or Decimal"]
    first -- "quote" --> str["String"]
    first -- "letter or *" --> tok["Token"]
    first -- ":" --> bytes["Byte Sequence"]
    first -- "?" --> bool["Boolean"]
    first -- "@" --> date["Date"]
    first -- "%" --> disp["Display String"]
    first -- "other" --> no["error"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class member,inner,item step
    class num,str,tok,bytes,bool,date,disp good
    class no bad
```

**Maps are lists.** `Parameters` and `Dictionary` are a `Vec` of keys and values in their order. For few keys that is
quick to search. A parser that meets the 33rd key builds a `BTreeMap` of the places, so that a field with thousands of
keys doesn't take a time that grows with their square.

**A Decimal is its thousandths.** 1.5 is 1500, so nothing is lost and nothing has to be rounded when it is written. A
number with more digits is rounded once, by `Decimal::rounded`.

**Several lines.** If a field comes in several lines, join them with `", "` and parse the result, as section 4.2 of the
RFC says. This library doesn't do it for you.

## API

| Part | Available |
|:--|:--|
| Parsing | `parse_item`, `parse_list`, `parse_dictionary`, from `&[u8]` |
| Serializing | `serialize_item`, `serialize_list`, `serialize_dictionary`, to a `String` |
| Types | `BareItem`, `Item`, `InnerList`, `ListEntry`, `Decimal`, and `List`, `Parameters` and `Dictionary` as names for a `Vec` |
| Maps | `get`, `insert` |
| Rounding | `Decimal::rounded(value, places)` for `value / 10^places` |
| `Error` | `Display`, `Debug`, `std::error::Error` |

### What is missing

- **The names of the crate's functions.** It has `Parser::new(input).parse()` and builders such as `ItemSerializer`.
- **The visitor interface**, for parsing without building a value.
- **RFC 8941.** The crate can also refuse Dates and Display Strings, which came with RFC 9651.
- **Types that rule out values without a text**, such as `Integer`, `Key` and `Token`. Here the serializer checks
  instead, and gives an `Error`, for example for an Integer of 16 digits.
- **Where and why parsing failed.** The crate's error has a message with an index. `Error` here has neither.
- **Decimals from `f64`.** The crate takes one and rounds it. It calls 0.5015 a tie and gives 0.502, though the nearest
  binary number is a little below it. Here you give whole numbers, and `rounded(5015, 4)` is a tie.
- **The feature `arbitrary`**, for fuzzing.

An empty List or Dictionary has an empty text here, and `None` in the crate. The RFC says to leave out the field then.

## Use it with an AI model

[`skills/sfv-rattle`](skills/sfv-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises, and
how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/sfv-rattle
/plugin install sfv-rattle@sfv-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
mkdir -p ~/.claude/skills
cp -r skills/sfv-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write a function that says whether a `Permissions-Policy` field allows the camera for every site, and prove it.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`sfv/src`](sfv/src) | The code, with its contracts |
| [`sfv/specs`](sfv/specs) | The algorithms of RFC 9651, laws for callers, and examples |
| [`sfv/proofs`](sfv/proofs) | The proofs |
| [`example`](example) | A small program with contracts of its own, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/structured-field-tests`](tests/structured-field-tests) | The HTTP working group's tests |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 571,590 cases. They are:

- 2,162 cases of the HTTP working group's [test
  suite](https://github.com/httpwg/structured-field-tests/tree/d2631437ac370a3a231be9f1d71aa8bfbf91a007), with the
  answers that it has
- 400,000 random fields, of which two in five have one or two changes that mostly break them, with the answers of the
  Rust crate 0.17.0
- every text of up to three characters out of 22, and every byte in five places, each as an Item, a List and a
  Dictionary
- random values of each type, with those that have no text, written alone, in a List and as keys
- 60,000 roundings, about a quarter of them near the middle of two decimals

For each field the test compares the value, and then writes that value and compares the text.

**One case where the suite allows two answers.** `:aGVsbG8==:` has a `=` too many. The suite says that a parser may take
or refuse it. This one refuses it, and so does the crate.

The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Forty-seven planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- numbers: an Integer of 16 digits, a Decimal with 13 digits before its point, with 4 after it or with none, 1.05 read
  as 1.5, a lost sign, a Date that is a Decimal
- rounding: a tie goes up, a tie goes to the odd digit, 13 digits before the point
- characters: a String with a tab or with byte 127, a key that begins with a digit or has a capital, a Token without
  slashes, a tab that is skipped in place of a space
- texts: an escaped character keeps its backslash, hexadecimal digits in capitals, the two digits of an octet change
  places, `?2` is a Boolean, a Byte Sequence without its last colon
- base64: a wrong symbol, a character that is no symbol, a lost byte at the end, no padding
- Lists and Dictionaries: a comma at the end, no comma, a space before `;` or after a key, tabs in an Inner List, its
  last Item needs a space, a key without a value is false or loses its parameters
- maps: `insert` changes the first value, a long map changes the first value or has wrong places, `get` gives the first
  value
- writing: a number of 16 digits, 1.05 as `1.00`, a quote that isn't escaped, an empty Token, octets in capitals, only
  true parameters have a value, no space between members, a member that is true loses its parameters
- the interface: only an Item with something after it is read, a List that can't be written gives an empty text

Each refusal counts only if the build showed a goal of a contract or an invariant that stays open, or a step of a proof
that fails over a value. Some proofs name the steps of the code, so that a change can be refused only because a name is
gone. Where that happened, the names in the proof were changed with the code and the bug was planted again. Bugs that
still failed only over a name aren't in this list. Two harmless changes, another way to write a character and more room
for a buffer, were accepted.

The build also accepts another text for `Error`. No contract speaks of it, and no test here checks it.

</details>

## Benchmarks

Nanoseconds for each call, and the lower the better. `Rust` is `sfv` 0.17.0, compiled by rustc 1.97 with LTO. Rattle
always assumes a processor with AVX2, and the last column lets rustc assume it too.

| Parse | Bytes | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|--:|
| Integer | 7 | **34** | 58 | 61 |
| Decimal | 9 | **35** | 59 | 60 |
| Token | 9 | **56** | 84 | 79 |
| String, 32 characters | 34 | **95** | 117 | 124 |
| String, escapes | 32 | **131** | 183 | 194 |
| Byte Sequence, 32 bytes | 46 | **120** | 157 | 174 |
| Display String | 46 | **153** | 211 | 207 |
| Byte Sequence, 3,600 bytes | 4,802 | 8,537 | **7,828** | 7,837 |
| String, 4,000 characters | 4,002 | 5,900 | **4,283** | 7,544 |
| `Priority` | 6 | **138** | 281 | 268 |
| `Permissions-Policy` | 70 | **475** | 709 | 699 |
| `Sec-CH-UA` | 65 | **521** | 862 | 848 |
| `Signature-Input` | 83 | **467** | 756 | 760 |
| Dictionary, 16 keys | 53 | **1,268** | 2,685 | 2,627 |
| Dictionary, 64 keys | 245 | 10,650 | **9,570** | 10,036 |
| Dictionary, 1,024 keys | 5,033 | 293,478 | 267,311 | **263,406** |
| Dictionary, 16,384 keys | 103,577 | 5,713,459 | 2,676,162 | **2,584,002** |

| Serialize | Bytes | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|--:|
| Integer | 7 | 65 | **48** | **48** |
| Decimal | 9 | **60** | 111 | 115 |
| Token | 9 | 45 | **31** | 31 |
| String, 32 characters | 34 | 133 | 62 | **61** |
| String, escapes | 32 | 121 | **114** | 130 |
| Byte Sequence, 32 bytes | 46 | 98 | **86** | 93 |
| Display String | 46 | 155 | **109** | 116 |
| Byte Sequence, 3,600 bytes | 4,802 | 4,456 | **2,667** | 2,775 |
| String, 4,000 characters | 4,002 | 6,029 | **3,013** | 3,016 |
| `Priority` | 6 | **57** | 59 | 60 |
| `Permissions-Policy` | 70 | 231 | **191** | **191** |
| `Sec-CH-UA` | 65 | 262 | **235** | 248 |
| `Signature-Input` | 83 | **309** | 316 | 321 |
| Dictionary, 16 keys | 53 | **294** | 306 | 298 |
| Dictionary, 64 keys | 245 | 1,015 | 898 | **886** |
| Dictionary, 1,024 keys | 5,033 | 15,050 | 8,564 | **8,324** |
| Dictionary, 16,384 keys | 103,577 | 274,938 | **126,046** | 126,298 |

So it parses short fields in about half to four fifths of the crate's time. At long Strings, long Byte Sequences and
Dictionaries of many keys the crate is faster, more than twice for 16,384 keys, and it writes most values faster.

The fields with names are made up, in the form of the ones that sites and browsers send. These are the best of 300 runs
on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little. `bazel run //bench` and
`cargo run --release` in `bench/rust` time the same source.

## FAQ

### Who uses the Rust crate?

Two browsers have it in their source: [Chromium](https://github.com/chromium/chromium/blob/550e7d25a16f118ea6cf2865020b854664574132/third_party/rust/sfv/v0_16/README.chromium)
version 0.16.1, which it marks as shipped and critical for security, and
[Firefox](https://github.com/mozilla-firefox/firefox/blob/b105ec6a202956c7c48db0248bb33b7ded670fc1/third_party/rust/sfv/Cargo.toml)
version 0.14.0. Neither has a part in this port.

### Which of two values counts if a key comes twice?

The last one, at the place of the first. RFC 9651 says so for Parameters and for Dictionaries.

### Does the crate have known faults?

RustSec listed no advisory for it in December 2026. That says only that none was reported there.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `sfv` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src/lib.rt` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //sfv:sfv.dev` is faster than a build and lists the goals that
are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/sfv-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

sfv-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change and
share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The types follow [`sfv`](https://github.com/undef1nd/sfv), copyright (c) 2020 Tania Batieva, which is under the MIT or
Apache-2.0 license, as you choose. Its authors have no part in this port. The algorithms are those of RFC 9651, by Mark
Nottingham and Poul-Henning Kamp. The test cases are the HTTP working group's. Some definitions and lemmas are from
[base64-rattle](https://github.com/jiayaoqijia/base64-rattle) and
[semver-rattle](https://github.com/jiayaoqijia/semver-rattle), by the same authors. [THIRD_PARTY.md](THIRD_PARTY.md) says
what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
