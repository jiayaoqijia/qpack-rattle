<p align="center"><img src="docs/logo.svg" width="128" alt="Checked QPACK field lines"></p>
<h1 align="center">qpack-rattle</h1>

<p align="center">
  <img src="https://img.shields.io/badge/QPACK-RFC%209204-28548a" alt="QPACK, RFC 9204">
  <img src="https://img.shields.io/badge/stateless%20round%20trip-proved-208054" alt="Stateless round trip proved">
  <img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="GPL-3.0-only">
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> · <a href="#formal-verification">Proofs</a> ·
  <a href="#api">API</a> · <a href="#benchmarks">Benchmarks</a> · <a href="SOUNDNESS.md">Assumptions</a>
</p>

> [!WARNING]
> Research only. This project is unaudited and unsuitable for production. Use synthetic headers.

A port of the stateless field section codec in
[Rust h3 0.0.9](https://docs.rs/crate/h3/0.0.9/source/src/qpack/)
to [Rattle](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56).
It handles HTTP/3 header compression with zero dynamic table capacity.
[AnTT](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/antt)
checks the decoder against a byte-level definition of [RFC 9204](https://www.rfc-editor.org/rfc/rfc9204.html).

This [example](example/src/main.rt) uses three fields. Its proof works for every list that fits the limit.
The size counts 32 bytes per field plus the lengths of its decoded name and value.

```rust
use qpack::{Decoded, decode_stateless, encode_stateless};
ghost { from Rattle.qpack.specs use table_size, plain };

/// The two contracts compose for any list that fits.
#[total]
pub fn round_trip(headers: &[(&[u8], &[u8])], limit: u64) -> Option<Decoded>
    requires { table_size (plain headers.now) ≤ limit }
    ensures {
        (it : _) × (result ≡ Some it) × (it.fields ≡ plain headers.now)
        × (it.mem_size ≡ table_size (plain headers.now))
    }
{
    let wire = encode_stateless(headers);
    decode_stateless(wire.as_slice(), limit)
}
```

| Evidence | Scope |
|:--|:--|
| Proved | A section decodes to the specified byte pairs and size or fails exactly when the definition rejects it. |
| Proved | Encoding then decoding recovers every field in order if the size limit permits it. |
| Tested | 1,880 cases against h3. Both implementations read each other's encodings. |
| No claim | Dynamic tables, forwarding N flags, HTTP validity, speed guarantees or limits on allocations. |

## Features

- All 99 entries of the zero-based static table, as complete fields or name references.
- Raw and HPACK Huffman strings, including literal names and multi-octet length prefixes.
- Arbitrary byte values. Duplicate fields keep their order.
- A size limit in decoded bytes under [RFC 9114 §4.2.2](https://www.rfc-editor.org/rfc/rfc9114.html#section-4.2.2).

## Quickstart

Use x86-64-v3 Linux with Git, Bazelisk, rustup and Rust 1.97. Rattle's
[bootstrap instructions](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
cover the compiler build. It can take hours. Skip the compiler steps if this revision is already built.
Keep the checkouts side by side.

```bash
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

git clone https://github.com/jiayaoqijia/qpack-rattle.git
cd qpack-rattle
bazel build //... --jobs=6
bazel run //example --jobs=6
mkdir -p tests/vectors
cargo run --release --manifest-path tests/oracle/Cargo.toml > tests/vectors/data
bazel run //tests/vector_test --jobs=6 -- "$PWD/tests/vectors/data" "$PWD/tests/vectors/back"
cargo run --release --manifest-path tests/oracle/Cargo.toml -- tests/vectors/back
```

Expect `3 fields, 123 bytes` and `vector_test: 1880 passed, 0 failed`. The final Rust run decodes the
returned sections and checks every field and size. Both runs print `h3: 1023 accepted, 857 rejected`.

## Formal verification

```mermaid
flowchart TD
    A["RFC 9204 · field representations"] --> B["Meaning of one line and its remaining bytes"]
    H["RFC 7541 · Huffman and prefix integers"] --> B
    B --> C["Meaning of the whole section under a size limit"]
    C --> D["Decoder success and failure contracts"]
    C --> E["Encoder readback contract"]
    D --> F["Round trip in example/src/main.rt"]
    E --> F
    classDef checked fill:#d8f5e6,stroke:#24855d,color:#16213a
    class F checked
```

### What is proved

| Part | Guarantee |
|:--|:--|
| Prefix integer | The number and suffix match the base-128 definition with up to nine continuation bytes. |
| Static table | Lookup returns exactly the entry at that index, or none past the end. |
| String | It yields the requested raw bytes or their Huffman decoding, with the exact suffix left over. |
| Field | A successful read consumes at least one byte. Unsupported references are rejected. |
| Section | Its result includes every field and the exact size. Malformed and oversized sections return `None`. |
| Encoder | With sufficient room, decoding gives the input list and its full size under the same definition. |

The [encoder proof](qpack/proofs/Coding.antt) considers any possible following bytes. Each field leaves those
bytes in place. The [section proof](qpack/proofs/Sections.antt) applies that fact repeatedly, starting from
the two-byte prefix. The implementation has no dependency on the test oracle.

### What the proofs rest on

Only `bazel build //...` checks the complete project. Development targets give no verdict.
The correspondence between RFC prose and [the specification](qpack/specs/Lib.antt) needs human review.
The result assumes Rattle's semantics, AnTT, the translation and build chain, and the target model.
Resource exhaustion can abort a program. See [SOUNDNESS.md](SOUNDNESS.md).

### What it took

Excluding blank lines and comments, `qpack/` and `qpack_wire/` together contain 332 lines of code,
49 of contracts, 186 of specification and 614 of proof. This includes the static table and the adapted
integer reader. The separate, unchanged `hpack/` library is excluded.

## Design

For example, the single field byte `d1` means static entry 17, the pair `:method` and `GET`. Its decoded
charge is 42 bytes. A literal could stand for the same pair at a different wire length.

```mermaid
flowchart LR
    A["Count zero, nonnegative Base"] --> B["Next field"]
    B -->|"11"| C["Static entry"]
    B -->|"01 N 1"| D["Static name"]
    B -->|"001 N"| E["Literal name"]
    E --> F["Literal value"]
    D --> F
    C --> G["Charge decoded lengths + 32"]
    F --> G
    G -->|"fits"| H["Append in order"]
    H -->|"bytes left"| B
    H -->|"end"| I["Fields and total size"]
```

The encoder groups candidate indices by the first name byte and length. It checks the actual bytes
for each candidate, preferring a whole field match over a name match. It writes a literal if neither exists.
It uses Huffman coding only when the compressed payload is shorter. Each call starts with a fresh section.

## API

| Rattle operation or type | Meaning |
|:--|:--|
| `encode_stateless(headers: &[(&[u8], &[u8])]) -> Vec<u8>` | Write a whole field section including its prefix. |
| `decode_stateless(buf: &[u8], max_size: u64) -> Option<Decoded>` | Read one complete section. |
| `HeaderField` | An owned `(Vec<u8>, Vec<u8>)` name and value. |
| `Decoded` | Public `fields: Vec<HeaderField>` and `mem_size: u64`. |

The Rust interface uses generic buffers, an iterator and `Cow` fields. The port borrows input slices and
returns owned outputs. Encoding returns the bytes directly. Decoding combines errors into `None`.
The Rust `dyn_ref` field is always false in this mode and is omitted here.

## What is missing

No dynamic table, encoder or decoder instruction stream, blocking, HTTP/3 framing or HTTP validation.
The encoder clears the never-index bit (N). The decoder accepts either value and drops the bit.
This makes the interface inappropriate for intermediaries that must preserve it. The integer reader covers
the required 62-bit range and accepts at most nine continuation bytes, including redundant ones.
There is no guarantee of byte-for-byte equality between encoders or of a bound on temporary memory.

## AI skill

The [skill](skills/qpack-rattle/SKILL.md) explains how to depend on the library and prove a caller's round trip.
The [plugin manifest](.claude-plugin/plugin.json) describes it.

## Layout

| Path | Contents |
|:--|:--|
| `qpack/` | Public API, section definition, contracts and proofs |
| `qpack_wire/` | Static table, integer reader and proofs |
| `hpack/` | Checked Huffman and integer code from hpack-rattle |
| `example/` | A caller with a round-trip contract |
| `tests/` | Rust oracle and Rattle comparison program |
| `bench/` | Shared timing loop and adapters for each codec |

## Tests

The [oracle](tests/oracle/src/main.rs) runs h3 0.0.9 over every static index, both N settings for static
name references, all possible first field octets in otherwise empty sections, the example from RFC 9204 B.1,
prefix boundaries, and 640 deterministic lists with binary values. Generated lists run at the exact limit
and one byte below it. The [comparison](tests/vector_test/src/main.rs) checks the decoded bytes and size
or rejection. It also re-encodes accepted fields and sends them back to Rust for a second check.

Two disagreements get separate checks. At zero table capacity h3 accepts `01 00` and `00 80` as empty
sections. The port rejects the former for its nonzero Required Insert Count and the latter for its negative
Base, following [RFC 9204 §4.5.1](https://www.rfc-editor.org/rfc/rfc9204.html#section-4.5.1).
Separate tests also cover integer length limits, Huffman padding and the forbidden EOS symbol.

### Planted bugs

Twelve changes were made one at a time. All twelve builds failed on a contract or a mismatched value
in a proof. The unchanged library built again after restoration.

| Part | Deliberate error |
|:--|:--|
| Section prefix | Require count 1 or allow a negative Base of −1. |
| Strings | Invert the Huffman bit or reject a string that fills its remaining input exactly. |
| Fields | Skip static index 0 or use five prefix bits for a static name. |
| Accounting | Charge 31 bytes of overhead or reject a field that exactly fits. |
| Encoder | Emit a dynamic index, mark a raw name as coded, mark a coded value as raw, or exchange name and value. |

## Benchmarks

Best of nine runs in nanoseconds per section on an Intel Xeon at 2.20 GHz, x86-64 Linux.
Rattle uses AVX2. Both Rust 1.97.1 columns use release mode, LTO and one code generation unit.
The last column also enables AVX2. The [shared loop](bench/src/times.rs) includes allocating and dropping
the result. The two decoders see identical bytes. The encoders choose their own representations.

| Section | Operation | Rattle | Rust | Rust + AVX2 |
|:--|:--|--:|--:|--:|
| Four static entries | Encode | 134 | 59 | 61 |
| Four static entries | Decode | 201 | 67 | 67 |
| Two indices, two name references, one literal | Encode | 431 | 862 | 895 |
| Two indices, two name references, one literal | Decode | 419 | 625 | 607 |
| One literal | Encode | 116 | 282 | 284 |
| One literal | Decode | 71 | 160 | 163 |

Rust is faster on the all-static section. Its decoder borrows static fields while the port copies them.
The port was faster on the mixed section and the single literal in this run. These small synthetic
workloads do not predict overall HTTP/3 throughput.

```bash
bazel run //bench --jobs=6
cargo run --release --manifest-path bench/rust/Cargo.toml
RUSTFLAGS="-C target-feature=+avx2" cargo run --release --manifest-path bench/rust/Cargo.toml
```

## FAQ

**Can I use the result as a validated HTTP request?** No. QPACK works on name and value bytes.
The HTTP layer must enforce its own rules.

**Why do the encoders produce different bytes?** Literal strings can use different codings. A name can
also occur more than once in the table. The contract specifies what a decoder will recover.

**Why bring in HPACK?** QPACK reuses the HPACK Huffman alphabet and the prefixed integer format.
The [HPACK proof](https://github.com/jiayaoqijia/hpack-rattle/tree/aa92eebd8c8d8959e9cce6997e58ae12db7597c9)
also supplies lemmas about how an integer leaves following bytes in place.

## Security

Please [report vulnerabilities privately](SECURITY.md). Never send live headers or credentials.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for verification and review steps.

## License and credits

New work is under [GPL-3.0-only](LICENSE). Thanks to the h3 and hpack-rattle contributors and the authors of
RFCs 9204 and 7541. [THIRD_PARTY.md](THIRD_PARTY.md) records versions, revisions and licenses.
