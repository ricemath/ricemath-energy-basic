//! The two-node thermal network (2R2C, 3R2C): the steady temperatures, the two time
//! constants, and the exact step of both node temperatures over a time step.
//!
//! Row: `RC-TWO-NODE`. Spec: `spec/rc2.yaml`. Fixture rows: `tests/fixtures/values.tsv`
//! (and the `_f32` twin), functions `two_node_steady`, `two_node_time_constants` and
//! `two_node_step`.
//!
//! The model is `c_air dTa/dt = g_air_out (t_out - Ta) + g_air_mass (Tm - Ta) + q_air`,
//! `c_mass dTm/dt = g_air_mass (Ta - Tm) + g_mass_out (t_out - Tm) + q_mass`, that is
//! `dx/dt = A x + b`. The units are the caller's (design point C9 of `PLAN.md`): one
//! energy unit, one temperature unit and one time unit. Results are `[air, mass]`; the
//! time constants are `[long, short]`. With `g_mass_out = 0` the network is 2R2C; with
//! all three conductances it is 3R2C.
//!
//! Inputs are checked first, in the order of the arguments: the fields of [`TwoNode`]
//! (`c_air` and `c_mass` greater than 0; conductances at least 0), then for the step `dt`
//! at least 0 and both elements of `state` (name `"state"`), then `t_out`, `q_air` and
//! `q_mass`. `det` not greater than 0 is [`Error::NoValue`] (a node has no path to the
//! outside). A result that is not finite is [`Error::NoValue`].
//!
//! Method (design point C7; the tolerance factors of the fixture rows were measured for
//! this operation order, `tools/oracle/mirror.py`). `c(x)` is `T::from_f64(x)`:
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
//!
//! This is `x + (exp(A dt) - I) (x - x_ss)` with `exp(A dt) - I` from the divided difference
//! of `exp_m1` at the two eigenvalues. The eigenvalues are real (an RC network).

use crate::error::{Error, Rule, check, finite};
use crate::float::Float;
use crate::TwoNode;

/// `a11`, `a12`, `a21`, `a22` and the eigenvalue gap `s`.
struct Rates<T> {
    air_self: T,
    air_from_mass: T,
    mass_from_air: T,
    mass_self: T,
    gap: T,
}

/// Checks the five fields of `net` in struct order.
fn check_net<T: Float>(net: &TwoNode<T>) -> Result<(), Error> {
    check("c_air", net.c_air, Rule::Positive)?;
    check("c_mass", net.c_mass, Rule::Positive)?;
    check("g_air_out", net.g_air_out, Rule::NonNegative)?;
    check("g_air_mass", net.g_air_mass, Rule::NonNegative)?;
    check("g_mass_out", net.g_mass_out, Rule::NonNegative)?;
    Ok(())
}

/// `det = gao gam + gao gmo + gam gmo`, or [`Error::NoValue`] when it is not greater than 0.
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

/// The system matrix in the operation order of the module doc.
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

/// Steady temperatures from a `det` that is already known to be greater than 0.
fn steady_temps<T: Float>(net: &TwoNode<T>, det: T, t_out: T, q_air: T, q_mass: T) -> [T; 2] {
    let x_air =
        t_out + ((net.g_air_mass + net.g_mass_out) * q_air + net.g_air_mass * q_mass) / det;
    let x_mass =
        t_out + (net.g_air_mass * q_air + (net.g_air_out + net.g_air_mass) * q_mass) / det;
    [x_air, x_mass]
}

/// `lam_fast = (a11 + a22 - s) * c(0.5)`.
fn lam_fast<T: Float>(rates: &Rates<T>) -> T {
    (rates.air_self + rates.mass_self - rates.gap) * T::from_f64(0.5)
}

/// Divided difference `dd`. A gap of either sign of zero uses `exp(mu_fast)` (`delta == 0`).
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

/// Both outputs, each through [`finite`](crate::error::finite).
fn finite_pair<T: Float>(first: T, second: T) -> Result<[T; 2], Error> {
    Ok([finite(first, "overflow")?, finite(second, "overflow")?])
}

/// The steady temperatures `[air, mass]` of the two nodes.
///
/// `x_air = t_out + ((g_air_mass + g_mass_out) q_air + g_air_mass q_mass) / det` and
/// `x_mass = t_out + (g_air_mass q_air + (g_air_out + g_air_mass) q_mass) / det`, with
/// `det = g_air_out g_air_mass + g_air_out g_mass_out + g_air_mass g_mass_out`.
///
/// Capacities, conductances, heat flows and temperatures must share one energy unit, one
/// temperature unit and one time unit (for example J, K and s: conductances in W/K, heat
/// in W). The capacities do not enter the steady value; they must still be finite and
/// greater than 0. Conductances must be finite and at least 0. `t_out`, `q_air` and
/// `q_mass` must be finite.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first field or argument outside its domain, in order
/// (`"c_air"`, `"c_mass"`, `"g_air_out"`, `"g_air_mass"`, `"g_mass_out"`, `"t_out"`,
/// `"q_air"`, `"q_mass"`). [`Error::NoValue`] when `det` is not greater than 0 (a node has
/// no path to the outside) or a temperature is not finite.
///
/// # Example
///
/// ```
/// use ricemath_energy_basic::TwoNode;
/// // 1000 W into the air node and 500 W/K onward, outside at -5: both nodes at 5.
/// let net = TwoNode {
///     c_air: 1e6_f64,
///     c_mass: 1e7,
///     g_air_out: 100.0,
///     g_air_mass: 500.0,
///     g_mass_out: 0.0,
/// };
/// let x = ricemath_energy_basic::rc2::two_node_steady(&net, -5.0, 1000.0, 0.0).unwrap();
/// assert_eq!(x, [5.0, 5.0]);
/// ```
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

/// The time constants `[long, short]` of the network, in its time unit.
///
/// `long = -lam_fast * ((c_air * c_mass) / det)` and `short = -(1 / lam_fast)`, where
/// `lam_fast` is the faster (more negative) eigenvalue `(a11 + a22 - s) * 0.5` of the
/// module doc. The long constant is the slow mode.
///
/// Capacities and conductances must share one consistent set of units. Capacities are
/// finite and greater than 0; conductances are finite and at least 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first field outside its domain (`"c_air"`, `"c_mass"`,
/// `"g_air_out"`, `"g_air_mass"`, `"g_mass_out"`). [`Error::NoValue`] when `det` is not
/// greater than 0, or a time constant is not finite.
///
/// # Example
///
/// ```
/// use ricemath_energy_basic::TwoNode;
/// // Two equal nodes, each 1R1C with r = 1 and c = 2: both time constants are 2.
/// let net = TwoNode {
///     c_air: 2.0_f64,
///     c_mass: 2.0,
///     g_air_out: 1.0,
///     g_air_mass: 0.0,
///     g_mass_out: 1.0,
/// };
/// let tau = ricemath_energy_basic::rc2::two_node_time_constants(&net).unwrap();
/// assert_eq!(tau, [2.0, 2.0]);
/// ```
pub fn two_node_time_constants<T: Float>(net: &TwoNode<T>) -> Result<[T; 2], Error> {
    check_net(net)?;
    let det = det_of(net)?;
    let fast = lam_fast(&rates(net));
    let long = -fast * ((net.c_air * net.c_mass) / det);
    let short = -(T::from_f64(1.0) / fast);
    finite_pair(long, short)
}

/// The node temperatures `[air, mass]` after one time step `dt`.
///
/// `x(dt) = x + (exp(A dt) - I) (x - x_ss)`, with `exp(A dt) - I` from the divided
/// difference of `exp_m1` at the two eigenvalues (module doc). The inputs are constant
/// over the step (zero-order hold). `dt = 0` gives `state`.
///
/// Units must agree, as for [`two_node_steady`]. Capacities are finite and greater than 0;
/// conductances and `dt` are finite and at least 0; both elements of `state`, `t_out`,
/// `q_air` and `q_mass` are finite.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first input outside its domain, in the order of the
/// arguments: the fields of `net`, then `"dt"`, then `"state"` (either element), then
/// `"t_out"`, `"q_air"` and `"q_mass"`. [`Error::NoValue`] when `det` is not greater than 0
/// or a temperature is not finite.
///
/// # Example
///
/// ```
/// use ricemath_energy_basic::TwoNode;
/// let net = TwoNode {
///     c_air: 1.0_f64,
///     c_mass: 1.0,
///     g_air_out: 1.0,
///     g_air_mass: 0.0,
///     g_mass_out: 1.0,
/// };
/// // A zero step keeps the state.
/// let same =
///     ricemath_energy_basic::rc2::two_node_step(&net, 0.0, [20.0, 15.0], 0.0, 0.0, 0.0)
///         .unwrap();
/// assert_eq!(same, [20.0, 15.0]);
/// // tau = 1 and the outside at 0: after one time constant the air node is 1/e of its start.
/// let y = ricemath_energy_basic::rc2::two_node_step(&net, 1.0, [1.0, 0.0], 0.0, 0.0, 0.0)
///     .unwrap();
/// assert!((y[0] - (-1.0_f64).exp()).abs() < 1e-12);
/// assert_eq!(y[1], 0.0);
/// ```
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
