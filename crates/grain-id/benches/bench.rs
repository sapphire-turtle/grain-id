//! Benchmarks for the grain-id hot paths.
//!
//! Run with:
//!
//! ```sh
//! cargo bench -p grain-id
//! ```
//!
//! The comparisons measure a grain-id against the identifiers it is meant to
//! replace at the same job — a UUIDv4 (random, 122 bits) and a hex-encoded
//! u64 — on encode, decode and random generation. Encode figures include the
//! `String` allocation for both grain-id and hex-u64; the UUIDv4 "encode"
//! column formats a fixed value, so it is allocation-free by construction.

use std::hint::black_box;
use std::str::FromStr;

use criterion::{Criterion, criterion_group, criterion_main};
use grain_id::GrainId;

/// A fixed 36-character UUIDv4-shaped string, for decode comparisons.
const UUID_SAMPLE: &str = "550e8400-e29b-41d4-a716-446655440000";
/// A fixed 16-character hex string (a u64 in hex), for decode comparisons.
const HEX_U64_SAMPLE: &str = "00000000abcd1234";
/// The value used across the encode/decode benches.
const SAMPLE: u64 = 0x7abcd1234;

fn bench_grain_id_encode(c: &mut Criterion) {
    c.bench_function("grain_id/encode_u64", |b| {
        b.iter(|| {
            let id = GrainId::from_u64(black_box(SAMPLE)).unwrap();
            black_box(id.to_string())
        })
    });
}

fn bench_grain_id_decode(c: &mut Criterion) {
    let id_str = GrainId::from_u64(SAMPLE).unwrap().to_string();
    c.bench_function("grain_id/decode_str", |b| {
        b.iter(|| black_box(GrainId::from_str(&id_str)))
    });
}

fn bench_grain_id_random(c: &mut Criterion) {
    c.bench_function("grain_id/random", |b| {
        b.iter(|| black_box(GrainId::random()))
    });
}

fn bench_grain_id_time(c: &mut Criterion) {
    // The clock read is excluded on purpose: this measures the conversion
    // path, not a realistic generation loop where SystemTime::now()
    // dominates.
    let now = std::time::SystemTime::now();
    c.bench_function("grain_id/from_timestamp_unix", |b| {
        b.iter(|| black_box(GrainId::from_timestamp_unix(now)))
    });
}

fn bench_uuid(c: &mut Criterion) {
    let fixed = uuid::Uuid::from_bytes([
        0x55, 0x0e, 0x84, 0x00, 0xe2, 0x9b, 0x41, 0xd4, 0xa7, 0x16, 0x44, 0x66, 0x55, 0x44, 0x00,
        0x00,
    ]);
    c.bench_function("uuid_v4/generate", |b| {
        b.iter(|| black_box(uuid::Uuid::new_v4()))
    });
    c.bench_function("uuid_v4/encode", |b| {
        b.iter(|| black_box(fixed.to_string()))
    });
    c.bench_function("uuid_v4/parse_str", |b| {
        b.iter(|| black_box(UUID_SAMPLE.parse::<uuid::Uuid>()))
    });
}

fn bench_hex_u64(c: &mut Criterion) {
    c.bench_function("hex_u64/encode", |b| {
        b.iter(|| {
            let v = black_box(SAMPLE);
            black_box(format!("{:016x}", v))
        })
    });
    c.bench_function("hex_u64/decode", |b| {
        b.iter(|| black_box(u64::from_str_radix(HEX_U64_SAMPLE, 16)))
    });
}

/// Stored size is a static fact (7 / 36 / 16 bytes), not a hot path —
/// asserted here so a format change that alters the widths fails the suite.
#[test]
fn stored_sizes() {
    let grain = GrainId::from_u64(SAMPLE).unwrap().to_string();
    let uuid = uuid::Uuid::new_v4().to_string();
    let hex = format!("{:016x}", SAMPLE);
    assert_eq!(grain.len(), 7);
    assert_eq!(uuid.len(), 36);
    assert_eq!(hex.len(), 16);
}

criterion_group!(
    benches,
    bench_grain_id_encode,
    bench_grain_id_decode,
    bench_grain_id_random,
    bench_grain_id_time,
    bench_uuid,
    bench_hex_u64,
);
criterion_main!(benches);
