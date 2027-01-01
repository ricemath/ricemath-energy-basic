//! The power law of a leaky envelope: the stack and wind pressure differences, the flow
//! through the envelope, the leakage area at a reference pressure, and the superposition of
//! the stack and the wind flows.
//!
//! The specification is in `spec/power_law.yaml`. Fixture rows:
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
//!
//! Wind profiles are also provided for transferring measured speed to another height.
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

/// Tells you the pressure that warm air makes when it rises in a building. Use it when you want to
/// know what pushes air through the gaps on a cold day.
///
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
/// - Background reading: [Stack effect](https://en.wikipedia.org/wiki/Stack_effect), [Pressure](https://en.wikipedia.org/wiki/Pressure).
///
/// # References
///
/// - Method: `docs/methods/power_law.md#stack_pressure`.
/// - Kind: derived; no outside source is named.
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

/// Tells you the pressure that wind puts on a wall. Use it when you want to know what pushes air
/// through the gaps on a windy day.
///
/// The wind pressure difference `rho cp speed^2 / 2`.
///
/// # Usage
///
/// Use it for the pressure from wind; for a temperature difference use [`stack_pressure`].
/// `rho`: air density, finite, greater than 0. `speed`: finite, at least 0.
/// `cp`: wind pressure coefficient, dimensionless, finite, any sign (your input).
/// kg/m^3 and m/s give Pa.
/// Common mistake: a wind speed in km/h.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first of `"rho"`, `"cp"` and `"speed"` outside its
/// domain; [`Error::NoValue`] when the pressure overflows.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::wind_pressure;
/// fn main() -> Result<(), ricemath_energy_basic::Error> {
///     // 0.5 * 1.2 * 0.5 * 4^2 = 4.8 Pa.
///     let dp = wind_pressure(1.2_f64, 0.5, 4.0)?;
///     assert!((dp - 4.8).abs() < 1e-12);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`stack_pressure`]: the pressure difference from temperature.
/// - [`power_law_flow`]: the flow at this pressure difference.
/// - [`superpose_flows`]: joins the wind flow with the stack flow.
/// - Background reading: [Dynamic pressure](https://en.wikipedia.org/wiki/Dynamic_pressure).
///
/// # References
///
/// - Method: `docs/methods/power_law.md#wind_pressure`.
/// - Kind: definition; no outside source is named.
pub fn wind_pressure<T: Float>(rho: T, cp: T, speed: T) -> Result<T, Error> {
    check("rho", rho, Rule::Positive)?;
    check("cp", cp, Rule::Finite)?;
    check("speed", speed, Rule::NonNegative)?;
    finite(T::HALF * rho * cp * (speed * speed), "overflow")
}

/// Wind speed at height `z` using the power law `speed_ref (z / z_ref)^alpha`.
///
/// # Usage
///
/// Use caller-supplied reference speed, reference height, target height and exponent.
/// Speeds are non-negative, heights positive, and `alpha` non-negative.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument; [`Error::NoValue`] means overflow.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::power_law::wind_speed_power_law;
/// assert_eq!(wind_speed_power_law(4.0_f64, 10.0, 10.0, 0.2).unwrap(), 4.0);
/// ```
///
/// # See also
///
/// [`wind_speed_log_law`], [`wind_speed_site`].
///
/// # References
///
/// - Method: `docs/methods/power_law.md#wind_speed_power_law`.
/// - Kind: definition; no outside source is named.
pub fn wind_speed_power_law<T: Float>(speed_ref: T, z_ref: T, z: T, alpha: T) -> Result<T, Error> {
    check("speed_ref", speed_ref, Rule::NonNegative)?;
    check("z_ref", z_ref, Rule::Positive)?;
    check("z", z, Rule::Positive)?;
    check("alpha", alpha, Rule::NonNegative)?;
    finite(speed_ref * (z / z_ref).powf(alpha), "overflow")
}

/// Wind speed at height `z` using the logarithmic profile.
///
/// # Usage
///
/// `z` and `z_ref` must both exceed the caller-supplied roughness length `z0`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument; [`Error::NoValue`] means overflow.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::power_law::wind_speed_log_law;
/// assert_eq!(wind_speed_log_law(3.0_f64, 10.0, 10.0, 0.1).unwrap(), 3.0);
/// ```
///
/// # See also
///
/// [`wind_speed_power_law`], [`wind_speed_site`].
///
/// # References
///
/// - Method: `docs/methods/power_law.md#wind_speed_log_law`.
/// - Kind: definition; no outside source is named.
pub fn wind_speed_log_law<T: Float>(speed_ref: T, z_ref: T, z: T, z0: T) -> Result<T, Error> {
    check("speed_ref", speed_ref, Rule::NonNegative)?;
    check("z_ref", z_ref, Rule::Positive)?;
    check("z", z, Rule::Positive)?;
    check("z0", z0, Rule::Positive)?;
    if z0 >= z || z0 >= z_ref {
        return Err(Error::InvalidInput {
            name: "z0",
            reason: "must be below z and z_ref",
        });
    }
    finite(speed_ref * (z / z0).ln() / (z_ref / z0).ln(), "overflow")
}

/// Transfer a met-station wind speed to a site using two power-law profiles.
///
/// # Usage
///
/// Heights and displacement heights are positive; exponents and speed are non-negative.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument; [`Error::NoValue`] means overflow.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::power_law::wind_speed_site;
/// let speed = wind_speed_site(5.0_f64, 10.0, 0.2, 2.0, 10.0, 0.2, 2.0).unwrap();
/// assert!((speed - 5.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`wind_speed_power_law`], [`wind_speed_log_law`].
///
/// # References
///
/// - Method: `docs/methods/power_law.md#wind_speed_site`.
/// - Kind: derived; no outside source is named.
pub fn wind_speed_site<T: Float>(
    speed_met: T,
    z_met: T,
    alpha_met: T,
    delta_met: T,
    z: T,
    alpha: T,
    delta: T,
) -> Result<T, Error> {
    check("speed_met", speed_met, Rule::NonNegative)?;
    check("z_met", z_met, Rule::Positive)?;
    check("alpha_met", alpha_met, Rule::NonNegative)?;
    check("delta_met", delta_met, Rule::Positive)?;
    check("z", z, Rule::Positive)?;
    check("alpha", alpha, Rule::NonNegative)?;
    check("delta", delta, Rule::Positive)?;
    finite(
        speed_met * (delta_met / z_met).powf(alpha_met) * (z / delta).powf(alpha),
        "overflow",
    )
}

/// Wind pressure at height `z` using the power-law speed profile.
///
/// # Usage
///
/// Uses [`wind_speed_power_law`] and [`wind_pressure`] with caller-supplied air density and coefficient.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument; [`Error::NoValue`] means overflow.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::power_law::wind_pressure_at_height;
/// assert_eq!(wind_pressure_at_height(1.0_f64, 0.5, 4.0, 10.0, 10.0, 0.2).unwrap(), 4.0);
/// ```
///
/// # See also
///
/// [`wind_pressure`], [`wind_speed_power_law`].
///
/// # References
///
/// - Method: `docs/methods/power_law.md#wind_pressure_at_height`.
/// - Kind: derived; no outside source is named.
pub fn wind_pressure_at_height<T: Float>(
    rho: T,
    cp: T,
    speed_ref: T,
    z_ref: T,
    z: T,
    alpha: T,
) -> Result<T, Error> {
    check("rho", rho, Rule::Positive)?;
    check("cp", cp, Rule::Finite)?;
    check("speed_ref", speed_ref, Rule::NonNegative)?;
    check("z_ref", z_ref, Rule::Positive)?;
    check("z", z, Rule::Positive)?;
    check("alpha", alpha, Rule::NonNegative)?;
    let speed = wind_speed_power_law(speed_ref, z_ref, z, alpha)?;
    finite(T::HALF * rho * cp * (speed * speed), "overflow")
}

/// Tells you how much air flows through the leaks of a building at a given pressure difference. You
/// need the coefficient and the exponent of the building. Use it after a blower-door fit.
///
/// The power-law flow `sign(dp) c |dp|^n`.
///
/// # Usage
///
/// Use it for the flow at a pressure difference; to get `c` and `n` use [`power_law_fit`](crate::power_law_fit).
/// `c`: flow coefficient, finite, at least 0 (for example m^3/s/Pa^n).
/// `n`: exponent in `(0, 1]`. `dp`: pressure difference, finite, may be negative (for example Pa).
/// A negative `dp` gives a negative flow; `dp == 0` gives 0.
/// Common mistakes: swapping `n` and `dp`, or `c` fitted in other units than `dp`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"c"` when `c` is not finite and at least 0, `"n"` when `n` is
/// not in `(0, 1]` (`n > 1` says `must be greater than 0 and at most 1`), `"dp"` when `dp`
/// is not finite; [`Error::NoValue`] when the flow overflows.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::power_law_flow;
/// fn main() -> Result<(), ricemath_energy_basic::Error> {
///     // 0.02 * 25^0.5 = 0.1, with the sign of dp.
///     let q = power_law_flow(0.02_f64, 0.5, -25.0)?;
///     assert!((q + 0.1).abs() < 1e-12);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`power_law_fit`](crate::power_law_fit): the reverse step, `c` and `n` from test points.
/// - [`leakage_area`]: the same law as an area at a reference pressure.
/// - [`stack_pressure`]: a pressure difference from temperature.
/// - [`wind_pressure`]: a pressure difference from wind.
/// - Background reading: [Power law](https://en.wikipedia.org/wiki/Power_law), [Blower door](https://en.wikipedia.org/wiki/Blower_door).
///
/// # References
///
/// - Method: `docs/methods/power_law.md#power_law_flow`.
/// - Kind: definition; no outside source is named.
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

/// Tells you the size of one hole that leaks as much air as all the gaps of a building, when you
/// know the coefficient and exponent of the building. Use it to state the leakage of a building as
/// one area.
///
/// The leakage area `c dp_ref^n sqrt(rho / (2 dp_ref)) / cd` at a reference pressure.
///
/// With `n = 1/2` and `cd = 1` the area is `c sqrt(rho / 2)`, the orifice that passes
/// `power_law_flow(c, n, dp_ref)`.
///
/// # Usage
///
/// Use it to state leakage as an area; for the flow itself use [`power_law_flow`].
/// `c`: finite, at least 0 (for example m^3/s/Pa^n). `n`: in `(0, 1]`.
/// `dp_ref` (reference pressure), `rho` (density): finite, greater than 0 (Pa, kg/m^3).
/// `cd`: discharge coefficient, finite, greater than 0 (1 for an effective leakage area).
/// The units above give m^2.
/// Common mistake: an area in m^2 passed where coefficients expect cm^2.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first of `"c"`, `"n"`, `"dp_ref"`, `"rho"` and `"cd"`
/// outside its domain (`n > 1` says `must be greater than 0 and at most 1`);
/// [`Error::NoValue`] when the area overflows.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::leakage_area;
/// fn main() -> Result<(), ricemath_energy_basic::Error> {
///     // 0.01 * 4^0.5 * sqrt(1.2 / 8) m^2.
///     let area = leakage_area(0.01_f64, 0.5, 4.0, 1.2, 1.0)?;
///     assert!((area - 0.02 * 0.15_f64.sqrt()).abs() < 1e-12);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`power_law_flow`]: the flow that the area stands for.
/// - [`power_law_fit`](crate::power_law_fit): `c` and `n` from test points.
/// - [`sherman_grimsrud_flow`](crate::sherman_grimsrud_flow): infiltration from a leakage area.
/// - Background reading: [Discharge coefficient](https://en.wikipedia.org/wiki/Discharge_coefficient), [Blower door](https://en.wikipedia.org/wiki/Blower_door).
///
/// # References
///
/// - Method: `docs/methods/power_law.md#leakage_area`.
/// - Kind: derived; no outside source is named.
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

/// Tells you the total air flow when the stack effect and the wind work together. Use it when you
/// know the flow that each one makes alone.
///
/// The superposition `(q_stack^(1/n) + q_wind^(1/n) + b (q_stack q_wind)^(1/(2n)))^n`.
///
/// With `q_wind = 0` the result is `q_stack`. A negative sum inside the power gives no value.
///
/// # Usage
///
/// Use it to join a stack flow and a wind flow; [`enhanced_flow`](crate::enhanced_flow) does both in one model.
/// `q_stack`, `q_wind`: finite, at least 0, in one unit (the result has that unit).
/// `n`: flow exponent in `(0, 1]`. `b`: interaction factor, finite (your input).
/// Common mistakes: signed flows from a negative `dp`, or flows in different units.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first of `"q_stack"`, `"q_wind"`, `"n"` and `"b"`
/// outside its domain (`n > 1` says `must be greater than 0 and at most 1`);
/// [`Error::NoValue`] when the sum inside the power is negative or the result overflows.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::superpose_flows;
/// fn main() -> Result<(), ricemath_energy_basic::Error> {
///     // n = 0.5 and b = 0: sqrt(0.03^2 + 0.04^2) = 0.05.
///     let q = superpose_flows(0.03_f64, 0.04, 0.5, 0.0)?;
///     assert!((q - 0.05).abs() < 1e-12);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`power_law_flow`]: each of the two flows from its pressure difference.
/// - [`stack_pressure`]: the pressure behind the stack flow.
/// - [`wind_pressure`]: the pressure behind the wind flow.
/// - [`enhanced_flow`](crate::enhanced_flow): stack and wind joined in quadrature.
/// - Background reading: [Stack effect](https://en.wikipedia.org/wiki/Stack_effect), [Infiltration](https://en.wikipedia.org/wiki/Infiltration_(HVAC)).
///
/// # References
///
/// - Method: `docs/methods/power_law.md#superpose_flows`.
/// - Walker, I. S.; Wilson, D. J. (1998), Field Validation of Algebraic Equations for Stack and Wind Driven Air Infiltration Calculations (not read; the formula is not yet traced to this work).
/// - Open gap: the named work was not read; the formula is not traced to it.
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

/// Neutral pressure height for a single zone with openings `[z, c, n]`.
///
/// # Usage
/// Finite heights, non-negative coefficients, `0<n<=1`; density, gravity and absolute
/// temperatures positive and finite. Volume balance uses one density. Bisect
/// `[min z, max z]` until width <= `4 EPSILON (|min z|+|max z|)` or 200 steps; midpoint.
///
/// # Errors
/// [`Error::InvalidInput`] names empty `"leaks"` or invalid `"z"`, `"c"`, `"n"`,
/// `"rho_out"`, `"g"`, `"t_in"`, `"t_out"` in argument order.
/// [`Error::NoValue`] means equal temperatures, equal heights, no active leak or overflow.
///
/// # Examples
/// ```
/// use ricemath_energy_basic::power_law::neutral_level;
/// let leaks = [[0.0_f64, 0.02, 0.5], [4.0, 0.02, 0.5]];
/// let h = neutral_level(&leaks, 1.2, 9.81, 300.0, 280.0).unwrap();
/// assert!((h - 2.0).abs() < 1e-13);
/// ```
///
/// # See also
/// [`stack_flows`], [`stack_pressure`], [`power_law_flow`].
///
/// # References
///
/// - Method: `docs/methods/power_law.md#neutral_level`.
/// - Kind: derived; no outside source is named.
pub fn neutral_level<T: Float>(
    leaks: &[[T; 3]],
    rho_out: T,
    g: T,
    t_in: T,
    t_out: T,
) -> Result<T, Error> {
    let (mut lo, mut hi) = neutral_inputs(leaks, [rho_out, g, t_in, t_out])?;
    if t_in == t_out || lo == hi || !leaks.iter().any(|v| v[1] > T::ZERO) {
        return Err(Error::NoValue {
            reason: "no unique neutral level",
        });
    }
    let factor = T::from_f64(4.0) * T::EPSILON;
    let tolerance = factor * lo.abs() + factor * hi.abs();
    for _ in 0..200 {
        if hi - lo <= tolerance {
            break;
        }
        let mid = T::HALF * lo + T::HALF * hi;
        let mut sum = T::ZERO;
        for &[z, c, n] in leaks {
            let dp = stack_pressure(rho_out, g, finite(z - mid, "overflow")?, t_in, t_out)?;
            sum = finite(sum + power_law_flow(c, n, dp)?, "overflow")?;
        }
        if (sum > T::ZERO) == (t_in > t_out) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    finite(T::HALF * lo + T::HALF * hi, "overflow")
}

fn neutral_inputs<T: Float>(leaks: &[[T; 3]], p: [T; 4]) -> Result<(T, T), Error> {
    let first = leaks.first().ok_or(Error::InvalidInput {
        name: "leaks",
        reason: "must not be empty",
    })?;
    let (mut lo, mut hi) = (first[0], first[0]);
    for &[z, c, n] in leaks {
        check("z", z, Rule::Finite)?;
        check("c", c, Rule::NonNegative)?;
        check_n(n)?;
        lo = if z < lo { z } else { lo };
        hi = if z > hi { z } else { hi };
    }
    for (name, value) in ["rho_out", "g", "t_in", "t_out"].into_iter().zip(p) {
        check(name, value, Rule::Positive)?;
    }
    Ok((lo, hi))
}

/// Per-opening stack flows, outward positive, and total inflow (positive magnitude).
///
/// # Usage
/// Inputs follow [`neutral_level`]. Writes the first `leaks.len()` entries of `out`.
/// Uses one-density volume balance. On arithmetic failure, some entries may be written.
///
/// # Errors
/// Errors from [`neutral_level`]; [`Error::InvalidInput`] named `"out"` for a short
/// buffer. Inputs are validated before solving; [`Error::NoValue`] also covers flow overflow.
///
/// # Examples
/// ```
/// use ricemath_energy_basic::power_law::stack_flows;
/// let mut out = [0.0_f64; 2];
/// let inflow = stack_flows(&[[0.0, 0.02, 0.5], [4.0, 0.02, 0.5]],
///                         1.2, 9.81, 300.0, 280.0, &mut out).unwrap();
/// assert!(inflow > 0.0 && out[0] < 0.0 && out[1] > 0.0);
/// ```
///
/// # See also
/// [`neutral_level`], [`power_law_flow`].
///
/// # References
///
/// - Method: `docs/methods/power_law.md#stack_flows`.
/// - Kind: derived; no outside source is named.
pub fn stack_flows<T: Float>(
    leaks: &[[T; 3]],
    rho_out: T,
    g: T,
    t_in: T,
    t_out: T,
    out: &mut [T],
) -> Result<T, Error> {
    neutral_inputs(leaks, [rho_out, g, t_in, t_out])?;
    if out.len() < leaks.len() {
        return Err(Error::InvalidInput {
            name: "out",
            reason: "must hold every opening",
        });
    }
    let h = neutral_level(leaks, rho_out, g, t_in, t_out)?;
    let mut inflow = T::ZERO;
    for (&[z, c, n], slot) in leaks.iter().zip(out.iter_mut()) {
        *slot = power_law_flow(
            c,
            n,
            stack_pressure(rho_out, g, finite(z - h, "overflow")?, t_in, t_out)?,
        )?;
        if *slot < T::ZERO {
            inflow = finite(inflow - *slot, "overflow")?;
        }
    }
    Ok(inflow)
}

mod uncertainty;
pub use uncertainty::{
    leakage_area_propagate, leakage_area_u, power_law_flow_propagate, power_law_flow_u,
    stack_pressure_propagate, stack_pressure_u, superpose_flows_propagate, superpose_flows_u,
    wind_pressure_at_height_propagate, wind_pressure_at_height_u, wind_pressure_propagate,
    wind_pressure_u, wind_speed_log_law_propagate, wind_speed_log_law_u,
    wind_speed_power_law_propagate, wind_speed_power_law_u, wind_speed_site_propagate,
    wind_speed_site_u,
};

#[rustfmt::skip]
#[path = "generated/power_law.rs"]
mod forms;
pub use forms::*;
