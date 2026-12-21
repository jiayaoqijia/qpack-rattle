// Copyright 2026 The qpack-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use h3::qpack::{HeaderField, decode_stateless, encode_stateless};
use std::io::{Read, Write};

fn put(n: usize) {
    std::io::stdout().write_all(&u16::try_from(n).unwrap().to_le_bytes()).unwrap();
}

fn bytes(s: &[u8]) {
    put(s.len());
    std::io::stdout().write_all(s).unwrap();
}

// In check mode read the corresponding Rattle encodings in order, recovering
// every field and size independently in Rust.
struct Run {
    back: Option<std::io::BufReader<std::fs::File>>,
    ok: usize,
    bad: usize,
}

impl Run {
    fn section(&mut self, wire: &[u8], limit: usize) {
        let expected = decode_stateless(&mut &wire[..], limit as u64);
        if self.back.is_none() {
            bytes(wire);
            put(limit);
        }
        match expected {
            Err(_) => {
                self.bad += 1;
                if self.back.is_none() {
                    put(65535);
                }
            }
            Ok(decoded) => {
                self.ok += 1;
                assert!(!decoded.dyn_ref);
                if let Some(file) = &mut self.back {
                    let mut size = [0; 2];
                    file.read_exact(&mut size).unwrap();
                    let mut encoded = vec![0; u16::from_le_bytes(size) as usize];
                    file.read_exact(&mut encoded).unwrap();
                    let actual = decode_stateless(&mut encoded.as_slice(), limit as u64).unwrap();
                    assert_eq!(actual.fields, decoded.fields);
                    assert_eq!(actual.mem_size, decoded.mem_size);
                } else {
                    put(decoded.fields.len());
                    put(decoded.mem_size as usize);
                    for h in decoded.fields {
                        bytes(&h.name);
                        bytes(&h.value);
                    }
                }
            }
        }
    }

    fn fields(&mut self, list: &[HeaderField]) {
        let mut encoded = Vec::new();
        let size = encode_stateless(&mut encoded, list).unwrap() as usize;
        let result = decode_stateless(&mut encoded.as_slice(), size as u64).unwrap();
        assert_eq!(result.fields, list);
        self.section(&encoded, size);
        if size > 0 {
            self.section(&encoded, size - 1);
        }
    }
}

fn main() {
    let back = std::env::args().nth(1)
        .map(|path| std::io::BufReader::new(std::fs::File::open(path).unwrap()));
    let mut run = Run { back, ok: 0, bad: 0 };
    // Two documented differences from RFC 9204 at zero capacity. Neither
    // input serves as an oracle for a valid field section.
    assert!(decode_stateless(&mut &[1u8, 0][..], 0).is_ok());
    assert!(decode_stateless(&mut &[0u8, 128][..], 0).is_ok());
    run.fields(&[]);
    // Appendix B.1
    run.section(b"\x00\x00\x51\x0b/index.html", 1024);
    for i in 0..99u8 {
        let mut indexed = vec![0, 0];
        if i < 63 {
            indexed.push(192 + i);
        } else {
            indexed.extend([255, i - 63]);
        }
        run.section(&indexed, 65535);
        for flags in [80, 112] {
            let mut named = vec![0, 0, flags + i.min(15)];
            if i >= 15 {
                named.push(i - 15);
            }
            named.extend_from_slice(b"\x03raw");
            run.section(&named, 65535);
        }
    }
    // Every leading field octet, including dynamic and post-base forms.
    for first in 0..=255 {
        run.section(&[0, 0, first], 65535);
    }
    for wire in [
        &b""[..], b"\x00", b"\x00\x7f", b"\x00\x7f\x00\xc1",
        b"\x00\x00\xff\x24", b"\x00\x00\xff\x80", b"\x00\x00\x31n\x01v",
        b"\x00\x00\x21n\x02v", b"\x00\x00\x20\x00",
    ] {
        run.section(wire, 65535);
    }
    for n in [0, 1, 6, 7, 8, 14, 15, 16, 31, 32, 63, 126, 127, 128, 255, 256, 1024, 4096] {
        run.fields(&[HeaderField::new(vec![b'x'; n], vec![b'0'; n])]);
    }
    let mut state = 317u32;
    let mut octet = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state >> 24) as u8
    };
    for i in 0..640 {
        let mut list = Vec::new();
        for _ in 0..(i % 7 + 1) {
            let n = octet() as usize % 24;
            let name: Vec<u8> = (0..n).map(|_| b'a' + octet() % 26).collect();
            let n = octet() as usize;
            let value: Vec<u8> = (0..n).map(|_| octet()).collect();
            list.push(HeaderField::new(name, value));
        }
        run.fields(&list);
    }
    if let Some(mut file) = run.back {
        assert_eq!(file.read(&mut [0]).unwrap(), 0);
    }
    eprintln!("h3: {} accepted, {} rejected", run.ok, run.bad);
}
