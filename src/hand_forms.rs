//! Forms with uncertainty (`_u`) of the functions that take a struct: the two-node network and
//! the 5R1C building.
//!
//! The rule is first order for independent inputs, `s^2 = sum (df/dx_i s_i)^2`. The slopes are
//! central differences of the plain function in `f64` (see `numeric_slope`). The value of each
//! result is the plain result, bit for bit. An input with the standard deviation 0 is not varied.

use crate::iso13790::{FiveRoneC, FiveRoneCInput, FiveRoneCState};
use crate::numeric_slope::std_devs;
use crate::uncertain::{Measured, Uncertain, UncertainError, Warning};
use crate::{Float, TwoNode, iso13790, rc2};

/// Pairs the plain values with their standard deviations and the warning.
fn pair<T: Float, const M: usize>(
    value: [T; M],
    std_dev: [f64; M],
    warning: Option<Warning>,
) -> [Uncertain<T>; M] {
    let mut s = std_dev.into_iter();
    value.map(|value| Uncertain {
        value,
        std_dev: T::from_f64(s.next().unwrap_or(0.0)),
        warning,
    })
}

/// Splits measured inputs into their values and standard deviations in `f64`.
fn split<T: Float, const N: usize>(m: [Measured<T>; N]) -> ([f64; N], [f64; N]) {
    (
        m.each_ref().map(|v| v.value().to_f64()),
        m.each_ref().map(|v| v.std_dev().to_f64()),
    )
}

/// The fields of [`TwoNode`] as an array, in the order of the struct.
fn net_array<T: Copy>(n: &TwoNode<T>) -> [T; 5] {
    [n.c_air, n.c_mass, n.g_air_out, n.g_air_mass, n.g_mass_out]
}

/// The [`TwoNode`] of five numbers in the order of the struct.
fn net_of<T>([c_air, c_mass, g_air_out, g_air_mass, g_mass_out]: [T; 5]) -> TwoNode<T> {
    TwoNode {
        c_air,
        c_mass,
        g_air_out,
        g_air_mass,
        g_mass_out,
    }
}

/// The values of a [`TwoNode`] of measured numbers.
fn net_values<T: Float>(n: &TwoNode<Measured<T>>) -> TwoNode<T> {
    net_of(net_array(n).each_ref().map(Measured::value))
}

const NET_NAMES: [&str; 5] = ["c_air", "c_mass", "g_air_out", "g_air_mass", "g_mass_out"];

/// [`rc2::two_node_steady`] with a standard deviation for each input.
///
/// # Usage
/// Give the inputs of the plain call as `Measured` numbers. The two results are the steady
/// temperatures of the air node and of the mass node. The value is the plain result, bit for bit.
/// The standard deviation is first order for independent inputs.
///
/// # Examples
/// ```
/// use ricemath_energy_basic::TwoNode;
/// use ricemath_energy_basic::rc2::two_node_steady_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// let m = |v: f64| Measured::new(v, 0.0).unwrap();
/// let net = TwoNode {
///     c_air: m(1000.0),
///     c_mass: m(2000.0),
///     g_air_out: m(10.0),
///     g_air_mass: m(5.0),
///     g_mass_out: m(1.0),
/// };
/// let t_out = Measured::new(0.0, 0.5).unwrap();
/// let [air, _mass] = two_node_steady_u(&net, t_out, m(100.0), m(0.0)).unwrap();
/// assert!((air.std_dev - 0.5).abs() < 1e-9);
/// ```
///
/// # Errors
/// The errors of the plain function, and `Unavailable` when a result has no single finite slope.
///
/// # See also
/// [`rc2::two_node_steady`].
///
/// # References
/// Same method as `two_node_steady`.
pub fn two_node_steady_u<T: Float>(
    net: &TwoNode<Measured<T>>,
    t_out: Measured<T>,
    q_air: Measured<T>,
    q_mass: Measured<T>,
) -> Result<[Uncertain<T>; 2], UncertainError> {
    let [a, b, c] = [t_out, q_air, q_mass].each_ref().map(Measured::value);
    let value = rc2::two_node_steady(&net_values(net), a, b, c)?;
    let [c0, c1, c2, c3, c4] = net_array(net);
    let (x, u) = split([c0, c1, c2, c3, c4, t_out, q_air, q_mass]);
    let f = |x: &[f64; 8]| {
        let [n0, n1, n2, n3, n4, t, qa, qm] = *x;
        rc2::two_node_steady(&net_of([n0, n1, n2, n3, n4]), t, qa, qm).ok()
    };
    let [n0, n1, n2, n3, n4] = NET_NAMES;
    let names = [n0, n1, n2, n3, n4, "t_out", "q_air", "q_mass"];
    let (s, w) = std_devs(f, &names, &x, &u)?;
    Ok(pair(value, s, w))
}

/// [`rc2::two_node_step`] with a standard deviation for each input.
///
/// # Usage
/// Give the inputs of the plain call as `Measured` numbers; `state` is the two start
/// temperatures. The results are the temperatures at the end of the step. The value is the plain
/// result, bit for bit. The standard deviation is first order for independent inputs.
///
/// # Examples
/// ```
/// use ricemath_energy_basic::TwoNode;
/// use ricemath_energy_basic::rc2::two_node_step_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// let m = |v: f64| Measured::new(v, 0.0).unwrap();
/// let net = TwoNode {
///     c_air: m(1000.0),
///     c_mass: m(2000.0),
///     g_air_out: m(10.0),
///     g_air_mass: m(5.0),
///     g_mass_out: m(1.0),
/// };
/// let t0 = Measured::new(20.0, 0.1).unwrap();
/// let [air, _mass] =
///     two_node_step_u(&net, m(60.0), [t0, m(20.0)], m(0.0), m(100.0), m(0.0)).unwrap();
/// assert!(air.std_dev > 0.0);
/// ```
///
/// # Errors
/// The errors of the plain function, and `Unavailable` when a result has no single finite slope.
///
/// # See also
/// [`rc2::two_node_step`].
///
/// # References
/// Same method as `two_node_step`.
pub fn two_node_step_u<T: Float>(
    net: &TwoNode<Measured<T>>,
    dt: Measured<T>,
    state: [Measured<T>; 2],
    t_out: Measured<T>,
    q_air: Measured<T>,
    q_mass: Measured<T>,
) -> Result<[Uncertain<T>; 2], UncertainError> {
    let [s0, s1] = state;
    let [d, a, b, c] = [dt, t_out, q_air, q_mass].each_ref().map(Measured::value);
    let value = rc2::two_node_step(&net_values(net), d, [s0.value(), s1.value()], a, b, c)?;
    let [c0, c1, c2, c3, c4] = net_array(net);
    let (x, u) = split([c0, c1, c2, c3, c4, dt, s0, s1, t_out, q_air, q_mass]);
    let f = |x: &[f64; 11]| {
        let [n0, n1, n2, n3, n4, d, y0, y1, t, qa, qm] = *x;
        rc2::two_node_step(&net_of([n0, n1, n2, n3, n4]), d, [y0, y1], t, qa, qm).ok()
    };
    let [n0, n1, n2, n3, n4] = NET_NAMES;
    let names = [
        n0, n1, n2, n3, n4, "dt", "state0", "state1", "t_out", "q_air", "q_mass",
    ];
    let (s, w) = std_devs(f, &names, &x, &u)?;
    Ok(pair(value, s, w))
}

/// The state of one 5R1C step with a standard deviation for each temperature.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct FiveRoneCStateU<T> {
    /// Mass temperature at the end of the step.
    pub mass_end: Uncertain<T>,
    /// Mass temperature over the step (the mean).
    pub mass_mean: Uncertain<T>,
    /// Surface temperature at the mean mass temperature.
    pub surface: Uncertain<T>,
    /// Air temperature at the mean mass temperature.
    pub air: Uncertain<T>,
}

const BUILDING_NAMES: [&str; 6] = ["h_ve", "h_is", "h_w", "h_ms", "h_em", "c_m"];
const INPUT_NAMES: [&str; 5] = ["t_sup", "t_ext", "phi_air", "phi_surface", "phi_mass"];

/// The fields of a building as an array, in the order of the struct.
fn building_array<T: Copy>(b: &FiveRoneC<T>) -> [T; 6] {
    [b.h_ve, b.h_is, b.h_w, b.h_ms, b.h_em, b.c_m]
}

/// The building of six numbers in the order of the struct.
fn building_of<T>(v: [T; 6]) -> FiveRoneC<T> {
    let [a, b, c, d, e, f] = v;
    FiveRoneC {
        h_ve: a,
        h_is: b,
        h_w: c,
        h_ms: d,
        h_em: e,
        c_m: f,
    }
}

/// The input of five numbers in the order of the struct.
fn input_of<T>([t_sup, t_ext, phi_air, phi_surface, phi_mass]: [T; 5]) -> FiveRoneCInput<T> {
    FiveRoneCInput {
        t_sup,
        t_ext,
        phi_air,
        phi_surface,
        phi_mass,
    }
}

/// The fields of the input as an array, in the order of the struct.
fn input_array<T: Copy>(i: &FiveRoneCInput<T>) -> [T; 5] {
    [i.t_sup, i.t_ext, i.phi_air, i.phi_surface, i.phi_mass]
}

/// The state as an array of four numbers.
fn state_array<T: Copy>(s: &FiveRoneCState<T>) -> [T; 4] {
    [s.mass_end, s.mass_mean, s.surface, s.air]
}

/// Common part of the three 5R1C forms: the 13 inputs in a flat array.
type Plain<T> =
    fn(&FiveRoneC<T>, T, T, &FiveRoneCInput<T>) -> Result<FiveRoneCState<T>, crate::Error>;

/// Runs a plain 5R1C step and its propagation.
fn run_state<T: Float>(
    plain: Plain<T>,
    plain64: Plain<f64>,
    building: &FiveRoneC<Measured<T>>,
    dt: Measured<T>,
    mass: Measured<T>,
    input: &FiveRoneCInput<Measured<T>>,
) -> Result<FiveRoneCStateU<T>, UncertainError> {
    let b = building_of(building_array(building).each_ref().map(Measured::value));
    let i = input_of(input_array(input).each_ref().map(Measured::value));
    let value = state_array(&plain(&b, dt.value(), mass.value(), &i)?);
    let [b0, b1, b2, b3, b4, b5] = building_array(building);
    let [i0, i1, i2, i3, i4] = input_array(input);
    let (x, u) = split([b0, b1, b2, b3, b4, b5, dt, mass, i0, i1, i2, i3, i4]);
    let f = |x: &[f64; 13]| {
        let [h0, h1, h2, h3, h4, h5, d, m, t0, t1, t2, t3, t4] = *x;
        plain64(
            &building_of([h0, h1, h2, h3, h4, h5]),
            d,
            m,
            &input_of([t0, t1, t2, t3, t4]),
        )
        .ok()
        .map(|s| state_array(&s))
    };
    let [n0, n1, n2, n3, n4, n5] = BUILDING_NAMES;
    let [m0, m1, m2, m3, m4] = INPUT_NAMES;
    let names = [n0, n1, n2, n3, n4, n5, "dt", "mass", m0, m1, m2, m3, m4];
    let (s, w) = std_devs(f, &names, &x, &u)?;
    let [mass_end, mass_mean, surface, air] = pair(value, s, w);
    Ok(FiveRoneCStateU {
        mass_end,
        mass_mean,
        surface,
        air,
    })
}

/// [`iso13790::iso13790_5r1c_step_cn`] with a standard deviation for each input.
///
/// # Usage
/// Give the inputs of the plain call as `Measured` numbers. The value of each temperature is the
/// plain result, bit for bit. The standard deviation is first order for independent inputs.
///
/// # Examples
/// ```
/// use ricemath_energy_basic::iso13790::{FiveRoneC, FiveRoneCInput, iso13790_5r1c_step_cn_u};
/// use ricemath_energy_basic::uncertain::Measured;
/// let m = |v: f64| Measured::new(v, 0.0).unwrap();
/// let building = FiveRoneC {
///     h_ve: m(20.0),
///     h_is: m(450.0),
///     h_w: m(30.0),
///     h_ms: m(900.0),
///     h_em: m(50.0),
///     c_m: m(2.0e7),
/// };
/// let input = FiveRoneCInput {
///     t_sup: m(0.0),
///     t_ext: Measured::new(0.0, 0.5).unwrap(),
///     phi_air: m(500.0),
///     phi_surface: m(0.0),
///     phi_mass: m(0.0),
/// };
/// let state = iso13790_5r1c_step_cn_u(&building, m(3600.0), m(20.0), &input).unwrap();
/// assert!(state.air.std_dev >= 0.0);
/// ```
///
/// # Errors
/// The errors of the plain function, and `Unavailable` when a result has no single finite slope.
///
/// # See also
/// [`iso13790::iso13790_5r1c_step_cn`].
///
/// # References
/// Same method as `iso13790_5r1c_step_cn`.
pub fn iso13790_5r1c_step_cn_u<T: Float>(
    building: &FiveRoneC<Measured<T>>,
    dt: Measured<T>,
    mass: Measured<T>,
    input: &FiveRoneCInput<Measured<T>>,
) -> Result<FiveRoneCStateU<T>, UncertainError> {
    run_state(
        iso13790::iso13790_5r1c_step_cn::<T>,
        iso13790::iso13790_5r1c_step_cn::<f64>,
        building,
        dt,
        mass,
        input,
    )
}

/// [`iso13790::iso13790_5r1c_step_exact`] with a standard deviation for each input.
///
/// # Usage
/// As [`iso13790_5r1c_step_cn_u`], for the exact step.
///
/// # Errors
/// The errors of the plain function, and `Unavailable` when a result has no single finite slope.
///
/// # See also
/// [`iso13790::iso13790_5r1c_step_exact`].
///
/// # References
/// Same method as `iso13790_5r1c_step_exact`.
pub fn iso13790_5r1c_step_exact_u<T: Float>(
    building: &FiveRoneC<Measured<T>>,
    dt: Measured<T>,
    mass: Measured<T>,
    input: &FiveRoneCInput<Measured<T>>,
) -> Result<FiveRoneCStateU<T>, UncertainError> {
    run_state(
        iso13790::iso13790_5r1c_step_exact::<T>,
        iso13790::iso13790_5r1c_step_exact::<f64>,
        building,
        dt,
        mass,
        input,
    )
}

/// [`iso13790::iso13790_5r1c_demand_cn`] with a standard deviation for each input.
///
/// # Usage
/// Give the inputs of the plain call as `Measured` numbers. The value is the plain result, bit
/// for bit. The standard deviation is first order for independent inputs.
///
/// # Errors
/// The errors of the plain function, and `Unavailable` when the result has no single finite slope.
///
/// # See also
/// [`iso13790::iso13790_5r1c_demand_cn`].
///
/// # References
/// Same method as `iso13790_5r1c_demand_cn`.
pub fn iso13790_5r1c_demand_cn_u<T: Float>(
    building: &FiveRoneC<Measured<T>>,
    dt: Measured<T>,
    mass: Measured<T>,
    input: &FiveRoneCInput<Measured<T>>,
    set_air: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let b = building_of(building_array(building).each_ref().map(Measured::value));
    let i = input_of(input_array(input).each_ref().map(Measured::value));
    let value =
        iso13790::iso13790_5r1c_demand_cn(&b, dt.value(), mass.value(), &i, set_air.value())?;
    let [b0, b1, b2, b3, b4, b5] = building_array(building);
    let [i0, i1, i2, i3, i4] = input_array(input);
    let (x, u) = split([
        b0, b1, b2, b3, b4, b5, dt, mass, i0, i1, i2, i3, i4, set_air,
    ]);
    let f = |x: &[f64; 14]| {
        let [h0, h1, h2, h3, h4, h5, d, m, t0, t1, t2, t3, t4, s] = *x;
        iso13790::iso13790_5r1c_demand_cn(
            &building_of([h0, h1, h2, h3, h4, h5]),
            d,
            m,
            &input_of([t0, t1, t2, t3, t4]),
            s,
        )
        .ok()
        .map(|v| [v])
    };
    let [n0, n1, n2, n3, n4, n5] = BUILDING_NAMES;
    let [m0, m1, m2, m3, m4] = INPUT_NAMES;
    let names = [
        n0, n1, n2, n3, n4, n5, "dt", "mass", m0, m1, m2, m3, m4, "set_air",
    ];
    let (s, w) = std_devs(f, &names, &x, &u)?;
    let [result] = pair([value], s, w);
    Ok(result)
}
