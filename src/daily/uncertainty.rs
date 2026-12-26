//! Uncertainty forms of the plain scalar calls.
use crate::Float;
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError};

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
///
/// # References
///
/// - Same method as [`hdd_single_triangle`].
pub fn hdd_single_triangle_u<T: Float>(
    t_min: Measured<T>,
    t_max: Measured<T>,
    base: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(
        0,
        [t_min.value(), t_max.value(), base.value()],
        [t_min.std_dev(), t_max.std_dev(), base.std_dev()],
        None,
        false,
    )?
    .output)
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
///
/// # References
///
/// - Same method as [`hdd_single_triangle`].
pub fn hdd_single_triangle_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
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
///
/// # References
///
/// - Same method as [`cdd_single_triangle`].
pub fn cdd_single_triangle_u<T: Float>(
    t_min: Measured<T>,
    t_max: Measured<T>,
    base: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(
        1,
        [t_min.value(), t_max.value(), base.value()],
        [t_min.std_dev(), t_max.std_dev(), base.std_dev()],
        None,
        false,
    )?
    .output)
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
///
/// # References
///
/// - Same method as [`cdd_single_triangle`].
pub fn cdd_single_triangle_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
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
///
/// # References
///
/// - Same method as [`hdd_double_triangle`].
pub fn hdd_double_triangle_u<T: Float>(
    t_min: Measured<T>,
    t_max: Measured<T>,
    t_min_next: Measured<T>,
    base: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(
        2,
        [
            t_min.value(),
            t_max.value(),
            t_min_next.value(),
            base.value(),
        ],
        [
            t_min.std_dev(),
            t_max.std_dev(),
            t_min_next.std_dev(),
            base.std_dev(),
        ],
        None,
        false,
    )?
    .output)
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
///
/// # References
///
/// - Same method as [`hdd_double_triangle`].
pub fn hdd_double_triangle_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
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
///
/// # References
///
/// - Same method as [`cdd_double_triangle`].
pub fn cdd_double_triangle_u<T: Float>(
    t_min: Measured<T>,
    t_max: Measured<T>,
    t_min_next: Measured<T>,
    base: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(
        3,
        [
            t_min.value(),
            t_max.value(),
            t_min_next.value(),
            base.value(),
        ],
        [
            t_min.std_dev(),
            t_max.std_dev(),
            t_min_next.std_dev(),
            base.std_dev(),
        ],
        None,
        false,
    )?
    .output)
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
///
/// # References
///
/// - Same method as [`cdd_double_triangle`].
pub fn cdd_double_triangle_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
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
///
/// # References
///
/// - Same method as [`hdd_mean`].
pub fn hdd_mean_u<T: Float>(
    t_min: Measured<T>,
    t_max: Measured<T>,
    base: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(
        4,
        [t_min.value(), t_max.value(), base.value()],
        [t_min.std_dev(), t_max.std_dev(), base.std_dev()],
        None,
        false,
    )?
    .output)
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
///
/// # References
///
/// - Same method as [`hdd_mean`].
pub fn hdd_mean_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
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
///
/// # References
///
/// - Same method as [`cdd_mean`].
pub fn cdd_mean_u<T: Float>(
    t_min: Measured<T>,
    t_max: Measured<T>,
    base: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(
        5,
        [t_min.value(), t_max.value(), base.value()],
        [t_min.std_dev(), t_max.std_dev(), base.std_dev()],
        None,
        false,
    )?
    .output)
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
///
/// # References
///
/// - Same method as [`cdd_mean`].
pub fn cdd_mean_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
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
///
/// # References
///
/// - Same method as [`hdd_met_office`].
/// - Open gap: same method as `hdd_met_office`; no source was read for this method.
pub fn hdd_met_office_u<T: Float>(
    t_min: Measured<T>,
    t_max: Measured<T>,
    base: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(
        6,
        [t_min.value(), t_max.value(), base.value()],
        [t_min.std_dev(), t_max.std_dev(), base.std_dev()],
        None,
        false,
    )?
    .output)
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
///
/// # References
///
/// - Same method as [`hdd_met_office`].
/// - Open gap: same method as `hdd_met_office`; no source was read for this method.
pub fn hdd_met_office_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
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
///
/// # References
///
/// - Same method as [`cdd_met_office`].
/// - Open gap: same method as `cdd_met_office`; no source was read for this method.
pub fn cdd_met_office_u<T: Float>(
    t_min: Measured<T>,
    t_max: Measured<T>,
    base: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(
        7,
        [t_min.value(), t_max.value(), base.value()],
        [t_min.std_dev(), t_max.std_dev(), base.std_dev()],
        None,
        false,
    )?
    .output)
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
///
/// # References
///
/// - Same method as [`cdd_met_office`].
/// - Open gap: same method as `cdd_met_office`; no source was read for this method.
pub fn cdd_met_office_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    run(7, values, std_dev, correlation, true)
}

fn run<T: Float, const N: usize>(
    kind: usize,
    values: [T; N],
    std_dev: [T; N],
    correlation: Option<[[T; N]; N]>,
    full: bool,
) -> Result<Propagated<T, N>, UncertainError> {
    use crate::uncertain::{deviation, finish, prepare};
    let [a, b, c, d] = core::array::from_fn(|i| values.get(i).copied().unwrap_or(T::ZERO));
    let value = match kind {
        0 => super::hdd_single_triangle(a, b, c)?,
        1 => super::cdd_single_triangle(a, b, c)?,
        2 => super::hdd_double_triangle(a, b, c, d)?,
        3 => super::cdd_double_triangle(a, b, c, d)?,
        4 => super::hdd_mean(a, b, c)?,
        5 => super::cdd_mean(a, b, c)?,
        6 => super::hdd_met_office(a, b, c)?,
        _ => super::cdd_met_office(a, b, c)?,
    };
    let double = kind == 2 || kind == 3;
    let names = [
        "t_min",
        "t_max",
        if double { "t_min_next" } else { "base" },
        "base",
    ];
    let names = core::array::from_fn(|i| names.get(i).copied().unwrap_or("input"));
    let (u, l) = prepare(std_dev, names, correlation)?;
    let [a, b, c, d] = [a, b, c, d].map(Float::to_f64);
    let base = if double { d } else { c };
    let (first, warning) = half(kind, [a, b, base], 0, double, u, &l, full)?;
    let (second, other_warning) = if double {
        half(kind, [c, b, base], 2, true, u, &l, full)?
    } else {
        ([Some([0.0; N]), None, None, None], None)
    };
    let mut best = [0.0; N];
    let mut largest = -1.0;
    for first in first.into_iter().flatten() {
        for second in second.into_iter().flatten() {
            let mut g = first;
            if double {
                for (v, other) in g.iter_mut().zip(second) {
                    *v = 0.5 * *v + 0.5 * other;
                }
            }
            let size = deviation(g, u, &l);
            if size > largest {
                largest = size;
                best = g;
            }
        }
    }
    finish(value, best, u, &l, warning.or(other_warning), full)
}

type Candidates<const N: usize> = ([Option<[f64; N]>; 4], Option<crate::uncertain::Warning>);
fn half<const N: usize>(
    kind: usize,
    point: [f64; 3],
    lo_index: usize,
    double: bool,
    u: [f64; N],
    l: &[[f64; N]; N],
    full: bool,
) -> Result<Candidates<N>, UncertainError> {
    use crate::uncertain::{deviation, near, unavailable};
    let [lo, hi, base] = point;
    let width = hi - lo;
    let mean = 0.5 * lo + 0.5 * hi;
    let base_index = if double { 3 } else { 2 };
    let decision = |low: f64, high: f64| {
        let mut g = [0.0; N];
        if let Some(v) = g.get_mut(lo_index) {
            *v = low;
        }
        if let Some(v) = g.get_mut(1) {
            *v = high;
        }
        if let Some(v) = g.get_mut(base_index) {
            *v = -low - high;
        }
        g
    };
    let width_u = deviation(decision(-1.0, 1.0), u, l);
    let mean_u = deviation(decision(-0.5, -0.5), u, l);
    let mut warning = if width_u > 0.0 && width <= 2.0 * width_u {
        near(if lo_index == 0 { "t_max" } else { "t_min_next" })
    } else {
        None
    };
    if !(4..6).contains(&kind)
        && width <= 2.0 * width_u
        && (base - mean).abs() <= 2.0 * mean_u
        && (full || width_u > 0.0 || mean_u > 0.0)
    {
        return Err(unavailable(
            "t_min, t_max and base have direction-dependent slopes at a collapsed day",
        ));
    }
    let seams = if (4..6).contains(&kind) {
        [mean, mean, mean]
    } else {
        [lo, if kind >= 6 { mean } else { hi }, hi]
    };
    let mut reach = [false; 3];
    for (j, (near_seam, &seam)) in reach.iter_mut().zip(&seams).enumerate() {
        let slope = if (4..6).contains(&kind) || (kind >= 6 && j == 1) {
            (-0.5, -0.5)
        } else if j == 0 {
            (-1.0, 0.0)
        } else {
            (0.0, -1.0)
        };
        let du = deviation(decision(slope.0, slope.1), u, l);
        *near_seam = du > 0.0 && (base - seam).abs() <= 2.0 * du;
        if *near_seam {
            warning = near("base");
        }
    }
    let nominal = if (4..6).contains(&kind) {
        usize::from(base >= mean)
    } else if base <= lo {
        0
    } else if base >= hi {
        3
    } else if kind >= 6 && base >= mean {
        2
    } else {
        1
    };
    let candidates = core::array::from_fn(|region| {
        if !allowed(kind, region, nominal, reach) {
            return None;
        }
        let (mut low, mut high) = slopes(kind, region, width, hi - base);
        if kind % 2 == 0 {
            low -= 0.5;
            high -= 0.5;
        }
        Some(decision(low, high))
    });
    Ok((candidates, warning))
}
fn allowed(kind: usize, region: usize, nominal: usize, reach: [bool; 3]) -> bool {
    if (4..6).contains(&kind) {
        return region < 2 && (region == nominal || reach[0]);
    }
    if kind < 4 {
        return region != 2
            && (region == nominal
                || (reach[0] && region <= 1)
                || (reach[2] && (region == 1 || region == 3)));
    }
    region == nominal
        || match region {
            0 => reach[0],
            1 => reach[0] || reach[1],
            2 => reach[1] || reach[2],
            _ => reach[2],
        }
}
fn slopes(kind: usize, region: usize, width: f64, height: f64) -> (f64, f64) {
    if (4..6).contains(&kind) {
        return if region == 0 { (0.5, 0.5) } else { (0.0, 0.0) };
    }
    if kind >= 6 {
        return match region {
            0 => (0.5, 0.5),
            1 => (0.25, 0.5),
            2 => (0.0, 0.25),
            _ => (0.0, 0.0),
        };
    }
    match region {
        0 => (0.5, 0.5),
        3 => (0.0, 0.0),
        _ => {
            let fraction = if width > 0.0 {
                (height / width).clamp(0.0, 1.0)
            } else {
                0.0
            };
            (
                0.5 * fraction * fraction,
                fraction - 0.5 * fraction * fraction,
            )
        }
    }
}
