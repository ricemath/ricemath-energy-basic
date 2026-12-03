//! Mutation-test additions for `monthly`, `series` and `sine`.
use ricemath_energy_basic::sine::cdd_single_sine_vertical;

/// With `upper == t_min` the capped part is taken from the arcsine branch, not the early
/// `fraction = 1` branch. Rounding in the arcsine branch leaves a residual near 1e-9 where the
/// early branch gives exactly 0, so the result tells the two comparisons apart.
#[test]
fn cutoff_upper_equal_to_min_uses_arcsine_branch() {
    let r = cdd_single_sine_vertical(0.13_f64, 1.12, -1.17, 0.13).unwrap();
    assert!(r.abs() < 1e-7);
    assert_ne!(r, 0.0);
}
