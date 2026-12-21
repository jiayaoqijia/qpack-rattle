---
name: qpack-rattle
description: "Encode and decode stateless HTTP/3 field sections in Rattle, port h3::qpack calls or prove a caller's round trip under an RFC 9114 size limit."
license: GPL-3.0-only
---

# Stateless QPACK in Rattle

This library is for research only. It is unaudited. Use synthetic fields. Keep credentials and captured
traffic out of source, tests and logs.

## Include the library

Use an x86-64-v3 Linux system and Rattle commit `3237c1496bb7566637d2bacf51c67d8c984d4e56`.
With sibling checkouts the root project's `MODULE.bazel` needs these entries, once per module.

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")
bazel_dep(name = "qpack_rattle")
local_path_override(module_name = "qpack_rattle", path = "../qpack-rattle")
```

Add `"@qpack_rattle//qpack"` to the target's dependencies alongside `"@rattle//library/std"`.
Inside this repository use `"//qpack"`. Keep the checked `hpack` and `qpack_wire` crates in the same tree.

## Port a caller

- Require zero dynamic table capacity. No instruction streams or dynamic references are supported.
- Pass one complete field section to `qpack::decode_stateless(buf, max_size)`. Supply the bytes after the
  HTTP/3 frame header. The limit counts 32 plus the decoded name and value lengths per field, including duplicates.
- Handle `None` as a malformed or oversized section. A `Decoded` holds a vector of byte pairs in order and
  a `mem_size`. Validate HTTP semantics separately. The output does not retain N bits. Avoid forwarding it.
- Pass a borrowed slice of name and value byte-slice pairs to `qpack::encode_stateless`. It returns a new
  byte vector including the field section prefix. Other implementations may choose different encodings.

## Verify a caller

Follow the [example](../../example/src/main.rt) for the imports and the proof. The key premise is
`table_size (plain headers.now) ≤ limit`. The encoder then specifies a successful `decode` of its result.
The decoder contract rules out `None` and identifies the field list and size on success. This argument
places no assumption on the particular representation of a string.

Run the [quickstart](../../README.md#quickstart) and verify the caller with `bazel build //...`.
A development run that lists open goals gives no verdict. Keep the [trust boundary](../../SOUNDNESS.md)
in mind when explaining what a green build means.
