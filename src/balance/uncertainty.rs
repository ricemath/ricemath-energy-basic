//! Uncertainty forms of the plain scalar calls.
use crate::Float;
use crate::uncertain::{Measured, Uncertain, UncertainError, Propagated};

/// Propagates input standard deviations through [`super::balance_point`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_set, gains, ua`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::balance::balance_point_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(balance_point_u(Measured::exact(21.0_f64), Measured::exact(600.0_f64), Measured::exact(200.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::balance_point`] and [`crate::uncertain::Measured`].
pub fn balance_point_u<T: Float>(t_set: Measured<T>, gains: Measured<T>, ua: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(0, [t_set.value(), gains.value(), ua.value()], [t_set.std_dev(), gains.std_dev(), ua.std_dev()], None, false)?.output)
}

/// Propagates input standard deviations through [`super::balance_point`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_set, gains, ua`.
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
/// use ricemath_energy_basic::balance::balance_point_propagate;
/// assert!(balance_point_propagate([21.0, 600.0, 200.0], [0.0_f64; 3], None).is_ok());
/// ```
/// # See also
/// [`super::balance_point`] and [`crate::uncertain::Measured`].
pub fn balance_point_propagate<T: Float>(values: [T; 3], std_dev: [T; 3], correlation: Option<[[T; 3]; 3]>) -> Result<Propagated<T, 3>, UncertainError> {
    run(0, values, std_dev, correlation, true)
}

/// Propagates input standard deviations through [`super::degree_day_energy`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `ua, degree_days, efficiency`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::balance::degree_day_energy_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(degree_day_energy_u(Measured::exact(200.0_f64), Measured::exact(2000.0_f64), Measured::exact(0.8_f64)).is_ok());
/// ```
/// # See also
/// [`super::degree_day_energy`] and [`crate::uncertain::Measured`].
pub fn degree_day_energy_u<T: Float>(ua: Measured<T>, degree_days: Measured<T>, efficiency: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(1, [ua.value(), degree_days.value(), efficiency.value()], [ua.std_dev(), degree_days.std_dev(), efficiency.std_dev()], None, false)?.output)
}

/// Propagates input standard deviations through [`super::degree_day_energy`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `ua, degree_days, efficiency`.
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
/// use ricemath_energy_basic::balance::degree_day_energy_propagate;
/// assert!(degree_day_energy_propagate([200.0, 2000.0, 0.8], [0.0_f64; 3], None).is_ok());
/// ```
/// # See also
/// [`super::degree_day_energy`] and [`crate::uncertain::Measured`].
pub fn degree_day_energy_propagate<T: Float>(values: [T; 3], std_dev: [T; 3], correlation: Option<[[T; 3]; 3]>) -> Result<Propagated<T, 3>, UncertainError> {
    run(1, values, std_dev, correlation, true)
}

/// Propagates input standard deviations through [`super::ua_from_energy`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `energy, degree_days, efficiency`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::balance::ua_from_energy_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(ua_from_energy_u(Measured::exact(12000000.0_f64), Measured::exact(2000.0_f64), Measured::exact(0.8_f64)).is_ok());
/// ```
/// # See also
/// [`super::ua_from_energy`] and [`crate::uncertain::Measured`].
pub fn ua_from_energy_u<T: Float>(energy: Measured<T>, degree_days: Measured<T>, efficiency: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(2, [energy.value(), degree_days.value(), efficiency.value()], [energy.std_dev(), degree_days.std_dev(), efficiency.std_dev()], None, false)?.output)
}

/// Propagates input standard deviations through [`super::ua_from_energy`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `energy, degree_days, efficiency`.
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
/// use ricemath_energy_basic::balance::ua_from_energy_propagate;
/// assert!(ua_from_energy_propagate([12000000.0, 2000.0, 0.8], [0.0_f64; 3], None).is_ok());
/// ```
/// # See also
/// [`super::ua_from_energy`] and [`crate::uncertain::Measured`].
pub fn ua_from_energy_propagate<T: Float>(values: [T; 3], std_dev: [T; 3], correlation: Option<[[T; 3]; 3]>) -> Result<Propagated<T, 3>, UncertainError> {
    run(2, values, std_dev, correlation, true)
}

