# What the proofs show

The [contracts](qpack/src/lib.rt) connect the code to a
[list specification](qpack/specs/Lib.antt) of stateless field sections. They make two different promises.
There is a specified meaning for **every input** to the decoder, including invalid ones. Every output of
the encoder has **the original fields** as its meaning whenever the caller's limit permits them.

## Reading a section

1. [Integers](qpack_wire/specs/Lib.antt) use the low bits of the leading byte and, for a full prefix,
   a sum of base-128 digits in least-significant-first order. Nine continuation octets cover every 62-bit
   value. The implementation accepts some larger values too. It refuses a tenth continuation octet, even
   if redundant. This is a length limit on encodings. It also bounds intermediate arithmetic.
2. [Lookup](qpack_wire/proofs/Indexing.antt) relates the array, including all bytes of each name and value,
   to the independent constant in the [specification](qpack_wire/specs/Tables.antt). Checking transcription
   against Appendix A remains a human task. The tests also compare all indices with the Rust table.
3. The first byte must be zero. The next integer uses seven prefix bits and a clear sign bit. With a zero
   Required Insert Count, a set sign bit would represent a negative Base. The magnitude does not affect
   static or literal fields. The decoder rejects every dynamic or post-base reference.
4. A string consumes its length integer and exactly that many payload bytes. The bit above the prefix selects
   raw bytes or [HPACK Huffman decoding](hpack/specs/Rfc7541.antt). The name and value use different prefix
   widths. A successful line returns the two byte lists and a strictly shorter remainder.
5. The [decoder loop](qpack/proofs/Invariants.antt) equates the original section's meaning with the result of
   decoding the remaining bytes starting from the current fields and size. The recursive specification
   starts with a budget of one step per remaining byte. A line always consumes at least one byte, so the
   budget never runs out before a valid section ends. A malformed line or an excessive charge makes the
   whole result absent. The arithmetic checks remaining space before adding the per-field overhead.

## Writing a section

`Writes` relates a byte sequence to a single field. For **any suffix**, reading a line from the concatenation
returns the field and leaves the suffix alone. Its proof uses the [coding lemmas](qpack/proofs/Coding.antt)
for integer prefixes, tags, raw strings and Huffman strings. A static index is used only with a proof of its
matching field or name. There is no promise of an optimal choice.

`Sent` extends this statement to a sequence and a running size. The
[composition lemma](qpack/proofs/Sections.antt) adds one field to that sequence and keeps the exact remaining
input. Starting with two zero bytes and finishing with an empty suffix yields the public round-trip theorem.
The [example](example/src/main.rt) combines the two public contracts. It needs no assumption about the bytes
chosen by one of the encoders.

## Scope and assumptions

- The model follows [RFC 9204](https://www.rfc-editor.org/rfc/rfc9204.html) for zero dynamic table capacity
  and [RFC 9114 §4.2.2](https://www.rfc-editor.org/rfc/rfc9114.html#section-4.2.2) for the decoded size.
  It works on byte pairs. It omits the meaning of HTTP fields, the forwarding requirement for N,
  instruction streams, connection state and HTTP/3 error codes. The encoder emits N clear. The decoder
  accepts either N value and loses it. Do not use this interface to forward sensitive headers.
- A size limit bounds the **accepted decoded section**. A large field can allocate memory before the
  size check. Timing, allocation bounds, compression side channels and denial of service are outside the proof.
- The Rust programs are interoperability tests and benchmarks. Their outputs are no premise of any proof.
  A test failure can expose disagreement between implementations or a mistake in the model. Passing a test
  cannot discharge a proof obligation. The unconfined entry point prints the example result.
- Rattle checks the total library code for x86-64 Linux under its model. Translation of the RFC to mathematics,
  source lowering, AnTT, caches, bootstrap, compiler driver, Bazel, and the machine and Linux models remain
  trusted. Resource exhaustion including stack overflow can abort execution. Termination assumes a responsive
  kernel and no starvation.
- See Rattle's
  [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  for the assumptions and known gaps. This research project has received no independent security audit.
