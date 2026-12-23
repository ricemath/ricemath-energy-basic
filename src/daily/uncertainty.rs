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

fn run<T: Float, const N: usize>(kind: usize, values: [T; N], std_dev: [T; N], correlation: Option<[[T; N]; N]>, full: bool) -> Result<Propagated<T, N>, UncertainError> {
    use crate::uncertain::{prepare, finish, deviation, near, unavailable};
    let [a,b,c,d] = core::array::from_fn(|i| values.get(i).copied().unwrap_or(T::ZERO));
    let value = match kind {
        0 => super::hdd_single_triangle(a,b,c)?, 1 => super::cdd_single_triangle(a,b,c)?,
        2 => super::hdd_double_triangle(a,b,c,d)?, 3 => super::cdd_double_triangle(a,b,c,d)?,
        4 => super::hdd_mean(a,b,c)?, 5 => super::cdd_mean(a,b,c)?,
        6 => super::hdd_met_office(a,b,c)?, _ => super::cdd_met_office(a,b,c)?,
    };
    let double = kind == 2 || kind == 3;
    let names = ["t_min","t_max", if double { "t_min_next" } else { "base" },"base"];
    let names = core::array::from_fn(|i| names.get(i).copied().unwrap_or("input"));
    let (u,l) = prepare(std_dev,names,correlation)?;
    let [a,b,c,d] = [a,b,c,d].map(Float::to_f64);
    let base = if double { d } else { c };
    let base_index = if double { 3 } else { 2 };
    let mut warning = None;
    let mut best = [0.0; N]; let mut largest = -1.0;
    let mut halves = [[[0.0; N]; 4]; 2];
    let mut active = [[false;4];2];
    for half in 0..if double { 2 } else { 1 } {
        let lo = if half == 0 { a } else { c };
        let lo_index = if half == 0 { 0 } else { 2 };
        let width = b-lo; let mean = 0.5*lo+0.5*b;
        let mut width_g = [0.0; N];
        if let Some(v) = width_g.get_mut(1) { *v = 1.0; }
        if let Some(v) = width_g.get_mut(lo_index) { *v = -1.0; }
        let width_u = deviation(width_g,u,&l);
        if width_u > 0.0 && width <= 2.0*width_u { warning = near(if half == 0 { "t_max" } else { "t_min_next" }); }
        let mut mean_g = [0.0; N];
        if let Some(v) = mean_g.get_mut(lo_index) { *v = -0.5; }
        if let Some(v) = mean_g.get_mut(1) { *v = -0.5; }
        if let Some(v) = mean_g.get_mut(base_index) { *v = 1.0; }
        let mean_u = deviation(mean_g,u,&l);
        if kind < 4 || kind >= 6 {
            if width <= 2.0*width_u && (base-mean).abs() <= 2.0*mean_u && (full || width_u > 0.0 || mean_u > 0.0) {
                return Err(unavailable("t_min, t_max and base have direction-dependent slopes at a collapsed day"));
            }
        }
        let seams = if kind == 4 || kind == 5 { [mean,mean,mean] } else { [lo, if kind >= 6 { mean } else { b }, b] };
        let mut reach = [false;3];
        for (j, &seam) in seams.iter().enumerate() {
            let mut decision = [0.0; N];
            if let Some(v) = decision.get_mut(base_index) { *v = 1.0; }
            if let Some(v) = decision.get_mut(lo_index) { *v -= if kind == 4 || kind == 5 || (kind >= 6 && j == 1) { 0.5 } else if j == 0 { 1.0 } else { 0.0 }; }
            if let Some(v) = decision.get_mut(1) { *v -= if kind == 4 || kind == 5 || (kind >= 6 && j == 1) { 0.5 } else if j == 0 { 0.0 } else { 1.0 }; }
            let du = deviation(decision,u,&l);
            reach[j] = du > 0.0 && (base-seam).abs() <= 2.0*du;
            if reach[j] { warning = near("base"); }
        }
        let nominal = if kind == 4 || kind == 5 { usize::from(base >= mean) } else if base <= lo { 0 } else if base >= b { 3 } else if kind >= 6 && base >= mean { 2 } else { 1 };
        for region in 0..4 {
            let allowed = if kind == 4 || kind == 5 { region < 2 && (region == nominal || reach[0]) }
                else if kind < 4 { region != 2 && (region == nominal || (reach[0] && region <= 1) || (reach[2] && (region == 1 || region == 3))) }
                else { region == nominal || (region == 0 && reach[0]) || (region == 1 && (reach[0] || reach[1])) || (region == 2 && (reach[1] || reach[2])) || (region == 3 && reach[2]) };
            active[half][region] = allowed;
            let (gl,gh,gb) = if kind == 4 || kind == 5 {
                if region == 0 { (0.5,0.5,-1.0) } else { (0.0,0.0,0.0) }
            } else if kind >= 6 {
                match region { 0 => (0.5,0.5,-1.0), 1 => (0.25,0.5,-0.75), 2 => (0.0,0.25,-0.25), _ => (0.0,0.0,0.0) }
            } else {
                match region { 0 => (0.5,0.5,-1.0), 3 => (0.0,0.0,0.0), _ => {
                    let fraction = if width > 0.0 { ((b-base)/width).clamp(0.0,1.0) } else { 0.0 };
                    (0.5*fraction*fraction, fraction-0.5*fraction*fraction, -fraction)
                } }
            };
            let mut g = [0.0; N];
            if let Some(v) = g.get_mut(lo_index) { *v = gl; }
            if let Some(v) = g.get_mut(1) { *v = gh; }
            if let Some(v) = g.get_mut(base_index) { *v = gb; }
            if kind % 2 == 0 {
                if let Some(v) = g.get_mut(lo_index) { *v -= 0.5; }
                if let Some(v) = g.get_mut(1) { *v -= 0.5; }
                if let Some(v) = g.get_mut(base_index) { *v += 1.0; }
            }
            halves[half][region] = g;
        }
    }
    if !double { active[1][0] = true; }
    for i in 0..4 { for j in 0..4 {
        if !active[0][i] || !active[1][j] { continue; }
        let g = core::array::from_fn(|k| if double { 0.5*halves[0][i][k]+0.5*halves[1][j][k] } else { halves[0][i][k] });
        let size = deviation(g,u,&l);
        if size > largest { largest = size; best = g; }
    } }
    finish(value,best,u,&l,warning,full)
}
