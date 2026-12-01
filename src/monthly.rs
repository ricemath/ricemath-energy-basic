//! Monthly degree days from the monthly mean temperature and the standard deviation of the
//! daily mean temperatures, by the method of Erbs, for heating and for cooling.
//!
//! Row: `MONTHLY-ERBS`. Spec: `spec/monthly.yaml`. Fixture rows: `tests/fixtures/values.tsv`
//! (and the `_f32` twin), functions `hdd_monthly_erbs` and `cdd_monthly_erbs`.
//!
//! `t_mean` is the mean temperature of the month, `sigma` the standard deviation of its
//! daily mean temperatures and `days` the number of days of the month (a real number). The
//! temperatures, `sigma` and the result are in one temperature unit (design point C9 of
//! `PLAN.md`). Inputs are checked first, in the order of the arguments: `t_mean` finite,
//! `sigma` greater than 0, `base` finite, `days` greater than 0. Method (stable form;
//! design point C7; the tolerance factors of the fixture rows were measured for this
//! operation order, `tools/oracle/mirror.py`):
//!
//! ```text
//! rn = sqrt(days);  h = (base - t_mean) / (sigma * rn)       (cdd: (t_mean - base) / ...)
//! x = ln_1p(exp(-(c(2) * c(1.698)) * abs(h))) / c(3.396)
//! br = if h > 0 { h + x } else { x }
//! dd = sigma * days * rn * br
//! ```
//!
//! `c(x)` is `T::from_f64(x)`. With `a = 1.698`, `h / 2 + ln(2 cosh(a h)) / (2 a)` is
//! `h + x` for `h > 0` and `x` otherwise, so a large `|h|` does not cancel. For a large
//! positive `h` the value tends to `days * (base - t_mean)`; heating minus cooling is
//! `days * (base - t_mean)`.

use crate::error::{Error, Rule, check, finite};
use crate::float::Float;

/// Stable Erbs value. `heating` selects the sign of `h`.
fn erbs<T: Float>(t_mean: T, sigma: T, base: T, days: T, heating: bool) -> Result<T, Error> {
    check("t_mean", t_mean, Rule::Finite)?;
    check("sigma", sigma, Rule::Positive)?;
    check("base", base, Rule::Finite)?;
    check("days", days, Rule::Positive)?;
    let rn = days.sqrt();
    let h = if heating {
        (base - t_mean) / (sigma * rn)
    } else {
        (t_mean - base) / (sigma * rn)
    };
    let x = ((-(T::from_f64(2.0) * T::from_f64(1.698))) * h.abs())
        .exp()
        .ln_1p()
        / T::from_f64(3.396);
    let br = if h > T::ZERO { h + x } else { x };
    finite(sigma * days * rn * br, "overflow")
}

/// The monthly heating degree days of Erbs,
/// `sigma * N^(3/2) * (h / 2 + ln(exp(-a h) + exp(a h)) / (2 a))`
/// with `a = 1.698`, `N = days` and `h = (base - t_mean) / (sigma * sqrt(days))`.
///
/// The value computed is the stable form of that expression: `x = ln(1 + exp(-2 a |h|)) / (2 a)`
/// (with `2 a` written `3.396` in the divisor), then `h + x` when `h > 0` and `x` otherwise,
/// times `sigma * days * sqrt(days)`. `t_mean`, `sigma` and `base` are in one temperature
/// unit; `days` is the length of the month; the result is in degree days of that unit.
/// `t_mean` and `base` are finite. `sigma` and `days` are finite and greater than 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"t_mean"`, `"sigma"`, `"base"` or `"days"` for an input outside
/// its domain; [`Error::NoValue`] when the result overflows.
///
/// # Example
///
/// ```
/// // Mean 30 degrees below the base, sigma 1, 30 days: within 1e-8 relative of 900.
/// let dd =
///     ricemath_energy_basic::monthly::hdd_monthly_erbs(-12.0_f64, 1.0, 18.0, 30.0).unwrap();
/// assert!((dd - 900.0).abs() <= 1e-8 * 900.0);
/// ```
pub fn hdd_monthly_erbs<T: Float>(t_mean: T, sigma: T, base: T, days: T) -> Result<T, Error> {
    erbs(t_mean, sigma, base, days, true)
}

/// The monthly cooling degree days of Erbs,
/// `sigma * N^(3/2) * (h / 2 + ln(exp(-a h) + exp(a h)) / (2 a))`
/// with `a = 1.698`, `N = days` and `h = (t_mean - base) / (sigma * sqrt(days))`.
///
/// The value computed is the same stable form as [`hdd_monthly_erbs`], with the sign of `h`
/// reversed. `t_mean`, `sigma` and `base` are in one temperature unit; `days` is the length
/// of the month; the result is in degree days of that unit. `t_mean` and `base` are finite.
/// `sigma` and `days` are finite and greater than 0. Heating minus cooling equals
/// `days * (base - t_mean)`.
///
/// # Errors
///
/// As [`hdd_monthly_erbs`].
///
/// # Example
///
/// ```
/// // Mean 30 degrees above the base, sigma 1, 30 days: within 1e-8 relative of 900.
/// let dd =
///     ricemath_energy_basic::monthly::cdd_monthly_erbs(42.0_f64, 1.0, 12.0, 30.0).unwrap();
/// assert!((dd - 900.0).abs() <= 1e-8 * 900.0);
/// ```
pub fn cdd_monthly_erbs<T: Float>(t_mean: T, sigma: T, base: T, days: T) -> Result<T, Error> {
    erbs(t_mean, sigma, base, days, false)
}
