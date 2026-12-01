//! The fit of the power law `q = c dp^n` to the points of a blower-door test, by least
//! squares in the logarithms.
//!
//! Row: `BLOWER-DOOR-FIT`. Spec: `spec/fit.yaml`. Fixture rows: `tests/fixtures/values.tsv`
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

use crate::PowerLawFit;
use crate::error::{Error, Rule, check, finite};
use crate::float::Float;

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

/// The least-squares fit of `q = c dp^n` through blower-door points, in the logarithms.
///
/// `dp` and `q` are the pressure differences and the measured flows, in one consistent set of
/// units and in the same order (for example pascals and cubic metres per second). `c` is the
/// flow at a pressure difference of 1 in those units; `n` is dimensionless. Both slices need
/// at least two points, the same length, and every element finite and greater than 0.
///
/// With `x = ln dp` and `y = ln q`, centred sums give `n = Sxy / Sxx`,
/// `c = exp(mean y - n mean x)` and `r_squared = min(Sxy^2 / (Sxx Syy), 1)` (1 when `Syy`
/// is 0).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"dp"` when `dp` has fewer than 2 points or an element is not
/// finite and greater than 0; `"q"` when `q` has a different length or an element is not
/// finite and greater than 0. [`Error::NoValue`] when every `dp` is equal (no spread) or a
/// result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_energy_basic::PowerLawFit;
/// // Equal flows of 1: the exponent is 0, the coefficient is 1 and r^2 is 1.
/// let fit = ricemath_energy_basic::fit::power_law_fit(&[1.0_f64, 2.0], &[1.0, 1.0]).unwrap();
/// assert_eq!(
///     fit,
///     PowerLawFit {
///         c: 1.0,
///         n: 0.0,
///         r_squared: 1.0,
///     },
/// );
/// ```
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
