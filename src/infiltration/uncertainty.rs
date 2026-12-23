//! Uncertainty forms of the plain scalar calls.
use crate::Float;
use crate::uncertain::{Measured, Uncertain, UncertainError, Propagated};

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
pub fn sherman_grimsrud_flow_u<T: Float>(ela: Measured<T>, dt: Measured<T>, wind: Measured<T>, c_stack: Measured<T>, c_wind: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(0, [ela.value(), dt.value(), wind.value(), c_stack.value(), c_wind.value()], [ela.std_dev(), dt.std_dev(), wind.std_dev(), c_stack.std_dev(), c_wind.std_dev()], None, false)?.output)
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
pub fn sherman_grimsrud_flow_propagate<T: Float>(values: [T; 5], std_dev: [T; 5], correlation: Option<[[T; 5]; 5]>) -> Result<Propagated<T, 5>, UncertainError> {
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
pub fn enhanced_flow_u<T: Float>(c: Measured<T>, n: Measured<T>, dt: Measured<T>, wind: Measured<T>, c_stack: Measured<T>, c_wind: Measured<T>, shelter: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(1, [c.value(), n.value(), dt.value(), wind.value(), c_stack.value(), c_wind.value(), shelter.value()], [c.std_dev(), n.std_dev(), dt.std_dev(), wind.std_dev(), c_stack.std_dev(), c_wind.std_dev(), shelter.std_dev()], None, false)?.output)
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
pub fn enhanced_flow_propagate<T: Float>(values: [T; 7], std_dev: [T; 7], correlation: Option<[[T; 7]; 7]>) -> Result<Propagated<T, 7>, UncertainError> {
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
pub fn air_changes_per_hour_u<T: Float>(flow: Measured<T>, volume: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(2, [flow.value(), volume.value()], [flow.std_dev(), volume.std_dev()], None, false)?.output)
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
pub fn air_changes_per_hour_propagate<T: Float>(values: [T; 2], std_dev: [T; 2], correlation: Option<[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError> {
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
pub fn ach_from_decay_u<T: Float>(c0: Measured<T>, c1: Measured<T>, c_out: Measured<T>, dt: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(3, [c0.value(), c1.value(), c_out.value(), dt.value()], [c0.std_dev(), c1.std_dev(), c_out.std_dev(), dt.std_dev()], None, false)?.output)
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
pub fn ach_from_decay_propagate<T: Float>(values: [T; 4], std_dev: [T; 4], correlation: Option<[[T; 4]; 4]>) -> Result<Propagated<T, 4>, UncertainError> {
    run(3, values, std_dev, correlation, true)
}

/// Propagates input standard deviations through [`super::ach_from_constant_injection`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `source, c_in, c_out, volume`.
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
pub fn ach_from_constant_injection_u<T: Float>(source: Measured<T>, c_in: Measured<T>, c_out: Measured<T>, volume: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(4, [source.value(), c_in.value(), c_out.value(), volume.value()], [source.std_dev(), c_in.std_dev(), c_out.std_dev(), volume.std_dev()], None, false)?.output)
}

/// Propagates input standard deviations through [`super::ach_from_constant_injection`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `source, c_in, c_out, volume`.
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
pub fn ach_from_constant_injection_propagate<T: Float>(values: [T; 4], std_dev: [T; 4], correlation: Option<[[T; 4]; 4]>) -> Result<Propagated<T, 4>, UncertainError> {
    run(4, values, std_dev, correlation, true)
}

