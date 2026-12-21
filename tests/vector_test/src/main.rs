// Copyright 2026 The sfv-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle/src/main.rs say what the file has.

use sfv::{
    BareItem, Decimal, Dictionary, InnerList, Item, List, ListEntry, Parameters, parse_dictionary, parse_item,
    parse_list, serialize_dictionary, serialize_item, serialize_list,
};

// ---- Writing a value

fn put_hex(bytes: &[u8], out: &mut String) {
    for &byte in bytes {
        out.push(char::from_digit((byte / 16) as u32, 16).unwrap());
        out.push(char::from_digit((byte % 16) as u32, 16).unwrap());
    }
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::new();
    put_hex(bytes, &mut out);
    out
}

fn show_bare(value: &BareItem, out: &mut String) {
    match value {
        BareItem::Integer(v) => out.push_str(&format!("i{}", *v)),
        BareItem::Decimal(v) => out.push_str(&format!("d{}", v.thousandths)),
        BareItem::String(v) => {
            out.push('s');
            put_hex(v.as_bytes(), out);
        }
        BareItem::Token(v) => {
            out.push('t');
            put_hex(v.as_bytes(), out);
        }
        BareItem::ByteSequence(v) => {
            out.push('b');
            put_hex(v.as_slice(), out);
        }
        BareItem::Boolean(v) => out.push_str(if *v { "?1" } else { "?0" }),
        BareItem::Date(v) => out.push_str(&format!("@{}", *v)),
        BareItem::DisplayString(v) => {
            out.push('u');
            put_hex(v.as_bytes(), out);
        }
    }
}

fn show_params(params: &Parameters, out: &mut String) {
    for param in params {
        out.push(';');
        put_hex(param.0.as_bytes(), out);
        out.push('=');
        show_bare(&param.1, out);
    }
}

fn show_item(item: &Item, out: &mut String) {
    show_bare(&item.bare_item, out);
    show_params(&item.params, out);
}

fn show_entry(entry: &ListEntry, out: &mut String) {
    match entry {
        ListEntry::Item(item) => show_item(item, out),
        ListEntry::InnerList(list) => {
            out.push('(');
            for i in 0..list.items.len() {
                if i > 0 {
                    out.push(' ');
                }
                show_item(&list.items[i], out);
            }
            out.push(')');
            show_params(&list.params, out);
        }
    }
}

fn show_list(list: &List) -> String {
    let mut out = String::new();
    for i in 0..list.len() {
        if i > 0 {
            out.push(',');
        }
        show_entry(&list[i], &mut out);
    }
    out
}

fn show_dictionary(dictionary: &Dictionary) -> String {
    let mut out = String::new();
    for i in 0..dictionary.len() {
        if i > 0 {
            out.push(',');
        }
        put_hex(dictionary[i].0.as_bytes(), &mut out);
        out.push('=');
        show_entry(&dictionary[i].1, &mut out);
    }
    out
}

// ---- Reading a value

struct Reader<'a> {
    text: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn peek(&self) -> u8 {
        if self.at < self.text.len() { self.text[self.at] } else { 0 }
    }

    fn takes(&mut self, c: u8) -> bool {
        let is = self.peek() == c;
        if is {
            self.at += 1;
        }
        is
    }

    fn digit(&self, at: usize) -> Option<u32> {
        if at < self.text.len() { (self.text[at] as char).to_digit(16) } else { None }
    }

    fn hex(&mut self) -> Vec<u8> {
        let mut bytes = Vec::new();
        while let (Some(first), Some(second)) = (self.digit(self.at), self.digit(self.at + 1)) {
            bytes.push((first * 16 + second) as u8);
            self.at += 2;
        }
        bytes
    }

    fn text(&mut self) -> String {
        String::from_utf8(self.hex()).unwrap()
    }

    fn number(&mut self) -> i64 {
        let start = self.at;
        while self.peek() == b'-' || (self.peek() >= b'0' && self.peek() <= b'9') {
            self.at += 1;
        }
        std::str::from_utf8(&self.text[start..self.at]).unwrap().parse::<i64>().unwrap()
    }

    fn bare(&mut self) -> BareItem {
        let kind = self.peek();
        self.at += 1;
        match kind {
            b'i' => BareItem::Integer(self.number()),
            b'd' => BareItem::Decimal(Decimal { thousandths: self.number() }),
            b's' => BareItem::String(self.text()),
            b't' => BareItem::Token(self.text()),
            b'b' => BareItem::ByteSequence(self.hex()),
            b'?' => BareItem::Boolean(self.number() == 1),
            b'@' => BareItem::Date(self.number()),
            _ => BareItem::DisplayString(self.text()),
        }
    }

    fn params(&mut self) -> Parameters {
        let mut params: Parameters = Vec::new();
        while self.takes(b';') {
            let key = self.text();
            self.takes(b'=');
            let value = self.bare();
            params.push((key, value));
        }
        params
    }

    fn item(&mut self) -> Item {
        let bare_item = self.bare();
        Item { bare_item, params: self.params() }
    }

    fn entry(&mut self) -> ListEntry {
        if !self.takes(b'(') {
            return ListEntry::Item(self.item());
        }
        let mut items: Vec<Item> = Vec::new();
        while !self.takes(b')') {
            items.push(self.item());
            self.takes(b' ');
        }
        ListEntry::InnerList(InnerList { items, params: self.params() })
    }

    fn list(&mut self) -> List {
        let mut list: List = Vec::new();
        while self.at < self.text.len() {
            list.push(self.entry());
            self.takes(b',');
        }
        list
    }

    fn dictionary(&mut self) -> Dictionary {
        let mut dictionary: Dictionary = Vec::new();
        while self.at < self.text.len() {
            let key = self.text();
            self.takes(b'=');
            dictionary.push((key, self.entry()));
            self.takes(b',');
        }
        dictionary
    }
}

// ---- The cases

fn written(text: Result<String, sfv::Error>) -> String {
    match text {
        Ok(text) => hex(text.as_bytes()),
        Err(_) => String::from("!"),
    }
}

fn is_parsed(kind: &str, input: &[u8], value: &str, text: &str) -> bool {
    let answer = match kind {
        "i" => match parse_item(input) {
            Ok(item) => {
                let mut out = String::new();
                show_item(&item, &mut out);
                Some((out, written(serialize_item(&item))))
            }
            Err(_) => None,
        },
        "l" => match parse_list(input) {
            Ok(list) => Some((show_list(&list), written(serialize_list(&list)))),
            Err(_) => None,
        },
        _ => match parse_dictionary(input) {
            Ok(dictionary) => Some((show_dictionary(&dictionary), written(serialize_dictionary(&dictionary)))),
            Err(_) => None,
        },
    };
    match answer {
        Some((found, back)) => found.as_str() == value && back.as_str() == text,
        None => value == "!" && text == "!",
    }
}

fn is_serialized(kind: &str, value: &str, text: &str) -> bool {
    let mut reader = Reader { text: value.as_bytes(), at: 0 };
    let found = match kind {
        "i" => serialize_item(&reader.item()),
        "l" => serialize_list(&reader.list()),
        _ => serialize_dictionary(&reader.dictionary()),
    };
    written(found).as_str() == text
}

fn is_rounded(value: &str, places: &str, thousandths: &str) -> bool {
    let places = places.parse::<u32>().unwrap();
    if places > 18 {
        return false;
    }
    match Decimal::rounded(value.parse::<i64>().unwrap(), places) {
        Some(decimal) => format!("{}", decimal.thousandths).as_str() == thousandths,
        None => thousandths == "!",
    }
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read_to_string(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut passed = 0;
    let mut failed = 0;
    for line in data.lines() {
        let mut fields: Vec<&str> = Vec::new();
        for field in line.split('\t') {
            fields.push(field);
        }
        let is_right = match fields[0] {
            "P" => {
                let mut reader = Reader { text: fields[2].as_bytes(), at: 0 };
                is_parsed(fields[1], &reader.hex(), fields[3], fields[4])
            }
            "S" => is_serialized(fields[1], fields[2], fields[3]),
            _ => is_rounded(fields[1], fields[2], fields[3]),
        };
        if is_right {
            passed += 1;
        } else {
            failed += 1;
            if failed <= 20 {
                println!("wrong: {}", line);
            }
        }
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
