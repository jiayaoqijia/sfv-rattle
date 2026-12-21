// Copyright 2026 The sfv-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

// The library's functions, by the names that times.rs uses
mod api {
    pub use sfv::{Dictionary, Item, List};

    pub fn item(input: &[u8]) -> Item {
        sfv::parse_item(input).unwrap()
    }

    pub fn list(input: &[u8]) -> List {
        sfv::parse_list(input).unwrap()
    }

    pub fn dictionary(input: &[u8]) -> Dictionary {
        sfv::parse_dictionary(input).unwrap()
    }

    pub fn item_text(value: &Item) -> String {
        sfv::serialize_item(value).unwrap()
    }

    pub fn list_text(value: &List) -> String {
        sfv::serialize_list(value).unwrap()
    }

    pub fn dictionary_text(value: &Dictionary) -> String {
        sfv::serialize_dictionary(value).unwrap()
    }
}

fn main() {
    times::all();
}
