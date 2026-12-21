// Copyright 2026 The sfv-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the library. bench/rust compiles this file against the Rust crate, through the names in its `api` module.

use crate::api::{self, Dictionary, Item, List};
use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 300;

// The best of the runs, for one call
fn time(name: &str, bytes: usize, calls: usize, mut run: impl FnMut()) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..calls {
            run();
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    let each = best * 10 / calls as u64;
    println!("{:<34} {:>7} bytes {:>9}.{} ns", name, bytes, each / 10, each % 10);
}

fn item(name: &str, text: &str, calls: usize) {
    let value: Item = api::item(text.as_bytes());
    time(&format!("parse {}", name), text.len(), calls, || {
        black_box(api::item(black_box(text.as_bytes())));
    });
    time(&format!("serialize {}", name), text.len(), calls, || {
        black_box(api::item_text(black_box(&value)));
    });
}

fn list(name: &str, text: &str, calls: usize) {
    let value: List = api::list(text.as_bytes());
    time(&format!("parse {}", name), text.len(), calls, || {
        black_box(api::list(black_box(text.as_bytes())));
    });
    time(&format!("serialize {}", name), text.len(), calls, || {
        black_box(api::list_text(black_box(&value)));
    });
}

fn dictionary(name: &str, text: &str, calls: usize) {
    let value: Dictionary = api::dictionary(text.as_bytes());
    time(&format!("parse {}", name), text.len(), calls, || {
        black_box(api::dictionary(black_box(text.as_bytes())));
    });
    time(&format!("serialize {}", name), text.len(), calls, || {
        black_box(api::dictionary_text(black_box(&value)));
    });
}

// `count` keys, all different
fn keys(count: usize) -> String {
    let mut text = String::new();
    for i in 0..count {
        if i > 0 {
            text.push(',');
        }
        text.push_str(&format!("k{}", i));
    }
    text
}

pub fn all() {
    item("Integer", "1234567", 2000);
    item("Decimal", "-1234.567", 2000);
    item("Token", "text/html", 2000);
    item("String, 32", "\"abcdefghijklmnopqrstuvwxyz012345\"", 2000);
    item("String, escapes", "\"a \\\"quoted\\\" word and a \\\\ too\"", 2000);
    item("Byte Sequence, 32", ":QUJDREVGR0hJSktMTU5PUFFSU1RVVldYWVowMTIzNDU=:", 2000);
    item("Display String", "%\"This is intended for display to %c3%bcsers.\"", 2000);
    let long = String::from("QUJDREVGR0hJ").repeat(400);
    item("Byte Sequence, 3600", &format!(":{}:", long), 50);
    let long = String::from("abcdefgh").repeat(500);
    item("String, 4000", &format!("\"{}\"", long), 50);
    // Header fields in the form that sites and browsers send
    dictionary("Priority", "u=1, i", 2000);
    dictionary("Permissions-Policy", "geolocation=(), camera=(self), fullscreen=(self \"https://example.com\")", 1000);
    list("Sec-CH-UA", "\"Chromium\";v=\"146\", \"Not-A.Brand\";v=\"24\", \"Google Chrome\";v=\"146\"", 1000);
    let signature = "sig1=(\"@method\" \"@target-uri\" \"content-digest\");created=1618884473;keyid=\"test-key\"";
    dictionary("Signature-Input", signature, 1000);
    for count in [16, 64, 1024, 16384] {
        dictionary(&format!("{} keys", count), &keys(count), if count > 9999 { 1 } else { 16384 / count });
    }
}
