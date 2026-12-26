//! Uncertainty forms of the plain first-order room model calls.
use crate::Float;
use crate::propagate::{Lim, Slope, drive, require_slopes};
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError, prepare};

/// Runs the shared limits, slopes and variance for one function.
fn finish_run<T: Float, const N: usize>(
    value: T,
    values: [T; N],
    std_dev: [T; N],
    correlation: Option<[[T; N]; N]>,
    shape: ([&'static str; N], [Lim; N]),
    g: [f64; N],
    full: bool,
) -> Result<Propagated<T, N>, UncertainError> {
    let (names, limits) = shape;
    let (u, _) = prepare(std_dev, names, correlation)?;
    require_slopes(&g, &u, names, full)?;
    drive(
        value,
        values,
        std_dev,
        correlation,
        names,
        limits,
        Slope::Smooth(g),
        full,
    )
}

/// The response of the step `e = 1 - exp(-dt / (r c))` and its derivatives for `r`, `c`, `dt`.
fn response(r: f64, c: f64, dt: f64) -> (f64, [f64; 3]) {
    let tau = r * c;
    let x = dt / tau;
    let decay = libm::exp(-x);
    let e = -libm::expm1(-x);
    let d_tau = -decay * x / tau;
    (e, [d_tau * c, d_tau * r, decay / tau])
}

fn run_rc1_time_constant<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
    full: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [r, c] = values;
    let value = super::rc1_time_constant(r, c)?;
    let [rf, cf] = values.map(Float::to_f64);
    finish_run(
        value,
        values,
        std_dev,
        correlation,
        (["r", "c"], [Lim::POS, Lim::POS]),
        [cf, rf],
        full,
    )
}

fn run_rc1_steady<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
    full: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [r, t_out, q] = values;
    let value = super::rc1_steady(r, t_out, q)?;
    let [rf, _, qf] = values.map(Float::to_f64);
    finish_run(
        value,
        values,
        std_dev,
        correlation,
        (["r", "t_out", "q"], [Lim::POS, Lim::FREE, Lim::FREE]),
        [qf, 1.0, rf],
        full,
    )
}

fn run_rc1_step<T: Float>(
    values: [T; 6],
    std_dev: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
    full: bool,
) -> Result<Propagated<T, 6>, UncertainError> {
    let [r, c, dt, t0, t_out, q] = values;
    let value = super::rc1_step(r, c, dt, t0, t_out, q)?;
    let [rf, cf, dtf, t0f, to, qf] = values.map(Float::to_f64);
    let (e, [er, ec, edt]) = response(rf, cf, dtf);
    let swing = to + rf * qf - t0f;
    let g = [
        swing * er + e * qf,
        swing * ec,
        swing * edt,
        1.0 - e,
        e,
        rf * e,
    ];
    finish_run(
        value,
        values,
        std_dev,
        correlation,
        (
            ["r", "c", "dt", "t0", "t_out", "q"],
            [
                Lim::POS,
                Lim::POS,
                Lim::NONNEG,
                Lim::FREE,
                Lim::FREE,
                Lim::FREE,
            ],
        ),
        g,
        full,
    )
}

fn run_rc1_heat_for_setpoint<T: Float>(
    values: [T; 6],
    std_dev: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
    full: bool,
) -> Result<Propagated<T, 6>, UncertainError> {
    let [r, c, dt, t0, t_out, t_set] = values;
    let value = super::rc1_heat_for_setpoint(r, c, dt, t0, t_out, t_set)?;
    let [rf, cf, dtf, t0f, _, ts] = values.map(Float::to_f64);
    let (e, [er, ec, edt]) = response(rf, cf, dtf);
    let out = value.to_f64();
    // heat = (t0 - t_out + (t_set - t0) / e) / r
    let de = -(ts - t0f) / (e * e * rf);
    let g = [
        -out / rf + de * er,
        de * ec,
        de * edt,
        (1.0 - 1.0 / e) / rf,
        -1.0 / rf,
        1.0 / (e * rf),
    ];
    finish_run(
        value,
        values,
        std_dev,
        correlation,
        (
            ["r", "c", "dt", "t0", "t_out", "t_set"],
            [
                Lim::POS,
                Lim::POS,
                Lim::POS,
                Lim::FREE,
                Lim::FREE,
                Lim::FREE,
            ],
        ),
        g,
        full,
    )
}

/// Propagates input standard deviations through [`super::rc1_time_constant`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `r, c`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::rc1::rc1_time_constant_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(rc1_time_constant_u(Measured::exact(0.01_f64), Measured::exact(1e6_f64)).is_ok());
/// ```
/// # See also
/// [`super::rc1_time_constant`] and [`crate::uncertain::Measured`].
///
/// # References
///
/// - Same method as [`rc1_time_constant`].
pub fn rc1_time_constant_u<T: Float>(
    r: Measured<T>,
    c: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run_rc1_time_constant(
        [r.value(), c.value()],
        [r.std_dev(), c.std_dev()],
        None,
        false,
    )?
    .output)
}

/// Propagates input standard deviations through [`super::rc1_time_constant`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `r, c`.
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
/// use ricemath_energy_basic::rc1::rc1_time_constant_propagate;
/// assert!(rc1_time_constant_propagate([0.01, 1e6], [0.0_f64; 2], None).is_ok());
/// ```
/// # See also
/// [`super::rc1_time_constant`] and [`crate::uncertain::Measured`].
///
/// # References
///
/// - Same method as [`rc1_time_constant`].
pub fn rc1_time_constant_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    run_rc1_time_constant(values, std_dev, correlation, true)
}

/// Propagates input standard deviations through [`super::rc1_steady`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `r, t_out, q`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::rc1::rc1_steady_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(rc1_steady_u(Measured::exact(0.01_f64), Measured::exact(0.0_f64), Measured::exact(1000.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::rc1_steady`] and [`crate::uncertain::Measured`].
///
/// # References
///
/// - Same method as [`rc1_steady`].
pub fn rc1_steady_u<T: Float>(
    r: Measured<T>,
    t_out: Measured<T>,
    q: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run_rc1_steady(
        [r.value(), t_out.value(), q.value()],
        [r.std_dev(), t_out.std_dev(), q.std_dev()],
        None,
        false,
    )?
    .output)
}

/// Propagates input standard deviations through [`super::rc1_steady`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `r, t_out, q`.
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
/// use ricemath_energy_basic::rc1::rc1_steady_propagate;
/// assert!(rc1_steady_propagate([0.01, 0.0, 1000.0], [0.0_f64; 3], None).is_ok());
/// ```
/// # See also
/// [`super::rc1_steady`] and [`crate::uncertain::Measured`].
///
/// # References
///
/// - Same method as [`rc1_steady`].
pub fn rc1_steady_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    run_rc1_steady(values, std_dev, correlation, true)
}

/// Propagates input standard deviations through [`super::rc1_step`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `r, c, dt, t0, t_out, q`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::rc1::rc1_step_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(rc1_step_u(Measured::exact(0.01_f64), Measured::exact(1e6_f64), Measured::exact(600.0_f64), Measured::exact(20.0_f64), Measured::exact(0.0_f64), Measured::exact(0.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::rc1_step`] and [`crate::uncertain::Measured`].
///
/// # References
///
/// - Same method as [`rc1_step`].
pub fn rc1_step_u<T: Float>(
    r: Measured<T>,
    c: Measured<T>,
    dt: Measured<T>,
    t0: Measured<T>,
    t_out: Measured<T>,
    q: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run_rc1_step(
        [
            r.value(),
            c.value(),
            dt.value(),
            t0.value(),
            t_out.value(),
            q.value(),
        ],
        [
            r.std_dev(),
            c.std_dev(),
            dt.std_dev(),
            t0.std_dev(),
            t_out.std_dev(),
            q.std_dev(),
        ],
        None,
        false,
    )?
    .output)
}

/// Propagates input standard deviations through [`super::rc1_step`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `r, c, dt, t0, t_out, q`.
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
/// use ricemath_energy_basic::rc1::rc1_step_propagate;
/// assert!(rc1_step_propagate([0.01, 1e6, 600.0, 20.0, 0.0, 0.0], [0.0_f64; 6], None).is_ok());
/// ```
/// # See also
/// [`super::rc1_step`] and [`crate::uncertain::Measured`].
///
/// # References
///
/// - Same method as [`rc1_step`].
pub fn rc1_step_propagate<T: Float>(
    values: [T; 6],
    std_dev: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<Propagated<T, 6>, UncertainError> {
    run_rc1_step(values, std_dev, correlation, true)
}

/// Propagates input standard deviations through [`super::rc1_heat_for_setpoint`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `r, c, dt, t0, t_out, t_set`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::rc1::rc1_heat_for_setpoint_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(rc1_heat_for_setpoint_u(Measured::exact(0.01_f64), Measured::exact(1e6_f64), Measured::exact(600.0_f64), Measured::exact(18.0_f64), Measured::exact(0.0_f64), Measured::exact(20.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::rc1_heat_for_setpoint`] and [`crate::uncertain::Measured`].
///
/// # References
///
/// - Same method as [`rc1_heat_for_setpoint`].
pub fn rc1_heat_for_setpoint_u<T: Float>(
    r: Measured<T>,
    c: Measured<T>,
    dt: Measured<T>,
    t0: Measured<T>,
    t_out: Measured<T>,
    t_set: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run_rc1_heat_for_setpoint(
        [
            r.value(),
            c.value(),
            dt.value(),
            t0.value(),
            t_out.value(),
            t_set.value(),
        ],
        [
            r.std_dev(),
            c.std_dev(),
            dt.std_dev(),
            t0.std_dev(),
            t_out.std_dev(),
            t_set.std_dev(),
        ],
        None,
        false,
    )?
    .output)
}

/// Propagates input standard deviations through [`super::rc1_heat_for_setpoint`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `r, c, dt, t0, t_out, t_set`.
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
/// use ricemath_energy_basic::rc1::rc1_heat_for_setpoint_propagate;
/// assert!(rc1_heat_for_setpoint_propagate([0.01, 1e6, 600.0, 18.0, 0.0, 20.0], [0.0_f64; 6], None).is_ok());
/// ```
/// # See also
/// [`super::rc1_heat_for_setpoint`] and [`crate::uncertain::Measured`].
///
/// # References
///
/// - Same method as [`rc1_heat_for_setpoint`].
pub fn rc1_heat_for_setpoint_propagate<T: Float>(
    values: [T; 6],
    std_dev: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<Propagated<T, 6>, UncertainError> {
    run_rc1_heat_for_setpoint(values, std_dev, correlation, true)
}
