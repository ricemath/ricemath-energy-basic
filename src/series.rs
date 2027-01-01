//! Degree days from many values: hourly temperatures, and the sum of the daily degree days
//! of many days by a chosen method.
//!
//! The specification is in `spec/series.yaml`. Fixture rows:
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
    bin_slice("temps", temps, Rule::Finite)?;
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

/// Tells you how many heating degree days a list of hourly temperatures gives. Use it when you have
/// measured the temperature every hour. The list can be any length.
///
/// The heating degree days of hourly temperatures, `sum(max(base - t, 0)) / 24`.
///
/// # Usage
///
/// Use measured hourly temperatures for accumulated heating degree days;
/// use [`degree_day_sum`] when only daily minima and maxima are available.
/// `temps` must be nonempty with finite values, and `base` must be finite, all in
/// one temperature unit (for example degrees Celsius). The result is degree days
/// in that unit. Each sample represents one hour; any number of hours is allowed.
/// Do not pass daily means or divide by 24 again.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"temps"` for an empty slice or an element that is not finite,
/// and `"base"` for a base that is not finite; [`Error::NoValue`] when the sum overflows.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::hdd_hourly;
/// // 24 hours at 10 degrees against a base of 18: 8 degree days.
/// assert_eq!(hdd_hourly(&[10.0_f64; 24], 18.0).unwrap(), 8.0);
/// assert_eq!(hdd_hourly(&[20.0_f64; 24], 18.0).unwrap(), 0.0);
/// ```
///
/// # See also
///
/// [`cdd_hourly`] counts cooling; [`degree_day_sum`] uses daily extrema.
/// - Background reading: [Degree day](https://en.wikipedia.org/wiki/Degree_day).
///
/// # References
///
/// - Method: `docs/methods/series.md#hdd_hourly`.
/// - Kind: definition; no outside source is named.
pub fn hdd_hourly<T: Float>(temps: &[T], base: T) -> Result<T, Error> {
    hourly(temps, base, |t, b| b - t)
}

/// Tells you how many cooling degree days a list of hourly temperatures gives. Use it when you have
/// measured the temperature every hour. The list can be any length.
///
/// The cooling degree days of hourly temperatures, `sum(max(t - base, 0)) / 24`.
///
/// # Usage
///
/// Use measured hourly temperatures for accumulated cooling degree days;
/// use [`degree_day_sum`] when only daily minima and maxima are available.
/// `temps` must be nonempty with finite values, and `base` must be finite, all in
/// one temperature unit (for example degrees Celsius). The result is degree days
/// in that unit. Each sample represents one hour; partial days are allowed.
/// Do not pass irregularly spaced samples or divide by 24 again.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"temps"` for an empty slice or a nonfinite
/// sample, or `"base"` for a nonfinite base. [`Error::NoValue`] means the sum overflows.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::cdd_hourly;
/// // 12 hours at 22 degrees against a base of 18: 12 * 4 / 24 = 2 degree days.
/// assert_eq!(cdd_hourly(&[22.0_f64; 12], 18.0).unwrap(), 2.0);
/// ```
///
/// # See also
///
/// [`hdd_hourly`] counts heating; [`degree_day_sum`] uses daily extrema.
/// - Background reading: [Degree day](https://en.wikipedia.org/wiki/Degree_day).
///
/// # References
///
/// - Method: `docs/methods/series.md#cdd_hourly`.
/// - Kind: definition; no outside source is named.
pub fn cdd_hourly<T: Float>(temps: &[T], base: T) -> Result<T, Error> {
    hourly(temps, base, |t, b| t - b)
}

/// Tells you the total degree days of many days, when you know the lowest and the highest
/// temperature of each day. You choose heating or cooling, and you choose the method for one day.
/// Use it for a month or a year of daily data.
///
/// The sum of the daily degree days of many days, `sum(daily(t_min, t_max, base))`.
///
/// # Usage
///
/// Use daily extrema to sum heating or cooling degree days by `kind` and `method`
/// (`Mean`, `MetOffice` or `SingleSine`); use [`hdd_hourly`] or [`cdd_hourly`] for
/// hourly measurements. `days` must be nonempty and hold finite `[t_min, t_max]`
/// pairs with `t_max >= t_min`; `base` must be finite. Use one temperature unit
/// (for example degrees Celsius); the result is degree days in that unit.
/// Do not reverse each pair or pass hourly temperatures as daily extrema.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"days"` for an empty slice. Otherwise the error of the daily
/// function for the first day that fails: a nonfinite `"t_min"`, `"t_max"` or `"base"`,
/// or `"t_max"` below `t_min`. [`Error::NoValue`] means a daily calculation is
/// nonfinite or the accumulated sum overflows.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::degree_day_sum;
/// use ricemath_energy_basic::{DailyMethod, DegreeDayKind};
/// // The daily means are 5 and 15 against a base of 15: 10 + 0 degree days.
/// let days = [[0.0_f64, 10.0], [10.0, 20.0]];
/// let sum = degree_day_sum(&days, 15.0, DegreeDayKind::Heating, DailyMethod::Mean);
/// assert_eq!(sum.unwrap(), 10.0);
/// ```
///
/// # See also
///
/// [`hdd_hourly`] and [`cdd_hourly`] use hourly data;
/// [`hdd_single_sine`] and [`cdd_single_sine`] estimate one day with a sine.
/// - Background reading: [Degree day](https://en.wikipedia.org/wiki/Degree_day).
///
/// # References
///
/// - Method: `docs/methods/series.md#degree_day_sum`.
/// - Kind: definition; no outside source is named.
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

/// Checks a nonempty bin slice in element order.
fn bin_slice<T: Float>(name: &'static str, values: &[T], rule: Rule) -> Result<(), Error> {
    if values.is_empty() {
        return Err(Error::InvalidInput {
            name,
            reason: "must not be empty",
        });
    }
    values.iter().try_for_each(|&v| check(name, v, rule))
}
/// Checks paired bin temperatures and durations before any arithmetic.
fn bin_inputs<T: Float>(bin_temps: &[T], hours: &[T]) -> Result<(), Error> {
    bin_slice("bin_temps", bin_temps, Rule::Finite)?;
    bin_slice("hours", hours, Rule::NonNegative)?;
    if bin_temps.len() != hours.len() {
        return Err(Error::InvalidInput {
            name: "hours",
            reason: "must match bin_temps length",
        });
    }
    Ok(())
}
/// Adds hourly sample counts to temperature bins.
/// # Usage
/// Nonempty hourly samples increment `[lowest+j*width, lowest+(j+1)*width)` in `T`;
/// clamp outliers to endpoint bins and retain existing finite, nonnegative counts.
/// # Errors
/// [`Error::InvalidInput`]: nonfinite temperatures/lowest, nonpositive width, or invalid hours.
/// [`Error::NoValue`] means an interior edge overflows. Errors leave `hours` unchanged.
/// # Examples
/// ```
/// use ricemath_energy_basic::series::temperature_bins;
/// let mut hours = [0.0_f64; 2];
/// temperature_bins(&[-1.0, 1.0, 9.0], 0.0, 1.0, &mut hours).unwrap();
/// assert_eq!(hours, [1.0, 2.0]);
/// ```
/// # See also
/// [`degree_days_from_bins`] and [`bin_energy`] use representative bin temperatures.
///
/// # References
///
/// - Method: `docs/methods/series.md#temperature_bins`.
/// - Kind: definition; no outside source is named.
pub fn temperature_bins<T: Float>(
    temps: &[T],
    lowest: T,
    width: T,
    hours: &mut [T],
) -> Result<(), Error> {
    bin_slice("temps", temps, Rule::Finite)?;
    check("lowest", lowest, Rule::Finite)?;
    check("width", width, Rule::Positive)?;
    bin_slice("hours", hours, Rule::NonNegative)?;
    let mut j = T::ONE;
    for _ in hours.iter().skip(1) {
        finite(lowest + j * width, "overflow")?;
        j = j + T::ONE;
    }
    let last = hours.len() - 1;
    let mut j = T::ZERO;
    for (index, count) in hours.iter_mut().enumerate() {
        let lower = lowest + j * width;
        j = j + T::ONE;
        let upper = lowest + j * width;
        for &t in temps {
            if (index == 0 || t >= lower) && (index == last || t < upper) {
                *count = *count + T::ONE;
            }
        }
    }
    Ok(())
}
/// Degree days from representative bin temperatures and hours.
/// # Usage
/// Matching nonempty slices: finite temperatures/base and finite nonnegative hours.
/// Sum `hours*max(base-t,0)` left to right in `T`, uncompensated, then /24; cooling reverses `d`.
/// # Errors
/// [`Error::InvalidInput`] names the first invalid argument; [`Error::NoValue`] means overflow.
/// # Examples
/// ```
/// use ricemath_energy_basic::{series::degree_days_from_bins, DegreeDayKind};
/// assert_eq!(degree_days_from_bins(&[10.0_f64], &[24.0], 18.0, DegreeDayKind::Heating), Ok(8.0));
/// ```
/// # See also
/// [`temperature_bins`], [`hdd_hourly`] and [`bin_energy`].
///
/// # References
///
/// - Method: `docs/methods/series.md#degree_days_from_bins`.
/// - Kind: definition; no outside source is named.
pub fn degree_days_from_bins<T: Float>(
    bin_temps: &[T],
    hours: &[T],
    base: T,
    kind: DegreeDayKind,
) -> Result<T, Error> {
    bin_inputs(bin_temps, hours)?;
    check("base", base, Rule::Finite)?;
    let mut sum = T::ZERO;
    for (&t, &h) in bin_temps.iter().zip(hours) {
        let d = match kind {
            DegreeDayKind::Heating => base - t,
            DegreeDayKind::Cooling => t - base,
        };
        if d > T::ZERO {
            sum = sum + h * d;
        }
    }
    finite(sum / T::from_f64(24.0), "overflow")
}
/// Heating energy from temperature bins, `sum(hours * ua * max(balance - t, 0) / efficiency)`.
/// # Usage
/// Matching nonempty slices: finite temperatures/balance, nonnegative finite hours/`ua`,
/// positive finite efficiency. Use consistent units; sum left to right in `T`, uncompensated.
/// # Errors
/// [`Error::InvalidInput`] names the first invalid argument; [`Error::NoValue`] means overflow.
/// # Examples
/// ```
/// use ricemath_energy_basic::series::bin_energy;
/// assert_eq!(bin_energy(&[10.0_f64], &[24.0], 2.0, 18.0, 0.5), Ok(768.0));
/// ```
/// # See also
/// [`degree_days_from_bins`] and [`temperature_bins`].
///
/// # References
///
/// - Method: `docs/methods/series.md#bin_energy`.
/// - Kind: derived; no outside source is named.
pub fn bin_energy<T: Float>(
    bin_temps: &[T],
    hours: &[T],
    ua: T,
    balance: T,
    efficiency: T,
) -> Result<T, Error> {
    bin_inputs(bin_temps, hours)?;
    check("ua", ua, Rule::NonNegative)?;
    check("balance", balance, Rule::Finite)?;
    check("efficiency", efficiency, Rule::Positive)?;
    let sum = bin_temps
        .iter()
        .zip(hours)
        .filter(|(t, _)| balance > **t)
        .fold(T::ZERO, |sum, (&t, &h)| {
            sum + h * ua * (balance - t) / efficiency
        });
    finite(sum, "overflow")
}

#[rustfmt::skip]
#[path = "generated/series.rs"]
mod forms;
pub use forms::*;
