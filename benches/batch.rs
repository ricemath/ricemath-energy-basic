//! Benchmark of the batch functions. No benchmark crate: `std::time::Instant` only.
//!
//! Run it twice and compare the rows: once without and once with the feature `simd`.
//! Without the feature, the batch uses the scalar kernel. With it, the batch uses the SIMD kernel
//! when the processor has one. Each output line is `function elements method ns_per_element`.

use core::hint::black_box;
use ricemath_energy_basic::{
    Error, air_changes_per_hour, air_changes_per_hour_batch, balance_point, balance_point_batch,
    batch_kernel, degree_day_energy, degree_day_energy_batch, ua_from_energy, ua_from_energy_batch,
};
use std::io::Write;
use std::time::Instant;

const SIZES: [u32; 3] = [64, 1_000, 100_000];

type Out = Vec<Result<f64, Error>>;
type Run = Result<(), String>;

/// Nanoseconds for each element of the best of five timed runs of `work`.
fn time(n: u32, mut work: impl FnMut() -> Run) -> Result<f64, String> {
    let reps = (2_000_000 / n).max(3);
    let mut best = f64::MAX;
    for _ in 0..5 {
        let start = Instant::now();
        for _ in 0..reps {
            work()?;
        }
        let per = start.elapsed().as_secs_f64() * 1e9 / (f64::from(reps) * f64::from(n));
        best = best.min(per);
    }
    Ok(best)
}

/// Input of `n` lanes: a spread from `lo` to `lo + scale`.
fn ramp(n: u32, lo: f64, scale: f64) -> Vec<f64> {
    (0..n)
        .map(|i| lo + scale * f64::from(i % 997) / 997.0)
        .collect()
}

fn line(name: &str, n: u32, method: &str, ns: f64) -> Run {
    writeln!(std::io::stdout(), "{name} {n} {method} {ns:.3}").map_err(|e| e.to_string())
}

fn report(name: &str, n: u32, scalar: f64, batch: f64) -> Run {
    line(name, n, "loop", scalar)?;
    line(name, n, &format!("batch-{}", batch_kernel()), batch)
}

fn batch_err<E: core::fmt::Debug>(e: E) -> String {
    format!("{e:?}")
}

fn main() -> Run {
    writeln!(std::io::stdout(), "kernel {}", batch_kernel()).map_err(|e| e.to_string())?;
    for n in SIZES {
        let mut out: Out = vec![Ok(0.0); n as usize];
        let a = ramp(n, 18.0, 4.0);
        let b = ramp(n, 500.0, 300.0);
        let c = ramp(n, 150.0, 100.0);
        let e = ramp(n, 0.7, 0.2);

        let s = time(n, || {
            for (((o, &x), &y), &z) in out.iter_mut().zip(&a).zip(&b).zip(&c) {
                *o = balance_point(black_box(x), black_box(y), black_box(z));
            }
            black_box(&out);
            Ok(())
        })?;
        let v = time(n, || {
            balance_point_batch(black_box(&a), black_box(&b), black_box(&c), &mut out)
                .map_err(batch_err)?;
            black_box(&out);
            Ok(())
        })?;
        report("balance_point", n, s, v)?;

        let s = time(n, || {
            for (((o, &x), &y), &z) in out.iter_mut().zip(&c).zip(&b).zip(&e) {
                *o = degree_day_energy(black_box(x), black_box(y), black_box(z));
            }
            black_box(&out);
            Ok(())
        })?;
        let v = time(n, || {
            degree_day_energy_batch(black_box(&c), black_box(&b), black_box(&e), &mut out)
                .map_err(batch_err)?;
            black_box(&out);
            Ok(())
        })?;
        report("degree_day_energy", n, s, v)?;

        let s = time(n, || {
            for (((o, &x), &y), &z) in out.iter_mut().zip(&b).zip(&c).zip(&e) {
                *o = ua_from_energy(black_box(x), black_box(y), black_box(z));
            }
            black_box(&out);
            Ok(())
        })?;
        let v = time(n, || {
            ua_from_energy_batch(black_box(&b), black_box(&c), black_box(&e), &mut out)
                .map_err(batch_err)?;
            black_box(&out);
            Ok(())
        })?;
        report("ua_from_energy", n, s, v)?;

        let s = time(n, || {
            for ((o, &x), &y) in out.iter_mut().zip(&e).zip(&c) {
                *o = air_changes_per_hour(black_box(x), black_box(y));
            }
            black_box(&out);
            Ok(())
        })?;
        let v = time(n, || {
            air_changes_per_hour_batch(black_box(&e), black_box(&c), &mut out)
                .map_err(batch_err)?;
            black_box(&out);
            Ok(())
        })?;
        report("air_changes_per_hour", n, s, v)?;
    }
    Ok(())
}
