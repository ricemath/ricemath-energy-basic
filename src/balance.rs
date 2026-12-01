//! The balance-point temperature and the degree-day energy of a building, and the heat loss
//! coefficient from a measured energy.
//!
//! Row `BALANCE-POINT-ENERGY`; replay and property tests are in `tests/balance.rs`.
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

/// Returns the balance-point temperature, `t_set - gains / ua`.
///
/// Use one temperature unit for `t_set` and the result. The power unit of `gains`
/// must match that of the heat loss coefficient `ua` (for example W and W/K).
/// `t_set` and `gains` must be finite; `ua` must be finite and positive.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first invalid argument, in argument
/// order, or [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_energy_basic::balance::balance_point;
/// assert_eq!(balance_point(21.0_f64, 300.0, 100.0), Ok(18.0));
/// ```
pub fn balance_point<T: Float>(t_set: T, gains: T, ua: T) -> Result<T, Error> {
    check("t_set", t_set, Rule::Finite)?;
    check("gains", gains, Rule::Finite)?;
    check("ua", ua, Rule::Positive)?;
    finite(
        t_set - gains / ua,
        "balance-point temperature is not finite",
    )
}

/// Returns degree-day energy, `24 * ua * degree_days / efficiency`.
///
/// The temperature unit of the degree days must match that in the heat loss
/// coefficient `ua`. Energy uses the power unit of `ua` times hours (Wh for
/// W/K and kelvin days). `efficiency` is dimensionless and may exceed one.
/// `ua` and `degree_days` must be finite and nonnegative; `efficiency` must be
/// finite and positive.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first invalid argument, in argument
/// order, or [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_energy_basic::balance::degree_day_energy;
/// assert_eq!(degree_day_energy(100.0_f64, 10.0, 0.5), Ok(48000.0));
/// ```
pub fn degree_day_energy<T: Float>(ua: T, degree_days: T, efficiency: T) -> Result<T, Error> {
    check("ua", ua, Rule::NonNegative)?;
    check("degree_days", degree_days, Rule::NonNegative)?;
    check("efficiency", efficiency, Rule::Positive)?;
    finite(
        T::from_f64(24.0) * ua * degree_days / efficiency,
        "degree-day energy is not finite",
    )
}

/// Returns the heat loss coefficient, `energy * efficiency / (24 * degree_days)`.
///
/// Energy must use the desired power unit times hours, and degree days must use
/// the desired temperature unit (Wh and kelvin days give W/K).
/// `efficiency` is dimensionless and may exceed one. `energy` must be finite
/// and nonnegative; `degree_days` and `efficiency` must be finite and positive.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first invalid argument, in argument
/// order, or [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_energy_basic::balance::ua_from_energy;
/// assert_eq!(ua_from_energy(48000.0_f64, 10.0, 0.5), Ok(100.0));
/// ```
pub fn ua_from_energy<T: Float>(energy: T, degree_days: T, efficiency: T) -> Result<T, Error> {
    check("energy", energy, Rule::NonNegative)?;
    check("degree_days", degree_days, Rule::Positive)?;
    check("efficiency", efficiency, Rule::Positive)?;
    finite(
        energy * efficiency / (T::from_f64(24.0) * degree_days),
        "heat loss coefficient is not finite",
    )
}
