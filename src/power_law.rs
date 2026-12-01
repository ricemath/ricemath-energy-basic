//! The power law of a leaky envelope: the stack and wind pressure differences, the flow
//! through the envelope, the leakage area at a reference pressure, and the superposition of
//! the stack and the wind flows.
//!
//! Row: `POWER-LAW-LEAKAGE`. Spec: `spec/power_law.yaml`. Fixture rows:
//! `tests/fixtures/values.tsv` (and the `_f32` twin), functions `stack_pressure`,
//! `wind_pressure`, `power_law_flow`, `leakage_area` and `superpose_flows`.
//!
//! Units are the caller's, one consistent set (for example SI: kg/m^3, m/s^2, m, K, Pa,
//! m^3/s). `height` is measured from the neutral pressure plane and may be negative. `t_in`
//! and `t_out` are absolute temperatures. `cp` is the wind pressure coefficient (any sign).
//! `dp` may be negative: the flow is then negative. `cd` is the discharge coefficient of the
//! leakage area. `b` is the interaction factor of the superposition.
//!
//! Inputs are checked first, in the order of the arguments. Method (the tolerance factors of
//! the fixture rows were measured for this operation order, `tools/oracle/mirror.py`):
//!
//! ```text
//! stack:      rho_out * g * height * ((t_in - t_out) / t_in)
//! wind:       0.5 * rho * cp * (speed * speed)
//! flow:       dp == 0: 0;  else v = c * pow(abs(dp), n);  dp > 0: v, else -v
//! leakage:    c * pow(dp_ref, n) * sqrt(rho / (2 * dp_ref)) / cd
//! superpose:  inv = 1 / n;  inner = pow(q_stack, inv) + pow(q_wind, inv)
//!                 + b * pow(q_stack * q_wind, inv * 0.5)
//!             inner < 0: NoValue;  pow(inner, n)
//! ```

use crate::error::{Error, Rule, check, finite};
use crate::float::Float;

/// Rejects an exponent outside `(0, 1]`.
///
/// A non-finite `n` and `n <= 0` fail [`check`] with [`Rule::Positive`]. A finite `n > 1`
/// is [`Error::InvalidInput`] named `"n"` with the reason
/// `must be greater than 0 and at most 1`.
fn check_n<T: Float>(n: T) -> Result<(), Error> {
    check("n", n, Rule::Positive)?;
    if n > T::ONE {
        Err(Error::InvalidInput {
            name: "n",
            reason: "must be greater than 0 and at most 1",
        })
    } else {
        Ok(())
    }
}

/// The stack pressure difference `rho_out g height (t_in - t_out) / t_in`.
///
/// # Usage
///
/// Use it for the pressure from a temperature difference; for wind use [`wind_pressure`].
/// `rho_out` (outside density), `g`: finite, greater than 0 (for example kg/m^3, m/s^2).
/// `height`: from the neutral pressure plane, finite, may be negative (for example m).
/// `t_in`, `t_out`: absolute temperatures, finite, greater than 0 (for example K).
/// One consistent set; the units above give Pa.
/// Common mistake: temperatures in Celsius instead of kelvin.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first of `"rho_out"`, `"g"`, `"height"`, `"t_in"` and
/// `"t_out"` outside its domain; [`Error::NoValue`] when the pressure overflows.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::stack_pressure;
/// fn main() -> Result<(), ricemath_energy_basic::Error> {
///     // 2.5 m above the neutral plane, 20 K warmer inside: about 2.008 Pa.
///     let dp = stack_pressure(1.2_f64, 9.81, 2.5, 293.15, 273.15)?;
///     assert!((dp - 2.008).abs() < 1e-3);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`wind_pressure`]: the pressure difference from wind.
/// - [`power_law_flow`]: the flow at this pressure difference.
/// - [`superpose_flows`]: joins the stack flow with the wind flow.
pub fn stack_pressure<T: Float>(
    rho_out: T,
    g: T,
    height: T,
    t_in: T,
    t_out: T,
) -> Result<T, Error> {
    check("rho_out", rho_out, Rule::Positive)?;
    check("g", g, Rule::Positive)?;
    check("height", height, Rule::Finite)?;
    check("t_in", t_in, Rule::Positive)?;
    check("t_out", t_out, Rule::Positive)?;
    finite(rho_out * g * height * ((t_in - t_out) / t_in), "overflow")
}

/// The wind pressure difference `rho cp speed^2 / 2`.
///
/// `rho` and `speed` are one consistent set (for example kg/m^3 and m/s; the result is then
/// in Pa). `cp` is dimensionless and may be negative. `rho` is finite and greater than 0,
/// `cp` is finite and `speed` is finite and at least 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first of `"rho"`, `"cp"` and `"speed"` outside its
/// domain; [`Error::NoValue`] when the pressure overflows.
///
/// # Example
///
/// ```
/// // 0.5 * 2 * 1 * 2^2 = 4.
/// assert_eq!(
///     ricemath_energy_basic::power_law::wind_pressure(2.0_f64, 1.0, 2.0).unwrap(),
///     4.0
/// );
/// ```
pub fn wind_pressure<T: Float>(rho: T, cp: T, speed: T) -> Result<T, Error> {
    check("rho", rho, Rule::Positive)?;
    check("cp", cp, Rule::Finite)?;
    check("speed", speed, Rule::NonNegative)?;
    finite(T::HALF * rho * cp * (speed * speed), "overflow")
}

/// The power-law flow `sign(dp) c |dp|^n`.
///
/// `c` and `dp` are one consistent set (for example m^3/s/Pa^n and Pa; the result is then a
/// volume flow in m^3/s). `c` is finite and at least 0, `dp` is finite (it may be negative)
/// and `n` is in `(0, 1]`. `dp == 0` gives 0 without a power.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"c"` when `c` is not finite and at least 0, `"n"` when `n` is
/// not in `(0, 1]` (`n > 1` says `must be greater than 0 and at most 1`), `"dp"` when `dp`
/// is not finite; [`Error::NoValue`] when the flow overflows.
///
/// # Example
///
/// ```
/// assert_eq!(
///     ricemath_energy_basic::power_law::power_law_flow(2.0_f64, 1.0, 3.0).unwrap(),
///     6.0
/// );
/// assert_eq!(
///     ricemath_energy_basic::power_law::power_law_flow(2.0_f64, 1.0, -3.0).unwrap(),
///     -6.0
/// );
/// assert_eq!(
///     ricemath_energy_basic::power_law::power_law_flow(2.0_f64, 1.0, 0.0).unwrap(),
///     0.0
/// );
/// ```
pub fn power_law_flow<T: Float>(c: T, n: T, dp: T) -> Result<T, Error> {
    check("c", c, Rule::NonNegative)?;
    check_n(n)?;
    check("dp", dp, Rule::Finite)?;
    let mag = dp.abs();
    if mag > T::ZERO {
        let v = c * mag.powf(n);
        finite(if dp > T::ZERO { v } else { -v }, "overflow")
    } else {
        Ok(T::ZERO)
    }
}

/// The leakage area `c dp_ref^n sqrt(rho / (2 dp_ref)) / cd` at a reference pressure.
///
/// `c`, `dp_ref` and `rho` are one consistent set (for example m^3/s/Pa^n, Pa and kg/m^3;
/// the result is then an area in m^2). `cd` is the discharge coefficient (1 for an effective
/// leakage area). `c` is finite and at least 0, `n` is in `(0, 1]` and `dp_ref`, `rho` and
/// `cd` are finite and greater than 0.
///
/// With `n = 1/2` and `cd = 1` the area is `c sqrt(rho / 2)`, the orifice that passes
/// `power_law_flow(c, n, dp_ref)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first of `"c"`, `"n"`, `"dp_ref"`, `"rho"` and `"cd"`
/// outside its domain (`n > 1` says `must be greater than 0 and at most 1`);
/// [`Error::NoValue`] when the area overflows.
///
/// # Example
///
/// ```
/// // 2 * 4^0.5 * sqrt(2 / (2 * 4)) / 1 = 2.
/// assert_eq!(
///     ricemath_energy_basic::power_law::leakage_area(2.0_f64, 0.5, 4.0, 2.0, 1.0).unwrap(),
///     2.0
/// );
/// ```
pub fn leakage_area<T: Float>(c: T, n: T, dp_ref: T, rho: T, cd: T) -> Result<T, Error> {
    check("c", c, Rule::NonNegative)?;
    check_n(n)?;
    check("dp_ref", dp_ref, Rule::Positive)?;
    check("rho", rho, Rule::Positive)?;
    check("cd", cd, Rule::Positive)?;
    finite(
        c * dp_ref.powf(n) * (rho / (T::TWO * dp_ref)).sqrt() / cd,
        "overflow",
    )
}

/// The superposition `(q_stack^(1/n) + q_wind^(1/n) + b (q_stack q_wind)^(1/(2n)))^n`.
///
/// `q_stack` and `q_wind` are volume flows in one unit (for example m^3/s); the result is
/// in that unit. Both are finite and at least 0, `n` is in `(0, 1]` and `b` is finite.
/// With `q_wind = 0` the result is `q_stack`. A negative sum inside the power gives no value.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first of `"q_stack"`, `"q_wind"`, `"n"` and `"b"`
/// outside its domain (`n > 1` says `must be greater than 0 and at most 1`);
/// [`Error::NoValue`] when the sum inside the power is negative or the result overflows.
///
/// # Example
///
/// ```
/// // n = 1 and b = 0: the flows add, 3 + 5 = 8.
/// assert_eq!(
///     ricemath_energy_basic::power_law::superpose_flows(3.0_f64, 5.0, 1.0, 0.0).unwrap(),
///     8.0
/// );
/// ```
pub fn superpose_flows<T: Float>(q_stack: T, q_wind: T, n: T, b: T) -> Result<T, Error> {
    check("q_stack", q_stack, Rule::NonNegative)?;
    check("q_wind", q_wind, Rule::NonNegative)?;
    check_n(n)?;
    check("b", b, Rule::Finite)?;
    let inv = T::ONE / n;
    let inner = q_stack.powf(inv) + q_wind.powf(inv) + b * (q_stack * q_wind).powf(inv * T::HALF);
    if inner < T::ZERO {
        Err(Error::NoValue {
            reason: "negative sum",
        })
    } else {
        finite(inner.powf(n), "overflow")
    }
}
