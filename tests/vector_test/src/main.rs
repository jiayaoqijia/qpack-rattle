// Copyright 2026 The qpack-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use qpack::{decode_stateless, encode_stateless};

fn word(input: &[u8], at: &mut usize) -> usize {
    *at += 2;
    input[*at - 2] as usize + 256 * input[*at - 1] as usize
}

fn field<'a>(input: &'a [u8], at: &mut usize) -> &'a [u8] {
    let n = word(input, at);
    let p = *at;
    *at += n;
    &input[p..*at]
}

fn check(data: &[u8], at: &mut usize, back: &mut Vec<u8>) -> bool {
    let wire = field(data, at);
    let limit = word(data, at) as u64;
    let count = word(data, at);
    if count == 65535 {
        return decode_stateless(wire, limit).is_none();
    }
    let size = word(data, at) as u64;
    let mut headers = Vec::new();
    for _ in 0..count {
        let name = field(data, at);
        let value = field(data, at);
        headers.push((name, value));
    }
    let encoded = encode_stateless(&headers);
    if encoded.len() >= 65536 {
        return false;
    }
    back.push((encoded.len() % 256) as u8);
    back.push((encoded.len() / 256) as u8);
    back.extend_from_slice(&encoded);
    for input in [wire, encoded.as_slice()] {
        let result = match decode_stateless(input, limit) {
            None => return false,
            Some(decoded) => decoded,
        };
        if result.fields.len() != count || result.mem_size != size {
            return false;
        }
        for i in 0..count {
            if result.fields[i].0.as_slice() != headers[i].0 || result.fields[i].1.as_slice() != headers[i].1 {
                return false;
            }
        }
    }
    true
}

fn main() {
    let path = std::env::args().nth(1).unwrap();
    let out = std::env::args().nth(2).unwrap();
    let data = std::fs::read(&path).unwrap();
    let mut at = 0;
    let mut passed = 0usize;
    let mut failed = 0usize;
    let mut back = Vec::new();
    while at < data.len() {
        let p = at;
        if check(&data, &mut at, &mut back) {
            passed += 1;
        } else {
            failed += 1;
            println!("failure at record {}, byte {}", passed + failed, p);
        }
    }
    std::fs::write(&out, back.as_slice()).unwrap();
    // Independent RFC checks. At zero capacity a nonzero Required Insert
    // Count and a negative Base are both invalid, even with no field lines.
    assert!(decode_stateless(&[1, 0], 0).is_none());
    assert!(decode_stateless(&[0, 128], 0).is_none());
    // An unterminated or overlong integer, bad Huffman padding and EOS.
    assert!(decode_stateless(&[0, 127, 128], 0).is_none());
    assert!(decode_stateless(&[0, 127, 128, 128, 128, 128, 128, 128, 128, 128, 128, 0], 0).is_none());
    assert!(decode_stateless(&[0, 0, 81, 129, 255], 256).is_none());
    assert!(decode_stateless(&[0, 0, 81, 132, 255, 255, 255, 255], 256).is_none());
    assert!(decode_stateless(&[0, 127, 128, 128, 128, 128, 128, 128, 128, 128, 63], 0).is_some());
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed != 1880 {
        std::process::exit(1);
    }
}
