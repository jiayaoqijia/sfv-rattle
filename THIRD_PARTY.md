# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `sfv`

Copyright (c) 2020 Tania Batieva, under the [MIT](licenses/sfv/LICENSE-MIT) or
[Apache-2.0](licenses/sfv/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `sfv/src/lib.rt` | Names and shapes of the types in version 0.17.0: `BareItem`, `Item`, `InnerList`, `ListEntry`, `List`, `Dictionary`, `Parameters`, `Decimal` and `Error`. The functions and the code are new |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## RFC 9651

`sfv/specs/Parsing.antt`, `Serializing.antt` and `Rounding.antt` follow the algorithms of
[RFC 9651](https://www.rfc-editor.org/rfc/rfc9651), by M. Nottingham and P-H. Kamp, section by section. The comments
name its variables and quote short parts of its steps, and `sfv/specs/Examples.antt` has some of its examples.

## The HTTP working group's tests

`tests/structured-field-tests` is a copy of the JSON files of
[httpwg/structured-field-tests](https://github.com/httpwg/structured-field-tests/tree/d2631437ac370a3a231be9f1d71aa8bfbf91a007)
at commit `d2631437`, unchanged. Copyright (c) 2018- IETF Trust and the persons identified as authors of the code, under
[their license](tests/structured-field-tests/LICENSE.md), which has the terms of the BSD license with three clauses.

## Other Rattle ports by the same authors

These are under GPL-3.0 as well:

| From | Commit | Here |
|:--|:--|:--|
| [base64-rattle](https://github.com/jiayaoqijia/base64-rattle) | `8fe38d3e` | The definitions `symbol` and `encode` in `sfv/specs/Base64.antt` |
| [semver-rattle](https://github.com/jiayaoqijia/semver-rattle) | `6e62d4ba` | `front`, `behind`, `starts` and `all` in `sfv/specs/Common.antt`, most of the laws in `sfv/specs/Laws/Runs.antt`, and the proof of `Display` for the error |
| [form_urlencoded-rattle](https://github.com/jiayaoqijia/form_urlencoded-rattle) | `2925f513` | The idea of the proof that ASCII is UTF-8 |

The layout of the project and of its pages is that of httpdate-rattle and bs58-rattle.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
