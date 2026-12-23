//! Uncertainty forms of the plain scalar calls.
use crate::Float;
use crate::propagate::{Lim, Seam, Slope, drive};
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError};

/// Propagates input standard deviations through [`super::stack_pressure`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `rho_out, g, height, t_in, t_out`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::power_law::stack_pressure_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(stack_pressure_u(Measured::exact(1.2_f64), Measured::exact(9.81_f64), Measured::exact(10.0_f64), Measured::exact(293.0_f64), Measured::exact(273.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::stack_pressure`] and [`crate::uncertain::Measured`].
pub fn stack_pressure_u<T: Float>(
    rho_out: Measured<T>,
    g: Measured<T>,
    height: Measured<T>,
    t_in: Measured<T>,
    t_out: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run_stack_pressure(
        [
            rho_out.value(),
            g.value(),
            height.value(),
            t_in.value(),
            t_out.value(),
        ],
        [
            rho_out.std_dev(),
            g.std_dev(),
            height.std_dev(),
            t_in.std_dev(),
            t_out.std_dev(),
        ],
        None,
        false,
    )?
    .output)
}

/// Propagates input standard deviations through [`super::stack_pressure`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `rho_out, g, height, t_in, t_out`.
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
/// use ricemath_energy_basic::power_law::stack_pressure_propagate;
/// assert!(stack_pressure_propagate([1.2, 9.81, 10.0, 293.0, 273.0], [0.0_f64; 5], None).is_ok());
/// ```
/// # See also
/// [`super::stack_pressure`] and [`crate::uncertain::Measured`].
pub fn stack_pressure_propagate<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    run_stack_pressure(values, std_dev, correlation, true)
}

fn run_stack_pressure<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
    full: bool,
) -> Result<Propagated<T, 5>, UncertainError> {
    let [v0, v1, v2, v3, v4] = values;
    let value = super::stack_pressure(v0, v1, v2, v3, v4)?;
    let (limits, slope) = parts_stack_pressure(&values.map(Float::to_f64));
    drive(
        value,
        values,
        std_dev,
        correlation,
        ["rho_out", "g", "height", "t_in", "t_out"],
        limits,
        slope,
        full,
    )
}

/// Propagates input standard deviations through [`super::wind_pressure`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `rho, cp, speed`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::power_law::wind_pressure_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(wind_pressure_u(Measured::exact(1.2_f64), Measured::exact(0.5_f64), Measured::exact(5.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::wind_pressure`] and [`crate::uncertain::Measured`].
pub fn wind_pressure_u<T: Float>(
    rho: Measured<T>,
    cp: Measured<T>,
    speed: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run_wind_pressure(
        [rho.value(), cp.value(), speed.value()],
        [rho.std_dev(), cp.std_dev(), speed.std_dev()],
        None,
        false,
    )?
    .output)
}

/// Propagates input standard deviations through [`super::wind_pressure`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `rho, cp, speed`.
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
/// use ricemath_energy_basic::power_law::wind_pressure_propagate;
/// assert!(wind_pressure_propagate([1.2, 0.5, 5.0], [0.0_f64; 3], None).is_ok());
/// ```
/// # See also
/// [`super::wind_pressure`] and [`crate::uncertain::Measured`].
pub fn wind_pressure_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    run_wind_pressure(values, std_dev, correlation, true)
}

fn run_wind_pressure<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
    full: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [v0, v1, v2] = values;
    let value = super::wind_pressure(v0, v1, v2)?;
    let (limits, slope) = parts_wind_pressure(&values.map(Float::to_f64));
    drive(
        value,
        values,
        std_dev,
        correlation,
        ["rho", "cp", "speed"],
        limits,
        slope,
        full,
    )
}

/// Propagates input standard deviations through [`super::wind_speed_power_law`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `speed_ref, z_ref, z, alpha`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::power_law::wind_speed_power_law_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(wind_speed_power_law_u(Measured::exact(5.0_f64), Measured::exact(10.0_f64), Measured::exact(20.0_f64), Measured::exact(0.2_f64)).is_ok());
/// ```
/// # See also
/// [`super::wind_speed_power_law`] and [`crate::uncertain::Measured`].
pub fn wind_speed_power_law_u<T: Float>(
    speed_ref: Measured<T>,
    z_ref: Measured<T>,
    z: Measured<T>,
    alpha: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run_wind_speed_power_law(
        [speed_ref.value(), z_ref.value(), z.value(), alpha.value()],
        [
            speed_ref.std_dev(),
            z_ref.std_dev(),
            z.std_dev(),
            alpha.std_dev(),
        ],
        None,
        false,
    )?
    .output)
}

/// Propagates input standard deviations through [`super::wind_speed_power_law`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `speed_ref, z_ref, z, alpha`.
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
/// use ricemath_energy_basic::power_law::wind_speed_power_law_propagate;
/// assert!(wind_speed_power_law_propagate([5.0, 10.0, 20.0, 0.2], [0.0_f64; 4], None).is_ok());
/// ```
/// # See also
/// [`super::wind_speed_power_law`] and [`crate::uncertain::Measured`].
pub fn wind_speed_power_law_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    run_wind_speed_power_law(values, std_dev, correlation, true)
}

fn run_wind_speed_power_law<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
    full: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [v0, v1, v2, v3] = values;
    let value = super::wind_speed_power_law(v0, v1, v2, v3)?;
    let (limits, slope) = parts_wind_speed_power_law(&values.map(Float::to_f64));
    drive(
        value,
        values,
        std_dev,
        correlation,
        ["speed_ref", "z_ref", "z", "alpha"],
        limits,
        slope,
        full,
    )
}

/// Propagates input standard deviations through [`super::wind_speed_log_law`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `speed_ref, z_ref, z, z0`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::power_law::wind_speed_log_law_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(wind_speed_log_law_u(Measured::exact(5.0_f64), Measured::exact(10.0_f64), Measured::exact(20.0_f64), Measured::exact(0.1_f64)).is_ok());
/// ```
/// # See also
/// [`super::wind_speed_log_law`] and [`crate::uncertain::Measured`].
pub fn wind_speed_log_law_u<T: Float>(
    speed_ref: Measured<T>,
    z_ref: Measured<T>,
    z: Measured<T>,
    z0: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run_wind_speed_log_law(
        [speed_ref.value(), z_ref.value(), z.value(), z0.value()],
        [
            speed_ref.std_dev(),
            z_ref.std_dev(),
            z.std_dev(),
            z0.std_dev(),
        ],
        None,
        false,
    )?
    .output)
}

/// Propagates input standard deviations through [`super::wind_speed_log_law`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `speed_ref, z_ref, z, z0`.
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
/// use ricemath_energy_basic::power_law::wind_speed_log_law_propagate;
/// assert!(wind_speed_log_law_propagate([5.0, 10.0, 20.0, 0.1], [0.0_f64; 4], None).is_ok());
/// ```
/// # See also
/// [`super::wind_speed_log_law`] and [`crate::uncertain::Measured`].
pub fn wind_speed_log_law_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    run_wind_speed_log_law(values, std_dev, correlation, true)
}

fn run_wind_speed_log_law<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
    full: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [v0, v1, v2, v3] = values;
    let value = super::wind_speed_log_law(v0, v1, v2, v3)?;
    let (limits, slope) = parts_wind_speed_log_law(&values.map(Float::to_f64));
    drive(
        value,
        values,
        std_dev,
        correlation,
        ["speed_ref", "z_ref", "z", "z0"],
        limits,
        slope,
        full,
    )
}

/// Propagates input standard deviations through [`super::wind_speed_site`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `speed_met, z_met, alpha_met, delta_met, z, alpha, delta`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::power_law::wind_speed_site_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(wind_speed_site_u(Measured::exact(5.0_f64), Measured::exact(10.0_f64), Measured::exact(0.15_f64), Measured::exact(270.0_f64), Measured::exact(20.0_f64), Measured::exact(0.3_f64), Measured::exact(460.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::wind_speed_site`] and [`crate::uncertain::Measured`].
pub fn wind_speed_site_u<T: Float>(
    speed_met: Measured<T>,
    z_met: Measured<T>,
    alpha_met: Measured<T>,
    delta_met: Measured<T>,
    z: Measured<T>,
    alpha: Measured<T>,
    delta: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run_wind_speed_site(
        [
            speed_met.value(),
            z_met.value(),
            alpha_met.value(),
            delta_met.value(),
            z.value(),
            alpha.value(),
            delta.value(),
        ],
        [
            speed_met.std_dev(),
            z_met.std_dev(),
            alpha_met.std_dev(),
            delta_met.std_dev(),
            z.std_dev(),
            alpha.std_dev(),
            delta.std_dev(),
        ],
        None,
        false,
    )?
    .output)
}

/// Propagates input standard deviations through [`super::wind_speed_site`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `speed_met, z_met, alpha_met, delta_met, z, alpha, delta`.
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
/// use ricemath_energy_basic::power_law::wind_speed_site_propagate;
/// assert!(wind_speed_site_propagate([5.0, 10.0, 0.15, 270.0, 20.0, 0.3, 460.0], [0.0_f64; 7], None).is_ok());
/// ```
/// # See also
/// [`super::wind_speed_site`] and [`crate::uncertain::Measured`].
pub fn wind_speed_site_propagate<T: Float>(
    values: [T; 7],
    std_dev: [T; 7],
    correlation: Option<[[T; 7]; 7]>,
) -> Result<Propagated<T, 7>, UncertainError> {
    run_wind_speed_site(values, std_dev, correlation, true)
}

fn run_wind_speed_site<T: Float>(
    values: [T; 7],
    std_dev: [T; 7],
    correlation: Option<[[T; 7]; 7]>,
    full: bool,
) -> Result<Propagated<T, 7>, UncertainError> {
    let [v0, v1, v2, v3, v4, v5, v6] = values;
    let value = super::wind_speed_site(v0, v1, v2, v3, v4, v5, v6)?;
    let (limits, slope) = parts_wind_speed_site(&values.map(Float::to_f64));
    drive(
        value,
        values,
        std_dev,
        correlation,
        [
            "speed_met",
            "z_met",
            "alpha_met",
            "delta_met",
            "z",
            "alpha",
            "delta",
        ],
        limits,
        slope,
        full,
    )
}

/// Propagates input standard deviations through [`super::wind_pressure_at_height`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `rho, cp, speed_ref, z_ref, z, alpha`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::power_law::wind_pressure_at_height_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(wind_pressure_at_height_u(Measured::exact(1.2_f64), Measured::exact(0.5_f64), Measured::exact(5.0_f64), Measured::exact(10.0_f64), Measured::exact(20.0_f64), Measured::exact(0.2_f64)).is_ok());
/// ```
/// # See also
/// [`super::wind_pressure_at_height`] and [`crate::uncertain::Measured`].
pub fn wind_pressure_at_height_u<T: Float>(
    rho: Measured<T>,
    cp: Measured<T>,
    speed_ref: Measured<T>,
    z_ref: Measured<T>,
    z: Measured<T>,
    alpha: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run_wind_pressure_at_height(
        [
            rho.value(),
            cp.value(),
            speed_ref.value(),
            z_ref.value(),
            z.value(),
            alpha.value(),
        ],
        [
            rho.std_dev(),
            cp.std_dev(),
            speed_ref.std_dev(),
            z_ref.std_dev(),
            z.std_dev(),
            alpha.std_dev(),
        ],
        None,
        false,
    )?
    .output)
}

/// Propagates input standard deviations through [`super::wind_pressure_at_height`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `rho, cp, speed_ref, z_ref, z, alpha`.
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
/// use ricemath_energy_basic::power_law::wind_pressure_at_height_propagate;
/// assert!(wind_pressure_at_height_propagate([1.2, 0.5, 5.0, 10.0, 20.0, 0.2], [0.0_f64; 6], None).is_ok());
/// ```
/// # See also
/// [`super::wind_pressure_at_height`] and [`crate::uncertain::Measured`].
pub fn wind_pressure_at_height_propagate<T: Float>(
    values: [T; 6],
    std_dev: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<Propagated<T, 6>, UncertainError> {
    run_wind_pressure_at_height(values, std_dev, correlation, true)
}

fn run_wind_pressure_at_height<T: Float>(
    values: [T; 6],
    std_dev: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
    full: bool,
) -> Result<Propagated<T, 6>, UncertainError> {
    let [v0, v1, v2, v3, v4, v5] = values;
    let value = super::wind_pressure_at_height(v0, v1, v2, v3, v4, v5)?;
    let (limits, slope) = parts_wind_pressure_at_height(&values.map(Float::to_f64));
    drive(
        value,
        values,
        std_dev,
        correlation,
        ["rho", "cp", "speed_ref", "z_ref", "z", "alpha"],
        limits,
        slope,
        full,
    )
}

/// Propagates input standard deviations through [`super::power_law_flow`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `c, n, dp`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::power_law::power_law_flow_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(power_law_flow_u(Measured::exact(0.01_f64), Measured::exact(0.65_f64), Measured::exact(4.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::power_law_flow`] and [`crate::uncertain::Measured`].
pub fn power_law_flow_u<T: Float>(
    c: Measured<T>,
    n: Measured<T>,
    dp: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run_power_law_flow(
        [c.value(), n.value(), dp.value()],
        [c.std_dev(), n.std_dev(), dp.std_dev()],
        None,
        false,
    )?
    .output)
}

/// Propagates input standard deviations through [`super::power_law_flow`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `c, n, dp`.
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
/// use ricemath_energy_basic::power_law::power_law_flow_propagate;
/// assert!(power_law_flow_propagate([0.01, 0.65, 4.0], [0.0_f64; 3], None).is_ok());
/// ```
/// # See also
/// [`super::power_law_flow`] and [`crate::uncertain::Measured`].
pub fn power_law_flow_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    run_power_law_flow(values, std_dev, correlation, true)
}

fn run_power_law_flow<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
    full: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [v0, v1, v2] = values;
    let value = super::power_law_flow(v0, v1, v2)?;
    let (limits, slope) = parts_power_law_flow(&values.map(Float::to_f64));
    drive(
        value,
        values,
        std_dev,
        correlation,
        ["c", "n", "dp"],
        limits,
        slope,
        full,
    )
}

/// Propagates input standard deviations through [`super::leakage_area`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `c, n, dp_ref, rho, cd`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::power_law::leakage_area_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(leakage_area_u(Measured::exact(0.01_f64), Measured::exact(0.65_f64), Measured::exact(4.0_f64), Measured::exact(1.2_f64), Measured::exact(0.6_f64)).is_ok());
/// ```
/// # See also
/// [`super::leakage_area`] and [`crate::uncertain::Measured`].
pub fn leakage_area_u<T: Float>(
    c: Measured<T>,
    n: Measured<T>,
    dp_ref: Measured<T>,
    rho: Measured<T>,
    cd: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run_leakage_area(
        [
            c.value(),
            n.value(),
            dp_ref.value(),
            rho.value(),
            cd.value(),
        ],
        [
            c.std_dev(),
            n.std_dev(),
            dp_ref.std_dev(),
            rho.std_dev(),
            cd.std_dev(),
        ],
        None,
        false,
    )?
    .output)
}

/// Propagates input standard deviations through [`super::leakage_area`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `c, n, dp_ref, rho, cd`.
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
/// use ricemath_energy_basic::power_law::leakage_area_propagate;
/// assert!(leakage_area_propagate([0.01, 0.65, 4.0, 1.2, 0.6], [0.0_f64; 5], None).is_ok());
/// ```
/// # See also
/// [`super::leakage_area`] and [`crate::uncertain::Measured`].
pub fn leakage_area_propagate<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    run_leakage_area(values, std_dev, correlation, true)
}

fn run_leakage_area<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
    full: bool,
) -> Result<Propagated<T, 5>, UncertainError> {
    let [v0, v1, v2, v3, v4] = values;
    let value = super::leakage_area(v0, v1, v2, v3, v4)?;
    let (limits, slope) = parts_leakage_area(&values.map(Float::to_f64));
    drive(
        value,
        values,
        std_dev,
        correlation,
        ["c", "n", "dp_ref", "rho", "cd"],
        limits,
        slope,
        full,
    )
}

fn parts_stack_pressure(v: &[f64; 5]) -> ([Lim; 5], Slope<5>) {
    let [rho, g, h, ti, to] = *v;
    let f = (ti - to) / ti;
    let slope = Slope::Smooth([
        g * h * f,
        rho * h * f,
        rho * g * f,
        rho * g * h * to / (ti * ti),
        -rho * g * h / ti,
    ]);
    ([Lim::POS, Lim::POS, Lim::FREE, Lim::POS, Lim::POS], slope)
}
fn parts_wind_pressure(v: &[f64; 3]) -> ([Lim; 3], Slope<3>) {
    let [rho, cp, s] = *v;
    (
        [Lim::POS, Lim::FREE, Lim::NONNEG],
        Slope::Smooth([0.5 * cp * s * s, 0.5 * rho * s * s, rho * cp * s]),
    )
}
fn parts_wind_speed_power_law(v: &[f64; 4]) -> ([Lim; 4], Slope<4>) {
    let [sr, zr, z, a] = *v;
    let p = libm::pow(z / zr, a);
    let w = sr * p;
    (
        [Lim::NONNEG, Lim::POS, Lim::POS, Lim::NONNEG],
        Slope::Smooth([p, -w * a / zr, w * a / z, w * libm::log(z / zr)]),
    )
}
fn parts_wind_speed_log_law(v: &[f64; 4]) -> ([Lim; 4], Slope<4>) {
    let [sr, zr, z, z0] = *v;
    let a = libm::log(z / z0);
    let b = libm::log(zr / z0);
    let w = sr * a / b;
    let top = z.min(zr);
    (
        [
            Lim::NONNEG,
            Lim::above(z0, true),
            Lim::above(z0, true),
            Lim::between(0.0, true, top, true),
        ],
        Slope::Smooth([
            a / b,
            -w / (b * zr),
            sr / (b * z),
            sr * (a - b) / (z0 * b * b),
        ]),
    )
}
fn parts_wind_speed_site(v: &[f64; 7]) -> ([Lim; 7], Slope<7>) {
    let [sm, zm, am, dm, z, a, d] = *v;
    let p1 = libm::pow(dm / zm, am);
    let p2 = libm::pow(z / d, a);
    let w = sm * p1 * p2;
    (
        [
            Lim::NONNEG,
            Lim::POS,
            Lim::NONNEG,
            Lim::POS,
            Lim::POS,
            Lim::NONNEG,
            Lim::POS,
        ],
        Slope::Smooth([
            p1 * p2,
            -w * am / zm,
            w * libm::log(dm / zm),
            w * am / dm,
            w * a / z,
            w * libm::log(z / d),
            -w * a / d,
        ]),
    )
}
fn parts_wind_pressure_at_height(v: &[f64; 6]) -> ([Lim; 6], Slope<6>) {
    let [rho, cp, sr, zr, z, a] = *v;
    let p = libm::pow(z / zr, a);
    let w = sr * p;
    let k = rho * cp * w;
    (
        [
            Lim::POS,
            Lim::FREE,
            Lim::NONNEG,
            Lim::POS,
            Lim::POS,
            Lim::NONNEG,
        ],
        Slope::Smooth([
            0.5 * cp * w * w,
            0.5 * rho * w * w,
            k * p,
            -k * w * a / zr,
            k * w * a / z,
            k * w * libm::log(z / zr),
        ]),
    )
}
fn parts_power_law_flow(v: &[f64; 3]) -> ([Lim; 3], Slope<3>) {
    let [c, n, dp] = *v;
    let mag = dp.abs();
    let sign = if dp > 0.0 { 1.0 } else { -1.0 };
    let (dc, dn, ddp) = if mag > 0.0 {
        let p = libm::pow(mag, n);
        let slope = if c == 0.0 {
            0.0
        } else {
            c * n * libm::pow(mag, n - 1.0)
        };
        (sign * p, c * sign * p * libm::log(mag), slope)
    } else if n < 1.0 {
        (0.0, 0.0, if c == 0.0 { 0.0 } else { f64::INFINITY })
    } else {
        (0.0, 0.0, c)
    };
    let g = [dc, dn, ddp];
    // The two sides of dp = 0 have the same slope (an even function of dp): a cusp or a line.
    let slope = Slope::Seam(Seam {
        sides: [g, g],
        decider: [0.0, 0.0, 1.0],
        value: dp,
        step: 0.0,
        cusp: n < 1.0 && c != 0.0,
    });
    (
        [Lim::NONNEG, Lim::between(0.0, true, 1.0, false), Lim::FREE],
        slope,
    )
}
fn parts_leakage_area(v: &[f64; 5]) -> ([Lim; 5], Slope<5>) {
    let [c, n, dp, rho, cd] = *v;
    let r = libm::sqrt(rho / (2.0 * dp));
    let base = libm::pow(dp, n) * r / cd;
    let l = c * base;
    (
        [
            Lim::NONNEG,
            Lim::between(0.0, true, 1.0, false),
            Lim::POS,
            Lim::POS,
            Lim::POS,
        ],
        Slope::Smooth([
            base,
            l * libm::log(dp),
            l * (n - 0.5) / dp,
            l / (2.0 * rho),
            -l / cd,
        ]),
    )
}
