//! Whole tasks in one call: the heating energy of a building for a year.
//!
//! One call gives the complete answer in one record, so that nobody must select and join
//! small functions. The functions here only call the public functions of the crate
//! ([`balance_point`], [`hdd_monthly_erbs`], [`degree_day_energy`]); no formula is written twice.
//!
//! The tests are in `tests/whole_task.rs`.

use crate::balance::{balance_point, degree_day_energy, degree_day_energy_u};
use crate::error::{Error, Rule, check, finite};
use crate::float::Float;
use crate::monthly::hdd_monthly_erbs;
use crate::uncertain::{Measured, Uncertain, UncertainError};

/// Days of each month of a year that is not a leap year.
const DAYS: [f64; 12] = [
    31.0, 28.0, 31.0, 30.0, 31.0, 30.0, 31.0, 31.0, 30.0, 31.0, 30.0, 31.0,
];

/// Reason texts that name the month number (January is month 1).
const NOT_FINITE: [&str; 12] = [
    "month 1 must be finite",
    "month 2 must be finite",
    "month 3 must be finite",
    "month 4 must be finite",
    "month 5 must be finite",
    "month 6 must be finite",
    "month 7 must be finite",
    "month 8 must be finite",
    "month 9 must be finite",
    "month 10 must be finite",
    "month 11 must be finite",
    "month 12 must be finite",
];

/// Reason texts that name the month number for a value that must be above 0.
const NOT_POSITIVE: [&str; 12] = [
    "month 1 must be finite and greater than 0",
    "month 2 must be finite and greater than 0",
    "month 3 must be finite and greater than 0",
    "month 4 must be finite and greater than 0",
    "month 5 must be finite and greater than 0",
    "month 6 must be finite and greater than 0",
    "month 7 must be finite and greater than 0",
    "month 8 must be finite and greater than 0",
    "month 9 must be finite and greater than 0",
    "month 10 must be finite and greater than 0",
    "month 11 must be finite and greater than 0",
    "month 12 must be finite and greater than 0",
];

/// The heating of one building for one year.
///
/// All fields are plain numbers; the arrays start with January.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeatingYear<T> {
    /// Base temperature in degC, `balance_point(t_set, gains, ua)`.
    pub base_temperature: T,
    /// Heating degree days of each month in K d.
    pub degree_days: [T; 12],
    /// Heating degree days of the year in K d (the sum of the months).
    pub degree_days_year: T,
    /// Energy that the heating system uses in each month, in kWh.
    pub energy_kwh_months: [T; 12],
    /// Energy that the heating system uses in the year, in kWh.
    pub energy_kwh_year: T,
    /// Heat that the building needs in the year (efficiency 1), in kWh.
    pub heat_kwh_year: T,
    /// Mean heat power over the year in W: `heat_kwh_year * 1000 / hours of the year`.
    pub mean_power_w: T,
}

/// Tells you the heating energy of a building for a whole year, when you know the monthly
/// mean outside temperatures. Use it to get the complete answer in one call.
///
/// Returns a [`HeatingYear`]: the base temperature, the degree days of each month and of
/// the year, the energy of each month and of the year, the heat, and the mean heat power.
///
/// # Usage
///
/// `mean_temperatures`: mean outside temperature of each month in degC, January first, finite.
/// `daily_sigmas`: standard deviation of the daily means in each month in K, finite and above 0.
/// `leap_year`: true gives 29 days in February.
/// `t_set`: wanted indoor temperature in degC, finite.
/// `gains`: mean free heat from sun, people and devices in W, finite and at least 0.
/// `ua`: heat-loss coefficient of the building in W/K, finite and above 0.
/// `efficiency`: a fraction, finite and above 0 (0.9 for a boiler; for a heat pump its mean
/// coefficient of performance, for example 3).
/// The Erbs formula estimates degree days from monthly means; hourly data with
/// [`hdd_hourly`](crate::hdd_hourly) is better. Hot water is not included.
/// Common mistakes: efficiency 90 for 0.9, and `ua` in kW/K.
/// This function has no `_u` form. For a measured `ua` or efficiency, give
/// `degree_days_year` of this record to
/// [`degree_day_energy_u`].
///
/// # Errors
///
/// [`Error::InvalidInput`] named by the argument (`"mean_temperatures"`, `"daily_sigmas"`,
/// `"t_set"`, `"gains"`, `"ua"` or `"efficiency"`, the first in argument order); for the two
/// arrays the reason names the month number. [`Error::NoValue`] when a result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::whole_task::heating_energy_year;
/// fn main() -> Result<(), ricemath_energy_basic::Error> {
///     // Mean 5 degC and sigma 2 K in each month, 150 W/K, no gains, set 20 degC, heat pump 3.
///     let y = heating_energy_year(&[5.0_f64; 12], &[2.0; 12], true, 20.0, 0.0, 150.0, 3.0)?;
///     assert_eq!(y.base_temperature, 20.0);
///     assert!((y.energy_kwh_year - 6602.1487395).abs() < 1e-6 * 6602.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`heating_energy_from_degree_days`]: the same energy when you have the degree days.
/// - [`balance_point`], [`hdd_monthly_erbs`], [`degree_day_energy`]: the parts.
///
/// # References
///
/// - Method: `docs/methods/whole_task.md#heating_energy_year`.
/// - Kind: derived; no outside source is named.
pub fn heating_energy_year<T: Float>(
    mean_temperatures: &[T; 12],
    daily_sigmas: &[T; 12],
    leap_year: bool,
    t_set: T,
    gains: T,
    ua: T,
    efficiency: T,
) -> Result<HeatingYear<T>, Error> {
    for (i, t) in mean_temperatures.iter().enumerate() {
        if !t.is_finite() {
            return Err(Error::InvalidInput {
                name: "mean_temperatures",
                reason: NOT_FINITE
                    .get(i)
                    .copied()
                    .unwrap_or("a month must be finite"),
            });
        }
    }
    for (i, s) in daily_sigmas.iter().enumerate() {
        if !(s.is_finite() && *s > T::ZERO) {
            return Err(Error::InvalidInput {
                name: "daily_sigmas",
                reason: NOT_POSITIVE
                    .get(i)
                    .copied()
                    .unwrap_or("a month must be finite and greater than 0"),
            });
        }
    }
    check("t_set", t_set, Rule::Finite)?;
    check("gains", gains, Rule::NonNegative)?;
    check("ua", ua, Rule::Positive)?;
    check("efficiency", efficiency, Rule::Positive)?;

    let base = balance_point(t_set, gains, ua)?;
    let mut degree_days = [T::ZERO; 12];
    let mut energy_kwh_months = [T::ZERO; 12];
    let mut dd_year = T::ZERO;
    let mut day_count = 0.0_f64;
    let thousand = T::from_f64(1000.0);
    for (i, d) in DAYS.iter().enumerate() {
        let days = if leap_year && i == 1 { 29.0 } else { *d };
        day_count += days;
        let mean = mean_temperatures.get(i).copied().unwrap_or(T::ZERO);
        let sigma = daily_sigmas.get(i).copied().unwrap_or(T::ONE);
        let dd = hdd_monthly_erbs(mean, sigma, base, T::from_f64(days))?;
        let wh = degree_day_energy(ua, dd, efficiency)?;
        if let Some(slot) = degree_days.get_mut(i) {
            *slot = dd;
        }
        if let Some(slot) = energy_kwh_months.get_mut(i) {
            *slot = wh / thousand;
        }
        dd_year = dd_year + dd;
    }
    let energy_kwh_year = degree_day_energy(ua, dd_year, efficiency)? / thousand;
    let heat_kwh_year = degree_day_energy(ua, dd_year, T::ONE)? / thousand;
    let mean_power_w = finite(
        heat_kwh_year * thousand / T::from_f64(day_count * 24.0),
        "mean power is not finite",
    )?;
    Ok(HeatingYear {
        base_temperature: base,
        degree_days,
        degree_days_year: dd_year,
        energy_kwh_months,
        energy_kwh_year,
        heat_kwh_year,
        mean_power_w,
    })
}

/// Tells you the heat and the energy of a year, when you know its degree days already.
///
/// Returns `(heat_kwh, energy_kwh)`: the heat that the building needs (efficiency 1) and
/// the energy that the heating system uses, both in kWh.
///
/// # Usage
///
/// `degree_days_year`: K d, finite and at least 0. `ua`: W/K, finite and at least 0.
/// `efficiency`: a fraction, finite and above 0.
/// Common mistakes: efficiency 90 for 0.9, and `ua` in kW/K.
///
/// # Errors
///
/// [`Error::InvalidInput`] named `"ua"`, `"degree_days_year"` or `"efficiency"` (the order
/// of [`degree_day_energy`]); [`Error::NoValue`] when a result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::whole_task::heating_energy_from_degree_days;
/// fn main() -> Result<(), ricemath_energy_basic::Error> {
///     let (heat, energy) = heating_energy_from_degree_days(2000.0_f64, 200.0, 0.8)?;
///     assert!((heat - 9600.0).abs() < 1e-9 && (energy - 12000.0).abs() < 1e-9);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`heating_energy_year`]: the same from monthly temperatures.
/// - [`heating_energy_from_degree_days_u`]: with measured inputs.
///
/// # References
///
/// - Method: `docs/methods/whole_task.md#heating_energy_from_degree_days`.
/// - Kind: derived; no outside source is named.
pub fn heating_energy_from_degree_days<T: Float>(
    degree_days_year: T,
    ua: T,
    efficiency: T,
) -> Result<(T, T), Error> {
    let thousand = T::from_f64(1000.0);
    let heat = degree_day_energy(ua, degree_days_year, T::ONE).map_err(rename)? / thousand;
    let energy = degree_day_energy(ua, degree_days_year, efficiency).map_err(rename)? / thousand;
    Ok((heat, energy))
}

/// Renames the argument `degree_days` of [`degree_day_energy`] to `degree_days_year`.
fn rename(e: Error) -> Error {
    match e {
        Error::InvalidInput {
            name: "degree_days",
            reason,
        } => Error::InvalidInput {
            name: "degree_days_year",
            reason,
        },
        other => other,
    }
}

/// Tells you the heat and the energy of a year with measured inputs.
///
/// Same as [`heating_energy_from_degree_days`], with a [`Measured`] for each input; it calls
/// [`degree_day_energy_u`]. Returns `(heat_kwh, energy_kwh)` with their standard deviations.
///
/// # Usage
///
/// Units and ranges follow [`heating_energy_from_degree_days`]. The 12-month function has no
/// `_u` form: a measured `ua` or efficiency goes into [`degree_day_energy_u`] with the
/// `degree_days_year` of the plain record.
///
/// # Errors
///
/// The errors of [`degree_day_energy_u`].
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::uncertain::Measured;
/// use ricemath_energy_basic::whole_task::heating_energy_from_degree_days_u;
/// let (heat, energy) = heating_energy_from_degree_days_u(
///     Measured::exact(2000.0_f64), Measured::exact(200.0), Measured::exact(0.8),
/// ).unwrap();
/// assert!((heat.value - 9600.0).abs() < 1e-9 && (energy.value - 12000.0).abs() < 1e-9);
/// ```
///
/// # See also
///
/// - [`heating_energy_from_degree_days`]: the plain call.
///
/// # References
///
/// - Same method as `heating_energy_from_degree_days`.
pub fn heating_energy_from_degree_days_u<T: Float>(
    degree_days_year: Measured<T>,
    ua: Measured<T>,
    efficiency: Measured<T>,
) -> Result<(Uncertain<T>, Uncertain<T>), UncertainError> {
    let thousand = T::from_f64(1000.0);
    let scale = |mut u: Uncertain<T>| {
        u.value = u.value / thousand;
        u.std_dev = u.std_dev / thousand;
        u
    };
    let heat = degree_day_energy_u(ua, degree_days_year, Measured::exact(T::ONE))?;
    let energy = degree_day_energy_u(ua, degree_days_year, efficiency)?;
    Ok((scale(heat), scale(energy)))
}

pub use crate::hand_forms::{HeatingYearU, heating_energy_year_u};

#[rustfmt::skip]
#[path = "generated/whole_task.rs"]
mod forms;
pub use forms::*;
