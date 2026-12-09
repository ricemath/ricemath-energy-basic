//! Mutation-test additions for `fit`, `power_law`, `series`, `infiltration`, `daily` and `monthly`.
use ricemath_energy_basic::fit::{degree_day_regression, variable_base_fit};
use ricemath_energy_basic::infiltration::ach_from_decay_series;
use ricemath_energy_basic::power_law::{neutral_level, power_law_flow};
use ricemath_energy_basic::series::temperature_bins;
use ricemath_energy_basic::{DegreeDayKind, Error};

/// A zero pressure difference gives a flow of positive zero, not negative zero.
#[test]
fn flow_at_zero_pressure_is_positive_zero() {
    let q = power_law_flow(0.02_f64, 0.5, 0.0).unwrap();
    assert_eq!(q.to_bits(), 0.0_f64.to_bits());
}

/// A leak listed after a lower leak still sets the lower end of the search range.
#[test]
fn neutral_level_with_lowest_leak_last() {
    let leaks = [[4.0_f64, 0.02, 0.5], [0.0, 0.02, 0.5]];
    let h = neutral_level(&leaks, 1.2, 9.81, 300.0, 280.0).unwrap();
    assert!((h - 2.0).abs() < 1e-13);
}

/// Openings with zero coefficient give no unique level.
#[test]
fn neutral_level_all_zero_coefficients_has_no_value() {
    let leaks = [[0.0_f64, 0.0, 0.5], [4.0, 0.0, 0.5]];
    let r = neutral_level(&leaks, 1.2, 9.81, 300.0, 280.0);
    assert!(matches!(r, Err(Error::NoValue { .. })));
}

/// Symmetric openings: the level 2 is met exactly at the first midpoint with zero net flow.
/// A zero sum moves the upper end, so the answer stays below 2 and within the tolerance
/// of 16 epsilon of the root.
#[test]
fn neutral_level_stops_at_tolerance_below_root() {
    let leaks = [[0.0_f64, 0.02, 0.5], [4.0, 0.02, 0.5]];
    let h = neutral_level(&leaks, 1.2, 9.81, 300.0, 280.0).unwrap();
    assert!(h < 2.0);
    assert_eq!(h, 2.0 - 0.5_f64.powi(49));
}

/// The bin boundary overflow check uses `lowest + j * width` for every boundary.
#[test]
fn temperature_bins_overflow_checks() {
    let mut two = [0.0_f64; 2];
    assert!(temperature_bins(&[0.0], 1e308, 1e308, &mut two).is_err());
    let mut three = [0.0_f64; 3];
    assert!(temperature_bins(&[0.0], 0.0, 1e308, &mut three).is_err());
    assert!(temperature_bins(&[0.0], 1e200, 1e200, &mut three).is_ok());
    assert!(temperature_bins(&[0.0], -1e308, 1e308, &mut two).is_ok());
}

/// `steps == 2` is the smallest accepted grid.
#[test]
fn variable_base_fit_accepts_two_steps() {
    let t = [0.0_f64, 5.0, 10.0, 14.0, 18.0, 22.0];
    let e = [33.0, 23.0, 13.0, 5.0, 3.0, 3.0];
    assert!(variable_base_fit(&t, &e, DegreeDayKind::Heating, 5.0, 25.0, 2).is_ok());
    assert!(variable_base_fit(&t, &e, DegreeDayKind::Heating, 5.0, 25.0, 1).is_err());
}

/// A kink at 10 gives a perfect fit at base 10; the grid base is `base_lo + index * width`.
#[test]
fn variable_base_fit_grid_position() {
    let t = [0.0_f64, 2.0, 4.0, 6.0, 8.0, 10.0, 12.0, 14.0, 16.0, 18.0];
    let e = [10.0, 8.0, 6.0, 4.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let [base, _, slope, r2] =
        variable_base_fit(&t, &e, DegreeDayKind::Heating, 0.0, 40.0, 4).unwrap();
    assert!((base - 10.0).abs() < 1e-6, "base {base}");
    assert!((slope - 1.0).abs() < 1e-6);
    assert!(r2 > 1.0 - 1e-9);
}

/// A perfect line never gives an r squared above one.
#[test]
fn regression_r_squared_not_above_one() {
    for k in 1..60 {
        let s = 0.1 * f64::from(k);
        let t: Vec<f64> = (0..7).map(|i| 0.37 * f64::from(i) * s + 1.1).collect();
        let e: Vec<f64> = t.iter().map(|x| 3.3 * (18.0 - x) + 0.7 * s).collect();
        let [_, _, r2] = degree_day_regression(&t, &e, 30.0, DegreeDayKind::Heating).unwrap();
        assert!(r2 <= 1.0);
    }
}

/// With an outdoor level the decay is that of `conc - c_out`.
#[test]
fn decay_series_with_outdoor_level() {
    let times = [0.0_f64, 1.0, 2.0, 3.0];
    let conc: Vec<f64> = times
        .iter()
        .map(|t| 400.0 + 1000.0 * (-0.25 * t).exp())
        .collect();
    let a = ach_from_decay_series(&times, &conc, 400.0).unwrap();
    assert!((a - 0.25).abs() < 1e-12);
}

/// The grid base is `base_lo + index * width`: a kink far from the lowest grid points is found.
#[test]
fn variable_base_fit_kink_far_from_start() {
    let t = [5.0_f64, 10.0, 15.0, 20.0, 24.0, 28.0, 32.0, 36.0, 40.0];
    let e: Vec<f64> = t.iter().map(|x| 2.0 * (25.0 - x).max(0.0)).collect();
    let [base, _, slope, r2] =
        variable_base_fit(&t, &e, DegreeDayKind::Heating, 0.0, 40.0, 8).unwrap();
    assert!((base - 25.0).abs() < 1e-6, "base {base}");
    assert!((slope - 2.0).abs() < 1e-6);
    assert!(r2 > 1.0 - 1e-9);
}

/// A base with no degree spread scores below every real fit, so the refinement keeps away
/// from the region where all points lie on the uncounted side.
#[test]
fn variable_base_fit_avoids_no_spread_region() {
    let t = [12.0_f64, 14.0, 16.0, 18.0, 22.0, 24.0, 26.0, 28.0];
    let e: Vec<f64> = t.iter().map(|x| 2.0 * (20.0 - x).max(0.0)).collect();
    let [base, _, _, r2] =
        variable_base_fit(&t, &e, DegreeDayKind::Heating, 0.0, 30.0, 2).unwrap();
    assert!(base > 12.0, "base {base}");
    assert!(r2 > 0.9, "r2 {r2}");
}
