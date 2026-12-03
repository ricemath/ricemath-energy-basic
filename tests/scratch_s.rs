//! scratch
use ricemath_energy_basic::sine::{cdd_single_sine_horizontal as hz, cdd_single_sine_vertical as v};
#[test]
fn s() {
    let mut n = 0;
    for i in 1..400 {
        for j in 1..40 {
            let lo = i as f64 * 0.1 + 0.03;
            let hi = lo + j as f64 * 0.07 + 0.01;
            let b = lo - 1.3;
            let a = v(lo, hi, b, lo).unwrap();
            let h = hz(lo, hi, b, lo).unwrap();
            let m = h - (lo - b);
            if a.to_bits() != m.to_bits() {
                n += 1;
                if n < 4 {
                    println!("{lo} {hi} {b} {a:e} {m:e}");
                }
            }
        }
    }
    println!("count {n}");
}
