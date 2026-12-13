//! Benchmark coverage for the grain-id format.
//!
//! These are coarse throughput benchmarks — encode/decode round trips,
//! integer conversions and random generation — using `std::time::Instant`
//! so the crate needs no new dependency. They measure *order of
//! magnitude*, not nanosecond precision: each case runs long enough
//! (~100 ms of work) that clock noise stays under a few percent.
//!
//! Run them with (the `schemars` feature is enabled here only so the
//! `jsonschema` dev-dependency chain compiles; the bench itself does not
//! use it):
//!
//! ```console
//! cargo bench -p grain-id --bench throughput --features schemars
//! ```
//!
//! The harness prints the iteration count and elapsed time per case, plus
//! ops/sec. For micro-benchmarking (branch prediction, inlining, cache
//! effects) reach for `criterion` in a scratch crate instead; the point of
//! these is to catch *regressions* in the common paths, not to publish
//! numbers.

use std::hint::black_box;
use std::time::Instant;

use grain_id::{GrainId, GrainIdPrefix};

/// Run `f` for at least `min_elapsed`, returning (iterations, elapsed).
fn measure<F: FnMut(usize)>(name: &str, min_elapsed: std::time::Duration, mut f: F) {
    // Calibrate: find an iteration count that fills the budget.
    let mut iters = 1usize;
    loop {
        let start = Instant::now();
        for i in 0..iters {
            f(i);
        }
        let elapsed = start.elapsed();
        if elapsed >= min_elapsed {
            let per_op = elapsed / iters as u32;
            println!(
                "{name:<28} {iters:>10} iters  {:>9.3?} total  {:>9.2?}/op  ({:.1}M ops/s)",
                elapsed,
                per_op,
                iters as f64 / elapsed.as_secs_f64() / 1e6
            );
            return;
        }
        // Grow geometrically, with a floor on the step so tiny ops don't
        // take forever to calibrate.
        iters = (iters * 4).max(1024);
    }
}

fn main() {
    println!("grain-id throughput benchmark (coarse; see the crate docs)");
    println!("==========================================================");

    // A deterministic population so conversion benches don't include
    // RNG cost: 1024 IDs spread across the space.
    let ids: Vec<GrainId> = (0..1024u64)
        .map(|i| {
            let mut b = [0u8; 5];
            b[..4].copy_from_slice(&(i as u32).to_le_bytes());
            GrainId::from_byte_prefix(&b)
        })
        .collect();
    let strings: Vec<String> = ids.iter().map(|id| id.to_string()).collect();

    // --- Encoding -------------------------------------------------------
    measure(
        "display (to_string)",
        std::time::Duration::from_millis(100),
        |i| {
            black_box(strings[i % strings.len()].clone());
        },
    );

    // --- Decoding --------------------------------------------------------
    measure(
        "parse (FromStr)",
        std::time::Duration::from_millis(100),
        |i| {
            let id: GrainId = strings[i % strings.len()].parse().unwrap();
            black_box(id);
        },
    );

    // --- Integer conversions --------------------------------------------
    measure(
        "try_from<u64>",
        std::time::Duration::from_millis(100),
        |i| {
            let id: GrainId = ids[i % ids.len()].to_u64().try_into().unwrap();
            black_box(id);
        },
    );

    measure(
        "from_byte_prefix",
        std::time::Duration::from_millis(100),
        |i| {
            let id = GrainId::from_byte_prefix(&ids[i % ids.len()].to_byte_prefix());
            black_box(id);
        },
    );

    // --- Generation ------------------------------------------------------
    #[cfg(feature = "rand")]
    {
        measure(
            "random generation",
            std::time::Duration::from_millis(100),
            |_| {
                black_box(GrainId::random());
            },
        );
    }

    // --- Aliased (worst-case) parsing ------------------------------------
    // `ol2atuw`-style inputs take the alias-resolution path.
    measure(
        "parse (aliased chars)",
        std::time::Duration::from_millis(100),
        |i| {
            let id: GrainId = ["ol2atuw", "iO1lIi1", "uVuVw00"][i % 3].parse().unwrap();
            black_box(id);
        },
    );

    // --- Prefix parsing ---------------------------------------------------
    measure("prefix parse", std::time::Duration::from_millis(100), |i| {
        let p: GrainIdPrefix = ["", "a", "a1", "zzzzzzz"][i % 4].parse().unwrap();
        black_box(p);
    });
}
