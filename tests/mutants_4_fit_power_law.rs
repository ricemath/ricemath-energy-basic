//! Mutation-test additions for the refine window and the score of `variable_base_fit`.
use ricemath_energy_basic::DegreeDayKind;
use ricemath_energy_basic::fit::variable_base_fit;

/// All grid bases above every temperature tie on r squared. The first one wins, so the refined
/// base stays in the first window, `base_lo` to `base_lo + width`.
#[test]
fn variable_base_fit_tie_keeps_first_grid_base() {
    let t = [0.0_f64, 1.0, 2.0, 3.0];
    let e = [7.0_f64, 5.0, 4.0, 1.0];
    let [base, ..] = variable_base_fit(&t, &e, DegreeDayKind::Heating, 10.0, 14.0, 2).unwrap();
    assert!(base <= 12.0 + 1e-9, "base {base}");
}

/// A best grid base at `base_hi` does not open the window above `base_hi`.
#[test]
fn variable_base_fit_window_stays_below_base_hi() {
    let t = [10.0_f64, 12.0, 14.0, 16.0, 18.0, 20.0];
    let e: Vec<f64> = t.iter().map(|x| 3.0 * (25.0 - x)).collect();
    let [base, ..] = variable_base_fit(&t, &e, DegreeDayKind::Heating, 0.0, 20.0, 4).unwrap();
    assert!(base <= 20.0, "base {base}");
}

/// A base with no spread scores worse than a real fit, so the search moves away from it.
#[test]
fn variable_base_fit_moves_away_from_no_spread() {
    let t = [12.0_f64, 14.0, 16.0, 18.0, 20.0, 22.0];
    let e = [5.0_f64, 1.0, 1.5, 1.0, 1.0, 1.0];
    let [base, ..] = variable_base_fit(&t, &e, DegreeDayKind::Heating, 8.2, 16.2, 4).unwrap();
    assert!(base > 13.0, "base {base}");
}
