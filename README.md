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

## Comparison with other ID systems

grain-id occupies a specific niche: a **human-quotable, distributed-safe**
identifier. Here is how it compares to the systems it is most often measured
against.

| System | Length | Charset | Collision source | Human-quotable | Distributed-safe |
|--------|--------|---------|------------------|----------------|------------------|
| **grain-id** | 7 chars (35 bits) | Crockford BASE32, ambiguous chars excluded on encode | Time component + entropy choice | Yes — type it over the phone | Yes — no coordination needed |
| **UUID v4** | 36 chars (122 bits) | Hex + hyphens | Birthday bound (~2^61 IDs for 50% odds) | Poor — 36 chars, 2 hyphen groups | Yes |
| **UUID v7** | 36 chars (122 bits, time-ordered) | Hex + hyphens | Same birthday math; time-ordered for index locality | Poor | Yes |
| **ULID** | 26 chars (128 bits) | Crockford BASE32 | 48-bit time + 80 bits randomness | Meh — long but sortable | Yes |
| **CUID2** | ~24 chars | Lowercase alphanumeric + timestamps | Counter + fingerprint + time | Meh | Yes |
| **Git abbreviated object IDs** | 7–8 chars | Hex | Truncation of a hash; collisions grow with object count | Yes | No — truncation, not construction |
| **Sequential integers** | up to 20 digits (u64) | Decimal | None — unique by construction | Yes | No — needs a coordinator |

### Where grain-id wins

- **Length.** 7 characters, no separators, one typeable token. UUIDs and
  ULIDs are 3–5× longer, which is where human quotability dies.
- **Distributed safety without coordination.** Like UUIDs/ULIDs, no central
  authority mints them; unlike sequential integers, two hosts can generate
  IDs without talking to each other.
- **A specification, not just a library.** `SPECS.md` defines the format
  language-agnostically, so other implementations can be interoperative.
  Short-hash conventions (git's 7 chars) have no such spec.
- **Readable encoding choices.** The alphabet excludes `i l o u` on encode,
  so a printed ID is unambiguous; decoding still accepts the aliases.

### Where the others win

- **Collision math.** UUID v4 carries 122 bits of randomness — the birthday
  bound is astronomically far. grain-id's 35 bits are sized for
  human-scale, personal systems (about 1090 years at second precision), not
  for a billion-row global table. If you need UUID-grade collision
  resistance at scale, use UUID v7.
- **Ecosystem.** UUIDs are everywhere: databases, ORMs, wire formats,
  every language has a builtin. grain-id is a young format with a Rust
  reference implementation and a spec others can follow.
- **Sorting.** ULID and UUID v7 are lexicographically sortable by
  construction. grain-id is sortable only when you generate it from a time
  component (`from_timestamp_unix` / `now_unix`).

### Rule of thumb

- Quoting an ID over the phone, a label, a log line you actually read →
  **grain-id**.
- A primary key in a large distributed database, or anything where a
  stranger's machine mints IDs → **UUID v7** (or ULID if you prefer BASE32).
- Single-writer, coordinator-known numbering → sequential integers are fine;
  you don't need grain-id for that.

For the full format definition (alphabet, aliases, range, encodings), see
[SPECS.md](SPECS.md).

---


## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT License ([LICENSE-MIT](LICENSE-MIT))

at your option.
