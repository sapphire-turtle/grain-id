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
//! u64 — on encode, decode and size.

use std::hint::black_box;
use std::str::FromStr;


use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use grain_id::GrainId;

/// A fixed 36-character UUIDv4-shaped string, for decode comparisons.
const UUID_SAMPLE: &str = "550e8400-e29b-41d4-a716-446655440000";
/// A fixed 16-character hex string (a u64 in hex), for decode comparisons.
const HEX_U64_SAMPLE: &str = "00000000abcd1234";

fn bench_grain_id_encode(c: &mut Criterion) {
    c.bench_function("grain_id/encode_u64", |b| {
        b.iter(|| {
            let id = GrainId::from_u64(black_box(0x7abcd1234)).unwrap();
            black_box(id.to_string())
        })
    });
}

fn bench_grain_id_decode(c: &mut Criterion) {
    let id_str = GrainId::from_u64(0x7abcd1234).unwrap().to_string();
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
    let now = std::time::SystemTime::now();
    c.bench_function("grain_id/from_timestamp_unix", |b| {
        b.iter(|| black_box(GrainId::from_timestamp_unix(now)))
    });
}

fn bench_uuid_v4(c: &mut Criterion) {
    c.bench_function("uuid_v4/generate", |b| {
        b.iter(|| black_box(uuid::Uuid::new_v4()))
    });
    c.bench_function("uuid_v4/parse_str", |b| {
        b.iter(|| black_box(UUID_SAMPLE.parse::<uuid::Uuid>()))
    });
}

fn bench_hex_u64(c: &mut Criterion) {
    c.bench_function("hex_u64/encode", |b| {
        b.iter(|| {
            let v = black_box(0x7abcd1234u64);
            black_box(format!("{:016x}", v))
        })
    });
    c.bench_function("hex_u64/decode", |b| {
        b.iter(|| black_box(u64::from_str_radix(HEX_U64_SAMPLE, 16)))
    });
}

/// Size comparison: bytes per identifier, as stored in a UTF-8 column.
fn bench_size(c: &mut Criterion) {
    let grain = GrainId::from_u64(0x7abcd1234).unwrap().to_string();
    let uuid = uuid::Uuid::new_v4().to_string();
    let hex = format!("{:016x}", 0x7abcd1234u64);
    c.bench_function("size/bytes_per_id", |b| {
        b.iter_batched(
            || (grain.clone(), uuid.clone(), hex.clone()),
            |(g, u, h)| black_box((g.len(), u.len(), h.len())),
            BatchSize::SmallInput,
        )
    });
}

criterion_group!(
    benches,
    bench_grain_id_encode,
    bench_grain_id_decode,
    bench_grain_id_random,
    bench_grain_id_time,
    bench_uuid_v4,
    bench_hex_u64,
    bench_size,
);
criterion_main!(benches);