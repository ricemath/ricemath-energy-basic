//! Air infiltration of a building: the Sherman-Grimsrud model (the basic model with an
//! effective leakage area), the enhanced model (flow coefficient and exponent), and the air
//! changes per hour.
//!
//! Row `INFILTRATION-MODELS`; replay and property tests are in `tests/infiltration.rs`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn sherman_grimsrud_flow<T: Float>(ela: T, dt: T, wind: T, c_stack: T, c_wind: T) -> Result<T, Error>
//! pub fn enhanced_flow<T: Float>(c: T, n: T, dt: T, wind: T, c_stack: T, c_wind: T, shelter: T) -> Result<T, Error>
//! pub fn air_changes_per_hour<T: Float>(flow: T, volume: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, functions `sherman_grimsrud_flow`, `enhanced_flow`, `air_changes_per_hour`.
//! Inputs are checked first, in the order of the arguments, with
//! `crate::error::check(name, v, Rule::Finite | Rule::Positive | Rule::NonNegative)` (and
//! `crate::error::check_day(t_min, t_max)` for a day); a result that is not finite is
//! `Error::NoValue` through `crate::error::finite(v, reason)`. `c(x)` below is
//! `T::from_f64(x)`; `exp`, `exp_m1`, `ln`, `ln_1p`, `sqrt`, `asin`, `pow` (`powf`) and
//! `abs` are the `Float` methods (libm). Keep the operation order: the tolerance factors of
//! the fixture rows were measured for it (`tools/oracle/mirror.py`).
//!
//! The stack coefficient `c_stack`, the wind coefficient `c_wind` and the shelter factor are
//! caller inputs (the tables of a handbook are not in this crate, owner decision D13). The
//! units must agree with those of the coefficients (for example `ela` in cm^2, `dt` in K,
//! `wind` in m/s and the flow in L/s with the coefficients of the same tables). `dt` is the
//! indoor-outdoor temperature difference (its sign does not matter). `flow` in
//! `air_changes_per_hour` is a volume per second; the result is per hour (`3600 flow / volume`).
//! Inputs: `sherman_grimsrud_flow`: `ela` at least 0, `dt` finite, `wind`, `c_stack`,
//! `c_wind` at least 0. `enhanced_flow`: `c` at least 0; `n` finite with `0 < n <= 1`, else
//! `InvalidInput { name: "n", reason: "must be greater than 0 and at most 1" }`; `dt` finite;
//! `wind`, `c_stack`, `c_wind`, `shelter` at least 0. `air_changes_per_hour`: `flow` at least
//! 0, `volume` positive.
//!
//! Method:
//!
//! ```text
//! sherman_grimsrud: ela * sqrt(c_stack * abs(dt) + c_wind * (wind * wind))
//! enhanced:         qs = c * c_stack * pow(abs(dt), n);  qw = c * c_wind * pow(shelter * wind, c(2) * n)
//!                   sqrt(qs * qs + qw * qw)
//! air_changes:      c(3600) * flow / volume
//! ```
//!
//! Property: with `n = 0.5` and `c_wind = 0`, the enhanced flow is `c * c_stack * sqrt(|dt|)`.

use crate::error::{Error, Rule, check, finite};
use crate::float::Float;

/// Returns the Sherman-Grimsrud flow, `ela * sqrt(c_stack * |dt| + c_wind * wind²)`.
///
/// # Usage
///
/// Use it when you have an effective leakage area; with `c` and `n` use [`enhanced_flow`].
/// `ela`: leakage area, at least 0. `dt`: indoor-outdoor temperature difference, either sign.
/// `wind`: wind speed, at least 0. `c_stack`, `c_wind`: your coefficients, at least 0.
/// All finite. The units must agree with the coefficients (for example cm^2, K, m/s and L/s).
/// Common mistakes: coefficients of one unit set with `ela` in another, or passing the two
/// temperatures instead of their difference.
///
/// # Errors
///
/// [`Error::InvalidInput`] named `"dt"` when it is not finite, and `"ela"`, `"wind"`,
/// `"c_stack"` or `"c_wind"` when it is not finite and at least 0 (the first in argument
/// order). [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::sherman_grimsrud_flow;
/// fn main() -> Result<(), ricemath_energy_basic::Error> {
///     // Illustrative coefficients of 1: 100 * sqrt(16 + 3^2) = 500.
///     assert_eq!(sherman_grimsrud_flow(100.0_f64, -16.0, 3.0, 1.0, 1.0)?, 500.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`enhanced_flow`]: from a flow coefficient and exponent, with shelter.
/// - [`air_changes_per_hour`]: the flow as air changes of a volume.
/// - [`leakage_area`](crate::leakage_area): the leakage area from `c` and `n`.
pub fn sherman_grimsrud_flow<T: Float>(
    ela: T,
    dt: T,
    wind: T,
    c_stack: T,
    c_wind: T,
) -> Result<T, Error> {
    check("ela", ela, Rule::NonNegative)?;
    check("dt", dt, Rule::Finite)?;
    check("wind", wind, Rule::NonNegative)?;
    check("c_stack", c_stack, Rule::NonNegative)?;
    check("c_wind", c_wind, Rule::NonNegative)?;
    finite(
        ela * (c_stack * dt.abs() + c_wind * (wind * wind)).sqrt(),
        "Sherman-Grimsrud flow is not finite",
    )
}

/// Returns the enhanced flow, `sqrt(qs² + qw²)`, where
/// `qs = c * c_stack * |dt|^n` and `qw = c * c_wind * (shelter * wind)^(2n)`.
///
/// Use temperature and wind units consistent with the caller's flow coefficient
/// `c`, stack coefficient `c_stack`, and wind coefficient `c_wind`. The shelter
/// factor and exponent are dimensionless. All inputs must be finite; `dt` may
/// have either sign, `n` must satisfy `0 < n <= 1`, and the others must be
/// nonnegative.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first invalid argument in argument
/// order, or [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_energy_basic::infiltration::enhanced_flow;
/// assert_eq!(enhanced_flow(2.0_f64, 1.0, -3.0, 0.0, 1.0, 0.0, 1.0), Ok(6.0));
/// ```
pub fn enhanced_flow<T: Float>(
    c: T,
    n: T,
    dt: T,
    wind: T,
    c_stack: T,
    c_wind: T,
    shelter: T,
) -> Result<T, Error> {
    check("c", c, Rule::NonNegative)?;
    check_exponent(n)?;
    check("dt", dt, Rule::Finite)?;
    check("wind", wind, Rule::NonNegative)?;
    check("c_stack", c_stack, Rule::NonNegative)?;
    check("c_wind", c_wind, Rule::NonNegative)?;
    check("shelter", shelter, Rule::NonNegative)?;
    let qs = c * c_stack * dt.abs().powf(n);
    let qw = c * c_wind * (shelter * wind).powf(T::from_f64(2.0) * n);
    finite((qs * qs + qw * qw).sqrt(), "enhanced flow is not finite")
}

fn check_exponent<T: Float>(n: T) -> Result<(), Error> {
    check("n", n, Rule::Positive)?;
    if n > T::ONE {
        return Err(Error::InvalidInput {
            name: "n",
            reason: "must be greater than 0 and at most 1",
        });
    }
    Ok(())
}

/// Returns air changes per hour, `3600 * flow / volume`.
///
/// `flow` must be a volume per second in the same volume unit as `volume`
/// (for example m³/s and m³). Both inputs must be finite; `flow` must be
/// nonnegative and `volume` must be positive.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first invalid argument in argument
/// order, or [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_energy_basic::infiltration::air_changes_per_hour;
/// assert_eq!(air_changes_per_hour(0.5_f64, 900.0), Ok(2.0));
/// ```
pub fn air_changes_per_hour<T: Float>(flow: T, volume: T) -> Result<T, Error> {
    check("flow", flow, Rule::NonNegative)?;
    check("volume", volume, Rule::Positive)?;
    finite(
        T::from_f64(3600.0) * flow / volume,
        "air changes per hour is not finite",
    )
}
