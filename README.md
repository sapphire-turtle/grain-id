# grain-id

<!-- cargo-rdme start -->

Compact, human-readable unique IDs — grain-sized, yet enough for a lifetime.

For a language agnostic specification of the grain-id format, see [SPECS.md](https://github.com/sapphire-turtle/grain-id/blob/main/SPECS.md)

## Quick Start
```rust
use grain_id::GrainId;

let id = GrainId::random();
println!("{}", id); // e.g. "123abcd"
```

## Why grain-id?

Traditional identifier systems face challenges in distributed environments:

- **Sequential numbers** (like GitHub issue numbers) cause collisions in distributed systems
- **UUIDs** are too long and not human-friendly
- **Short hashes** (like Git commit hashes) lack standardization

grain-id bridges the gap between human readability and technical requirements.

## Installation

Add this to your `Cargo.toml`:
```toml
[dependencies]
grain-id = "0.17"

# With optional features
grain-id = { version = "0.17", features = ["arbitrary", "serde", "schemars"] }
```

### For no_std Environments

This crate supports `no_std` and does not need an allocator.
To use it in a `no_std` environment, disable the default features.
```toml
[dependencies]
grain-id = { version = "0.17", default-features = false }
```

## Features

- **Human-friendly**: Easy to read, type, and communicate
- **Collision-resistant**: Sufficient entropy for personal distributed systems
- **Compact**: Shorter than UUIDs while maintaining uniqueness
- **Type-safe**: Rust implementation with strong typing
- **Primitive-friendly**: Backed by a `u64`, so it maps directly onto integer columns and fields

### Optional Feature Flags

- `arbitrary`: `arbitrary::Arbitrary` support for fuzzing tests.
- `serde`: Serialization/deserialization support
- `schemars`: JSON Schema support

Integrations with databases, ORMs, or serialization formats beyond serde are intentionally not built in.
`GrainId` converts losslessly to and from `u64`, so you can store it as an integer column or field and convert at the boundary.
To derive an ID from a hash, pass the first 5 bytes of any digest to `GrainId::from_byte_prefix`.
If you would like a specific integration to be provided by this crate, please open an issue.

## Examples
```rust
use grain_id::GrainId;
// Generate random grain-id
let grain_id = GrainId::random();

// e.g. `123abcd`
println!("'{}'", grain_id);

// Parse from string
let valid_id: GrainId = "012atvw".parse()?;

// When decoding from BASE32, ambiguous characters (1/l/I, 0/o, v/u) are treated as 1, 0 and v respectively, so they do not cause errors.
let also_valid_id: GrainId = "ol2atuw".parse()?;
assert_eq!(valid_id, also_valid_id);

// Convert to/from integer
let num: u64 = valid_id.into();
let id_from_int: GrainId = num.try_into()?;
assert_eq!(valid_id, id_from_int);

// Lossy conversion from oversized int is allowed.
let id_from_overflowed_int = GrainId::from_u64_lossy((1 << GrainId::BITS) + num);
assert_eq!(valid_id, id_from_overflowed_int);

```

<!-- cargo-rdme end -->

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT License ([LICENSE-MIT](LICENSE-MIT))

at your option.

## Benchmarks

The benchmarks live in [`crates/grain-id/benches/bench.rs`](crates/grain-id/benches/bench.rs) and run with:

```sh
cargo bench -p grain-id
```

They compare a grain-id against the identifiers it replaces at the same job —
a random UUIDv4 (122 bits) and a hex-encoded `u64` — on encode, decode and
stored size. Measured on an x86-64 Linux host (Rust stable, release profile);
numbers are per-operation and will differ by machine:

| operation | grain-id | UUIDv4 | hex u64 |
|---|---|---|---|
| encode (u64 → string, incl. allocation) | ~23 ns | ~18 ns (fixed value) | ~41 ns |
| decode (string → id) | ~11 ns | ~17 ns (parse) | ~4 ns |
| random generation | ~4 ns | ~31 ns | — |
| stored size (UTF-8) | 7 bytes | 36 bytes | 16 bytes |

Takeaways:

- grain-id decodes faster than a UUID (~11 ns against ~17 ns) and generates
  a random id in about a seventh of the time (~4 ns against ~31 ns). Its
  encode (~23 ns) is *slower* than formatting a fixed UUID (~18 ns) and much
  slower than hex-u64's decode, though faster than hex-u64's encode (~41 ns);
  all three encode figures include the `String` allocation. The 7-character
  form costs a little per encode and buys five times the column width back.
- It stores in 7 bytes against a UUID's 36 — a fifth of the column width —
  while still carrying 35 bits of entropy.
- A hex `u64` decodes slightly faster (a single `from_str_radix` over 16
  digits) but encodes slower and carries no collision guarantee across
  sources; grain-id's decode is the trade you accept for that guarantee.

Stored size is asserted by the suite (`stored_sizes`) rather than timed:
7 / 36 / 16 bytes is a static fact, not a hot path.
