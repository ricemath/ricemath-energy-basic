//! Uncertainty forms of the plain scalar calls.
use crate::Float;
use crate::uncertain::{Measured, Uncertain, UncertainError, Propagated};

/// Propagates input standard deviations through [`super::hdd_single_triangle`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_min, t_max, base`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::daily::hdd_single_triangle_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(hdd_single_triangle_u(Measured::exact(2.0_f64), Measured::exact(12.0_f64), Measured::exact(8.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::hdd_single_triangle`] and [`crate::uncertain::Measured`].
pub fn hdd_single_triangle_u<T: Float>(t_min: Measured<T>, t_max: Measured<T>, base: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(0, [t_min.value(), t_max.value(), base.value()], [t_min.std_dev(), t_max.std_dev(), base.std_dev()], None, false)?.output)
}

/// Propagates input standard deviations through [`super::hdd_single_triangle`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_min, t_max, base`.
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
/// use ricemath_energy_basic::daily::hdd_single_triangle_propagate;
/// assert!(hdd_single_triangle_propagate([2.0, 12.0, 8.0], [0.0_f64; 3], None).is_ok());
/// ```
/// # See also
/// [`super::hdd_single_triangle`] and [`crate::uncertain::Measured`].
pub fn hdd_single_triangle_propagate<T: Float>(values: [T; 3], std_dev: [T; 3], correlation: Option<[[T; 3]; 3]>) -> Result<Propagated<T, 3>, UncertainError> {
    run(0, values, std_dev, correlation, true)
}

/// Propagates input standard deviations through [`super::cdd_single_triangle`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_min, t_max, base`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::daily::cdd_single_triangle_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(cdd_single_triangle_u(Measured::exact(2.0_f64), Measured::exact(12.0_f64), Measured::exact(8.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::cdd_single_triangle`] and [`crate::uncertain::Measured`].
pub fn cdd_single_triangle_u<T: Float>(t_min: Measured<T>, t_max: Measured<T>, base: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(1, [t_min.value(), t_max.value(), base.value()], [t_min.std_dev(), t_max.std_dev(), base.std_dev()], None, false)?.output)
}

/// Propagates input standard deviations through [`super::cdd_single_triangle`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_min, t_max, base`.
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
/// use ricemath_energy_basic::daily::cdd_single_triangle_propagate;
/// assert!(cdd_single_triangle_propagate([2.0, 12.0, 8.0], [0.0_f64; 3], None).is_ok());
/// ```
/// # See also
/// [`super::cdd_single_triangle`] and [`crate::uncertain::Measured`].
pub fn cdd_single_triangle_propagate<T: Float>(values: [T; 3], std_dev: [T; 3], correlation: Option<[[T; 3]; 3]>) -> Result<Propagated<T, 3>, UncertainError> {
    run(1, values, std_dev, correlation, true)
}

/// Propagates input standard deviations through [`super::hdd_double_triangle`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_min, t_max, t_min_next, base`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::daily::hdd_double_triangle_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(hdd_double_triangle_u(Measured::exact(2.0_f64), Measured::exact(12.0_f64), Measured::exact(3.0_f64), Measured::exact(8.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::hdd_double_triangle`] and [`crate::uncertain::Measured`].
pub fn hdd_double_triangle_u<T: Float>(t_min: Measured<T>, t_max: Measured<T>, t_min_next: Measured<T>, base: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(2, [t_min.value(), t_max.value(), t_min_next.value(), base.value()], [t_min.std_dev(), t_max.std_dev(), t_min_next.std_dev(), base.std_dev()], None, false)?.output)
}

/// Propagates input standard deviations through [`super::hdd_double_triangle`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_min, t_max, t_min_next, base`.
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
/// use ricemath_energy_basic::daily::hdd_double_triangle_propagate;
/// assert!(hdd_double_triangle_propagate([2.0, 12.0, 3.0, 8.0], [0.0_f64; 4], None).is_ok());
/// ```
/// # See also
/// [`super::hdd_double_triangle`] and [`crate::uncertain::Measured`].
pub fn hdd_double_triangle_propagate<T: Float>(values: [T; 4], std_dev: [T; 4], correlation: Option<[[T; 4]; 4]>) -> Result<Propagated<T, 4>, UncertainError> {
    run(2, values, std_dev, correlation, true)
}

/// Propagates input standard deviations through [`super::cdd_double_triangle`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_min, t_max, t_min_next, base`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::daily::cdd_double_triangle_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(cdd_double_triangle_u(Measured::exact(2.0_f64), Measured::exact(12.0_f64), Measured::exact(3.0_f64), Measured::exact(8.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::cdd_double_triangle`] and [`crate::uncertain::Measured`].
pub fn cdd_double_triangle_u<T: Float>(t_min: Measured<T>, t_max: Measured<T>, t_min_next: Measured<T>, base: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(3, [t_min.value(), t_max.value(), t_min_next.value(), base.value()], [t_min.std_dev(), t_max.std_dev(), t_min_next.std_dev(), base.std_dev()], None, false)?.output)
}

/// Propagates input standard deviations through [`super::cdd_double_triangle`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_min, t_max, t_min_next, base`.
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
/// use ricemath_energy_basic::daily::cdd_double_triangle_propagate;
/// assert!(cdd_double_triangle_propagate([2.0, 12.0, 3.0, 8.0], [0.0_f64; 4], None).is_ok());
/// ```
/// # See also
/// [`super::cdd_double_triangle`] and [`crate::uncertain::Measured`].
pub fn cdd_double_triangle_propagate<T: Float>(values: [T; 4], std_dev: [T; 4], correlation: Option<[[T; 4]; 4]>) -> Result<Propagated<T, 4>, UncertainError> {
    run(3, values, std_dev, correlation, true)
}

/// Propagates input standard deviations through [`super::hdd_mean`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_min, t_max, base`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::daily::hdd_mean_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(hdd_mean_u(Measured::exact(2.0_f64), Measured::exact(12.0_f64), Measured::exact(8.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::hdd_mean`] and [`crate::uncertain::Measured`].
pub fn hdd_mean_u<T: Float>(t_min: Measured<T>, t_max: Measured<T>, base: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(4, [t_min.value(), t_max.value(), base.value()], [t_min.std_dev(), t_max.std_dev(), base.std_dev()], None, false)?.output)
}

/// Propagates input standard deviations through [`super::hdd_mean`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_min, t_max, base`.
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
/// use ricemath_energy_basic::daily::hdd_mean_propagate;
/// assert!(hdd_mean_propagate([2.0, 12.0, 8.0], [0.0_f64; 3], None).is_ok());
/// ```
/// # See also
/// [`super::hdd_mean`] and [`crate::uncertain::Measured`].
pub fn hdd_mean_propagate<T: Float>(values: [T; 3], std_dev: [T; 3], correlation: Option<[[T; 3]; 3]>) -> Result<Propagated<T, 3>, UncertainError> {
    run(4, values, std_dev, correlation, true)
}

/// Propagates input standard deviations through [`super::cdd_mean`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_min, t_max, base`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::daily::cdd_mean_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(cdd_mean_u(Measured::exact(2.0_f64), Measured::exact(12.0_f64), Measured::exact(8.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::cdd_mean`] and [`crate::uncertain::Measured`].
pub fn cdd_mean_u<T: Float>(t_min: Measured<T>, t_max: Measured<T>, base: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(5, [t_min.value(), t_max.value(), base.value()], [t_min.std_dev(), t_max.std_dev(), base.std_dev()], None, false)?.output)
}

/// Propagates input standard deviations through [`super::cdd_mean`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_min, t_max, base`.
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
/// use ricemath_energy_basic::daily::cdd_mean_propagate;
/// assert!(cdd_mean_propagate([2.0, 12.0, 8.0], [0.0_f64; 3], None).is_ok());
/// ```
/// # See also
/// [`super::cdd_mean`] and [`crate::uncertain::Measured`].
pub fn cdd_mean_propagate<T: Float>(values: [T; 3], std_dev: [T; 3], correlation: Option<[[T; 3]; 3]>) -> Result<Propagated<T, 3>, UncertainError> {
    run(5, values, std_dev, correlation, true)
}

/// Propagates input standard deviations through [`super::hdd_met_office`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_min, t_max, base`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::daily::hdd_met_office_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(hdd_met_office_u(Measured::exact(2.0_f64), Measured::exact(12.0_f64), Measured::exact(8.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::hdd_met_office`] and [`crate::uncertain::Measured`].
pub fn hdd_met_office_u<T: Float>(t_min: Measured<T>, t_max: Measured<T>, base: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(6, [t_min.value(), t_max.value(), base.value()], [t_min.std_dev(), t_max.std_dev(), base.std_dev()], None, false)?.output)
}

/// Propagates input standard deviations through [`super::hdd_met_office`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_min, t_max, base`.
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
/// use ricemath_energy_basic::daily::hdd_met_office_propagate;
/// assert!(hdd_met_office_propagate([2.0, 12.0, 8.0], [0.0_f64; 3], None).is_ok());
/// ```
/// # See also
/// [`super::hdd_met_office`] and [`crate::uncertain::Measured`].
pub fn hdd_met_office_propagate<T: Float>(values: [T; 3], std_dev: [T; 3], correlation: Option<[[T; 3]; 3]>) -> Result<Propagated<T, 3>, UncertainError> {
    run(6, values, std_dev, correlation, true)
}

/// Propagates input standard deviations through [`super::cdd_met_office`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_min, t_max, base`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::daily::cdd_met_office_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(cdd_met_office_u(Measured::exact(2.0_f64), Measured::exact(12.0_f64), Measured::exact(8.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::cdd_met_office`] and [`crate::uncertain::Measured`].
pub fn cdd_met_office_u<T: Float>(t_min: Measured<T>, t_max: Measured<T>, base: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(7, [t_min.value(), t_max.value(), base.value()], [t_min.std_dev(), t_max.std_dev(), base.std_dev()], None, false)?.output)
}

/// Propagates input standard deviations through [`super::cdd_met_office`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_min, t_max, base`.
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
/// use ricemath_energy_basic::daily::cdd_met_office_propagate;
/// assert!(cdd_met_office_propagate([2.0, 12.0, 8.0], [0.0_f64; 3], None).is_ok());
/// ```
/// # See also
/// [`super::cdd_met_office`] and [`crate::uncertain::Measured`].
pub fn cdd_met_office_propagate<T: Float>(values: [T; 3], std_dev: [T; 3], correlation: Option<[[T; 3]; 3]>) -> Result<Propagated<T, 3>, UncertainError> {
    run(7, values, std_dev, correlation, true)
}

