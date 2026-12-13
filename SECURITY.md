# Security

## Trust model

grain-id is an identifier library, not an authentication or authorization
mechanism. A grain-id tells you *what* an object is, not *who* created it or
*whether* it is allowed to exist. Keep that in mind when reading the notes
below: most of the surface is about parsing untrusted strings and generating
IDs without leaking entropy.

## Untrusted input

The most common way a grain-id meets hostile input is parsing: IDs arrive in
URLs, file names, database rows and API payloads that an attacker may
control.

- **Parsing is total and infallible-by-design.** `FromStr` (`str::parse`) on
  a string accepts the full 7-character alphabet (with the ambiguous-character
  aliases `o/O`→`0`, `i/I/l/L`→`1`, `u/U/v/V`→`v` per SPECS.md) and rejects
  anything else with an `Error`. There is no panicking parse path, and no
  panicking construction either: the fallible entry points (`TryFrom<u64>`,
  `from_u64`) return `Result`, and the lossy ones (`from_u64_lossy`,
  `wrapping_sub`, `increment`) truncate or wrap by design. An out-of-range
  value is only reachable through those, never through parsing.
- **Do not assume uniqueness from parsing.** Two different input strings can
  parse to the same ID (the aliases above). If uniqueness matters, enforce it
  at the storage layer (e.g. a unique constraint on the integer column you
  derived from the ID).
- **Display/round-trip stability.** `to_string` / `Display` always emits the
  canonical encoding, so a value that was parsed from an aliased string
  round-trips to its canonical form. Comparisons use the canonical `u64`
  value, never the string form.

## Randomness

- `GrainId::random()` (the `rand` and `std` features) draws 35 bits from the
  OS-backed `rand::rng()` thread RNG. Two bounds to keep in mind: at
  random, the birthday bound gives 50% collision odds at roughly 2^17.7 ≈
  220k IDs; against a deliberate attacker generating many IDs, 35 bits
  offers no meaningful resistance. The space is sized for personal,
  distributed, human-scale use (see SPECS.md), which is exactly where a
  few hundred thousand IDs is plenty.
  Do not use random IDs as capability tokens or unguessable secrets; if you
  need that, store a proper secret next to the ID.
- Time-based generation (`from_timestamp_unix`, `now_unix`) is monotonic but
  **predictable**: two IDs generated close together differ only in their low
  bits. Never treat a time-derived grain-id as a secret.
- The `no_std` build without `rand` has no RNG at all — generation is the
  caller's job, and whatever entropy source you bring with it is your trust
  boundary.

## Hash-derived IDs

`GrainId::from_byte_prefix` / `from_byte_suffix` map the first (or last) 5
bytes of any digest into the ID space. Two properties matter:

- The mapping is **many-to-one**: the 40 bits of a 5-byte digest prefix
  become a 35-bit ID, so distinct digests can collide. Fine for
  sharding/hashing workloads; not a cryptographic guarantee.
- If you feed it a digest of attacker-influenced input, the resulting IDs are
  as predictable as the digest — use a keyed hash (HMAC or a seeded BLAKE3)
  if the input should not be guessable.

## Dependency posture

- The dependency tree is deliberately thin: `thiserror` in the core, with
  `rand`, `serde`, `schemars` and `arbitrary` all optional. The CLI and the
  library share one lockfile.
- `cargo deny` runs in CI (advisories, bans, licenses, sources). New
  dependencies should justify themselves against that bar.
- The library targets `no_std` with no allocator, which keeps the embedded
  attack surface small.

## Supported versions

| Version | Support |
|---------|---------|
| 0.17.x  | supported |
| 0.16.x  | best effort (dependency updates only) |
| < 0.16  | unsupported |

## Reporting a vulnerability

Please report security issues privately before a public disclosure whenever
practical:

- Open a [security advisory](https://github.com/sapphire-turtle/grain-id/security/advisories/new)
  on this repository, or
- Email the maintainer (see the GitHub profile for `sapphire-turtle`).

A good report includes the affected version(s), the input or construction
that triggers the problem, and the observed behavior. We aim to acknowledge
within a week and to publish a fix or a mitigation with the next patch
release.
