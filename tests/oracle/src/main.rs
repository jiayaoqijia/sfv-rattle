// Copyright 2026 The sfv-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test: those of the HTTP working group's test suite, with the answers that it gives, and
//! random ones with the answers of the Rust crate `sfv` 0.17.0. It also checks that the crate passes the suite.
//!
//! A case is a line of fields with a tab between them. A field's type is `i` for an Item, `l` for a List or `d` for a
//! Dictionary. A text is in hexadecimal, and `!` stands for a refusal.
//!
//! - `P`, a type, a text, the value that it has, and the text of that value.
//! - `S`, a type, a value, and its text.
//! - `R`, a number, how many of its digits are after the point, and the thousandths that it is rounded to.
//!
//! A value is a letter and what follows: `i12`, `d1500` (thousandths), `s`, `t`, `b` or `u` (String, Token, Byte
//! Sequence, Display String) and hexadecimal, `?0`, `?1` or `@12`. Parameters are `;`, the key in hexadecimal, `=` and
//! a value. An Inner List has parentheses and a space between its Items. The members of a List or a Dictionary have
//! a comma between them, and those of a Dictionary begin with the key in hexadecimal and `=`.

use serde_json::Value;
use sfv::{
    BareItem, Date, Decimal, Dictionary, DictionarySerializer, InnerList, Integer, Item, ItemSerializer, Key, List,
    ListEntry, ListSerializer, Parameters, Parser, Token,
};
use std::io::Write;

const LIMIT: i64 = 1_000_000_000_000_000;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

// ---- Values of the crate

fn show_bare(value: &BareItem) -> String {
    match value {
        BareItem::Integer(v) => format!("i{v}"),
        BareItem::Decimal(v) => format!("d{}", v.as_integer_scaled_1000()),
        BareItem::String(v) => format!("s{}", hex(v.as_str().as_bytes())),
        BareItem::Token(v) => format!("t{}", hex(v.as_str().as_bytes())),
        BareItem::ByteSequence(v) => format!("b{}", hex(v)),
        BareItem::Boolean(v) => format!("?{}", *v as u8),
        BareItem::Date(v) => format!("@{}", v.unix_seconds()),
        BareItem::DisplayString(v) => format!("u{}", hex(v.as_bytes())),
    }
}

fn show_params(params: &Parameters) -> String {
    params.iter().map(|(k, v)| format!(";{}={}", hex(k.as_str().as_bytes()), show_bare(v))).collect()
}

fn show_item(item: &Item) -> String {
    show_bare(&item.bare_item) + &show_params(&item.params)
}

fn show_entry(entry: &ListEntry) -> String {
    match entry {
        ListEntry::Item(item) => show_item(item),
        ListEntry::InnerList(list) => {
            let items: Vec<String> = list.items.iter().map(show_item).collect();
            format!("({}){}", items.join(" "), show_params(&list.params))
        }
    }
}

fn show_list(list: &List) -> String {
    list.iter().map(show_entry).collect::<Vec<_>>().join(",")
}

fn show_dictionary(dictionary: &Dictionary) -> String {
    let members: Vec<String> =
        dictionary.iter().map(|(k, v)| format!("{}={}", hex(k.as_str().as_bytes()), show_entry(v))).collect();
    members.join(",")
}

fn item_text(item: &Item) -> String {
    let mut ser = ItemSerializer::new(&item.bare_item);
    ser.parameters(&item.params);
    ser.finish()
}

fn list_text(list: &List) -> String {
    let mut ser = ListSerializer::new();
    ser.members(list);
    ser.finish().unwrap_or_default()
}

fn dictionary_text(dictionary: &Dictionary) -> String {
    let mut ser = DictionarySerializer::new();
    ser.members(dictionary);
    ser.finish().unwrap_or_default()
}

/// What the crate gives: the value, and its text.
fn answer(kind: char, input: &[u8]) -> Option<(String, String)> {
    match kind {
        'i' => {
            let item: Item = Parser::new(input).parse().ok()?;
            Some((show_item(&item), item_text(&item)))
        }
        'l' => {
            let list: List = Parser::new(input).parse().ok()?;
            Some((show_list(&list), list_text(&list)))
        }
        _ => {
            let dictionary: Dictionary = Parser::new(input).parse().ok()?;
            Some((show_dictionary(&dictionary), dictionary_text(&dictionary)))
        }
    }
}

// ---- The working group's JSON

fn base32(text: &str) -> Vec<u8> {
    let (mut bits, mut count, mut bytes) = (0u32, 0, Vec::new());
    for c in text.bytes().filter(|&c| c != b'=') {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            _ => c - b'2' + 26,
        };
        bits = bits << 5 | v as u32;
        count += 5;
        if count >= 8 {
            count -= 8;
            bytes.push((bits >> count) as u8);
            bits &= (1 << count) - 1;
        }
    }
    bytes
}

/// A decimal number as a whole one and how many of its digits are after the point.
fn scaled(text: &str) -> (i64, usize) {
    let places = text.len() - text.find('.').unwrap() - 1;
    (text.replace('.', "").parse().unwrap(), places)
}

/// Rounds as section 4.1.5 of the RFC says, with whole numbers only.
fn rounded(value: i64, places: u32) -> i128 {
    let (n, d) = (value.unsigned_abs() as u128 * 1000, 10u128.pow(places));
    let (q, r) = (n / d, n % d);
    let up = 2 * r > d || (2 * r == d && q % 2 == 1);
    let nearest = (q + up as u128) as i128;
    if value < 0 { -nearest } else { nearest }
}

fn json_bare(value: &Value) -> String {
    match value {
        Value::Bool(v) => format!("?{}", *v as u8),
        Value::Number(v) => {
            let text = v.to_string();
            if text.contains('.') {
                let (value, places) = scaled(&text);
                format!("d{}", rounded(value, places as u32))
            } else {
                format!("i{}", text.parse::<i64>().unwrap())
            }
        }
        Value::String(v) => format!("s{}", hex(v.as_bytes())),
        Value::Object(v) => {
            let value = &v["value"];
            match v["__type"].as_str().unwrap() {
                "token" => format!("t{}", hex(value.as_str().unwrap().as_bytes())),
                "binary" => format!("b{}", hex(&base32(value.as_str().unwrap()))),
                "date" => format!("@{value}"),
                "displaystring" => format!("u{}", hex(value.as_str().unwrap().as_bytes())),
                other => panic!("{other}"),
            }
        }
        _ => panic!("{value}"),
    }
}

fn json_key(value: &Value) -> String {
    hex(value.as_str().unwrap().as_bytes())
}

fn json_params(value: &Value) -> String {
    let all = value.as_array().unwrap();
    all.iter().map(|it| format!(";{}={}", json_key(&it[0]), json_bare(&it[1]))).collect()
}

fn json_entry(value: &Value) -> String {
    if let Value::Array(items) = &value[0] {
        let items: Vec<String> = items.iter().map(json_entry).collect();
        return format!("({}){}", items.join(" "), json_params(&value[1]));
    }
    json_bare(&value[0]) + &json_params(&value[1])
}

fn json_value(kind: char, value: &Value) -> String {
    let all = value.as_array().unwrap();
    match kind {
        'i' => json_entry(value),
        'l' => all.iter().map(json_entry).collect::<Vec<_>>().join(","),
        _ => all.iter().map(|it| format!("{}={}", json_key(&it[0]), json_entry(&it[1]))).collect::<Vec<_>>().join(","),
    }
}

fn one_text(value: &Value) -> String {
    let lines: Vec<&str> = value.as_array().unwrap().iter().map(|it| it.as_str().unwrap()).collect();
    lines.join(", ")
}

struct Cases {
    out: std::io::BufWriter<std::fs::File>,
    count: usize,
}

impl Cases {
    fn put(&mut self, fields: &[&str]) {
        writeln!(self.out, "{}", fields.join("\t")).unwrap();
        self.count += 1;
    }

    fn suite(&mut self, folder: &std::path::Path) {
        let mut files: Vec<_> = std::fs::read_dir(folder).unwrap().map(|it| it.unwrap().path()).collect();
        files.sort();
        for file in files.iter().filter(|it| it.extension().is_some_and(|it| it == "json")) {
            let tests: Value = serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
            for test in tests.as_array().unwrap() {
                let header_type = test["header_type"].as_str().unwrap();
                let kind = header_type.chars().next().unwrap();
                let fails = test["must_fail"].as_bool().unwrap_or(false);
                if test["raw"].is_null() {
                    let text = if fails { "!".to_string() } else { hex(one_text(&test["canonical"]).as_bytes()) };
                    self.put(&["S", &kind.to_string(), &json_value(kind, &test["expected"]), &text]);
                    continue;
                }
                let raw = one_text(&test["raw"]);
                let expected = if fails {
                    None
                } else {
                    let text = if test["canonical"].is_null() { raw.clone() } else { one_text(&test["canonical"]) };
                    Some((json_value(kind, &test["expected"]), text))
                };
                let theirs = answer(kind, raw.as_bytes());
                if theirs.is_none() && test["can_fail"].as_bool().unwrap_or(false) {
                    // `aGVsbG8==` has a `=` too many. The suite allows to refuse it, as the crate does.
                    assert_eq!(test["name"], "extra padding");
                    self.parsed(kind, raw.as_bytes(), None);
                    continue;
                }
                assert_eq!(theirs, expected, "{file:?}: {}", test["name"]);
                self.parsed(kind, raw.as_bytes(), expected);
            }
        }
    }

    fn parsed(&mut self, kind: char, input: &[u8], answer: Option<(String, String)>) {
        let (value, text) = match answer {
            Some((value, text)) => (value, hex(text.as_bytes())),
            None => ("!".to_string(), "!".to_string()),
        };
        self.put(&["P", &kind.to_string(), &hex(input), &value, &text]);
    }

    fn text(&mut self, kind: char, input: &[u8]) {
        self.parsed(kind, input, answer(kind, input));
    }
}

// ---- Random texts and values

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

    fn of(&mut self, characters: &[u8], len: usize) -> Vec<u8> {
        (0..len).map(|_| characters[self.below(characters.len())]).collect()
    }

    fn one(&mut self, texts: &[&str]) -> Vec<u8> {
        texts[self.below(texts.len())].as_bytes().to_vec()
    }

    // Mostly as the grammar has it, but with the limits passed at times
    fn bare(&mut self) -> Vec<u8> {
        let mut text = Vec::new();
        match self.below(10) {
            0 | 1 => {
                text.extend(self.one(&["", "", "-", "@", "@-"]));
                let len = if self.below(3) == 0 { 13 + self.below(5) } else { 1 + self.below(4) };
                text.extend(self.of(b"0123456789", len));
            }
            2 | 3 => {
                text.extend(self.one(&["", "", "-"]));
                let len = if self.below(3) == 0 { 11 + self.below(3) } else { 1 + self.below(4) };
                text.extend(self.of(b"0123456789", len));
                text.push(b'.');
                let len = self.below(5);
                text.extend(self.of(b"0012345678", len));
            }
            4 => {
                text.push(b'"');
                for _ in 0..self.below(12) {
                    let piece = self.one(&["a", "B ", "\\\"", "\\\\", "~", "%", ";=,()", "xyz", " "]);
                    text.extend(piece);
                }
                text.push(b'"');
            }
            5 => {
                text.extend(self.of(b"abzAZ*", 1));
                let len = self.below(12);
                text.extend(self.of(b"azAZ09!#$%&'*+-.^_`|~:/", len));
            }
            6 => {
                text.push(b':');
                let len = self.below(14);
                text.extend(self.of(b"ABCXYZabcxyz0189+/", len));
                text.extend(self.one(&["", "", "=", "==", "==="]));
                text.push(b':');
            }
            7 => text.extend(self.one(&["?0", "?1"])),
            _ => {
                text.extend(b"%\"");
                for _ in 0..self.below(8) {
                    let piece = self.one(&[
                        "a", "B ", "\\", "%25", "%22", "%00", "%c3%bc", "%e2%82%ac", "%f0%9f%98%80", "%7f", "~", "%20",
                        "%c3", "%ed%a0%80", "%c0%80", "%ff", "%bc", "%f4%90%80%80", "xyz",
                    ]);
                    text.extend(piece);
                }
                text.push(b'"');
            }
        }
        text
    }

    fn key(&mut self) -> Vec<u8> {
        let mut text = self.of(b"ab*", 1);
        let len = self.below(3);
        text.extend(self.of(b"ab*_-.09", len));
        text
    }

    fn params(&mut self) -> Vec<u8> {
        let mut text = Vec::new();
        for _ in 0..self.below(9).saturating_sub(4) {
            text.push(b';');
            text.extend(self.one(&["", "", " ", "  "]));
            text.extend(self.key());
            if self.below(3) > 0 {
                text.push(b'=');
                text.extend(self.bare());
            }
        }
        text
    }

    fn item(&mut self) -> Vec<u8> {
        let mut text = self.bare();
        text.extend(self.params());
        text
    }

    fn entry(&mut self) -> Vec<u8> {
        if self.below(3) > 0 {
            return self.item();
        }
        let mut text = b"(".to_vec();
        text.extend(self.one(&["", "", " ", "  "]));
        for i in 0..self.below(5) {
            if i > 0 {
                text.extend(self.one(&[" ", " ", "  "]));
            }
            text.extend(self.item());
        }
        text.extend(self.one(&["", "", " ", "  "]));
        text.push(b')');
        text.extend(self.params());
        text
    }

    fn field(&mut self, kind: char) -> Vec<u8> {
        let mut text = self.one(&["", "", "", " ", "  "]);
        if kind == 'i' {
            text.extend(self.item());
        } else {
            for i in 0..self.below(5) {
                if i > 0 {
                    text.extend(self.one(&[",", ", ", ", ", " ,\t", "\t, \t"]));
                }
                if kind == 'd' {
                    text.extend(self.key());
                    match self.below(4) {
                        0 => text.extend(self.params()),
                        _ => {
                            text.push(b'=');
                            text.extend(self.entry());
                        }
                    }
                } else {
                    text.extend(self.entry());
                }
            }
        }
        text.extend(self.one(&["", "", "", " ", "  "]));
        text
    }

    fn changed(&mut self, mut text: Vec<u8>) -> Vec<u8> {
        const CHARACTERS: &[u8] = b" \t,;=()\"\\:?@%*-.01a9fAzZ_/~!{\n\0\x1f\x7f\x80\xc3\xff";
        for _ in 0..1 + self.below(2) {
            let c = CHARACTERS[self.below(CHARACTERS.len())];
            if text.is_empty() {
                text.push(c);
                continue;
            }
            let i = self.below(text.len());
            match self.below(5) {
                0 => drop(text.remove(i)),
                1 => text.insert(i, c),
                2 => text.truncate(i),
                3 if i + 1 < text.len() => text.swap(i, i + 1),
                _ => text[i] = c,
            }
        }
        text
    }
}

/// An Item with this bare item, and the same as a List and as a Dictionary, with parameters. A value that the crate
/// can't hold is refused.
fn values(cases: &mut Cases, shown: &str, value: Option<BareItem>) {
    let text = match &value {
        Some(value) => hex(item_text(&Item::new(value.clone())).as_bytes()),
        None => "!".to_string(),
    };
    cases.put(&["S", "i", shown, &text]);
    let text = match value {
        Some(value) => {
            let mut params = Parameters::new();
            params.insert(Key::from_string("k".to_string()).unwrap(), value.clone());
            let list = InnerList::with_params(vec![Item::with_params(value.clone(), params.clone())], params);
            hex(list_text(&vec![ListEntry::InnerList(list), value.into()]).as_bytes())
        }
        None => "!".to_string(),
    };
    cases.put(&["S", "l", &format!("({shown};6b={shown});6b={shown},{shown}"), &text]);
}

fn random_values(cases: &mut Cases, random: &mut Random) {
    let mut numbers = vec![0, 1, -1, 9, 10, 99, 100, 999, 1000, 1001, 1010, 1100, 123_456, i64::MAX, i64::MIN];
    numbers.extend([LIMIT - 1, LIMIT, LIMIT + 1, 1 - LIMIT, -LIMIT, -LIMIT - 1]);
    for _ in 0..3000 {
        let shift = random.below(64);
        numbers.push(random.next() as i64 >> shift);
    }
    for n in numbers {
        let value = Integer::try_from(n).ok();
        values(cases, &format!("i{n}"), value.map(BareItem::Integer));
        values(cases, &format!("@{n}"), value.map(|v| BareItem::Date(Date::from_unix_seconds(v))));
        values(cases, &format!("d{n}"), value.map(|v| BareItem::Decimal(Decimal::from_integer_scaled_1000(v))));
    }
    for i in 0..6000 {
        let len = random.below(12);
        let text = match i % 4 {
            0 => random.of(b"azAZ09!#$%&'*+-.^_`|~:/", len),
            1 => random.of(b"abc \"\\%~", len),
            2 => random.of(b"ab\"\\%\x00\x1f\x7f (,", len),
            _ => "aé€😀\u{7f}%\"\\".chars().cycle().skip(random.below(9)).take(len).collect::<String>().into_bytes(),
        };
        let shown = hex(&text);
        let bytes: Vec<u8> = (0..random.below(20)).map(|_| random.next() as u8).collect();
        values(cases, &format!("b{}", hex(&bytes)), Some(BareItem::ByteSequence(bytes)));
        let text = String::from_utf8(text).unwrap();
        values(cases, &format!("t{shown}"), Token::try_from(text.clone()).ok().map(BareItem::Token));
        values(cases, &format!("s{shown}"), sfv::String::try_from(text.clone()).ok().map(BareItem::String));
        values(cases, &format!("u{shown}"), Some(BareItem::DisplayString(text.clone())));
        let key = Key::try_from(text).ok().map(|key| {
            let mut dictionary = Dictionary::new();
            dictionary.insert(key, ListEntry::from(7));
            hex(dictionary_text(&dictionary).as_bytes())
        });
        cases.put(&["S", "d", &format!("{shown}=i7"), key.as_deref().unwrap_or("!")]);
    }
}

fn roundings(cases: &mut Cases, random: &mut Random) {
    for i in 0..60_000 {
        let places = random.below(19) as u32;
        let mut value = random.next() as i64 >> random.below(64);
        if i % 3 == 0 && places > 3 {
            // Close to the middle of two decimals
            let half = 5 * 10i64.pow(places - 4);
            let n = (value % 2000).checked_mul(2 * half);
            value = n.and_then(|n| n.checked_add(half + random.below(3) as i64 - 1)).unwrap_or(value);
        }
        let nearest = rounded(value, places);
        let text = if nearest.abs() < LIMIT as i128 { nearest.to_string() } else { "!".to_string() };
        cases.put(&["R", &value.to_string(), &places.to_string(), &text]);
        // The crate rounds only binary floating-point numbers. If one has the value exactly, it gives the same.
        let float = value as f64 / 10f64.powi(places as i32);
        if value.abs() < 1 << 40 && places <= 9 && value % 5i64.pow(places) == 0 {
            let theirs = Decimal::try_from(float).ok().map(|it| i64::from(it.as_integer_scaled_1000()).to_string());
            assert_eq!(theirs.as_deref().unwrap_or("!"), text, "{value} {places}");
        }
    }
}

/// What README.md says of the crate
fn claims() {
    // The number 0.5015 has no exact binary value: the nearest one is below it. The crate takes it for the tie.
    let near = 0.5015f64;
    assert!(format!("{near:.20}").starts_with("0.50149999"));
    assert_eq!(i64::from(Decimal::try_from(near).unwrap().as_integer_scaled_1000()), 502);
    assert_eq!(i64::from(Decimal::try_from(2.0005f64).unwrap().as_integer_scaled_1000()), 2000);
    assert!(Decimal::try_from(f64::NAN).is_err());
    // An empty List has no text.
    assert_eq!(ListSerializer::new().finish(), None);
}

fn main() {
    claims();
    let mut args = std::env::args().skip(1);
    let suite = std::path::PathBuf::from(args.next().expect("name the folder structured-field-tests"));
    let path = args.next().expect("name the file to write");
    let mut cases = Cases { out: std::io::BufWriter::new(std::fs::File::create(path).unwrap()), count: 0 };
    cases.suite(&suite);
    cases.suite(&suite.join("serialisation-tests"));
    eprintln!("{} cases of the working group", cases.count);

    let mut random = Random { state: 9651 };
    for i in 0..400_000 {
        let kind = ['i', 'l', 'd'][i % 3];
        let mut text = random.field(kind);
        if i % 5 < 2 {
            text = random.changed(text);
        }
        cases.text(kind, &text);
    }
    // Every text of up to three characters of some, and every byte alone and in quotes
    const SOME: &[u8] = b" \t,;=()\"\\:?@%*-.01aA\x7f\xc3";
    for kind in ['i', 'l', 'd'] {
        for a in SOME {
            cases.text(kind, &[*a]);
            for b in SOME {
                cases.text(kind, &[*a, *b]);
                for c in SOME {
                    cases.text(kind, &[*a, *b, *c]);
                }
            }
        }
        for byte in 0..=255 {
            let places: [&[u8]; 5] =
                [&[byte], &[b'a', byte], &[b'"', byte, b'"'], &[b'%', b'"', byte, b'"'], &[b':', b'a', byte, b':']];
            for text in places {
                cases.text(kind, text);
            }
        }
    }
    random_values(&mut cases, &mut random);
    roundings(&mut cases, &mut random);
    cases.out.flush().unwrap();
    eprintln!("{} cases in all", cases.count);
}
