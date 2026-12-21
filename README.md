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

## Comparison with other ID systems

| Property | grain-id | UUIDv4 | ULID | KSUID | Shortened hash (e.g. git) |
|---|---|---|---|---|---|
| Text length | 7 chars | 36 chars | 26 chars | 27 chars | varies (7+ in git) |
| Random entropy | 35 bits | 122 bits | 80 bits | 128 bits | digest-dependent |
| Sortable by time | yes, with `GrainId::now_unix()` | no | yes (timestamp prefix) | yes (timestamp prefix) | no |
| Human-friendly | yes — lowercase BASE32, no ambiguous glyphs produced | no — hex, 36 chars | partially — Crockford BASE32, but 26 chars | partially | no |
| Fixed length | yes | yes | yes | yes | no |
| Standardised format spec | yes ([SPECS.md](https://github.com/sapphire-turtle/grain-id/blob/main/SPECS.md)) | yes (RFC 9562) | yes | de facto | no |
| Case-insensitive decode | yes (aliases per SPECS.md) | yes (hex) | yes | yes | yes |

grain-id trades entropy for brevity and readability: 35 bits fit in 7 characters
and give roughly 1090 years of range at Unix-second precision (or ~109 years at
decisecond precision — see [SPECS.md](https://github.com/sapphire-turtle/grain-id/blob/main/SPECS.md)).
That is designed for **personal, distributed systems** where a human reads,
types and remembers the ID — not for globally-unique keys across millions of
writers, where a UUID or ULID is the right tool.

For randomly generated IDs, the birthday bound puts a ~50% collision chance at
about 220,000 IDs (~6% at 65,000) — see [SECURITY.md](SECURITY.md).

## Security notes

- **Not a secret.** The reason is the entropy, not the generator: a 35-bit
  space (~34 billion values) is trivially enumerable, so an attacker who
  knows one grain-id can guess or forge others regardless of how it was
  produced. (`GrainId::random()`, available with the default `rand` + `std` features,
  is backed by `rand`'s `ThreadRng`, a ChaCha-based generator that implements
  `TryCryptoRng` — but swapping in a CSPRNG would not change the entropy
  limit.) Use grain-ids as identifiers,
  not as session IDs, API keys or any value that must be unguessable.
- **Entropy is 35 bits.** With `GrainId::now_unix()` (decisecond precision,
  roughly monotonically increasing), two IDs generated in the same decisecond
  can collide; generate IDs at most one per decisecond, or use
  `GrainId::random()` and accept the ~1-in-2^35 collision chance per pair
  (birthday bound: ~50% at ~220,000 IDs, ~6% at 65,000).
- **Decoding is lenient by design.** Ambiguous characters (`i`, `l`, `o`, `u`)
  decode as aliases of `1`, `0` and `v`, and letters are case-insensitive, so
  `"ol2atuw"` and `"012atvw"` are the same ID. Parsing still rejects wrong
  lengths and characters outside the alias table; what it does not enforce is
  *canonical form*. If you need canonical input, compare against
  `id.to_string()` rather than trusting the parse.
- **No checksum.** The 7 characters carry no redundancy, so a single mistyped
  character silently produces a different, still-valid ID. For human-typed
  input where typos matter, compare against stored IDs rather than trusting
  the parse.
- **Timestamp IDs leak time.** `GrainId::now_unix()` / `now_since()` expose
  the generation time in the ID itself (decisecond resolution). Fine for
  personal use; do not use where the creation time must stay hidden.
