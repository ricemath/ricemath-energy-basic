//! Monthly degree days from the monthly mean temperature and the standard deviation of the
//! daily mean temperatures, by the method of Erbs, for heating and for cooling.
//!
//! The specification is in `spec/monthly.yaml`. Fixture rows: `tests/fixtures/values.tsv`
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

/// Tells you how many heating degree days a month gives, when you know only the mean temperature of
/// the month and how much the daily means vary. Use it when you have no daily data.
///
/// The monthly heating degree days of Erbs,
/// `sigma * N^(3/2) * (h / 2 + ln(exp(-a h) + exp(a h)) / (2 a))`
/// with `a = 1.698`, `N = days` and `h = (base - t_mean) / (sigma * sqrt(days))`.
///
/// The value computed is the stable form of that expression: `x = ln(1 + exp(-2 a |h|)) / (2 a)`
/// (with `2 a` written `3.396` in the divisor), then `h + x` when `h > 0` and `x` otherwise,
/// times `sigma * days * sqrt(days)`.
///
/// # Usage
///
/// Use it when you have only monthly statistics; with daily data use [`hdd_mean`](crate::hdd_mean).
/// `t_mean`: monthly mean temperature, finite. `base`: finite.
/// `sigma`: standard deviation of the daily means, finite and greater than 0.
/// `days`: length of the month, finite and greater than 0.
/// One temperature unit throughout; the result is in degree days of that unit for the month.
/// Common mistakes: passing the variance as `sigma`, or `sigma = 0`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"t_mean"`, `"sigma"`, `"base"` or `"days"` for an input outside
/// its domain; [`Error::NoValue`] when the result overflows.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::hdd_monthly_erbs;
/// fn main() -> Result<(), ricemath_energy_basic::Error> {
///     // Mean 30 degrees below the base, sigma 1, 30 days: within 1e-8 relative of 900.
///     let dd = hdd_monthly_erbs(-12.0_f64, 1.0, 18.0, 30.0)?;
///     assert!((dd - 900.0).abs() <= 1e-8 * 900.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`cdd_monthly_erbs`]: the cooling side.
/// - [`hdd_mean`](crate::hdd_mean): one day from its minimum and maximum.
/// - [`degree_day_sum`](crate::degree_day_sum): a sum over many days of daily data.
/// - [`degree_day_energy`](crate::degree_day_energy): the energy for these degree days.
/// - Background reading: [Standard deviation](https://en.wikipedia.org/wiki/Standard_deviation), [Degree day](https://en.wikipedia.org/wiki/Degree_day).
///
/// # References
///
/// - Method: `docs/methods/monthly.md#hdd_monthly_erbs`.
/// - Erbs, D. G.; Klein, S. A.; Beckman, W. A. (1983), Estimation of degree-days and ambient temperature bin data from monthly-average temperatures (not read; the formula is not yet traced to this work).
/// - Open gap: the named work was not read; the formula is not traced to it.
pub fn hdd_monthly_erbs<T: Float>(t_mean: T, sigma: T, base: T, days: T) -> Result<T, Error> {
    erbs(t_mean, sigma, base, days, true)
}

/// Tells you how many cooling degree days a month gives, when you know only the mean temperature of
/// the month and how much the daily means vary. Use it when you have no daily data.
///
/// The monthly cooling degree days of Erbs,
/// `sigma * N^(3/2) * (h / 2 + ln(exp(-a h) + exp(a h)) / (2 a))`
/// with `a = 1.698`, `N = days` and `h = (t_mean - base) / (sigma * sqrt(days))`.
///
/// The value computed is the same stable form as [`hdd_monthly_erbs`], with the sign of `h`
/// reversed. Heating minus cooling equals `days * (base - t_mean)`.
///
/// # Usage
///
/// Use it for cooling from monthly statistics; with daily data use [`cdd_mean`](crate::cdd_mean).
/// `t_mean`: monthly mean temperature, finite. `base`: finite.
/// `sigma`: standard deviation of the daily means, finite and greater than 0.
/// `days`: length of the month, finite and greater than 0.
/// One temperature unit throughout; the result is in degree days of that unit for the month.
/// Common mistakes: passing the variance as `sigma`, or reusing the heating base.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"t_mean"`, `"sigma"`, `"base"` or `"days"` for an input outside
/// its domain; [`Error::NoValue`] when the result overflows.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::cdd_monthly_erbs;
/// fn main() -> Result<(), ricemath_energy_basic::Error> {
///     // Mean 30 degrees above the base, sigma 1, 30 days: within 1e-8 relative of 900.
///     let dd = cdd_monthly_erbs(42.0_f64, 1.0, 12.0, 30.0)?;
///     assert!((dd - 900.0).abs() <= 1e-8 * 900.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`hdd_monthly_erbs`]: the heating side.
/// - [`cdd_mean`](crate::cdd_mean): one day from its minimum and maximum.
/// - [`degree_day_sum`](crate::degree_day_sum): a sum over many days of daily data.
/// - Background reading: [Standard deviation](https://en.wikipedia.org/wiki/Standard_deviation), [Degree day](https://en.wikipedia.org/wiki/Degree_day).
///
/// # References
///
/// - Method: `docs/methods/monthly.md#cdd_monthly_erbs`.
/// - Erbs, D. G.; Klein, S. A.; Beckman, W. A. (1983), Estimation of degree-days and ambient temperature bin data from monthly-average temperatures (not read; the formula is not yet traced to this work).
/// - Open gap: the named work was not read; the formula is not traced to it.
pub fn cdd_monthly_erbs<T: Float>(t_mean: T, sigma: T, base: T, days: T) -> Result<T, Error> {
    erbs(t_mean, sigma, base, days, false)
}

/// Hitchin's stable form, with input checks in signature order.
fn hitchin<T: Float>(t_mean: T, base: T, k: T, days: T, heating: bool) -> Result<T, Error> {
    check("t_mean", t_mean, Rule::Finite)?;
    check("base", base, Rule::Finite)?;
    check("k", k, Rule::Positive)?;
    check("days", days, Rule::Positive)?;
    let x = if heating {
        base - t_mean
    } else {
        t_mean - base
    };
    let dd = if x > T::ZERO {
        days * x / (-(-k * x).exp_m1())
    } else if x < T::ZERO {
        days * x.abs() * (k * x).exp() / (-(k * x).exp_m1())
    } else {
        days / k
    };
    finite(dd, "overflow")
}
/// Monthly heating degree days of Hitchin: `days * x / (1 - exp(-k*x))`,
/// where `x = base - t_mean`; at zero the limit is `days/k`.
/// # Usage
/// # See also
/// [`hdd_monthly_hitchin`] gives the units and zero limit.
/// # Errors
/// Invalid inputs fail in argument order; overflow gives [`Error::NoValue`].
/// # Examples
/// ```
/// use ricemath_energy_basic::monthly::hdd_monthly_hitchin;
/// assert_eq!(hdd_monthly_hitchin(18.0_f64, 18.0, 0.5, 30.0), Ok(60.0));
/// ```
///
/// # References
///
/// - Method: `docs/methods/monthly.md#hdd_monthly_hitchin`.
/// - Hitchin, E. R. (1983), Estimating monthly degree-days (not read; the formula is not yet traced to this work).
/// - Open gap: the named work was not read; the formula is not traced to it.
pub fn hdd_monthly_hitchin<T: Float>(t_mean: T, base: T, k: T, days: T) -> Result<T, Error> {
    hitchin(t_mean, base, k, days, true)
}
/// Monthly cooling degree days of Hitchin, using `x = t_mean - base`.
/// # Usage
/// # See also
/// [`hdd_monthly_hitchin`] gives the units and zero limit.
/// # Errors
/// Invalid inputs fail in argument order; overflow gives [`Error::NoValue`].
/// # Examples
/// ```
/// use ricemath_energy_basic::monthly::cdd_monthly_hitchin;
/// assert_eq!(cdd_monthly_hitchin(18.0_f64, 18.0, 0.5, 30.0), Ok(60.0));
/// ```
///
/// # References
///
/// - Method: `docs/methods/monthly.md#cdd_monthly_hitchin`.
/// - Hitchin, E. R. (1983), Estimating monthly degree-days (not read; the formula is not yet traced to this work).
/// - Open gap: the named work was not read; the formula is not traced to it.
pub fn cdd_monthly_hitchin<T: Float>(t_mean: T, base: T, k: T, days: T) -> Result<T, Error> {
    hitchin(t_mean, base, k, days, false)
}
/// Sum Hitchin degree days left to right over `[t_mean, days]` pairs.
/// # Usage
/// # See also
/// [`hdd_monthly_hitchin`] gives the units and zero limit.
/// # Errors
/// Returns [`Error::InvalidInput`] for empty `months` or invalid monthly arguments
/// in slice order; [`Error::NoValue`] for monthly or sum overflow.
/// # Examples
/// ```
/// use ricemath_energy_basic::{monthly::degree_days_hitchin_months, DegreeDayKind};
/// assert_eq!(degree_days_hitchin_months(&[[18.0_f64, 30.0]], 18.0, 0.5, DegreeDayKind::Heating), Ok(60.0));
/// ```
///
/// # References
///
/// - Method: `docs/methods/monthly.md#degree_days_hitchin_months`.
/// - Hitchin, E. R. (1983), Estimating monthly degree-days (not read; the formula is not yet traced to this work).
/// - Open gap: the named work was not read; the formula is not traced to it.
pub fn degree_days_hitchin_months<T: Float>(
    months: &[[T; 2]],
    base: T,
    k: T,
    kind: crate::DegreeDayKind,
) -> Result<T, Error> {
    if months.is_empty() {
        return Err(Error::InvalidInput {
            name: "months",
            reason: "must not be empty",
        });
    }
    let mut total = T::ZERO;
    for &[t_mean, days] in months {
        total = finite(
            total + hitchin(t_mean, base, k, days, kind == crate::DegreeDayKind::Heating)?,
            "overflow",
        )?;
    }
    Ok(total)
}

mod uncertainty;
pub use uncertainty::{
    cdd_monthly_erbs_propagate, cdd_monthly_erbs_u, cdd_monthly_hitchin_propagate,
    cdd_monthly_hitchin_u, hdd_monthly_erbs_propagate, hdd_monthly_erbs_u,
    hdd_monthly_hitchin_propagate, hdd_monthly_hitchin_u,
};

#[rustfmt::skip]
#[path = "generated/monthly.rs"]
mod forms;
pub use forms::*;
