//! Replay of the blower-door power-law fit, and route P properties of `power_law_fit`.

mod common;

use ricemath_energy_basic::fit::power_law_fit;
use ricemath_energy_basic::{Error, Float};

fn within_abs(got: f64, want: f64, tol: f64) -> bool {
    (got - want).abs() <= tol
}

fn within_rel(got: f64, want: f64, tol: f64) -> bool {
    (got - want).abs() <= tol * want.abs()
}

/// Five points on the exact power law `q = 0.3 dp^0.6`.
fn on_the_power_law() -> ([f64; 5], [f64; 5]) {
    let dp = [10.0, 20.0, 30.0, 40.0, 50.0];
    let mut q = [0.0; 5];
    for (flow, &pressure) in q.iter_mut().zip(dp) {
        *flow = 0.3 * pressure.powf(0.6);
    }
    (dp, q)
}

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("power_law_fit", |v, _, l| {
        power_law_fit(&l[0], &l[1]).map(|f| match v {
            "c" => f.c,
            "n" => f.n,
            _ => f.r_squared,
        })
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (27, 12, 15));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("power_law_fit", |v, _, l| {
        power_law_fit(&l[0], &l[1]).map(|f| match v {
            "c" => f.c,
            "n" => f.n,
            _ => f.r_squared,
        })
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (27, 12, 15));
}

/// Route P: points on `q = 0.3 dp^0.6` recover that coefficient and exponent, with `r^2 = 1`.
#[test]
fn exact_power_law_recovers_c_n_and_r2() {
    let (dp, q) = on_the_power_law();
    let fit = power_law_fit(&dp, &q).unwrap();
    assert!(within_abs(fit.n, 0.6, 1e-12), "n={}", fit.n);
    assert!(within_rel(fit.c, 0.3, 1e-12), "c={}", fit.c);
    assert!(
        within_abs(fit.r_squared, 1.0, 1e-12),
        "r2={}",
        fit.r_squared
    );
}

/// Route P: scaling every flow by 2 keeps `n` and doubles `c`.
#[test]
fn scaling_flows_keeps_n_and_doubles_c() {
    let (dp, q) = on_the_power_law();
    let base = power_law_fit(&dp, &q).unwrap();
    let doubled = q.map(|flow| flow * 2.0);
    let fit = power_law_fit(&dp, &doubled).unwrap();
    assert!(
        within_rel(fit.n, base.n, 1e-12),
        "n {} {}",
        fit.n,
        base.n
    );
    assert!(
        within_rel(fit.c, base.c * 2.0, 1e-12),
        "c {} {}",
        fit.c,
        base.c
    );
}

/// Route P: the order of the points does not change the fit.
#[test]
fn reversed_points_match() {
    let (dp, q) = on_the_power_law();
    let forward = power_law_fit(&dp, &q).unwrap();
    let mut dp_rev = dp;
    let mut q_rev = q;
    dp_rev.reverse();
    q_rev.reverse();
    let backward = power_law_fit(&dp_rev, &q_rev).unwrap();
    assert!(within_rel(backward.c, forward.c, 1e-13), "c");
    assert!(within_rel(backward.n, forward.n, 1e-13), "n");
    assert!(
        within_rel(backward.r_squared, forward.r_squared, 1e-13),
        "r2"
    );
}

/// Route P: `f32` agrees with `f64` on the points of the exact power law.
#[test]
fn f32_agrees_with_f64() {
    let (dp, q) = on_the_power_law();
    let wide = power_law_fit(&dp, &q).unwrap();
    let narrow = power_law_fit(&dp.map(f32::from_f64), &q.map(f32::from_f64)).unwrap();
    assert!(within_rel(f64::from(narrow.c), wide.c, 1e-4), "c");
    assert!(within_rel(f64::from(narrow.n), wide.n, 1e-4), "n");
    assert!(
        within_rel(f64::from(narrow.r_squared), wide.r_squared, 1e-4),
        "r2"
    );
}

/// Route P: one point, a length mismatch and equal pressures are errors.
#[test]
fn rejected_inputs() {
    assert!(matches!(
        power_law_fit(&[4.0_f64], &[1.0]),
        Err(Error::InvalidInput { name: "dp", .. })
    ));
    assert!(matches!(
        power_law_fit::<f64>(&[], &[]),
        Err(Error::InvalidInput { name: "dp", .. })
    ));
    assert!(matches!(
        power_law_fit(&[4.0_f64, 10.0], &[1.0]),
        Err(Error::InvalidInput { name: "q", .. })
    ));
    assert!(matches!(
        power_law_fit(&[4.0_f64, 10.0], &[1.0, 2.0, 3.0]),
        Err(Error::InvalidInput { name: "q", .. })
    ));
    assert!(matches!(
        power_law_fit(&[0.0_f64, 10.0], &[-1.0, 1.0]),
        Err(Error::InvalidInput { name: "dp", .. })
    ));
    assert!(matches!(
        power_law_fit(&[10.0_f64, 10.0, 10.0], &[1.0, 2.0, 3.0]),
        Err(Error::NoValue { .. })
    ));
}
