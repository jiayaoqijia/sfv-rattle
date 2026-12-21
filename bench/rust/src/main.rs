// Copyright 2026 The sfv-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

// The crate's functions, by the names that times.rs uses
mod api {
    pub use sfv::{Dictionary, Item, List};

    pub fn item(input: &[u8]) -> Item {
        sfv::Parser::new(input).parse().unwrap()
    }

    pub fn list(input: &[u8]) -> List {
        sfv::Parser::new(input).parse().unwrap()
    }

    pub fn dictionary(input: &[u8]) -> Dictionary {
        sfv::Parser::new(input).parse().unwrap()
    }

    pub fn item_text(value: &Item) -> String {
        let mut ser = sfv::ItemSerializer::new(&value.bare_item);
        ser.parameters(&value.params);
        ser.finish()
    }

    pub fn list_text(value: &List) -> String {
        let mut ser = sfv::ListSerializer::new();
        ser.members(value);
        ser.finish().unwrap()
    }

    pub fn dictionary_text(value: &Dictionary) -> String {
        let mut ser = sfv::DictionarySerializer::new();
        ser.members(value);
        ser.finish().unwrap()
    }
}

fn main() {
    times::all();
}
