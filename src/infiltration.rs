//! Air infiltration of a building: the Sherman-Grimsrud model (the basic model with an
//! effective leakage area), the enhanced model (flow coefficient and exponent), and the air
//! changes per hour.
//!
//! The replay and property tests are in `tests/infiltration.rs`.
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

/// Tells you the air flow that leaks into a building, when you know its effective leakage area, the
/// indoor-outdoor temperature difference and the wind speed. Use it when you have no blower-door
/// fit.
///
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
/// - Background reading: [Infiltration (HVAC)](https://en.wikipedia.org/wiki/Infiltration_(HVAC)).
///
/// # References
///
/// - Method: `docs/methods/infiltration.md#sherman_grimsrud_flow`.
/// - Sherman, M. H.; Grimsrud, D. T. (1980), Infiltration-pressurization correlation: simplified physical modeling (not read; the formula is not yet traced to this work).
/// - Open gap: the named work was not read; the formula is not traced to it.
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

/// Tells you the air flow that leaks into a building, when you know its flow coefficient and
/// exponent. It counts both the temperature difference and the wind. Use it after a blower-door
/// fit.
///
/// Returns the enhanced flow, `sqrt(qs² + qw²)`, where
/// `qs = c * c_stack * |dt|^n` and `qw = c * c_wind * (shelter * wind)^(2n)`.
///
/// # Usage
///
/// Use it with a fitted `c` and `n`; with only a leakage area use [`sherman_grimsrud_flow`].
/// `c`: flow coefficient, at least 0. `n`: exponent, `0 < n <= 1`. `dt`: temperature
/// difference, either sign. `wind`, `c_stack`, `c_wind`, `shelter`: at least 0. All finite.
/// Temperature and wind units must agree with `c` and the coefficients.
/// `shelter` multiplies the wind speed before the power; `n` and `shelter` are dimensionless.
/// Common mistake: swapping `dt` and `wind`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first argument outside its domain, in argument order:
/// `"c"`, `"wind"`, `"c_stack"`, `"c_wind"`, `"shelter"` (finite, at least 0), `"n"` (not in
/// `(0, 1]`) or `"dt"` (not finite). [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::enhanced_flow;
/// fn main() -> Result<(), ricemath_energy_basic::Error> {
///     // Illustrative coefficients of 1: qs = 0.2, qw = 0.15, flow 0.25.
///     let q = enhanced_flow(0.05_f64, 0.5, 16.0, 3.0, 1.0, 1.0, 1.0)?;
///     assert!((q - 0.25).abs() < 1e-12);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`sherman_grimsrud_flow`]: the basic model with a leakage area.
/// - [`power_law_fit`](crate::power_law_fit): gets `c` and `n` from a blower-door test.
/// - [`superpose_flows`](crate::superpose_flows): another way to join stack and wind flows.
/// - [`air_changes_per_hour`]: the flow as air changes of a volume.
/// - Background reading: [Infiltration (HVAC)](https://en.wikipedia.org/wiki/Infiltration_(HVAC)).
///
/// # References
///
/// - Method: `docs/methods/infiltration.md#enhanced_flow`.
/// - Kind: published; no outside source is named.
/// - Open gap: no source was read for this method.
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

/// Tells you how many times the air of a building is replaced in one hour, when you know the air
/// flow and the volume. Use it to compare leaks of buildings of different size.
///
/// Returns air changes per hour, `3600 * flow / volume`.
///
/// # Usage
///
/// Use it to express an infiltration flow relative to the volume of the building.
/// `flow`: volume per second, finite and at least 0 (for example m^3/s).
/// `volume`: finite and greater than 0, in the same volume unit (for example m^3).
/// The result is per hour.
/// Common mistakes: a flow in L/s with a volume in m^3, or a flow already per hour.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"flow"` when it is not finite and at least 0, `"volume"` when it
/// is not finite and greater than 0; [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::air_changes_per_hour;
/// fn main() -> Result<(), ricemath_energy_basic::Error> {
///     // 0.05 m^3/s in a 360 m^3 house: 0.5 per hour.
///     let ach = air_changes_per_hour(0.05_f64, 360.0)?;
///     assert!((ach - 0.5).abs() < 1e-12);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`sherman_grimsrud_flow`]: a flow from a leakage area.
/// - [`enhanced_flow`]: a flow from `c` and `n`.
/// - [`power_law_flow`](crate::power_law_flow): a flow at a pressure difference.
/// - Background reading: [Air changes per hour](https://en.wikipedia.org/wiki/Air_changes_per_hour).
///
/// # References
///
/// - Method: `docs/methods/infiltration.md#air_changes_per_hour`.
/// - Kind: definition; no outside source is named.
pub fn air_changes_per_hour<T: Float>(flow: T, volume: T) -> Result<T, Error> {
    check("flow", flow, Rule::NonNegative)?;
    check("volume", volume, Rule::Positive)?;
    finite(
        T::from_f64(3600.0) * flow / volume,
        "air changes per hour is not finite",
    )
}

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Returns the air change rate from two readings of a decaying tracer gas, per unit of `dt`.
///
/// # Usage
///
/// Use it with two concentrations `c0` then `c1` of a well-mixed tracer taken `dt` apart.
/// The balance `V dC/dt = -Q (C - c_out)` gives `ln((c0 - c_out)/(c1 - c_out))/dt`, formed as
/// `ln_1p((c0 - c1)/(c1 - c_out))/dt` so that close readings keep their digits. The rate is per
/// unit of the time of `dt` (per hour when `dt` is in hours). `c_out` is the outdoor level.
/// Common mistakes: a `c_out` above a reading, or a `dt` in minutes read as hours.
///
/// # Errors
///
/// [`Error::InvalidInput`] named `"c0"`, `"c1"`, `"c_out"` when not finite, `"dt"` when not
/// finite and greater than 0 (in that order); then `"c0"` or `"c1"` when not greater than
/// `c_out`. [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::infiltration::ach_from_decay;
/// fn main() -> Result<(), ricemath_energy_basic::Error> {
///     // 1000 falls to 500 above an outdoor level of 0 in 2 hours: ln(2)/2 per hour.
///     let ach = ach_from_decay(1000.0_f64, 500.0, 0.0, 2.0)?;
///     assert!((ach - core::f64::consts::LN_2 / 2.0).abs() < 1e-12);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`ach_from_decay_series`]: a fit over many readings.
/// - [`ach_from_constant_injection`]: the rate from a steady injection.
///
/// # References
///
/// - Method: `docs/methods/infiltration.md#ach_from_decay`.
/// - Kind: derived; no outside source is named.
pub fn ach_from_decay<T: Float>(c0: T, c1: T, c_out: T, dt: T) -> Result<T, Error> {
    check("c0", c0, Rule::Finite)?;
    check("c1", c1, Rule::Finite)?;
    check("c_out", c_out, Rule::Finite)?;
    check("dt", dt, Rule::Positive)?;
    if c0 <= c_out {
        return Err(invalid("c0", "must be greater than c_out"));
    }
    if c1 <= c_out {
        return Err(invalid("c1", "must be greater than c_out"));
    }
    finite(
        ((c0 - c1) / (c1 - c_out)).ln_1p() / dt,
        "air change rate is not finite",
    )
}

/// Returns the air change rate from a decay series, per unit of the time of `times`.
///
/// # Usage
///
/// Use it with readings `conc` taken at `times` and the outdoor level `c_out`. It fits a
/// least-squares line to `ln(conc - c_out)` against time and returns minus the slope. The sums
/// are centred on the means. A rising series gives a negative rate. The rate is per hour when
/// the times are hours.
/// Common mistakes: forgetting `c_out`, or times in seconds read as hours.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"times"` when it has fewer than 2 points, `"conc"` when its length
/// differs, `"times"` or `"conc"` when a value is not finite, `"c_out"` when not finite,
/// `"conc"` when a value is not greater than `c_out`, `"times"` when all are equal.
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::infiltration::ach_from_decay_series;
/// fn main() -> Result<(), ricemath_energy_basic::Error> {
///     let ach = ach_from_decay_series(&[0.0_f64, 1.0, 2.0], &[8.0, 4.0, 2.0], 0.0)?;
///     assert!((ach - core::f64::consts::LN_2).abs() < 1e-12);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`ach_from_decay`]: the two-point form.
///
/// # References
///
/// - Method: `docs/methods/infiltration.md#ach_from_decay_series`.
/// - Kind: derived; no outside source is named.
pub fn ach_from_decay_series<T: Float>(times: &[T], conc: &[T], c_out: T) -> Result<T, Error> {
    if times.len() < 2 {
        return Err(invalid("times", "needs at least 2 points"));
    }
    if conc.len() != times.len() {
        return Err(invalid("conc", "must have the length of times"));
    }
    for &t in times {
        check("times", t, Rule::Finite)?;
    }
    for &c in conc {
        check("conc", c, Rule::Finite)?;
    }
    check("c_out", c_out, Rule::Finite)?;
    for &c in conc {
        if c <= c_out {
            return Err(invalid("conc", "must be greater than c_out"));
        }
    }
    // Pass 1: means. The count is a sum of ones, so there is no cast.
    let mut count = T::ZERO;
    let mut sum_time = T::ZERO;
    let mut sum_ln = T::ZERO;
    for (&t, &c) in core::iter::zip(times, conc) {
        count = count + T::ONE;
        sum_time = sum_time + t;
        sum_ln = sum_ln + (c - c_out).ln();
    }
    let mean_time = sum_time / count;
    let mean_ln = sum_ln / count;
    // Pass 2: centred sums.
    let mut sum_sq_t = T::ZERO;
    let mut sum_prod = T::ZERO;
    for (&t, &c) in core::iter::zip(times, conc) {
        let dev_t = t - mean_time;
        sum_sq_t = sum_sq_t + dev_t * dev_t;
        sum_prod = sum_prod + dev_t * ((c - c_out).ln() - mean_ln);
    }
    if sum_sq_t <= T::ZERO {
        return Err(invalid("times", "must not all be equal"));
    }
    finite(-(sum_prod / sum_sq_t), "air change rate is not finite")
}

/// Returns the air change rate from a constant tracer injection at steady state, per unit of
/// the time in `rate` (per hour when `rate` is a volume per hour).
///
/// # Usage
///
/// Use it when a tracer is injected at `rate` (volume of tracer per time) and the mixed
/// concentration `conc` is steady above the outdoor level `c_out`. The balance gives
/// `rate / ((conc - c_out) volume)`. `volume` is the zone volume.
/// Common mistakes: a `rate` and a `conc` in different volume units.
///
/// # Errors
///
/// [`Error::InvalidInput`] named `"rate"` when not finite and greater than 0, `"conc"`,
/// `"c_out"` when not finite, `"volume"` when not finite and greater than 0 (in that order);
/// then `"conc"` when not greater than `c_out`. [`Error::NoValue`] when the result is not
/// finite.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::infiltration::ach_from_constant_injection;
/// fn main() -> Result<(), ricemath_energy_basic::Error> {
///     let ach = ach_from_constant_injection(2.0_f64, 5.0, 1.0, 100.0)?;
///     assert!((ach - 0.005).abs() < 1e-15);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`ach_from_decay`]: the decay form.
///
/// # References
///
/// - Method: `docs/methods/infiltration.md#ach_from_constant_injection`.
/// - Kind: derived; no outside source is named.
pub fn ach_from_constant_injection<T: Float>(
    rate: T,
    conc: T,
    c_out: T,
    volume: T,
) -> Result<T, Error> {
    check("rate", rate, Rule::Positive)?;
    check("conc", conc, Rule::Finite)?;
    check("c_out", c_out, Rule::Finite)?;
    check("volume", volume, Rule::Positive)?;
    if conc <= c_out {
        return Err(invalid("conc", "must be greater than c_out"));
    }
    finite(
        rate / ((conc - c_out) * volume),
        "air change rate is not finite",
    )
}

mod uncertainty;
pub use uncertainty::{
    ach_from_constant_injection_propagate, ach_from_constant_injection_u, ach_from_decay_propagate,
    ach_from_decay_u, air_changes_per_hour_propagate, air_changes_per_hour_u,
    enhanced_flow_propagate, enhanced_flow_u, sherman_grimsrud_flow_propagate,
    sherman_grimsrud_flow_u,
};

#[rustfmt::skip]
#[path = "generated/infiltration.rs"]
mod forms;
pub use forms::*;
