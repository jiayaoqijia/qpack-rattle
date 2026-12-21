# Third-party sources

Original work in this repository is under [GPL-3.0-only](LICENSE). The following material retains its own
notices and terms.

## Rust h3

The port follows the two stateless operations of the
[h3 0.0.9 QPACK module](https://docs.rs/crate/h3/0.0.9/source/src/qpack/).
Copyright 2020 h3 authors, [MIT license](licenses/h3/LICENSE). Cargo fetches that exact release for
`tests/oracle` and `bench/rust`. The crates.io archive SHA-256 is
`1f4e2c6a913fc1792a3f22d0e4b6f48378956aec17a6dc5a59b52c2e7138944e`. The published archive marks its
source tree as dirty, so the archive is the reference for this comparison. The port has its own implementation
and specification. No Rust implementation from that archive is included.

## hpack-rattle and loona-hpack

The complete `hpack/` library and its proofs are unchanged from
[hpack-rattle](https://github.com/jiayaoqijia/hpack-rattle/tree/aa92eebd8c8d8959e9cce6997e58ae12db7597c9/hpack).
Copyright 2026 The hpack-rattle Authors, [GPL-3.0-only](LICENSE). QPACK uses the HPACK Huffman codec,
prefixed integer encoder, list and field definitions, and lemmas on the encoded bytes.

The following adaptations also come from that revision.

- `qpack_wire/src/integer.rt`, `qpack_wire/specs/Lib.antt` and the integer proofs and invariants in
  `qpack_wire/proofs/` adapt the prefix reader to nine continuation octets. The original functions are
  in `hpack/src/integer.rt`, `hpack/specs/Rfc7541.antt`, `hpack/proofs/Integers.antt`,
  `hpack/proofs/Lib.antt` and `hpack/proofs/Invariants.antt`.
- `qpack_wire/proofs/Indexing.antt` adapts the static-table proof to zero-based indices.
- `qpack/proofs/Coding.antt` adapts the integer readback lemma from
  `hpack/specs/Lemmas/Writing.antt`. The proof files also share imports and proof patterns.

As recorded in the
[notices](https://github.com/jiayaoqijia/hpack-rattle/blob/aa92eebd8c8d8959e9cce6997e58ae12db7597c9/THIRD_PARTY.md),
`hpack/src/{decoder,encoder,huffman,table}.rt` follow the interface, error handling and representation choices
of [loona-hpack 0.4.3](https://docs.rs/crate/loona-hpack/0.4.3), copyright 2015 Marko Lalic,
[MIT license](licenses/loona-hpack/LICENSE).

## Standards

- [RFC 9204](https://www.rfc-editor.org/rfc/rfc9204.html), copyright 2022 IETF Trust and the document authors.
  `qpack_wire/specs/Tables.antt` and `qpack_wire/src/tables.rt` transcribe Appendix A.
  `tests/oracle` and `bench/src/times.rs` use the example from Appendix B.1.
- [RFC 7541](https://www.rfc-editor.org/rfc/rfc7541.html), copyright 2015 IETF Trust and the document authors.
  `hpack/specs/Tables.antt` and `hpack/src/tables.rt` contain the tables in Appendices A and B.
  `hpack/proofs/Examples.antt` uses Appendix C. The mixed benchmark uses the Huffman bytes in Appendix C.4.1.

See the [IETF notices](licenses/ietf/LICENSE) and [Trust Legal Provisions](https://trustee.ietf.org/license-info).

## Build tools

[Rattle and its standard library](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56)
are under Apache-2.0. They live outside this repository. Programs built here include parts of them.
