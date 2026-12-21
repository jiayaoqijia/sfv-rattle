---
name: sfv-rattle
description: "Use sfv-rattle, which parses and serializes Structured Field Values for HTTP (RFC 9651, RFC 8941) in Rattle, with proofs. Use when Rattle code (.rt files) handles header fields such as Priority, Permissions-Policy, Signature-Input, Sec-CH-UA, Cache-Status or Integrity-Policy, when porting Rust code that uses the `sfv` crate, or when a proof needs what such a field means."
license: GPL-3.0-only
---

# sfv-rattle

It parses an Item, a List or a Dictionary of RFC 9651 from bytes, and writes one as a `String`. Its contracts are
proved, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `sfv-rattle`. If there is none, clone `https://github.com/jiayaoqijia/sfv-rattle.git` beside
   the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "sfv_rattle")
   local_path_override(module_name = "sfv_rattle", path = "../sfv-rattle")
   ```

3. Add `"@sfv_rattle//sfv"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with two contracts and a proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use sfv::{BareItem, Item, ListEntry, get, insert, parse_dictionary, serialize_dictionary};

let Ok(mut members) = parse_dictionary(b"u=1, i") else { return .. };      // Result<Dictionary, sfv::Error>
match get(members.as_slice(), "u") {                                       // Option<&ListEntry>
    Some(ListEntry::Item(item)) => ..,                                     // item.bare_item, item.params
    Some(ListEntry::InnerList(list)) => ..,                                // list.items, list.params
    None => ..,
}
insert(&mut members, String::from("u"), ListEntry::Item(Item { bare_item: BareItem::Integer(2), params: Vec::new() }));
let text = serialize_dictionary(members.as_slice());                       // Result<String, sfv::Error>
```

- **The definition of the header says which of the three it is.** Nothing in the text tells. `a` is valid as each.
- **Several lines of one field** have to be joined with `", "` before you parse them.
- **If parsing fails, ignore the whole field**, unless its definition says otherwise. Don't use a part of it.
- **Look at keys that you don't know as extensions**, and skip them. The parser doesn't refuse them.
- **`List`, `Dictionary` and `Parameters` are `Vec`s.** Use `insert` to add a key. A `push` can make one come twice, and
  then the round trip isn't proved.
- **A `Decimal` has `thousandths`**: 1.5 is `Decimal { thousandths: 1500 }`. `Decimal::rounded(value, places)` rounds
  `value / 10^places`, with `places` at most 18.
- **Serializing fails** for an Integer, a Date or a Decimal with more than 15 digits, a String with characters that
  aren't printable ASCII (use `DisplayString`), and a Token or key with characters that it can't have.
- **Leave the field out** if the List or Dictionary is empty. Its text is then empty.
- **Limit the size of what you parse** before. This library has no limit.

## Prove with it

`Rattle.sfv.specs` has the definitions. A text is the list of its bytes, `Parameters` and `Dictionary` are lists of
pairs, and a Decimal is `record { thousandths = .. }`, with an integer:

| Word | Meaning |
|:--|:--|
| `parse item text`, `parse list text`, `parse dictionary text` | The value of the whole field, as an `Option` |
| `item_text`, `list_text`, `dictionary_text` | The text of a value, as an `Option` |
| `bare_item`, `parameters`, `key` and others | The RFC's algorithms. They give the value and what is left of the input |
| `ok result` | A `Result` as an `Option` |
| `lookup key entries`, `put key value entries` | What `get` finds, and what `insert` gives |
| `rounded value places` | The thousandths of `Decimal::rounded`, as an `Option` |
| `DistinctItem`, `DistinctList`, `DistinctDictionary` | No key comes twice in one map |

What the calls say. `.dev` prints the names of the facts:

| After | The fact is |
|:--|:--|
| `parse_dictionary(s)` | `known.parse_dictionary.ensures.value : ok result ≡ parse dictionary s.now` |
| `serialize_dictionary(d)` | `known.serialize_dictionary.ensures.value : ok result ≡ dictionary_text d.now` |
| `get(d, key)` | `known.get.ensures.value : referent result ≡ lookup key.now d.now` |
| `insert(&mut d, key, v)` | `known.insert.ensures.value : d.new ≡ put key v d.old` |

`Rattle.sfv.specs.Laws.RoundTrip` has the laws that callers need most:

| Law | Says |
|:--|:--|
| `item-round-trip it text is distinct` | From `item_text it ≡ some text` and `DistinctItem it`: `parse item text ≡ some it` |
| `list-round-trip`, `dictionary-round-trip` | The same for a List and a Dictionary |
| `insert-distinct entries key value distinct` | `put` keeps the keys distinct |

`Rattle.sfv.specs.Laws.Parsed` has `item-parsed`, `list-parsed` and `dictionary-parsed`: a value that was parsed has
distinct keys. Its `dictionary-passed-on input text members` and the like say that such a value reads back from its
text. `Rattle.sfv.specs.Laws.Ascii` says that each text is ASCII. No law says that a parsed value always has a text.

[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) uses `dictionary-round-trip` for a field with one key.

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
