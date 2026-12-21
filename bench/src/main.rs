// Copyright 2026 The qpack-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use qpack::{decode_stateless, encode_stateless};
mod times;

type Field = (&'static [u8], &'static [u8]);

fn field(name: &'static [u8], value: &'static [u8]) -> Field {
    (name, value)
}

fn encode(fields: &[Field]) -> Vec<u8> {
    encode_stateless(fields)
}

fn decode(bytes: &[u8]) -> u64 {
    let decoded = decode_stateless(bytes, 65535).unwrap();
    std::hint::black_box(&decoded.fields);
    decoded.mem_size
}

fn main() {
    times::all();
}
