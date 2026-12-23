//! Uncertainty forms of the plain scalar calls.
use crate::Float;
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError};

/// Propagates input standard deviations through [`super::sherman_grimsrud_flow`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `ela, dt, wind, c_stack, c_wind`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::infiltration::sherman_grimsrud_flow_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(sherman_grimsrud_flow_u(Measured::exact(100.0_f64), Measured::exact(16.0_f64), Measured::exact(3.0_f64), Measured::exact(1.0_f64), Measured::exact(1.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::sherman_grimsrud_flow`] and [`crate::uncertain::Measured`].
pub fn sherman_grimsrud_flow_u<T: Float>(
    ela: Measured<T>,
    dt: Measured<T>,
    wind: Measured<T>,
    c_stack: Measured<T>,
    c_wind: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(
        0,
        [
            ela.value(),
            dt.value(),
            wind.value(),
            c_stack.value(),
            c_wind.value(),
        ],
        [
            ela.std_dev(),
            dt.std_dev(),
            wind.std_dev(),
            c_stack.std_dev(),
            c_wind.std_dev(),
        ],
        None,
        false,
    )?
    .output)
}

/// Propagates input standard deviations through [`super::sherman_grimsrud_flow`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `ela, dt, wind, c_stack, c_wind`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// The optional correlation matrix must be symmetric, positive semidefinite, with unit diagonal.
/// All partial derivatives are returned, including those of exact inputs.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::infiltration::sherman_grimsrud_flow_propagate;
/// assert!(sherman_grimsrud_flow_propagate([100.0, 16.0, 3.0, 1.0, 1.0], [0.0_f64; 5], None).is_ok());
/// ```
/// # See also
/// [`super::sherman_grimsrud_flow`] and [`crate::uncertain::Measured`].
pub fn sherman_grimsrud_flow_propagate<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    run(0, values, std_dev, correlation, true)
}

/// Propagates input standard deviations through [`super::enhanced_flow`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `c, n, dt, wind, c_stack, c_wind, shelter`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::infiltration::enhanced_flow_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(enhanced_flow_u(Measured::exact(0.05_f64), Measured::exact(0.6_f64), Measured::exact(16.0_f64), Measured::exact(3.0_f64), Measured::exact(1.0_f64), Measured::exact(1.0_f64), Measured::exact(0.8_f64)).is_ok());
/// ```
/// # See also
/// [`super::enhanced_flow`] and [`crate::uncertain::Measured`].
pub fn enhanced_flow_u<T: Float>(
    c: Measured<T>,
    n: Measured<T>,
    dt: Measured<T>,
    wind: Measured<T>,
    c_stack: Measured<T>,
    c_wind: Measured<T>,
    shelter: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(
        1,
        [
            c.value(),
            n.value(),
            dt.value(),
            wind.value(),
            c_stack.value(),
            c_wind.value(),
            shelter.value(),
        ],
        [
            c.std_dev(),
            n.std_dev(),
            dt.std_dev(),
            wind.std_dev(),
            c_stack.std_dev(),
            c_wind.std_dev(),
            shelter.std_dev(),
        ],
        None,
        false,
    )?
    .output)
}

/// Propagates input standard deviations through [`super::enhanced_flow`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `c, n, dt, wind, c_stack, c_wind, shelter`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// The optional correlation matrix must be symmetric, positive semidefinite, with unit diagonal.
/// All partial derivatives are returned, including those of exact inputs.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::infiltration::enhanced_flow_propagate;
/// assert!(enhanced_flow_propagate([0.05, 0.6, 16.0, 3.0, 1.0, 1.0, 0.8], [0.0_f64; 7], None).is_ok());
/// ```
/// # See also
/// [`super::enhanced_flow`] and [`crate::uncertain::Measured`].
pub fn enhanced_flow_propagate<T: Float>(
    values: [T; 7],
    std_dev: [T; 7],
    correlation: Option<[[T; 7]; 7]>,
) -> Result<Propagated<T, 7>, UncertainError> {
    run(1, values, std_dev, correlation, true)
}

/// Propagates input standard deviations through [`super::air_changes_per_hour`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `flow, volume`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::infiltration::air_changes_per_hour_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(air_changes_per_hour_u(Measured::exact(0.05_f64), Measured::exact(360.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::air_changes_per_hour`] and [`crate::uncertain::Measured`].
pub fn air_changes_per_hour_u<T: Float>(
    flow: Measured<T>,
    volume: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(
        2,
        [flow.value(), volume.value()],
        [flow.std_dev(), volume.std_dev()],
        None,
        false,
    )?
    .output)
}

/// Propagates input standard deviations through [`super::air_changes_per_hour`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `flow, volume`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// The optional correlation matrix must be symmetric, positive semidefinite, with unit diagonal.
/// All partial derivatives are returned, including those of exact inputs.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::infiltration::air_changes_per_hour_propagate;
/// assert!(air_changes_per_hour_propagate([0.05, 360.0], [0.0_f64; 2], None).is_ok());
/// ```
/// # See also
/// [`super::air_changes_per_hour`] and [`crate::uncertain::Measured`].
pub fn air_changes_per_hour_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    run(2, values, std_dev, correlation, true)
}

/// Propagates input standard deviations through [`super::ach_from_decay`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `c0, c1, c_out, dt`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::infiltration::ach_from_decay_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(ach_from_decay_u(Measured::exact(1000.0_f64), Measured::exact(500.0_f64), Measured::exact(100.0_f64), Measured::exact(2.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::ach_from_decay`] and [`crate::uncertain::Measured`].
pub fn ach_from_decay_u<T: Float>(
    c0: Measured<T>,
    c1: Measured<T>,
    c_out: Measured<T>,
    dt: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(
        3,
        [c0.value(), c1.value(), c_out.value(), dt.value()],
        [c0.std_dev(), c1.std_dev(), c_out.std_dev(), dt.std_dev()],
        None,
        false,
    )?
    .output)
}

/// Propagates input standard deviations through [`super::ach_from_decay`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `c0, c1, c_out, dt`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// The optional correlation matrix must be symmetric, positive semidefinite, with unit diagonal.
/// All partial derivatives are returned, including those of exact inputs.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::infiltration::ach_from_decay_propagate;
/// assert!(ach_from_decay_propagate([1000.0, 500.0, 100.0, 2.0], [0.0_f64; 4], None).is_ok());
/// ```
/// # See also
/// [`super::ach_from_decay`] and [`crate::uncertain::Measured`].
pub fn ach_from_decay_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    run(3, values, std_dev, correlation, true)
}

/// Propagates input standard deviations through [`super::ach_from_constant_injection`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `rate, conc, c_out, volume`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::infiltration::ach_from_constant_injection_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(ach_from_constant_injection_u(Measured::exact(0.01_f64), Measured::exact(0.002_f64), Measured::exact(0.0004_f64), Measured::exact(360.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::ach_from_constant_injection`] and [`crate::uncertain::Measured`].
pub fn ach_from_constant_injection_u<T: Float>(
    rate: Measured<T>,
    conc: Measured<T>,
    c_out: Measured<T>,
    volume: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(
        4,
        [rate.value(), conc.value(), c_out.value(), volume.value()],
        [
            rate.std_dev(),
            conc.std_dev(),
            c_out.std_dev(),
            volume.std_dev(),
        ],
        None,
        false,
    )?
    .output)
}

/// Propagates input standard deviations through [`super::ach_from_constant_injection`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `rate, conc, c_out, volume`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// The optional correlation matrix must be symmetric, positive semidefinite, with unit diagonal.
/// All partial derivatives are returned, including those of exact inputs.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::infiltration::ach_from_constant_injection_propagate;
/// assert!(ach_from_constant_injection_propagate([0.01, 0.002, 0.0004, 360.0], [0.0_f64; 4], None).is_ok());
/// ```
/// # See also
/// [`super::ach_from_constant_injection`] and [`crate::uncertain::Measured`].
pub fn ach_from_constant_injection_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    run(4, values, std_dev, correlation, true)
}

fn run<T: Float, const N: usize>(
    kind: usize,
    values: [T; N],
    std_dev: [T; N],
    correlation: Option<[[T; N]; N]>,
    full: bool,
) -> Result<Propagated<T, N>, UncertainError> {
    use crate::uncertain::{deviation, finish, near, prepare, unavailable};
    let [a, b, c, d, e, f, h] = core::array::from_fn(|i| values.get(i).copied().unwrap_or(T::ZERO));
    let (value, names, bounded) = match kind {
        0 => (
            super::sherman_grimsrud_flow(a, b, c, d, e)?,
            ["ela", "dt", "wind", "c_stack", "c_wind", "", ""],
            [true, false, true, true, true, false, false],
        ),
        1 => (
            super::enhanced_flow(a, b, c, d, e, f, h)?,
            ["c", "n", "dt", "wind", "c_stack", "c_wind", "shelter"],
            [true, true, false, true, true, true, true],
        ),
        2 => (
            super::air_changes_per_hour(a, b)?,
            ["flow", "volume", "", "", "", "", ""],
            [true, true, false, false, false, false, false],
        ),
        3 => (
            super::ach_from_decay(a, b, c, d)?,
            ["c0", "c1", "c_out", "dt", "", "", ""],
            [false, false, false, true, false, false, false],
        ),
        _ => (
            super::ach_from_constant_injection(a, b, c, d)?,
            ["rate", "conc", "c_out", "volume", "", "", ""],
            [true, false, false, true, false, false, false],
        ),
    };
    let names = core::array::from_fn(|i| names.get(i).copied().unwrap_or("input"));
    let (u, l) = prepare(std_dev, names, correlation)?;
    let mut warning =
        values
            .iter()
            .zip(u)
            .zip(bounded)
            .zip(names)
            .find_map(|(((v, u), bounded), name)| {
                if bounded && u > 0.0 && v.to_f64() <= 2.0 * u {
                    near(name)
                } else {
                    None
                }
            });
    let [a, b, c, d, e, f, h] = [a, b, c, d, e, f, h].map(Float::to_f64);
    let mut g = [0.0; 7];
    match kind {
        0 => {
            let rad = d * b.abs() + e * c * c;
            let root = libm::sqrt(rad);
            g = [
                root,
                a * d * b.signum() / (2.0 * root),
                a * e * c / root,
                a * b.abs() / (2.0 * root),
                a * c * c / (2.0 * root),
                0.0,
                0.0,
            ];
            if rad == 0.0 {
                g = [0.0, f64::NAN, f64::NAN, f64::NAN, f64::NAN, 0.0, 0.0];
            }
            let ub = u.get(1).copied().unwrap_or(0.0);
            if ub > 0.0 && b.abs() <= 2.0 * ub && d > 0.0 {
                if root == 0.0 {
                    return Err(unavailable(
                        "dt has no finite derivative at zero driving pressure",
                    ));
                }
                warning = near("dt");
                // Compare whole gradients for the two signs of dt.
                let mut other = g;
                other[1] = -other[1];
                let x = core::array::from_fn(|i| g.get(i).copied().unwrap_or(0.0));
                let y = core::array::from_fn(|i| other.get(i).copied().unwrap_or(0.0));
                if deviation(y, u, &l) > deviation(x, u, &l) {
                    g = other;
                }
            }
        }
        1 => {
            let p = libm::pow(c.abs(), b);
            let q = libm::pow(h * d, 2.0 * b);
            let stack = a * e * p;
            let wind = a * f * q;
            let norm = libm::sqrt(stack * stack + wind * wind);
            let s = stack / norm;
            let w = wind / norm;
            g = [
                s * e * p + w * f * q,
                s * stack * libm::log(c.abs()) + w * wind * 2.0 * libm::log(h * d),
                s * a * e * b * libm::pow(c.abs(), b - 1.0) * c.signum(),
                w * a * f * 2.0 * b * libm::pow(h * d, 2.0 * b - 1.0) * h,
                s * a * p,
                w * a * q,
                w * a * f * 2.0 * b * libm::pow(h * d, 2.0 * b - 1.0) * d,
            ];
            if c == 0.0 && b > 0.5 && wind > 0.0 {
                g[2] = 0.0;
            }
            if c == 0.0 && wind > 0.0 {
                g[1] = w * wind * 2.0 * libm::log(h * d);
            }
            if h * d == 0.0 && stack > 0.0 {
                g[1] = s * stack * libm::log(c.abs());
                if b > 0.25 {
                    g[3] = 0.0;
                    g[6] = 0.0;
                }
            }
            if a == 0.0 {
                g[0] = libm::sqrt((e * p) * (e * p) + (f * q) * (f * q));
            }
            let uc = u.get(2).copied().unwrap_or(0.0);
            if uc > 0.0 && c.abs() <= 2.0 * uc && e > 0.0 {
                if b < 0.5 || (wind == 0.0 && b < 1.0) {
                    return Err(unavailable("dt has no finite single derivative near zero"));
                }
                warning = near("dt");
            }
            let un = u.get(1).copied().unwrap_or(0.0);
            if un > 0.0 && b + 2.0 * un >= 1.0 {
                warning = near("n");
            }
        }
        2 => {
            g[0] = 3600.0 / b;
            g[1] = -(3600.0 * a / b) / b;
        }
        3 => {
            g[0] = 1.0 / ((a - c) * d);
            g[1] = -1.0 / ((b - c) * d);
            g[2] = (1.0 / (b - c) - 1.0 / (a - c)) / d;
            g[3] = -value.to_f64() / d;
        }
        _ => {
            g[0] = 1.0 / ((b - c) * d);
            g[1] = -value.to_f64() / (b - c);
            g[2] = value.to_f64() / (b - c);
            g[3] = -value.to_f64() / d;
        }
    }
    if kind >= 3 {
        for i in 0..if kind == 3 { 2 } else { 1 } {
            let mut delta = [0.0; N];
            let index = if kind == 3 { i } else { 1 };
            if let Some(v) = delta.get_mut(index) {
                *v = 1.0;
            }
            if let Some(v) = delta.get_mut(2) {
                *v = -1.0;
            }
            let input = if kind == 3 && i == 0 { a } else { b };
            if input - c <= 2.0 * deviation(delta, u, &l) && deviation(delta, u, &l) > 0.0 {
                warning = near(names.get(index).copied().unwrap_or("concentration"));
            }
        }
    }
    for (i, v) in g.iter().enumerate().take(N) {
        if !v.is_finite() && (full || u.get(i).copied().unwrap_or(0.0) > 0.0) {
            return Err(unavailable(names.get(i).copied().unwrap_or("input")));
        }
    }
    finish(
        value,
        core::array::from_fn(|i| g.get(i).copied().unwrap_or(0.0)),
        u,
        &l,
        warning,
        full,
    )
}
