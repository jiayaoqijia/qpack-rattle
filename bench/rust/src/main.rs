// Copyright 2026 The qpack-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use h3::qpack::{HeaderField as Field, decode_stateless, encode_stateless};
#[path = "../../src/times.rs"]
mod times;

fn field(name: &'static [u8], value: &'static [u8]) -> Field {
    Field::new(name, value)
}

fn encode(fields: &[Field]) -> Vec<u8> {
    let mut out = Vec::new();
    encode_stateless(&mut out, fields).unwrap();
    out
}

fn decode(mut bytes: &[u8]) -> u64 {
    let decoded = decode_stateless(&mut bytes, 65535).unwrap();
    std::hint::black_box(&decoded.fields);
    decoded.mem_size
}

fn main() {
    times::all();
}
