//! The one-node thermal model 1R1C: one heat capacity `c` joined to the outside by one
//! resistance `r`, with a heat input `q` at the node. Its time constant, its steady
//! temperature, the exact step over a time step with constant inputs, and the heat input that
//! reaches a set temperature at the end of one step.
//!
//! The specification is in `spec/rc1.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and the
//! `_f32` twin), functions `rc1_time_constant`, `rc1_steady`, `rc1_step` and
//! `rc1_heat_for_setpoint`.
//!
//! The model is `c dT/dt = (t_out - T) / r + q`. The units are the caller's (design point C9
//! of `PLAN.md`): for example `r` in K/W, `c` in J/K, `q` in W, times in s, temperatures in
//! degrees Celsius. Inputs are checked first, in the order of the arguments: `r` and `c`
//! finite and greater than 0; `dt` finite and at least 0 (greater than 0 for
//! `rc1_heat_for_setpoint`); temperatures and `q` finite. A result that is not finite is
//! `Error::NoValue`. Method (design point C7; the tolerance factors of the fixture rows were
//! measured for this operation order, `tools/oracle/mirror.py`):
//!
//! ```text
//! tau = r * c
//! steady:   t_ss = t_out + r * q
//! step:     e = -exp_m1(-(dt / tau));  t1 = t0 + (t_ss - t0) * e
//! setpoint: e = -exp_m1(-(dt / tau));  t_ss = t0 + (t_set - t0) / e;  q = (t_ss - t_out) / r
//! ```
//!
//! `-exp_m1(-x)` is `1 - exp(-x)` without the cancellation of the plain form at a small time
//! step. The step is exact for inputs that are constant over the step (zero-order hold).

use crate::error::{Error, Rule, check, finite};
use crate::float::Float;

/// Tells you how fast a room or a wall reacts to a change in outside temperature. A large value
/// means a slow reaction. Use it to judge how fast a simple building part warms or cools.
///
/// The time constant `r c` of the node.
///
/// # Usage
///
/// Use this to estimate a one-node response time; use [`crate::two_node_time_constants`]
/// when air and mass need separate nodes. Finite `r > 0` (K/W) and `c > 0` (J/K)
/// give seconds; other consistent unit sets work too. Do not supply conductance as `r`.
/// Large products can overflow, especially in `f32`; use `f64` for a wider range.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"r"` or `"c"` for a nonfinite or nonpositive input;
/// [`Error::NoValue`] when the product overflows.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::rc1_time_constant;
/// // 0.005 K/W and 2e6 J/K: 1e4 s.
/// assert!((rc1_time_constant(0.005_f64, 2e6).unwrap() - 1e4).abs() < 1e-9);
/// ```
///
/// # See also
///
/// [`rc1_step`] advances temperature; [`crate::two_node_time_constants`] gives two response times.
/// - Background reading: [Time constant](https://en.wikipedia.org/wiki/Time_constant), [Thermal resistance](https://en.wikipedia.org/wiki/Thermal_resistance), [Heat capacity](https://en.wikipedia.org/wiki/Heat_capacity).
///
/// # References
///
/// - Method: `docs/methods/rc1.md#rc1_time_constant`.
/// - Kind: definition; no outside source is named.
pub fn rc1_time_constant<T: Float>(r: T, c: T) -> Result<T, Error> {
    check("r", r, Rule::Positive)?;
    check("c", c, Rule::Positive)?;
    finite(r * c, "overflow")
}

/// Tells you the temperature that a room reaches in the end, when the outside temperature and the
/// heat input stay the same. Use it to see where a simple model settles.
///
/// The steady temperature `t_out + r q` of the node.
///
/// # Usage
///
/// Use this for the equilibrium under constant outside temperature and heat input;
/// use [`rc1_step`] for a finite duration. Supply finite `r > 0` in K/W, `t_out`
/// in degrees Celsius and `q` in W, or equivalent consistent units. The result uses
/// `t_out`'s temperature unit. Negative `q` means cooling, not an invalid input.
/// Do not confuse resistance with conductance.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"r"` for a nonfinite or nonpositive resistance,
/// or `"t_out"` or `"q"` for a nonfinite value. [`Error::NoValue`] means overflow.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::rc1_steady;
/// // 2000 W through 0.005 K/W lifts the node 10 K above the outside.
/// assert_eq!(rc1_steady(0.005_f64, -5.0, 2000.0).unwrap(), 5.0);
/// ```
///
/// # See also
///
/// [`rc1_step`] gives a transient temperature; [`crate::two_node_steady`] separates air and mass.
/// - Background reading: [Steady state](https://en.wikipedia.org/wiki/Steady_state), [Thermal resistance](https://en.wikipedia.org/wiki/Thermal_resistance).
///
/// # References
///
/// - Method: `docs/methods/rc1.md#rc1_steady`.
/// - Kind: derived; no outside source is named.
pub fn rc1_steady<T: Float>(r: T, t_out: T, q: T) -> Result<T, Error> {
    check("r", r, Rule::Positive)?;
    check("t_out", t_out, Rule::Finite)?;
    check("q", q, Rule::Finite)?;
    finite(t_out + r * q, "overflow")
}

/// Tells you the temperature of a room after some time, when the outside temperature and the heat
/// input stay the same. Use it to step a simple model forward in time.
///
/// The node temperature after one time step `dt` from `t0`, with `t_out` and `q` constant
/// over the step: `t_ss + (t0 - t_ss) exp(-dt / (r c))`.
///
/// # Usage
///
/// Use this for a one-node temperature update with constant `t_out` and `q` over
/// `dt`; use [`crate::two_node_step`] for separate air and mass temperatures.
/// Supply finite `r > 0` (K/W), `c > 0` (J/K), `dt >= 0` (s), and finite `t0`,
/// `t_out` (degrees Celsius) and `q` (W), or another consistent unit set.
/// The result has the same temperature unit. `dt = 0` gives `t0` for ordinary
/// representable inputs. Do not mix hours with capacities expressed in J/K.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first nonfinite input, nonpositive `r` or `c`,
/// or negative `dt`, in argument order. [`Error::NoValue`] means the calculation
/// produces a nonfinite result, for example through overflow.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::rc1_step;
/// // One time constant: the node moves 1 - 1/e of the way to its steady temperature 0.
/// let t1 = rc1_step(1.0_f64, 3600.0, 3600.0, 20.0, 0.0, 0.0).unwrap();
/// assert!((t1 - 20.0 * (-1.0_f64).exp()).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`rc1_steady`] gives equilibrium; [`rc1_heat_for_setpoint`] solves for heat input;
/// [`crate::two_node_step`] advances two nodes.
/// - Background reading: [Lumped-element model](https://en.wikipedia.org/wiki/Lumped-element_model), [Exponential decay](https://en.wikipedia.org/wiki/Exponential_decay).
///
/// # References
///
/// - Method: `docs/methods/rc1.md#rc1_step`.
/// - Kind: derived; no outside source is named.
pub fn rc1_step<T: Float>(r: T, c: T, dt: T, t0: T, t_out: T, q: T) -> Result<T, Error> {
    check("r", r, Rule::Positive)?;
    check("c", c, Rule::Positive)?;
    check("dt", dt, Rule::NonNegative)?;
    check("t0", t0, Rule::Finite)?;
    check("t_out", t_out, Rule::Finite)?;
    check("q", q, Rule::Finite)?;
    let tau = r * c;
    let t_ss = t_out + r * q;
    let e = -(-(dt / tau)).exp_m1();
    finite(t0 + (t_ss - t0) * e, "overflow")
}

/// Tells you how much heat you must add during one step to bring a room to a wanted temperature at
/// the end of the step. Use it to size a heater for a simple model.
///
/// The constant heat input over one time step `dt` that takes the node from `t0` to `t_set`
/// at the end of the step.
///
/// # Usage
///
/// Use this to find constant heat input that reaches `t_set` after one step;
/// use [`rc1_step`] when heat input is already known. Supply finite `r > 0` (K/W),
/// `c > 0` (J/K), `dt > 0` (s), and finite `t0`, `t_out`, `t_set` in degrees Celsius,
/// or another consistent unit set. The result is W in this unit set; negative means
/// cooling. A zero duration is invalid, and a very short duration can overflow.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first nonfinite input or nonpositive `r`, `c`
/// or `dt`, in argument order. [`Error::NoValue`] means a nonfinite result,
/// for example when `dt` is so small relative to `r c` that the heat overflows.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::{rc1_heat_for_setpoint, rc1_step};
/// let q = rc1_heat_for_setpoint(0.01_f64, 1e6, 600.0, 15.0, 0.0, 20.0).unwrap();
/// let t1 = rc1_step(0.01_f64, 1e6, 600.0, 15.0, 0.0, q).unwrap();
/// assert!((t1 - 20.0).abs() < 1e-9);
/// ```
///
/// # See also
///
/// [`rc1_step`] applies the resulting heat; [`rc1_steady`] gives equilibrium under constant heat.
/// - Background reading: [Lumped-element model](https://en.wikipedia.org/wiki/Lumped-element_model), [Heat capacity](https://en.wikipedia.org/wiki/Heat_capacity).
///
/// # References
///
/// - Method: `docs/methods/rc1.md#rc1_heat_for_setpoint`.
/// - Kind: derived; no outside source is named.
pub fn rc1_heat_for_setpoint<T: Float>(
    r: T,
    c: T,
    dt: T,
    t0: T,
    t_out: T,
    t_set: T,
) -> Result<T, Error> {
    check("r", r, Rule::Positive)?;
    check("c", c, Rule::Positive)?;
    check("dt", dt, Rule::Positive)?;
    check("t0", t0, Rule::Finite)?;
    check("t_out", t_out, Rule::Finite)?;
    check("t_set", t_set, Rule::Finite)?;
    let tau = r * c;
    let e = -(-(dt / tau)).exp_m1();
    let t_ss = t0 + (t_set - t0) / e;
    finite((t_ss - t_out) / r, "overflow")
}

/// Simulate 1R1C over equal-length outside-temperature and heat-input slices.
///
/// Each output is the end temperature of its step. The next step starts at the previous
/// output. `r` and `c` are positive; `dt` is non-negative; all values are finite; slices
/// have equal length at least one and `out` is long enough.
///
/// # Usage
///
/// Use this for a series of one-node temperature updates with a fixed `dt`; use
/// [`rc1_step`] for one step. Units are those of [`rc1_step`]. `t0` is the start of the
/// first step. Elements of `out` beyond the input length are not written.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an invalid scalar, slice length, or slice value, and
/// [`Error::NoValue`] if an intermediate result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::rc1::rc1_simulate;
/// let mut out = [0.0_f64; 2];
/// rc1_simulate(1.0, 10.0, 1.0, 20.0, &[0.0, 0.0], &[0.0, 0.0], &mut out).unwrap();
/// assert!(out[1] < out[0]);
/// ```
///
/// # See also
///
/// [`rc1_heat_for_setpoints`] solves for the heat series;
/// [`crate::rc2::two_node_simulate`] simulates two nodes.
///
/// # References
///
/// - Method: `docs/methods/rc1.md#rc1_simulate`.
/// - Kind: derived; no outside source is named.
pub fn rc1_simulate<T: Float>(
    r: T,
    c: T,
    dt: T,
    t0: T,
    t_out: &[T],
    q: &[T],
    out: &mut [T],
) -> Result<(), Error> {
    check("r", r, Rule::Positive)?;
    check("c", c, Rule::Positive)?;
    check("dt", dt, Rule::NonNegative)?;
    check("t0", t0, Rule::Finite)?;
    if t_out.is_empty() {
        return Err(Error::InvalidInput {
            name: "t_out",
            reason: "must have equal length at least one",
        });
    }
    if q.len() != t_out.len() {
        return Err(Error::InvalidInput {
            name: "q",
            reason: "must have same length as t_out",
        });
    }
    if out.len() < t_out.len() {
        return Err(Error::InvalidInput {
            name: "out",
            reason: "must be at least as long as inputs",
        });
    }
    for &v in t_out {
        check("t_out", v, Rule::Finite)?;
    }
    for &v in q {
        check("q", v, Rule::Finite)?;
    }
    let tau = r * c;
    finite(tau, "overflow")?;
    let e = finite(-(-(dt / tau)).exp_m1(), "overflow")?;
    let mut start = t0;
    for ((&outside, &heat), result) in t_out.iter().zip(q).zip(out.iter_mut()) {
        let steady = finite(outside + r * heat, "overflow")?;
        *result = finite(start + (steady - start) * e, "overflow")?;
        start = *result;
    }
    Ok(())
}

/// Calculate heat series that reach each requested end temperature.
///
/// Inputs follow [`rc1_simulate`], with `t_set` replacing `q`; `dt` must be positive. Each
/// output is the heat held over that step, and the next step starts at the requested setpoint.
///
/// # Usage
///
/// Use this to find the heat series that follows a setpoint series; use
/// [`rc1_heat_for_setpoint`] for one step. Units are those of [`rc1_heat_for_setpoint`];
/// negative heat means cooling.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an invalid input and [`Error::NoValue`] if a result is
/// not finite.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::rc1::{rc1_heat_for_setpoints, rc1_simulate};
/// let mut q = [0.0_f64; 1];
/// rc1_heat_for_setpoints(1.0, 10.0, 1.0, 0.0, &[0.0], &[5.0], &mut q).unwrap();
/// let mut t = [0.0];
/// rc1_simulate(1.0, 10.0, 1.0, 0.0, &[0.0], &q, &mut t).unwrap();
/// assert!((t[0] - 5.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`rc1_heat_for_setpoint`] solves one step; [`rc1_simulate`] applies a known heat series.
///
/// # References
///
/// - Method: `docs/methods/rc1.md#rc1_heat_for_setpoints`.
/// - Kind: derived; no outside source is named.
pub fn rc1_heat_for_setpoints<T: Float>(
    r: T,
    c: T,
    dt: T,
    t0: T,
    t_out: &[T],
    t_set: &[T],
    out: &mut [T],
) -> Result<(), Error> {
    check("r", r, Rule::Positive)?;
    check("c", c, Rule::Positive)?;
    check("dt", dt, Rule::Positive)?;
    check("t0", t0, Rule::Finite)?;
    if t_out.is_empty() {
        return Err(Error::InvalidInput {
            name: "t_out",
            reason: "must have equal length at least one",
        });
    }
    if t_set.len() != t_out.len() {
        return Err(Error::InvalidInput {
            name: "t_set",
            reason: "must have same length as t_out",
        });
    }
    if out.len() < t_out.len() {
        return Err(Error::InvalidInput {
            name: "out",
            reason: "must be at least as long as inputs",
        });
    }
    for &v in t_out {
        check("t_out", v, Rule::Finite)?;
    }
    for &v in t_set {
        check("t_set", v, Rule::Finite)?;
    }
    let tau = r * c;
    finite(tau, "overflow")?;
    let e = finite(-(-(dt / tau)).exp_m1(), "overflow")?;
    let mut start = t0;
    for ((&outside, &setpoint), result) in t_out.iter().zip(t_set).zip(out.iter_mut()) {
        let steady = finite(start + (setpoint - start) / e, "overflow")?;
        *result = finite((steady - outside) / r, "overflow")?;
        start = setpoint;
    }
    Ok(())
}

mod uncertainty;
pub use uncertainty::{
    rc1_heat_for_setpoint_propagate, rc1_heat_for_setpoint_u, rc1_steady_propagate, rc1_steady_u,
    rc1_step_propagate, rc1_step_u, rc1_time_constant_propagate, rc1_time_constant_u,
};

#[rustfmt::skip]
#[path = "generated/rc1.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{rc1_heat_for_setpoint, rc1_steady, rc1_step, rc1_time_constant};
    use crate::error::Error;

    #[test]
    fn step_limits() {
        // dt = 0 keeps t0; a long step reaches the steady temperature.
        assert_eq!(
            rc1_step(0.01_f64, 1e5, 0.0, 12.5, 0.0, 100.0).unwrap(),
            12.5
        );
        let ss = rc1_steady(0.01_f64, 0.0, 100.0).unwrap();
        let t = rc1_step(0.01_f64, 1e5, 1e9, 12.5, 0.0, 100.0).unwrap();
        assert!((t - ss).abs() < 1e-12);
        // A very small step moves by about (t_ss - t0) dt / tau, without cancellation.
        let t = rc1_step(1.0_f32, 1.0, 1e-6, 0.0, 1.0, 0.0).unwrap();
        assert!((f64::from(t) - 9.999_995e-7).abs() <= 1e-12);
    }

    #[test]
    fn errors() {
        assert!(matches!(
            rc1_time_constant(0.0_f64, 1.0),
            Err(Error::InvalidInput { name: "r", .. })
        ));
        assert!(matches!(
            rc1_step(1.0_f32, 1.0, -1.0, 0.0, 0.0, 0.0),
            Err(Error::InvalidInput { name: "dt", .. })
        ));
        assert!(matches!(
            rc1_heat_for_setpoint(1.0_f64, 1.0, 0.0, 0.0, 0.0, 1.0),
            Err(Error::InvalidInput { name: "dt", .. })
        ));
        assert!(matches!(
            rc1_time_constant(1e30_f32, 1e30),
            Err(Error::NoValue { .. })
        ));
    }
}
