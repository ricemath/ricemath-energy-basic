//! Benchmark of the batch functions. No benchmark crate: `std::time::Instant` only.
//!
//! Run it twice and compare the rows: once without and once with the feature `simd`.
//! Without the feature, the batch uses the scalar kernel. With it, the batch uses the SIMD kernel
//! when the processor has one. Each output line is `function elements method ns_per_element`.

use core::hint::black_box;
use ricemath_energy_basic::{
    air_changes_per_hour, air_changes_per_hour_batch, balance_point, balance_point_batch,
    batch_kernel, degree_day_energy, degree_day_energy_batch, ua_from_energy, ua_from_energy_batch,
};
use std::time::Instant;

const SIZES: [usize; 3] = [64, 1_000, 100_000];

/// Nanoseconds for each element of the best of several runs of `work`.
fn time(n: usize, mut work: impl FnMut()) -> f64 {
    let reps = (2_000_000 / n).max(3);
    let mut best = f64::MAX;
    for _ in 0..5 {
        let start = Instant::now();
        for _ in 0..reps {
            work();
        }
        let per = start.elapsed().as_secs_f64() * 1e9 / (reps * n) as f64;
        best = best.min(per);
    }
    best
}

/// Input value for lane `i`: a spread in `[lo, lo + 1)`, no fixture values.
fn ramp(n: usize, lo: f64, scale: f64) -> Vec<f64> {
    (0..n)
        .map(|i| lo + scale * (i % 997) as f64 / 997.0)
        .collect()
}

fn report(name: &str, n: usize, scalar: f64, batch: f64) {
    let kernel = batch_kernel();
    println!("{name} {n} loop {scalar:.3}");
    println!("{name} {n} batch-{kernel} {batch:.3}");
}

fn main() {
    println!("kernel {}", batch_kernel());
    for n in SIZES {
        let mut out = vec![Ok(0.0_f64); n];
        let a = ramp(n, 18.0, 4.0);
        let b = ramp(n, 500.0, 300.0);
        let c = ramp(n, 150.0, 100.0);
        let e = ramp(n, 0.7, 0.2);

        let s = time(n, || {
            for i in 0..n {
                out[i] = balance_point(black_box(a[i]), black_box(b[i]), black_box(c[i]));
            }
            black_box(&out);
        });
        let v = time(n, || {
            balance_point_batch(black_box(&a), black_box(&b), black_box(&c), &mut out).unwrap();
            black_box(&out);
        });
        report("balance_point", n, s, v);

        let s = time(n, || {
            for i in 0..n {
                out[i] = degree_day_energy(black_box(c[i]), black_box(b[i]), black_box(e[i]));
            }
            black_box(&out);
        });
        let v = time(n, || {
            degree_day_energy_batch(black_box(&c), black_box(&b), black_box(&e), &mut out).unwrap();
            black_box(&out);
        });
        report("degree_day_energy", n, s, v);

        let s = time(n, || {
            for i in 0..n {
                out[i] = ua_from_energy(black_box(b[i]), black_box(c[i]), black_box(e[i]));
            }
            black_box(&out);
        });
        let v = time(n, || {
            ua_from_energy_batch(black_box(&b), black_box(&c), black_box(&e), &mut out).unwrap();
            black_box(&out);
        });
        report("ua_from_energy", n, s, v);

        let s = time(n, || {
            for i in 0..n {
                out[i] = air_changes_per_hour(black_box(e[i]), black_box(c[i]));
            }
            black_box(&out);
        });
        let v = time(n, || {
            air_changes_per_hour_batch(black_box(&e), black_box(&c), &mut out).unwrap();
            black_box(&out);
        });
        report("air_changes_per_hour", n, s, v);
    }
}
