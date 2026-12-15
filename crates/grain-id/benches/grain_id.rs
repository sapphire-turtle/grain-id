//! Benchmarks for the hot paths of `grain-id`: encoding, decoding and
//! parsing.
//!
//! Run with:
//!
//! ```sh
//! cargo bench -p grain-id
//! ```
//!
//! Every operation is O(1); the only allocation is the `String` that
//! `format!` returns (setup is excluded from timing via `iter_batched`).
//! The comparison table in the README quotes these results.

use criterion::{BatchSize, BenchmarkId, Criterion, criterion_group, criterion_main};
use grain_id::{GrainId, GrainIdPrefix};

/// A few representative IDs: NIL, a mid-range value and MAX.
const SAMPLES: [&str; 3] = ["0000000", "123abcd", "zzzzzzz"];

fn bench_format(c: &mut Criterion) {
    let id = GrainId::from_u64(0x123456789).unwrap();
    c.bench_function("format/Display", |b| {
        b.iter_batched(|| id, |id| format!("{id}"), BatchSize::SmallInput)
    });
}

fn bench_parse(c: &mut Criterion) {
    let mut group = c.benchmark_group("parse");
    for sample in SAMPLES {
        group.bench_with_input(BenchmarkId::new("FromStr", sample), sample, |b, s| {
            b.iter_batched(
                || (*s).to_string(),
                |s| s.parse::<GrainId>().unwrap(),
                BatchSize::SmallInput,
            )
        });
    }
    group.finish();
}

fn bench_roundtrip(c: &mut Criterion) {
    c.bench_function("roundtrip/parse+format", |b| {
        b.iter_batched(
            || "123abcd".to_string(),
            |s| {
                let id: GrainId = s.parse().unwrap();
                format!("{id}")
            },
            BatchSize::SmallInput,
        )
    });
}

fn bench_prefix(c: &mut Criterion) {
    let prefix: GrainIdPrefix = "a1".parse().unwrap();
    let id: GrainId = "a1b2c3d".parse().unwrap();
    c.bench_function("prefix/contains", |b| {
        b.iter_batched(|| id, |id| prefix.contains(id), BatchSize::SmallInput)
    });
}

criterion_group!(
    benches,
    bench_format,
    bench_parse,
    bench_roundtrip,
    bench_prefix
);
criterion_main!(benches);
