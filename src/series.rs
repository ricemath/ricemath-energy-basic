//! Degree days from many values: hourly temperatures, and the sum of the daily degree days
//! of many days by a chosen method.
//!
//! Row: `DEGREE-DAY-SERIES`. Spec: `spec/series.yaml`. Fixture rows:
//! `tests/fixtures/values.tsv` (and the `_f32` twin), functions `hdd_hourly`, `cdd_hourly`
//! and `degree_day_sum`.
//!
//! `temps` are hourly temperatures (any count); the result is in degree days (the sum of the
//! hourly degree hours over 24). `days` holds `[t_min, t_max]` per day. The temperatures and
//! the base are in one temperature unit. Inputs are checked first, in the order of the
//! arguments. Method (left-to-right sums in `T`, no compensation; the tolerance factors of
//! the fixture rows were measured for this operation order, `tools/oracle/mirror.py`):
//!
//! ```text
//! hourly: acc = 0;  for t in temps { d = base - t (cdd: t - base); if d > 0 { acc = acc + d } }
//!         result = acc / 24
//! sum:    acc = 0;  for [t_min, t_max] in days { acc = acc + daily(t_min, t_max, base)? }
//! ```
//!
//! The sum over one day equals the daily function.

use crate::daily::{cdd_mean, cdd_met_office, hdd_mean, hdd_met_office};
use crate::error::{Error, Rule, check, finite};
use crate::float::Float;
use crate::kinds::{DailyMethod, DegreeDayKind};
use crate::sine::{cdd_single_sine, hdd_single_sine};

/// Checks `temps` and `base`, then gives the sum of the positive `difference(t, base)` over
/// the hours, divided by 24.
fn hourly<T: Float>(temps: &[T], base: T, difference: impl Fn(T, T) -> T) -> Result<T, Error> {
    if temps.is_empty() {
        return Err(Error::InvalidInput {
            name: "temps",
            reason: "must not be empty",
        });
    }
    for &t in temps {
        check("temps", t, Rule::Finite)?;
    }
    check("base", base, Rule::Finite)?;
    let mut acc = T::ZERO;
    for &t in temps {
        let d = difference(t, base);
        if d > T::ZERO {
            acc = acc + d;
        }
    }
    finite(acc / T::from_f64(24.0), "overflow")
}

/// The heating degree days of hourly temperatures, `sum(max(base - t, 0)) / 24`.
///
/// `temps` holds one temperature per hour (any count, not empty) and `base` is the base
/// temperature, all finite and in one temperature unit. The result is in degree days of
/// that unit.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"temps"` for an empty slice or an element that is not finite,
/// and `"base"` for a base that is not finite; [`Error::NoValue`] when the sum overflows.
///
/// # Example
///
/// ```
/// use ricemath_energy_basic::series::hdd_hourly;
/// // 24 hours at 10 degrees against a base of 18: 8 degree days.
/// assert_eq!(hdd_hourly(&[10.0_f64; 24], 18.0).unwrap(), 8.0);
/// assert_eq!(hdd_hourly(&[20.0_f64; 24], 18.0).unwrap(), 0.0);
/// ```
pub fn hdd_hourly<T: Float>(temps: &[T], base: T) -> Result<T, Error> {
    hourly(temps, base, |t, b| b - t)
}

/// The cooling degree days of hourly temperatures, `sum(max(t - base, 0)) / 24`.
///
/// The inputs are those of [`hdd_hourly`].
///
/// # Errors
///
/// As [`hdd_hourly`].
///
/// # Example
///
/// ```
/// use ricemath_energy_basic::series::cdd_hourly;
/// // 12 hours at 22 degrees against a base of 18: 12 * 4 / 24 = 2 degree days.
/// assert_eq!(cdd_hourly(&[22.0_f64; 12], 18.0).unwrap(), 2.0);
/// ```
pub fn cdd_hourly<T: Float>(temps: &[T], base: T) -> Result<T, Error> {
    hourly(temps, base, |t, b| t - b)
}

/// The sum of the daily degree days of many days, `sum(daily(t_min, t_max, base))`.
///
/// `days` holds `[t_min, t_max]` per day (not empty) and `base` is the base temperature, all
/// finite and in one temperature unit, with `t_max >= t_min` in every day. `kind` selects
/// heating or cooling and `method` the daily function (modules [`crate::daily`] and
/// [`crate::sine`]). The result is in degree days of that unit.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"days"` for an empty slice. Otherwise the error of the daily
/// function for the first day that fails, unchanged: `"t_min"`, `"t_max"` or `"base"`, or
/// [`Error::NoValue`]. Also [`Error::NoValue`] when the sum overflows.
///
/// # Example
///
/// ```
/// use ricemath_energy_basic::series::degree_day_sum;
/// use ricemath_energy_basic::{DailyMethod, DegreeDayKind};
/// // The daily means are 5 and 15 against a base of 15: 10 + 0 degree days.
/// let days = [[0.0_f64, 10.0], [10.0, 20.0]];
/// let sum = degree_day_sum(&days, 15.0, DegreeDayKind::Heating, DailyMethod::Mean);
/// assert_eq!(sum.unwrap(), 10.0);
/// ```
pub fn degree_day_sum<T: Float>(
    days: &[[T; 2]],
    base: T,
    kind: DegreeDayKind,
    method: DailyMethod,
) -> Result<T, Error> {
    if days.is_empty() {
        return Err(Error::InvalidInput {
            name: "days",
            reason: "must not be empty",
        });
    }
    let daily: fn(T, T, T) -> Result<T, Error> = match (kind, method) {
        (DegreeDayKind::Heating, DailyMethod::Mean) => hdd_mean,
        (DegreeDayKind::Cooling, DailyMethod::Mean) => cdd_mean,
        (DegreeDayKind::Heating, DailyMethod::MetOffice) => hdd_met_office,
        (DegreeDayKind::Cooling, DailyMethod::MetOffice) => cdd_met_office,
        (DegreeDayKind::Heating, DailyMethod::SingleSine) => hdd_single_sine,
        (DegreeDayKind::Cooling, DailyMethod::SingleSine) => cdd_single_sine,
    };
    let mut acc = T::ZERO;
    for &[t_min, t_max] in days {
        acc = acc + daily(t_min, t_max, base)?;
    }
    finite(acc, "overflow")
}
