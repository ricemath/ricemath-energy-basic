//! The fit of the power law `q = c dp^n` to the points of a blower-door test, by least
//! squares in the logarithms.
//!
//! The specification is in `spec/fit.yaml`. Fixture rows: `tests/fixtures/values.tsv`
//! (and the `_f32` twin), function `power_law_fit`.
//!
//! `dp` are the pressure differences and `q` the measured flows of the test points, in one
//! consistent set of units and in the same order. The result is [`PowerLawFit`] `{ c, n,
//! r_squared }`. No allocation: two passes over the slices.
//!
//! Inputs, in this order: `dp.len() >= 2`, else `InvalidInput { name: "dp", reason: "needs at
//! least 2 points" }`; `q.len() == dp.len()`, else `InvalidInput { name: "q", reason: "must
//! have the length of dp" }`; each `dp` element positive (`check("dp", v, Rule::Positive)`),
//! then each `q` element positive (`"q"`). All `dp` equal (no spread): `Error::NoValue`.
//! A result that is not finite is `Error::NoValue` through `finite`.
//!
//! Method (two passes, centred sums; the count `m` is formed by adding `T::ONE` per point, no
//! cast):
//!
//! ```text
//! pass 1: m = m + 1;  sx = sx + ln(dp_i);  sy = sy + ln(q_i);      mx = sx / m;  my = sy / m
//! pass 2: du = ln(dp_i) - mx;  dv = ln(q_i) - my
//!         sxx = sxx + du * du;  sxy = sxy + du * dv;  syy = syy + dv * dv
//! sxx == 0: NoValue;  n = sxy / sxx;  c = exp(my - n * mx)
//! r_squared = if syy == 0 { 1 } else { min((sxy * sxy) / (sxx * syy), 1) }
//! ```
//!
//! The centred second pass keeps its accuracy for points with close pressures (a hard case of
//! the fixtures), where the one-pass form `sum x^2 - (sum x)^2 / m` cancels. Fixture
//! variants: `c`, `n`, `r2` (the field of the result).
//!
//! The specification is in `spec/variable_base.yaml` and the tests are in `tests/variable_base.rs`.
//! The functions [`degree_day_regression`] and [`variable_base_fit`] fit energy against degree days at a
//! given base and search the base with the best fit (variable-base degree days). They are
//! reached by their module path.

use crate::PowerLawFit;
use crate::error::{Error, Rule, check, finite};
use crate::float::Float;
use crate::kinds::DegreeDayKind;

/// True when `value` is zero, including `-0`, and false for NaN.
///
/// This is the result of `value == 0`. Comparisons avoid a float-equality lint. The centred
/// sum of squares is zero when every pressure logarithm is the same value.
fn is_zero<T: Float>(value: T) -> bool {
    matches!(
        value.partial_cmp(&T::ZERO),
        Some(core::cmp::Ordering::Equal)
    )
}

/// Finds the flow coefficient and the exponent of a building from blower-door measurements. Use it
/// when you have pairs of pressure difference and air flow. The result also says how well the line
/// fits.
///
/// The least-squares fit of `q = c dp^n` through blower-door points, in the logarithms.
///
/// With `x = ln dp` and `y = ln q`, centred sums give `n = Sxy / Sxx`,
/// `c = exp(mean y - n mean x)` and `r_squared = min(Sxy^2 / (Sxx Syy), 1)` (1 when `Syy`
/// is 0).
///
/// # Usage
///
/// Use it to get `c` and `n` from test points; with them known, use [`power_law_flow`](crate::power_law_flow).
/// `dp`, `q`: pressure differences and flows (for example Pa and m^3/s), same order and length,
/// at least 2 points, every element finite and greater than 0; the `dp` must not all be equal.
/// `c` is the flow at a pressure difference of 1 in your units; `n` is dimensionless.
/// The fitted `n` is not limited to `(0, 1]`: check it before [`power_law_flow`](crate::power_law_flow).
/// Common mistakes: negative (depressurization) readings, or flows in mixed units.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"dp"` when `dp` has fewer than 2 points or an element is not
/// finite and greater than 0; `"q"` when `q` has a different length or an element is not
/// finite and greater than 0. [`Error::NoValue`] when every `dp` is equal (no spread) or a
/// result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::power_law_fit;
/// fn main() -> Result<(), ricemath_energy_basic::Error> {
///     // Points on q = 2 dp^0.5.
///     let fit = power_law_fit(&[4.0_f64, 16.0, 64.0], &[4.0, 8.0, 16.0])?;
///     assert!((fit.c - 2.0).abs() < 1e-12);
///     assert!((fit.n - 0.5).abs() < 1e-12);
///     assert!((fit.r_squared - 1.0).abs() < 1e-12);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`power_law_flow`](crate::power_law_flow): the flow from the fitted `c` and `n`.
/// - [`leakage_area`](crate::leakage_area): a leakage area from `c` and `n`.
/// - [`enhanced_flow`](crate::enhanced_flow): infiltration from `c` and `n`.
/// - Background reading: [Blower door](https://en.wikipedia.org/wiki/Blower_door), [Least squares](https://en.wikipedia.org/wiki/Least_squares), [Coefficient of determination](https://en.wikipedia.org/wiki/Coefficient_of_determination).
///
/// # References
///
/// - Method: `docs/methods/fit.md#power_law_fit`.
/// - Kölsch; Walker (2021), Reducing wind sensitivity for blower door testing, eq. 2 to 5, p. 3 (n and C) (read directly).
/// - United States Environmental Protection Agency (n.d.), 40 CFR 1065.602, eq. 1065.602-14 (r squared) (read directly).
pub fn power_law_fit<T: Float>(dp: &[T], q: &[T]) -> Result<PowerLawFit<T>, Error> {
    if dp.len() < 2 {
        return Err(Error::InvalidInput {
            name: "dp",
            reason: "needs at least 2 points",
        });
    }
    if q.len() != dp.len() {
        return Err(Error::InvalidInput {
            name: "q",
            reason: "must have the length of dp",
        });
    }
    for &pressure in dp {
        check("dp", pressure, Rule::Positive)?;
    }
    for &flow in q {
        check("q", flow, Rule::Positive)?;
    }

    // Pass 1. The count is a sum of ones, so there is no cast. Means are formed after the pass.
    let mut count = T::ZERO;
    let mut sum_ln_dp = T::ZERO;
    let mut sum_ln_q = T::ZERO;
    for (&pressure, &flow) in core::iter::zip(dp, q) {
        count = count + T::ONE;
        sum_ln_dp = sum_ln_dp + pressure.ln();
        sum_ln_q = sum_ln_q + flow.ln();
    }
    let mean_ln_dp = sum_ln_dp / count;
    let mean_ln_q = sum_ln_q / count;

    // Pass 2 centres on those means. A one-pass sum of squares cancels for close pressures.
    let mut sum_sq_dp = T::ZERO;
    let mut sum_prod = T::ZERO;
    let mut sum_sq_q = T::ZERO;
    for (&pressure, &flow) in core::iter::zip(dp, q) {
        let dev_dp = pressure.ln() - mean_ln_dp;
        let dev_q = flow.ln() - mean_ln_q;
        sum_sq_dp = sum_sq_dp + dev_dp * dev_dp;
        sum_prod = sum_prod + dev_dp * dev_q;
        sum_sq_q = sum_sq_q + dev_q * dev_q;
    }
    if is_zero(sum_sq_dp) {
        return Err(Error::NoValue {
            reason: "all dp are equal",
        });
    }
    let n = sum_prod / sum_sq_dp;
    let c = (mean_ln_q - n * mean_ln_dp).exp();
    let r_squared = if is_zero(sum_sq_q) {
        T::ONE
    } else {
        let ratio = (sum_prod * sum_prod) / (sum_sq_dp * sum_sq_q);
        if ratio > T::ONE { T::ONE } else { ratio }
    };
    Ok(PowerLawFit {
        c: finite(c, "overflow")?,
        n: finite(n, "overflow")?,
        r_squared: finite(r_squared, "overflow")?,
    })
}

/// The degree value of one mean temperature: the gap on the counted side of `base`, or 0.
fn degree<T: Float>(t: T, base: T, kind: DegreeDayKind) -> T {
    let gap = match kind {
        DegreeDayKind::Heating => base - t,
        DegreeDayKind::Cooling => t - base,
    };
    if gap > T::ZERO { gap } else { T::ZERO }
}

/// Centred two-pass regression of `energy` on the degrees at `base`: `[intercept, slope,
/// r_squared]`, or `None` when the degrees have no spread.
fn regress<T: Float>(t_mean: &[T], energy: &[T], base: T, kind: DegreeDayKind) -> Option<[T; 3]> {
    let mut count = T::ZERO;
    let mut sum_x = T::ZERO;
    let mut sum_y = T::ZERO;
    for (&t, &y) in core::iter::zip(t_mean, energy) {
        count = count + T::ONE;
        sum_x = sum_x + degree(t, base, kind);
        sum_y = sum_y + y;
    }
    let mean_x = sum_x / count;
    let mean_y = sum_y / count;
    let mut sxx = T::ZERO;
    let mut sxy = T::ZERO;
    let mut syy = T::ZERO;
    for (&t, &y) in core::iter::zip(t_mean, energy) {
        let dx = degree(t, base, kind) - mean_x;
        let dy = y - mean_y;
        sxx = sxx + dx * dx;
        sxy = sxy + dx * dy;
        syy = syy + dy * dy;
    }
    if is_zero(sxx) {
        return None;
    }
    let slope = sxy / sxx;
    let r_squared = if is_zero(syy) {
        T::ONE
    } else {
        let ratio = (sxy * sxy) / (sxx * syy);
        if ratio > T::ONE { T::ONE } else { ratio }
    };
    Some([mean_y - slope * mean_x, slope, r_squared])
}

/// The r squared of the regression at `base`, or -1 when the degrees have no spread.
fn score<T: Float>(t_mean: &[T], energy: &[T], base: T, kind: DegreeDayKind) -> T {
    regress(t_mean, energy, base, kind).map_or(T::ZERO - T::ONE, |fit| {
        let [_, _, r_squared] = fit;
        r_squared
    })
}

/// Checks the two series, in argument order.
fn check_series<T: Float>(t_mean: &[T], energy: &[T]) -> Result<(), Error> {
    if t_mean.len() < 3 {
        return Err(Error::InvalidInput {
            name: "t_mean",
            reason: "needs at least 3 points",
        });
    }
    if energy.len() != t_mean.len() {
        return Err(Error::InvalidInput {
            name: "energy",
            reason: "must have the length of t_mean",
        });
    }
    for &t in t_mean {
        check("t_mean", t, Rule::Finite)?;
    }
    for &y in energy {
        check("energy", y, Rule::Finite)?;
    }
    Ok(())
}

/// The least-squares line of energy against the degree days at a given base temperature.
///
/// With `x = max(base - t, 0)` (heating) or `max(t - base, 0)` (cooling) and `y = energy`,
/// centred sums give `slope = Sxy / Sxx`, `intercept = mean y - slope mean x` and
/// `r_squared = min(Sxy^2 / (Sxx Syy), 1)` (1 when `Syy` is 0).
///
/// # Usage
///
/// Use it to get the base load (`intercept`) and the energy per degree (`slope`) of a
/// building from periodic mean temperatures `t_mean` and the energy used in the same
/// periods, in one consistent set of units. At least 3 points, same length, all finite;
/// `base` finite, in the units of `t_mean`. Without any spread in the degrees (for example
/// every period is on the uncounted side of `base`) there is no line.
/// Common mistake: periods of different length; give energy per equal period.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"t_mean"` for fewer than 3 points or a non-finite element;
/// `"energy"` for a different length or a non-finite element; `"base"` when it is not
/// finite. [`Error::NoValue`] when the degrees have no spread or a result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::DegreeDayKind;
/// use ricemath_energy_basic::fit::degree_day_regression;
/// fn main() -> Result<(), ricemath_energy_basic::Error> {
///     // Energy 3 + 2 per degree below a base of 15.
///     let [a, b, r2] = degree_day_regression(
///         &[5.0_f64, 10.0, 20.0],
///         &[23.0, 13.0, 3.0],
///         15.0,
///         DegreeDayKind::Heating,
///     )?;
///     assert!((a - 3.0).abs() < 1e-12 && (b - 2.0).abs() < 1e-12 && (r2 - 1.0).abs() < 1e-12);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`variable_base_fit`]: the search for the best base.
/// - [`power_law_fit`]: a fit by the same two-pass sums.
///
/// # References
///
/// - Method: `docs/methods/fit.md#degree_day_regression`.
/// - Fels, M. F. (1986), PRISM: An introduction (not read; the formula is not yet traced to this work).
pub fn degree_day_regression<T: Float>(
    t_mean: &[T],
    energy: &[T],
    base: T,
    kind: DegreeDayKind,
) -> Result<[T; 3], Error> {
    check_series(t_mean, energy)?;
    check("base", base, Rule::Finite)?;
    let [intercept, slope, r_squared] =
        regress(t_mean, energy, base, kind).ok_or(Error::NoValue {
            reason: "degrees have no spread",
        })?;
    Ok([
        finite(intercept, "overflow")?,
        finite(slope, "overflow")?,
        finite(r_squared, "overflow")?,
    ])
}

/// The base temperature with the best fit of energy against degree days (variable base).
///
/// The r squared is taken at `steps + 1` equal-spaced bases from `base_lo` to `base_hi`
/// (the first largest wins; a base with no spread scores -1). A golden-section search of
/// 60 steps then refines the base on the two grid intervals around the winner, clipped to
/// the range. The result is the line at that base.
///
/// # Usage
///
/// Use it when the balance temperature of the building is not known. `base_lo < base_hi`
/// is the range to search, in the units of `t_mean`; `steps >= 2` sets the grid. The
/// other inputs are as in [`degree_day_regression`]. The result is `[base, intercept,
/// slope, r_squared]`. The fit may not be unimodal: a coarse grid can miss a narrow best
/// base. Common mistake: a range with no period on the counted side.
///
/// # Errors
///
/// [`Error::InvalidInput`] in this order: `"t_mean"`, `"energy"` (as for
/// [`degree_day_regression`]), `"base_lo"` or `"base_hi"` when not finite, `"base_hi"` when
/// not greater than `base_lo`, `"steps"` when less than 2. [`Error::NoValue`] when no base
/// of the grid has spread or a result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::DegreeDayKind;
/// use ricemath_energy_basic::fit::variable_base_fit;
/// fn main() -> Result<(), ricemath_energy_basic::Error> {
///     let t = [0.0_f64, 5.0, 10.0, 14.0, 18.0, 22.0];
///     let e = [33.0, 23.0, 13.0, 5.0, 3.0, 3.0];
///     let [base, _, slope, r2] = variable_base_fit(&t, &e, DegreeDayKind::Heating, 5.0, 25.0, 20)?;
///     assert!((base - 18.0).abs() <= 4.0 && slope > 1.0 && r2 > 0.9);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`degree_day_regression`]: the line at one given base.
/// - [`power_law_fit`]: another least-squares fit of this module.
///
/// # References
///
/// - Method: `docs/methods/fit.md#variable_base_fit`.
/// - Fels, M. F. (1986), PRISM: An introduction (not read; the formula is not yet traced to this work).
/// - Open gap: the named work was not read; the formula is not traced to it.
pub fn variable_base_fit<T: Float>(
    t_mean: &[T],
    energy: &[T],
    kind: DegreeDayKind,
    base_lo: T,
    base_hi: T,
    steps: usize,
) -> Result<[T; 4], Error> {
    check_series(t_mean, energy)?;
    check("base_lo", base_lo, Rule::Finite)?;
    check("base_hi", base_hi, Rule::Finite)?;
    if base_hi <= base_lo {
        return Err(Error::InvalidInput {
            name: "base_hi",
            reason: "must be greater than base_lo",
        });
    }
    if steps < 2 {
        return Err(Error::InvalidInput {
            name: "steps",
            reason: "needs at least 2",
        });
    }
    let mut steps_t = T::ZERO;
    for _ in 0..steps {
        steps_t = steps_t + T::ONE;
    }
    let width = (base_hi - base_lo) / steps_t;
    let mut best: Option<(T, T)> = None;
    let mut index = T::ZERO;
    for j in 0..=steps {
        let base = if j == steps {
            base_hi
        } else {
            base_lo + index * width
        };
        index = index + T::ONE;
        if let Some([_, _, r_squared]) = regress(t_mean, energy, base, kind) {
            if best.is_none_or(|(_, top)| r_squared > top) {
                best = Some((base, r_squared));
            }
        }
    }
    let (grid_base, _) = best.ok_or(Error::NoValue {
        reason: "no base has spread",
    })?;
    let mut a = if grid_base - width > base_lo {
        grid_base - width
    } else {
        base_lo
    };
    let mut b = if grid_base + width < base_hi {
        grid_base + width
    } else {
        base_hi
    };
    let ratio = (T::from_f64(5.0).sqrt() - T::ONE) * T::HALF;
    for _ in 0..60 {
        let c = b - (b - a) * ratio;
        let d = a + (b - a) * ratio;
        if score(t_mean, energy, c, kind) > score(t_mean, energy, d, kind) {
            b = d;
        } else {
            a = c;
        }
    }
    let base = (a + b) * T::HALF;
    let [intercept, slope, r_squared] =
        regress(t_mean, energy, base, kind).ok_or(Error::NoValue {
            reason: "degrees have no spread",
        })?;
    Ok([
        finite(base, "overflow")?,
        finite(intercept, "overflow")?,
        finite(slope, "overflow")?,
        finite(r_squared, "overflow")?,
    ])
}

#[rustfmt::skip]
#[path = "generated/fit.rs"]
mod forms;
pub use forms::*;
