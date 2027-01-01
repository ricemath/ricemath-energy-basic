//! The balance-point temperature and the degree-day energy of a building, and the heat loss
//! coefficient from a measured energy.
//!
//! The replay and property tests are in `tests/balance.rs`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn balance_point<T: Float>(t_set: T, gains: T, ua: T) -> Result<T, Error>
//! pub fn degree_day_energy<T: Float>(ua: T, degree_days: T, efficiency: T) -> Result<T, Error>
//! pub fn ua_from_energy<T: Float>(energy: T, degree_days: T, efficiency: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, functions `balance_point`, `degree_day_energy`, `ua_from_energy`.
//! Inputs are checked first, in the order of the arguments, with
//! `crate::error::check(name, v, Rule::Finite | Rule::Positive | Rule::NonNegative)` (and
//! `crate::error::check_day(t_min, t_max)` for a day); a result that is not finite is
//! `Error::NoValue` through `crate::error::finite(v, reason)`. `c(x)` below is
//! `T::from_f64(x)`; `exp`, `exp_m1`, `ln`, `ln_1p`, `sqrt`, `asin`, `pow` (`powf`) and
//! `abs` are the `Float` methods (libm). Keep the operation order: the tolerance factors of
//! the fixture rows were measured for it (`tools/oracle/mirror.py`).
//!
//! `ua` is the heat loss coefficient (for example W/K), `gains` the mean internal and solar
//! gains (W), `t_set` the set temperature. The energy is in the unit of `ua` times one hour
//! times the temperature unit (for example Wh): one degree day is 24 degree hours.
//! Inputs: `balance_point`: `t_set` finite, `gains` finite, `ua` positive.
//! `degree_day_energy`: `ua` and `degree_days` at least 0, `efficiency` positive.
//! `ua_from_energy`: `energy` at least 0, `degree_days` positive, `efficiency` positive.
//!
//! Method:
//!
//! ```text
//! balance_point:     t_set - gains / ua
//! degree_day_energy: c(24) * ua * degree_days / efficiency
//! ua_from_energy:    energy * efficiency / (c(24) * degree_days)
//! ```
//!
//! Property: `ua_from_energy(degree_day_energy(ua, dd, eff), dd, eff)` gives `ua` back.

use crate::error::{Error, Rule, check, finite};
use crate::float::Float;

/// Tells you the outside temperature below which a building needs heat. Use it to choose the base
/// temperature for degree days. You need the wanted indoor temperature, the free heat and the heat
/// loss coefficient.
///
/// Returns the balance-point temperature, `t_set - gains / ua`.
///
/// # Usage
///
/// Use it to find the base temperature for degree days from the set temperature and gains.
/// `t_set`: finite, any temperature unit (the result has the same unit).
/// `gains`: mean internal and solar gains, finite (for example W).
/// `ua`: heat loss coefficient, finite and greater than 0, in the unit of `gains` per degree
/// (for example W/K).
/// Common mistake: `gains` in kW with `ua` in W/K.
///
/// # Errors
///
/// [`Error::InvalidInput`] named `"t_set"` or `"gains"` when it is not finite, and `"ua"`
/// when it is not finite and greater than 0 (the first in argument order).
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::balance_point;
/// fn main() -> Result<(), ricemath_energy_basic::Error> {
///     // Set point 21 degrees C, gains 600 W, 200 W/K: 18 degrees C.
///     assert_eq!(balance_point(21.0_f64, 600.0, 200.0)?, 18.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`degree_day_energy`]: the energy for degree days counted against this base.
/// - [`hdd_met_office`](crate::hdd_met_office): heating degree days of a day against a base.
/// - Background reading: [Balance point temperature](https://en.wikipedia.org/wiki/Balance_point_temperature).
///
/// # References
///
/// - Method: `docs/methods/balance.md#balance_point`.
/// - Kind: derived; no outside source is named.
pub fn balance_point<T: Float>(t_set: T, gains: T, ua: T) -> Result<T, Error> {
    check("t_set", t_set, Rule::Finite)?;
    check("gains", gains, Rule::Finite)?;
    check("ua", ua, Rule::Positive)?;
    finite(
        t_set - gains / ua,
        "balance-point temperature is not finite",
    )
}

/// Tells you how much energy a building needs over a period, when you know its heat loss
/// coefficient and the degree days of the period. Use it to estimate a heating bill.
///
/// Returns degree-day energy, `24 * ua * degree_days / efficiency`.
///
/// # Usage
///
/// Use it to estimate energy from degree days; to find `ua` from a meter use [`ua_from_energy`].
/// `ua`: heat loss coefficient, finite and at least 0 (for example W/K).
/// `degree_days`: finite and at least 0, in the temperature unit of `ua`.
/// `efficiency`: dimensionless, finite and greater than 0; it may exceed 1.
/// The result is in the power unit of `ua` times hours (Wh for W/K and kelvin days).
/// Common mistakes: giving degree hours (the factor 24 is applied here), or efficiency in percent.
///
/// # Errors
///
/// [`Error::InvalidInput`] named `"ua"` or `"degree_days"` when it is not finite and at
/// least 0, and `"efficiency"` when it is not finite and greater than 0 (the first in
/// argument order). [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::degree_day_energy;
/// fn main() -> Result<(), ricemath_energy_basic::Error> {
///     // 200 W/K, 2000 kelvin days, efficiency 0.8: 12 MWh.
///     let wh = degree_day_energy(200.0_f64, 2000.0, 0.8)?;
///     assert!((wh - 12.0e6).abs() < 1e-3);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`ua_from_energy`]: the inverse, `ua` from a measured energy.
/// - [`balance_point`]: the base temperature for the degree days.
/// - [`degree_day_sum`](crate::degree_day_sum): the degree days of many days.
/// - Background reading: [Energy conversion efficiency](https://en.wikipedia.org/wiki/Energy_conversion_efficiency), [Degree day](https://en.wikipedia.org/wiki/Degree_day).
///
/// # References
///
/// - Method: `docs/methods/balance.md#degree_day_energy`.
/// - Kind: derived; no outside source is named.
pub fn degree_day_energy<T: Float>(ua: T, degree_days: T, efficiency: T) -> Result<T, Error> {
    check("ua", ua, Rule::NonNegative)?;
    check("degree_days", degree_days, Rule::NonNegative)?;
    check("efficiency", efficiency, Rule::Positive)?;
    finite(
        T::from_f64(24.0) * ua * degree_days / efficiency,
        "degree-day energy is not finite",
    )
}

/// Tells you the heat loss coefficient of a building, when you know the energy that it used and the
/// degree days of the same period. Use it to learn about a building from its energy meter.
///
/// Returns the heat loss coefficient, `energy * efficiency / (24 * degree_days)`.
///
/// # Usage
///
/// Use it to find `ua` from a metered energy; for the energy from `ua` use [`degree_day_energy`].
/// `energy`: finite and at least 0, power unit times hours (for example Wh).
/// `degree_days`: finite and greater than 0, for the same period as `energy`.
/// `efficiency`: dimensionless, finite and greater than 0; it may exceed 1.
/// Wh and kelvin days give W/K.
/// Common mistakes: energy in kWh when W/K is wanted, or zero degree days.
///
/// # Errors
///
/// [`Error::InvalidInput`] named `"energy"` when it is not finite and at least 0, and
/// `"degree_days"` or `"efficiency"` when it is not finite and greater than 0 (the first in
/// argument order). [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::ua_from_energy;
/// fn main() -> Result<(), ricemath_energy_basic::Error> {
///     // 12 MWh over 2000 kelvin days at efficiency 0.8: 200 W/K.
///     let ua = ua_from_energy(12.0e6_f64, 2000.0, 0.8)?;
///     assert!((ua - 200.0).abs() < 1e-9);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`degree_day_energy`]: the inverse, energy from `ua`.
/// - [`balance_point`]: uses `ua` to find the base temperature.
/// - Background reading: [Heat transfer coefficient](https://en.wikipedia.org/wiki/Heat_transfer_coefficient), [Degree day](https://en.wikipedia.org/wiki/Degree_day).
///
/// # References
///
/// - Method: `docs/methods/balance.md#ua_from_energy`.
/// - Kind: derived; no outside source is named.
pub fn ua_from_energy<T: Float>(energy: T, degree_days: T, efficiency: T) -> Result<T, Error> {
    check("energy", energy, Rule::NonNegative)?;
    check("degree_days", degree_days, Rule::Positive)?;
    check("efficiency", efficiency, Rule::Positive)?;
    finite(
        energy * efficiency / (T::from_f64(24.0) * degree_days),
        "heat loss coefficient is not finite",
    )
}

mod uncertainty;
pub use uncertainty::{
    balance_point_propagate, balance_point_u, degree_day_energy_propagate, degree_day_energy_u,
    ua_from_energy_propagate, ua_from_energy_u,
};

#[rustfmt::skip]
#[path = "generated/balance.rs"]
mod forms;
pub use forms::*;
