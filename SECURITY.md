# Security Policy

## Trust model

A grain-id is an **identifier**, not a capability. It is designed to be
readable, typable and memorable by a human in a personal distributed system.
It is not designed to be unguessable, and nothing in the format protects it
from an adversary.

## Parsing never panics

No parsing or construction entry point panics; the fallible ones return
`Result`:

- `str::parse::<GrainId>()` (`FromStr`) — exactly 7 characters; ambiguous
  characters (`i`, `l`, `o`, `u`) decode as aliases of `1`, `0` and `v`
  per [SPECS.md](SPECS.md); letters are case-insensitive.
- `GrainId::from_u64(u64)` — errors on values above `GrainId::MAX`
  (`Error::ValueOutOfRange`); `GrainId::from_u64_lossy` masks instead.
- `GrainId::try_from(u64)` — same as `from_u64`.
- `GrainId::from_byte_prefix(&[u8; 5])` — infallible; takes the leading 35
  bits of the 5 bytes. `GrainId::from_byte_suffix` takes the trailing 35
  bits.

Parsing is lenient about *aliases* but strict about *length and alphabet*:
wrong lengths and characters outside the alias table are rejected. What it
does not enforce is canonical form — `"ol2atuw"` and `"012atvw"` are the same
ID. If you need canonical input, compare against `id.to_string()` rather than
trusting the parse.

## Randomness

`GrainId::random()` (with the default `rand` + `std` features) is backed by
`rand`'s `ThreadRng`, a ChaCha-based generator that implements
`TryCryptoRng`. Swapping in a CSPRNG would not change the entropy limit,
though: the space is 35 bits (~34 billion values), which is trivially
enumerable. An attacker who knows one grain-id can guess or forge others
regardless of how it was produced.

**Birthday bound.** For randomly generated IDs, the chance of at least one
collision among *n* IDs is roughly 50% at *n* ≈ 220,000, and about 6% at
65,000. That is the scale this format is built for — personal collections,
not global keys.

**Timestamp IDs.** `GrainId::now_unix()` / `now_since()` use decisecond
precision and are roughly monotonically increasing. Two IDs generated in the
same decisecond can collide; generate at most one per decisecond, or use
`GrainId::random()`. Timestamp IDs also leak their generation time — fine for
personal use, not where the creation time must stay hidden.

## Deriving IDs from a hash

To derive an ID from a hash, pass the first 5 bytes of any digest to
`GrainId::from_byte_prefix` (40 bits, of which the leading 35 are kept). For
multiple writers deriving from the same input space, prefer a keyed hash
(e.g. BLAKE3 with an HMAC-style key or `BLAKE3::keyed_hash`) so the IDs are
not predictable from the input alone. There is no checksum: a single mistyped
character silently produces a different, still-valid ID, so for human-typed
input compare against stored IDs rather than trusting the parse.

## Dependency posture

The core crate depends on `thiserror` only; `rand`, `serde`, `arbitrary` and
`schemars` are optional features. `cargo-deny` runs in CI (advisories,
licenses, bans). Supported versions: the latest published `0.x` line; older
minor versions are not patched.

## Reporting

Open an issue at
<https://github.com/sapphire-turtle/grain-id/issues>, or contact the
maintainer directly for anything that should not be public yet.
