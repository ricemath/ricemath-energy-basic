//! Time for each call of the three most used scalar functions. No benchmark crate:
//! `std::time::Instant` only. Each output line is `function nanoseconds_per_call`.

use core::hint::black_box;
use ricemath_energy_basic::{balance_point, degree_day_energy, hdd_met_office};
use std::io::Write;
use std::time::Instant;

const CALLS: u32 = 2_000_000;

/// Nanoseconds for each call of the best of five timed runs of `call`.
fn time(mut call: impl FnMut(u32)) -> f64 {
    let mut best = f64::MAX;
    for _ in 0..5 {
        let start = Instant::now();
        for i in 0..CALLS {
            call(i);
        }
        best = best.min(start.elapsed().as_secs_f64() * 1e9 / f64::from(CALLS));
    }
    best
}

fn main() -> Result<(), String> {
    let mut out = std::io::stdout();
    // The input changes a little on each call so that the compiler cannot lift the call out.
    let rows = [
        (
            "balance_point",
            time(|i| {
                let x = f64::from(i % 97);
                let _ = black_box(balance_point(
                    black_box(18.0 + x * 0.01),
                    black_box(500.0),
                    black_box(250.0),
                ));
            }),
        ),
        (
            "degree_day_energy",
            time(|i| {
                let x = f64::from(i % 97);
                let _ = black_box(degree_day_energy(
                    black_box(250.0 + x),
                    black_box(2500.0),
                    black_box(0.9),
                ));
            }),
        ),
        (
            "hdd_met_office",
            time(|i| {
                let x = f64::from(i % 97);
                let _ = black_box(hdd_met_office(
                    black_box(2.0 + x * 0.01),
                    black_box(12.0),
                    black_box(15.5),
                ));
            }),
        ),
    ];
    for (name, ns) in rows {
        writeln!(out, "{name} {ns:.2}").map_err(|e| e.to_string())?;
    }
    Ok(())
}
