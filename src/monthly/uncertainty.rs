//! Uncertainty forms of the plain scalar calls.
use crate::Float;
use crate::propagate::{Lim, Seam, Slope, drive};
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError};

/// Propagates input standard deviations through [`super::hdd_monthly_erbs`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_mean, sigma, base, days`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::monthly::hdd_monthly_erbs_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(hdd_monthly_erbs_u(Measured::exact(10.0_f64), Measured::exact(3.0_f64), Measured::exact(15.0_f64), Measured::exact(30.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::hdd_monthly_erbs`] and [`crate::uncertain::Measured`].
///
/// # References
///
/// - Same method as [`hdd_monthly_erbs`].
/// - Open gap: same method as `hdd_monthly_erbs`; the named work was not read; the formula is not traced to it.
pub fn hdd_monthly_erbs_u<T: Float>(
    t_mean: Measured<T>,
    sigma: Measured<T>,
    base: Measured<T>,
    days: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run_hdd_monthly_erbs(
        [t_mean.value(), sigma.value(), base.value(), days.value()],
        [
            t_mean.std_dev(),
            sigma.std_dev(),
            base.std_dev(),
            days.std_dev(),
        ],
        None,
        false,
    )?
    .output)
}

/// Propagates input standard deviations through [`super::hdd_monthly_erbs`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_mean, sigma, base, days`.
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
/// use ricemath_energy_basic::monthly::hdd_monthly_erbs_propagate;
/// assert!(hdd_monthly_erbs_propagate([10.0, 3.0, 15.0, 30.0], [0.0_f64; 4], None).is_ok());
/// ```
/// # See also
/// [`super::hdd_monthly_erbs`] and [`crate::uncertain::Measured`].
///
/// # References
///
/// - Same method as [`hdd_monthly_erbs`].
/// - Open gap: same method as `hdd_monthly_erbs`; the named work was not read; the formula is not traced to it.
pub fn hdd_monthly_erbs_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    run_hdd_monthly_erbs(values, std_dev, correlation, true)
}

fn run_hdd_monthly_erbs<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
    full: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [v0, v1, v2, v3] = values;
    let value = super::hdd_monthly_erbs(v0, v1, v2, v3)?;
    let (limits, slope) = parts_hdd_monthly_erbs(&values.map(Float::to_f64));
    drive(
        value,
        values,
        std_dev,
        correlation,
        ["t_mean", "sigma", "base", "days"],
        limits,
        slope,
        full,
    )
}

/// Propagates input standard deviations through [`super::cdd_monthly_erbs`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_mean, sigma, base, days`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::monthly::cdd_monthly_erbs_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(cdd_monthly_erbs_u(Measured::exact(10.0_f64), Measured::exact(3.0_f64), Measured::exact(15.0_f64), Measured::exact(30.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::cdd_monthly_erbs`] and [`crate::uncertain::Measured`].
///
/// # References
///
/// - Same method as [`cdd_monthly_erbs`].
/// - Open gap: same method as `cdd_monthly_erbs`; the named work was not read; the formula is not traced to it.
pub fn cdd_monthly_erbs_u<T: Float>(
    t_mean: Measured<T>,
    sigma: Measured<T>,
    base: Measured<T>,
    days: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run_cdd_monthly_erbs(
        [t_mean.value(), sigma.value(), base.value(), days.value()],
        [
            t_mean.std_dev(),
            sigma.std_dev(),
            base.std_dev(),
            days.std_dev(),
        ],
        None,
        false,
    )?
    .output)
}

/// Propagates input standard deviations through [`super::cdd_monthly_erbs`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_mean, sigma, base, days`.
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
/// use ricemath_energy_basic::monthly::cdd_monthly_erbs_propagate;
/// assert!(cdd_monthly_erbs_propagate([10.0, 3.0, 15.0, 30.0], [0.0_f64; 4], None).is_ok());
/// ```
/// # See also
/// [`super::cdd_monthly_erbs`] and [`crate::uncertain::Measured`].
///
/// # References
///
/// - Same method as [`cdd_monthly_erbs`].
/// - Open gap: same method as `cdd_monthly_erbs`; the named work was not read; the formula is not traced to it.
pub fn cdd_monthly_erbs_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    run_cdd_monthly_erbs(values, std_dev, correlation, true)
}

fn run_cdd_monthly_erbs<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
    full: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [v0, v1, v2, v3] = values;
    let value = super::cdd_monthly_erbs(v0, v1, v2, v3)?;
    let (limits, slope) = parts_cdd_monthly_erbs(&values.map(Float::to_f64));
    drive(
        value,
        values,
        std_dev,
        correlation,
        ["t_mean", "sigma", "base", "days"],
        limits,
        slope,
        full,
    )
}

/// Propagates input standard deviations through [`super::hdd_monthly_hitchin`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_mean, base, k, days`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::monthly::hdd_monthly_hitchin_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(hdd_monthly_hitchin_u(Measured::exact(10.0_f64), Measured::exact(15.0_f64), Measured::exact(0.4_f64), Measured::exact(30.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::hdd_monthly_hitchin`] and [`crate::uncertain::Measured`].
///
/// # References
///
/// - Same method as [`hdd_monthly_hitchin`].
/// - Open gap: same method as `hdd_monthly_hitchin`; the named work was not read; the formula is not traced to it.
pub fn hdd_monthly_hitchin_u<T: Float>(
    t_mean: Measured<T>,
    base: Measured<T>,
    k: Measured<T>,
    days: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run_hdd_monthly_hitchin(
        [t_mean.value(), base.value(), k.value(), days.value()],
        [
            t_mean.std_dev(),
            base.std_dev(),
            k.std_dev(),
            days.std_dev(),
        ],
        None,
        false,
    )?
    .output)
}

/// Propagates input standard deviations through [`super::hdd_monthly_hitchin`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_mean, base, k, days`.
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
/// use ricemath_energy_basic::monthly::hdd_monthly_hitchin_propagate;
/// assert!(hdd_monthly_hitchin_propagate([10.0, 15.0, 0.4, 30.0], [0.0_f64; 4], None).is_ok());
/// ```
/// # See also
/// [`super::hdd_monthly_hitchin`] and [`crate::uncertain::Measured`].
///
/// # References
///
/// - Same method as [`hdd_monthly_hitchin`].
/// - Open gap: same method as `hdd_monthly_hitchin`; the named work was not read; the formula is not traced to it.
pub fn hdd_monthly_hitchin_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    run_hdd_monthly_hitchin(values, std_dev, correlation, true)
}

fn run_hdd_monthly_hitchin<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
    full: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [v0, v1, v2, v3] = values;
    let value = super::hdd_monthly_hitchin(v0, v1, v2, v3)?;
    let (limits, slope) = parts_hdd_monthly_hitchin(&values.map(Float::to_f64));
    drive(
        value,
        values,
        std_dev,
        correlation,
        ["t_mean", "base", "k", "days"],
        limits,
        slope,
        full,
    )
}

/// Propagates input standard deviations through [`super::cdd_monthly_hitchin`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_mean, base, k, days`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::monthly::cdd_monthly_hitchin_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(cdd_monthly_hitchin_u(Measured::exact(10.0_f64), Measured::exact(15.0_f64), Measured::exact(0.4_f64), Measured::exact(30.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::cdd_monthly_hitchin`] and [`crate::uncertain::Measured`].
///
/// # References
///
/// - Same method as [`cdd_monthly_hitchin`].
/// - Open gap: same method as `cdd_monthly_hitchin`; the named work was not read; the formula is not traced to it.
pub fn cdd_monthly_hitchin_u<T: Float>(
    t_mean: Measured<T>,
    base: Measured<T>,
    k: Measured<T>,
    days: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run_cdd_monthly_hitchin(
        [t_mean.value(), base.value(), k.value(), days.value()],
        [
            t_mean.std_dev(),
            base.std_dev(),
            k.std_dev(),
            days.std_dev(),
        ],
        None,
        false,
    )?
    .output)
}

/// Propagates input standard deviations through [`super::cdd_monthly_hitchin`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_mean, base, k, days`.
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
/// use ricemath_energy_basic::monthly::cdd_monthly_hitchin_propagate;
/// assert!(cdd_monthly_hitchin_propagate([10.0, 15.0, 0.4, 30.0], [0.0_f64; 4], None).is_ok());
/// ```
/// # See also
/// [`super::cdd_monthly_hitchin`] and [`crate::uncertain::Measured`].
///
/// # References
///
/// - Same method as [`cdd_monthly_hitchin`].
/// - Open gap: same method as `cdd_monthly_hitchin`; the named work was not read; the formula is not traced to it.
pub fn cdd_monthly_hitchin_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    run_cdd_monthly_hitchin(values, std_dev, correlation, true)
}

fn run_cdd_monthly_hitchin<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
    full: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [v0, v1, v2, v3] = values;
    let value = super::cdd_monthly_hitchin(v0, v1, v2, v3)?;
    let (limits, slope) = parts_cdd_monthly_hitchin(&values.map(Float::to_f64));
    drive(
        value,
        values,
        std_dev,
        correlation,
        ["t_mean", "base", "k", "days"],
        limits,
        slope,
        full,
    )
}

const ERBS_A: f64 = 3.396;

/// Erbs `br(h)` and its derivative; the two branches of the plain call are one smooth curve.
fn erbs_br(h: f64) -> (f64, f64) {
    let e = libm::exp(-ERBS_A * h.abs());
    let x = libm::log1p(e) / ERBS_A;
    if h > 0.0 {
        (h + x, 1.0 / (1.0 + e))
    } else {
        (x, e / (1.0 + e))
    }
}

fn erbs_parts<const S: i32>(v: &[f64; 4]) -> ([Lim; 4], Slope<4>) {
    let [tm, sigma, base, days] = *v;
    let s = f64::from(S);
    let rn = libm::sqrt(days);
    let h = s * (base - tm) / (sigma * rn);
    let (br, d) = erbs_br(h);
    let g = [
        -s * days * d,
        days * rn * (br - h * d),
        s * days * d,
        sigma * rn * (1.5 * br - 0.5 * h * d),
    ];
    let c = s / (sigma * rn);
    // On both sides of h = 0 the slope is the same: the seam is a smooth join (slope 0.5).
    let slope = Slope::Seam(Seam {
        sides: [g, g],
        decider: [-c, -h / sigma, c, -h / (2.0 * days)],
        value: h,
        step: 0.0,
        cusp: false,
    });
    ([Lim::FREE, Lim::POS, Lim::FREE, Lim::POS], slope)
}
fn parts_hdd_monthly_erbs(v: &[f64; 4]) -> ([Lim; 4], Slope<4>) {
    erbs_parts::<1>(v)
}
fn parts_cdd_monthly_erbs(v: &[f64; 4]) -> ([Lim; 4], Slope<4>) {
    erbs_parts::<-1>(v)
}

/// `h(t) = t / (exp(k t) - 1)`, its slope in `t` and in `k`, for `t >= 0`.
fn hitchin_h(t: f64, k: f64) -> (f64, f64, f64) {
    let z = k * t;
    if z < 0.25 {
        let z2 = z * z;
        let s = 1.0 - z / 2.0 + z2 / 12.0 - z2 * z2 / 720.0 + z2 * z2 * z2 / 30240.0
            - z2 * z2 * z2 * z2 / 1_209_600.0;
        let ds =
            -0.5 + z / 6.0 - z * z2 / 180.0 + z * z2 * z2 / 5040.0 - z * z2 * z2 * z2 / 151_200.0;
        let dk = 1.0 - z2 / 12.0 + z2 * z2 / 240.0 - z2 * z2 * z2 / 6048.0
            + z2 * z2 * z2 * z2 / 172_800.0;
        (s / k, ds, -dk / (k * k))
    } else {
        let e = libm::exp(-z);
        let w = -libm::expm1(-z);
        (t * e / w, e * (w - z) / (w * w), -t * t * e / (w * w))
    }
}

fn hitchin_parts<const S: i32>(v: &[f64; 4]) -> ([Lim; 4], Slope<4>) {
    let [tm, base, k, days] = *v;
    let s = f64::from(S);
    let x = s * (base - tm);
    let t = x.abs();
    let (h, dt, dk) = hitchin_h(t, k);
    let (gv, gx) = if x > 0.0 { (h + x, 1.0 + dt) } else { (h, -dt) };
    let g = [-s * days * gx, s * days * gx, days * dk, gv];
    // g(x) = x / (1 - exp(-k x)) is smooth at x = 0 (slope 0.5): both sides agree.
    let slope = Slope::Seam(Seam {
        sides: [g, g],
        decider: [-s, s, 0.0, 0.0],
        value: x,
        step: 0.0,
        cusp: false,
    });
    ([Lim::FREE, Lim::FREE, Lim::POS, Lim::POS], slope)
}
fn parts_hdd_monthly_hitchin(v: &[f64; 4]) -> ([Lim; 4], Slope<4>) {
    hitchin_parts::<1>(v)
}
fn parts_cdd_monthly_hitchin(v: &[f64; 4]) -> ([Lim; 4], Slope<4>) {
    hitchin_parts::<-1>(v)
}
