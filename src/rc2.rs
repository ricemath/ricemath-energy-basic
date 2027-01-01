//! The two-node thermal network (2R2C, 3R2C): steady temperatures, the two time
//! constants, and the exact step of both node temperatures.
//!
//! The specification is in `spec/rc2.yaml`. Fixtures: `tests/fixtures/values.tsv`
//! and `values_f32.tsv`. The model is `dx/dt = A x + b`:
//! `c_air dTa/dt = g_air_out (t_out - Ta) + g_air_mass (Tm - Ta) + q_air`,
//! `c_mass dTm/dt = g_air_mass (Ta - Tm) + g_mass_out (t_out - Tm) + q_mass`.
//! Units are the caller's (one energy, temperature and time unit). Results are
//! `[air, mass]`; time constants are `[long, short]`.
//!
//! Inputs are checked first, in argument order, with `crate::error::check`:
//! the fields of [`TwoNode`] (`c_air` and `c_mass` positive; conductances at least 0),
//! then for the step `dt` at least 0 and both elements of `state` (name `"state"`),
//! then `t_out`, `q_air` and `q_mass`. `det` not greater than 0 is [`Error::NoValue`].
//! A result that is not finite is [`Error::NoValue`] through `crate::error::finite`.
//! `c(x)` below is `T::from_f64(x)`. Tolerances were measured for this order.
//!
//! Method:
//!
//! ```text
//! det = gao * gam + gao * gmo + gam * gmo
//! a11 = -(gao + gam) / c_air;  a12 = gam / c_air;  a21 = gam / c_mass;  a22 = -(gam + gmo) / c_mass
//! d = a11 - a22;  s = sqrt(d * d + c(4) * (a12 * a21))
//! lam_fast = (a11 + a22 - s) * c(0.5);   lam_slow = (det / (c_air * c_mass)) / lam_fast
//! steady:  x_air  = t_out + ((gam + gmo) * q_air + gam * q_mass) / det
//!          x_mass = t_out + (gam * q_air + (gao + gam) * q_mass) / det
//! tau:     long = -lam_fast * ((c_air * c_mass) / det);   short = -(1 / lam_fast)
//! step:    (x_air, x_mass) from steady;  y0 = state[0] - x_air;  y1 = state[1] - x_mass
//!          mu1 = lam_slow * dt;  mu2 = lam_fast * dt;  delta = s * dt;  e1 = exp_m1(mu1)
//!          dd = delta == 0: exp(mu2);  delta < 1: exp(mu2) * (exp_m1(delta) / delta);
//!               else: (exp(mu1) - exp(mu2)) / delta
//!          z0 = dt * (a11 * y0 + a12 * y1);  z1 = dt * (a21 * y0 + a22 * y1)
//!          air  = state[0] + (e1 * y0 + dd * (z0 - mu1 * y0))
//!          mass = state[1] + (e1 * y1 + dd * (z1 - mu1 * y1))
//! ```

use crate::TwoNode;
use crate::error::{Error, Rule, check, finite};
use crate::float::Float;

struct Rates<T> {
    air_self: T,
    air_from_mass: T,
    mass_from_air: T,
    mass_self: T,
    gap: T,
}

fn check_net<T: Float>(net: &TwoNode<T>) -> Result<(), Error> {
    check("c_air", net.c_air, Rule::Positive)?;
    check("c_mass", net.c_mass, Rule::Positive)?;
    check("g_air_out", net.g_air_out, Rule::NonNegative)?;
    check("g_air_mass", net.g_air_mass, Rule::NonNegative)?;
    check("g_mass_out", net.g_mass_out, Rule::NonNegative)?;
    Ok(())
}

fn det_of<T: Float>(net: &TwoNode<T>) -> Result<T, Error> {
    let det = net.g_air_out * net.g_air_mass
        + net.g_air_out * net.g_mass_out
        + net.g_air_mass * net.g_mass_out;
    if det > T::ZERO {
        Ok(det)
    } else {
        Err(Error::NoValue {
            reason: "a node has no path to the outside",
        })
    }
}

fn rates<T: Float>(net: &TwoNode<T>) -> Rates<T> {
    let air_self = -(net.g_air_out + net.g_air_mass) / net.c_air;
    let air_from_mass = net.g_air_mass / net.c_air;
    let mass_from_air = net.g_air_mass / net.c_mass;
    let mass_self = -(net.g_air_mass + net.g_mass_out) / net.c_mass;
    let differ = air_self - mass_self;
    let gap = (differ * differ + T::from_f64(4.0) * (air_from_mass * mass_from_air)).sqrt();
    Rates {
        air_self,
        air_from_mass,
        mass_from_air,
        mass_self,
        gap,
    }
}

fn steady_temps<T: Float>(net: &TwoNode<T>, det: T, t_out: T, q_air: T, q_mass: T) -> [T; 2] {
    let x_air = t_out + ((net.g_air_mass + net.g_mass_out) * q_air + net.g_air_mass * q_mass) / det;
    let x_mass = t_out + (net.g_air_mass * q_air + (net.g_air_out + net.g_air_mass) * q_mass) / det;
    [x_air, x_mass]
}

fn lam_fast<T: Float>(rates: &Rates<T>) -> T {
    (rates.air_self + rates.mass_self - rates.gap) * T::from_f64(0.5)
}

fn diff_exp<T: Float>(mu_slow: T, mu_fast: T, delta: T) -> T {
    if delta < T::ONE {
        if delta > T::ZERO {
            mu_fast.exp() * (delta.exp_m1() / delta)
        } else {
            mu_fast.exp()
        }
    } else {
        (mu_slow.exp() - mu_fast.exp()) / delta
    }
}

fn finite_pair<T: Float>(first: T, second: T) -> Result<[T; 2], Error> {
    Ok([finite(first, "overflow")?, finite(second, "overflow")?])
}

/// Tells you the final temperatures of the air and of the mass in a room, when the outside
/// temperature and the heat inputs stay the same. Use it to see where a two-node model settles.
///
/// The steady temperatures `[air, mass]` of the two nodes.
///
/// # Usage
///
/// Use this for equilibrium `[air, mass]` temperatures; use [`two_node_step`] for
/// finite-duration updates or [`crate::rc1_steady`] for a single node.
/// All inputs must be finite: `net.c_air`, `net.c_mass` > 0 (J/K), and all three
/// conductances >= 0 (W/K); `t_out` is in degrees Celsius and `q_air`, `q_mass` in W.
/// Equivalent consistent units work; results use the temperature unit of `t_out`.
/// Both nodes need a path to outside. Zero coupling is allowed only if each node
/// has its own outside path; do not supply resistances as conductances.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first nonfinite field or argument, nonpositive
/// capacity, or negative conductance. [`Error::NoValue`] means the conductance
/// determinant is not positive (no outside path or numerical underflow), or a
/// calculated temperature is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::{TwoNode, two_node_steady};
/// let net = TwoNode { c_air: 1e6_f64, c_mass: 1e7, g_air_out: 100.0, g_air_mass: 500.0, g_mass_out: 0.0 };
/// let x = two_node_steady(&net, -5.0, 1000.0, 0.0).unwrap();
/// assert_eq!(x, [5.0, 5.0]);
/// ```
///
/// # See also
///
/// [`two_node_step`] advances temperatures; [`two_node_time_constants`] gives response times;
/// [`crate::rc1_steady`] uses a single node.
/// - Background reading: [Steady state](https://en.wikipedia.org/wiki/Steady_state), [Thermal mass](https://en.wikipedia.org/wiki/Thermal_mass).
///
/// # References
///
/// - Method: `docs/methods/rc2.md#two_node_steady`.
/// - Kind: derived; no outside source is named.
pub fn two_node_steady<T: Float>(
    net: &TwoNode<T>,
    t_out: T,
    q_air: T,
    q_mass: T,
) -> Result<[T; 2], Error> {
    check_net(net)?;
    check("t_out", t_out, Rule::Finite)?;
    check("q_air", q_air, Rule::Finite)?;
    check("q_mass", q_mass, Rule::Finite)?;
    let det = det_of(net)?;
    let [x_air, x_mass] = steady_temps(net, det, t_out, q_air, q_mass);
    finite_pair(x_air, x_mass)
}

/// Tells you how fast a two-node model reacts. It gives one slow time and one fast time. Use it to
/// see how long the air and the mass need to settle.
///
/// The time constants `[long, short]` of the network, in its time unit.
///
/// # Usage
///
/// Use this to estimate slow and fast response times, returned as `[long, short]`;
/// use [`crate::rc1_time_constant`] for a one-node model. All network fields must be
/// finite: `c_air`, `c_mass` > 0 (J/K), all three conductances >= 0 (W/K).
/// Results are seconds with these units; other consistent unit sets work.
/// Both nodes need a path to outside. Equal time constants are allowed;
/// zero coupling does not by itself make a network invalid.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first nonfinite field, nonpositive capacity,
/// or negative conductance. [`Error::NoValue`] means the conductance determinant
/// is not positive (no outside path or numerical underflow), or a calculated
/// time constant is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::{TwoNode, two_node_time_constants};
/// let net = TwoNode { c_air: 1e6_f64, c_mass: 1e6, g_air_out: 100.0, g_air_mass: 0.0, g_mass_out: 100.0 };
/// let tau = two_node_time_constants(&net).unwrap();
/// // Two uncoupled nodes, each with a time constant of 1e4 seconds.
/// assert_eq!(tau, [1e4, 1e4]);
/// ```
///
/// # See also
///
/// [`two_node_step`] advances temperatures; [`crate::rc1_time_constant`] gives one response time.
/// - Background reading: [Eigenvalues and eigenvectors](https://en.wikipedia.org/wiki/Eigenvalues_and_eigenvectors), [Thermal mass](https://en.wikipedia.org/wiki/Thermal_mass).
///
/// # References
///
/// - Method: `docs/methods/rc2.md#two_node_time_constants`.
/// - Kind: derived; no outside source is named.
pub fn two_node_time_constants<T: Float>(net: &TwoNode<T>) -> Result<[T; 2], Error> {
    check_net(net)?;
    let det = det_of(net)?;
    let fast = lam_fast(&rates(net));
    let long = -fast * ((net.c_air * net.c_mass) / det);
    let short = -(T::from_f64(1.0) / fast);
    finite_pair(long, short)
}

/// Tells you the temperatures of the air and of the mass after some time, when the outside
/// temperature and the heat inputs stay the same. Use it to step a two-node model forward in time.
///
/// The node temperatures `[air, mass]` after one time step `dt`.
///
/// # Usage
///
/// Use this to update `[air, mass]` temperatures with constant outside temperature
/// and heat inputs over `dt`; use [`crate::rc1_step`] for a single node.
/// All inputs must be finite: capacities > 0 (J/K), conductances >= 0 (W/K),
/// `dt >= 0` (s), `state = [air, mass]` and `t_out` (degrees Celsius),
/// `q_air`, `q_mass` (W). Other consistent unit sets work; results use the same
/// temperature unit. Both nodes need a path to outside even for `dt = 0`.
/// Do not reverse the state order or mix hours with J/K capacities.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first nonfinite input, nonpositive capacity,
/// negative conductance or negative `dt`. Network fields are checked before `dt`,
/// `state`, `t_out`, `q_air`, `q_mass`. [`Error::NoValue`] means the conductance
/// determinant is not positive (no outside path or numerical underflow), or a
/// calculated temperature is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::{TwoNode, two_node_step};
/// let net = TwoNode { c_air: 1e6_f64, c_mass: 1e7, g_air_out: 100.0, g_air_mass: 500.0, g_mass_out: 0.0 };
/// // At equilibrium, a 600-second step preserves both temperatures.
/// let same = two_node_step(&net, 600.0, [5.0, 5.0], -5.0, 1000.0, 0.0).unwrap();
/// assert_eq!(same, [5.0, 5.0]);
/// ```
///
/// # See also
///
/// [`two_node_steady`] gives equilibrium; [`two_node_time_constants`] gives response times;
/// [`crate::rc1_step`] uses a single node.
/// - Background reading: [Lumped-element model](https://en.wikipedia.org/wiki/Lumped-element_model), [Thermal mass](https://en.wikipedia.org/wiki/Thermal_mass).
///
/// # References
///
/// - Method: `docs/methods/rc2.md#two_node_step`.
/// - Kind: derived; no outside source is named.
pub fn two_node_step<T: Float>(
    net: &TwoNode<T>,
    dt: T,
    state: [T; 2],
    t_out: T,
    q_air: T,
    q_mass: T,
) -> Result<[T; 2], Error> {
    check_net(net)?;
    check("dt", dt, Rule::NonNegative)?;
    let [t_air, t_mass] = state;
    check("state", t_air, Rule::Finite)?;
    check("state", t_mass, Rule::Finite)?;
    check("t_out", t_out, Rule::Finite)?;
    check("q_air", q_air, Rule::Finite)?;
    check("q_mass", q_mass, Rule::Finite)?;
    let det = det_of(net)?;
    let [x_air, x_mass] = steady_temps(net, det, t_out, q_air, q_mass);
    let rates = rates(net);
    let fast = lam_fast(&rates);
    let slow = (det / (net.c_air * net.c_mass)) / fast;
    let mu_slow = slow * dt;
    let mu_fast = fast * dt;
    let delta = rates.gap * dt;
    let e1 = mu_slow.exp_m1();
    let dd = diff_exp(mu_slow, mu_fast, delta);
    let y_air = t_air - x_air;
    let y_mass = t_mass - x_mass;
    let z_air = dt * (rates.air_self * y_air + rates.air_from_mass * y_mass);
    let z_mass = dt * (rates.mass_from_air * y_air + rates.mass_self * y_mass);
    let air = t_air + (e1 * y_air + dd * (z_air - mu_slow * y_air));
    let mass = t_mass + (e1 * y_mass + dd * (z_mass - mu_slow * y_mass));
    finite_pair(air, mass)
}

/// Simulates the two-node network over zero-order-hold input slices.
///
/// Each output is `[air, mass]` at the end of its step. The exact transition matrix and
/// input coefficients are computed once, then applied to each step. Inputs follow the
/// rules of [`two_node_step`]; all three input slices and `out` must have equal nonzero
/// lengths. `out` is not modified if validation fails.
///
/// # Usage
///
/// Use this for a series of temperature updates with a fixed `dt`; use [`two_node_step`]
/// for one step. `state = [air, mass]` is the start of the first step. Units are those of
/// [`two_node_step`], for example J/K, W/K, s, degrees Celsius and W.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first invalid argument or unequal slice lengths.
/// Returns [`Error::NoValue`] when the network has no path to outside or any output overflows.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::TwoNode;
/// let net = TwoNode { c_air: 1.0_f64, c_mass: 1.0, g_air_out: 1.0, g_air_mass: 0.0, g_mass_out: 1.0 };
/// let mut out = [[0.0; 2]; 1];
/// ricemath_energy_basic::rc2::two_node_simulate(&net, 1.0, [20.0, 15.0], &[0.0], &[0.0], &[0.0], &mut out).unwrap();
/// ```
///
/// # See also
///
/// [`two_node_step`] advances one step; [`two_node_steady`] gives equilibrium;
/// [`crate::rc1::rc1_simulate`] simulates a single node.
///
/// # References
///
/// - Method: `docs/methods/rc2.md#two_node_simulate`.
/// - Kind: derived; no outside source is named.
pub fn two_node_simulate<T: Float>(
    net: &TwoNode<T>,
    dt: T,
    state: [T; 2],
    t_out: &[T],
    q_air: &[T],
    q_mass: &[T],
    out: &mut [[T; 2]],
) -> Result<(), Error> {
    check_net(net)?;
    check("dt", dt, Rule::NonNegative)?;
    check("state", state[0], Rule::Finite)?;
    check("state", state[1], Rule::Finite)?;
    let len = t_out.len();
    if len == 0 {
        return Err(Error::InvalidInput {
            name: "t_out",
            reason: "must not be empty",
        });
    }
    if q_air.len() != len {
        return Err(Error::InvalidInput {
            name: "q_air",
            reason: "must have same length as t_out",
        });
    }
    if q_mass.len() != len {
        return Err(Error::InvalidInput {
            name: "q_mass",
            reason: "must have same length as t_out",
        });
    }
    if out.len() != len {
        return Err(Error::InvalidInput {
            name: "out",
            reason: "must have same length as t_out",
        });
    }
    for &v in t_out {
        check("t_out", v, Rule::Finite)?;
    }
    for &v in q_air {
        check("q_air", v, Rule::Finite)?;
    }
    for &v in q_mass {
        check("q_mass", v, Rule::Finite)?;
    }
    let det = det_of(net)?;
    let r = rates(net);
    let fast = lam_fast(&r);
    let slow = (det / (net.c_air * net.c_mass)) / fast;
    let mu_slow = slow * dt;
    let mu_fast = fast * dt;
    let delta = r.gap * dt;
    let e1 = mu_slow.exp_m1();
    let dd = diff_exp(mu_slow, mu_fast, delta);
    let advance = |current: [T; 2], outside: T, air_heat: T, mass_heat: T| {
        let [x_air, x_mass] = steady_temps(net, det, outside, air_heat, mass_heat);
        let y_air = current[0] - x_air;
        let y_mass = current[1] - x_mass;
        let z_air = dt * (r.air_self * y_air + r.air_from_mass * y_mass);
        let z_mass = dt * (r.mass_from_air * y_air + r.mass_self * y_mass);
        finite_pair(
            current[0] + (e1 * y_air + dd * (z_air - mu_slow * y_air)),
            current[1] + (e1 * y_mass + dd * (z_mass - mu_slow * y_mass)),
        )
    };
    let mut current = state;
    for ((&outside, &air_heat), &mass_heat) in t_out.iter().zip(q_air).zip(q_mass) {
        current = advance(current, outside, air_heat, mass_heat)?;
    }
    current = state;
    for ((&outside, &air_heat), (&mass_heat, output)) in t_out
        .iter()
        .zip(q_air)
        .zip(q_mass.iter().zip(out.iter_mut()))
    {
        current = advance(current, outside, air_heat, mass_heat)?;
        *output = current;
    }
    Ok(())
}

pub use crate::hand_forms::{two_node_steady_u, two_node_step_u, two_node_time_constants_u};

#[rustfmt::skip]
#[path = "generated/rc2.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod mutant_tests {
    use super::diff_exp;

    #[test]
    fn diff_exp_at_delta_one_uses_the_difference_of_exponentials() {
        // delta = 1 is the first value of the last branch: (exp(slow) - exp(fast)) / 1.
        for &(slow, fast) in &[(0.0_f64, -1.0), (-0.3, -1.3), (-0.1, -2.1), (0.2, -0.8)] {
            let expected = libm::exp(slow) - libm::exp(fast);
            assert_eq!(diff_exp(slow, fast, 1.0).to_bits(), expected.to_bits());
        }
        // Below 1 the expm1 branch applies; at 0 it is exp(fast).
        assert_eq!(diff_exp(0.0_f64, -1.0, 0.0), libm::exp(-1.0));
    }
}
