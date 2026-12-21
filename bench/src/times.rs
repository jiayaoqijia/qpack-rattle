// Copyright 2026 The qpack-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use crate::{Field, decode, encode, field};
use std::hint::black_box;
use std::time::Instant;

fn measure(label: &str, fields: &[Field], wire: &[u8], rounds: usize) {
    let mut send = u64::MAX;
    let mut read = u64::MAX;
    for _ in 0..9 {
        let start = Instant::now();
        for _ in 0..rounds {
            black_box(encode(black_box(fields)));
        }
        send = send.min(start.elapsed().as_nanos() as u64);

        let start = Instant::now();
        for _ in 0..rounds {
            black_box(decode(black_box(wire)));
        }
        read = read.min(start.elapsed().as_nanos() as u64);
    }
    println!("{} encode {} ns decode {} ns", label, send / rounds as u64, read / rounds as u64);
}

pub fn all() {
    let indexed = [
        field(b":method", b"GET"),
        field(b":scheme", b"https"),
        field(b":path", b"/"),
        field(b"accept", b"*/*"),
    ];
    measure("static", &indexed, &[0, 0, 209, 215, 193, 221], 50000);

    let mixed = [
        field(b":method", b"GET"),
        field(b":scheme", b"https"),
        field(b":authority", b"www.example.com"),
        field(b":path", b"/index.html"),
        field(b"x-mode", b"live"),
    ];
    // Static indexes, a Huffman value from RFC 7541 C.4.1, a static name,
    // then a literal field. Both decoders get exactly these bytes.
    measure("mixed", &mixed,
        b"\x00\x00\xd1\xd7\x50\x8c\xf1\xe3\xc2\xe5\xf2\x3a\x6b\xa0\xab\x90\xf4\xff\x51\x0b/index.html\x26x-mode\x04live",
        20000);

    let literal = [field(b"x-mode", b"live")];
    measure("literal", &literal, b"\x00\x00\x26x-mode\x04live", 30000);
}
