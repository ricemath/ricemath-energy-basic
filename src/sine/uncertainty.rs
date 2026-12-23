//! Uncertainty forms of the sine degree-day calls.
//!
//! Every join of the sine formulas (`base` or `upper` at the day minimum or maximum) is smooth:
//! the value and the first derivatives are the same on both sides. A join gives the
//! `near_limit` warning within 2 standard deviations. The vertical cutoff has a one-sided
//! infinite slope at `upper` equal to the minimum or maximum: no single slope exists there.
use crate::Float;
use crate::propagate::require_slopes;
use crate::uncertain::{
    Measured, Propagated, Uncertain, UncertainError, deviation, finish, near, prepare, unavailable,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Hdd,
    Cdd,
    Horizontal,
    Vertical,
}

/// Gradient (min, max, x) of the heating or cooling value of one day.
fn day(heat: bool, lo: f64, hi: f64, x: f64) -> [f64; 3] {
    let half_pi = 0.5 * core::f64::consts::PI;
    let pi = core::f64::consts::PI;
    let (d_mean, d_amp, d_x) = if heat {
        if x >= hi {
            (-1.0, 0.0, 1.0)
        } else if x <= lo {
            (0.0, 0.0, 0.0)
        } else {
            let s = (x - 0.5 * lo - 0.5 * hi) / (0.5 * hi - 0.5 * lo);
            let (th, cs) = (libm::asin(s), libm::sqrt((1.0 - s) * (1.0 + s)));
            (-(half_pi + th) / pi, cs / pi, (half_pi + th) / pi)
        }
    } else if x <= lo {
        (1.0, 0.0, -1.0)
    } else if x >= hi {
        (0.0, 0.0, 0.0)
    } else {
        let s = (x - 0.5 * lo - 0.5 * hi) / (0.5 * hi - 0.5 * lo);
        let (th, cs) = (libm::asin(s), libm::sqrt((1.0 - s) * (1.0 + s)));
        ((half_pi - th) / pi, cs / pi, -(half_pi - th) / pi)
    };
    [0.5 * d_mean - 0.5 * d_amp, 0.5 * d_mean + 0.5 * d_amp, d_x]
}

/// Gradient (min, max, base, upper) of the cutoff degree days of one day.
/// `region` of `upper`: 0 below the minimum, 1 inside, 2 at or above the maximum.
fn cutoff(vertical: bool, region: usize, lo: f64, hi: f64, base: f64, upper: f64) -> [f64; 4] {
    let b = day(false, lo, hi, base);
    let t = day(false, lo, hi, upper);
    let h = [b[0] - t[0], b[1] - t[1], b[2], -t[2]];
    if !vertical || region == 2 {
        return h;
    }
    let gap = upper - base;
    let v = if region == 0 {
        [0.0, 0.0, -1.0, 1.0]
    } else {
        let (w, amp) = (hi - lo, 0.5 * hi - 0.5 * lo);
        let uc = upper.clamp(lo, hi);
        let s = ((uc - 0.5 * lo - 0.5 * hi) / amp).clamp(-1.0, 1.0);
        let frac = (0.5 * core::f64::consts::PI - libm::asin(s)) / core::f64::consts::PI;
        let cs = libm::sqrt((1.0 - s) * (1.0 + s));
        // d(frac)/dx = -(ds/dx) / (pi cs); a zero ds/dx stays zero where cs is 0.
        let d_frac = |ds: f64| {
            if ds == 0.0 {
                0.0
            } else {
                -ds / (core::f64::consts::PI * cs)
            }
        };
        let (ds_lo, ds_hi, ds_up) = (
            -2.0 * (hi - uc) / (w * w),
            -2.0 * (uc - lo) / (w * w),
            1.0 / amp,
        );
        [
            gap * d_frac(ds_lo),
            gap * d_frac(ds_hi),
            -frac,
            frac + gap * d_frac(ds_up),
        ]
    };
    [h[0] - v[0], h[1] - v[1], h[2] - v[2], h[3] - v[3]]
}

/// Places a gradient of one day (min, max, base, upper) in the input order, with a weight.
fn embed<const N: usize>(g: [f64; 4], at: [Option<usize>; 4], weight: f64) -> [f64; N] {
    let mut out = [0.0; N];
    for (v, i) in g.iter().zip(at) {
        if let Some(cell) = i.and_then(|i| out.get_mut(i)) {
            *cell += weight * v;
        }
    }
    out
}

fn run<T: Float, const N: usize>(
    kind: Kind,
    double: bool,
    values: [T; N],
    std_dev: [T; N],
    correlation: Option<[[T; N]; N]>,
    full: bool,
) -> Result<Propagated<T, N>, UncertainError> {
    let [a, b, c, d, e] = core::array::from_fn(|i| values.get(i).copied().unwrap_or(T::ZERO));
    let value = match (kind, double) {
        (Kind::Hdd, false) => super::hdd_single_sine(a, b, c)?,
        (Kind::Cdd, false) => super::cdd_single_sine(a, b, c)?,
        (Kind::Hdd, true) => super::hdd_double_sine(a, b, c, d)?,
        (Kind::Cdd, true) => super::cdd_double_sine(a, b, c, d)?,
        (Kind::Horizontal, false) => super::cdd_single_sine_horizontal(a, b, c, d)?,
        (Kind::Vertical, false) => super::cdd_single_sine_vertical(a, b, c, d)?,
        (Kind::Horizontal, true) => super::cdd_double_sine_horizontal(a, b, c, d, e)?,
        (Kind::Vertical, true) => super::cdd_double_sine_vertical(a, b, c, d, e)?,
    };
    let names = if double {
        ["t_min", "t_max", "t_min_next", "base", "upper"]
    } else {
        ["t_min", "t_max", "base", "upper", "input"]
    };
    let names: [&'static str; N] =
        core::array::from_fn(|i| names.get(i).copied().unwrap_or("input"));
    let (u, l) = prepare(std_dev, names, correlation)?;
    let x: [f64; N] = values.map(Float::to_f64);
    let get = |i: usize| x.get(i).copied().unwrap_or(f64::NAN);
    let cut = matches!(kind, Kind::Horizontal | Kind::Vertical);
    let base_at = if double { 3 } else { 2 };
    let upper_at = if cut { Some(base_at + 1) } else { None };
    let mut warning = None;
    let mut candidates: [[Option<[f64; N]>; 3]; 2] = [[None; 3]; 2];
    let halves = if double { 2 } else { 1 };
    for (half, slot) in candidates.iter_mut().enumerate().take(halves) {
        let lo_at = if half == 0 { 0 } else { 2 };
        let at = [Some(lo_at), Some(1), Some(base_at), upper_at];
        let (lo, hi, base) = (get(lo_at), get(1), get(base_at));
        let upper = upper_at.map_or(f64::NAN, get);
        let dev = |g: [f64; 4]| deviation(embed::<N>(g, at, 1.0), u, &l);
        let (width, mean) = (hi - lo, 0.5 * lo + 0.5 * hi);
        let width_u = dev([-1.0, 1.0, 0.0, 0.0]);
        if width_u > 0.0 && width <= 2.0 * width_u {
            warning = warning.or(near(if half == 0 { "t_max" } else { "t_min_next" }));
        }
        let points: [(f64, [f64; 4], [f64; 4], [f64; 4], &'static str); 2] = [
            (
                base,
                [-1.0, 0.0, 1.0, 0.0],
                [0.0, -1.0, 1.0, 0.0],
                [-0.5, -0.5, 1.0, 0.0],
                "base",
            ),
            (
                upper,
                [-1.0, 0.0, 0.0, 1.0],
                [0.0, -1.0, 0.0, 1.0],
                [-0.5, -0.5, 0.0, 1.0],
                "upper",
            ),
        ];
        let mut reach = [false; 2];
        for (index, (p, to_lo, to_hi, to_mean, name)) in points.into_iter().enumerate() {
            if index == 1 && !cut {
                continue;
            }
            for (seam, decider, k) in [(lo, to_lo, 0), (hi, to_hi, 1)] {
                let du = dev(decider);
                if du > 0.0 && (p - seam).abs() <= 2.0 * du {
                    warning = warning.or(near(name));
                    if index == 1 {
                        if let Some(r) = reach.get_mut(k) {
                            *r = true;
                        }
                    }
                }
            }
            let mean_u = dev(to_mean);
            if width <= 2.0 * width_u
                && (p - mean).abs() <= 2.0 * mean_u
                && (full || width_u > 0.0 || mean_u > 0.0)
            {
                return Err(unavailable(
                    "t_min, t_max and the base or upper limit have direction-dependent slopes at a collapsed day",
                ));
            }
        }
        if cut {
            let gap_u = dev([0.0, 0.0, -1.0, 1.0]);
            if gap_u > 0.0 && upper - base <= 2.0 * gap_u {
                warning = warning.or(near("upper"));
            }
        }
        let weight = if double { 0.5 } else { 1.0 };
        if kind == Kind::Vertical {
            let nominal = if upper >= hi {
                2
            } else if upper < lo {
                0
            } else {
                1
            };
            for (region, cell) in slot.iter_mut().enumerate() {
                let low = reach[0] && nominal <= 1;
                let high = reach[1] && nominal >= 1;
                let wanted = region == nominal
                    || match region {
                        0 => low,
                        1 => low || high,
                        _ => high,
                    };
                if wanted {
                    // Near a join the gradient of each side is taken at the join itself.
                    let at_join = if reach[0] {
                        lo
                    } else if reach[1] {
                        hi
                    } else {
                        upper
                    };
                    *cell = Some(embed(
                        cutoff(true, region, lo, hi, base, at_join),
                        at,
                        weight,
                    ));
                }
            }
        } else if cut {
            if let Some(cell) = slot.first_mut() {
                *cell = Some(embed(cutoff(false, 2, lo, hi, base, upper), at, weight));
            }
        } else if let Some(cell) = slot.first_mut() {
            let [g0, g1, g2] = day(kind == Kind::Hdd, lo, hi, base);
            *cell = Some(embed([g0, g1, g2, 0.0], at, weight));
        }
    }
    let mut best = [0.0; N];
    let mut largest = -1.0;
    let second = if double {
        candidates.get(1).copied().unwrap_or([None; 3])
    } else {
        [Some([0.0; N]), None, None]
    };
    for first in candidates
        .first()
        .copied()
        .unwrap_or([None; 3])
        .into_iter()
        .flatten()
    {
        for other in second.into_iter().flatten() {
            let mut g = first;
            for (v, o) in g.iter_mut().zip(other) {
                *v += o;
            }
            require_slopes(&g, &u, names, full)?;
            let size = deviation(g, u, &l);
            if size > largest {
                largest = size;
                best = g;
            }
        }
    }
    finish(value, best, u, &l, warning, full)
}

/// Propagates input standard deviations through [`super::hdd_single_sine`].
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
/// use ricemath_energy_basic::sine::hdd_single_sine_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(hdd_single_sine_u(Measured::exact(2.0_f64), Measured::exact(12.0_f64), Measured::exact(8.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::hdd_single_sine`] and [`crate::uncertain::Measured`].
pub fn hdd_single_sine_u<T: Float>(
    t_min: Measured<T>,
    t_max: Measured<T>,
    base: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(
        Kind::Hdd,
        false,
        [t_min.value(), t_max.value(), base.value()],
        [t_min.std_dev(), t_max.std_dev(), base.std_dev()],
        None,
        false,
    )?
    .output)
}

/// Propagates input standard deviations through [`super::hdd_single_sine`].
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
/// use ricemath_energy_basic::sine::hdd_single_sine_propagate;
/// assert!(hdd_single_sine_propagate([2.0, 12.0, 8.0], [0.0_f64; 3], None).is_ok());
/// ```
/// # See also
/// [`super::hdd_single_sine`] and [`crate::uncertain::Measured`].
pub fn hdd_single_sine_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    run(Kind::Hdd, false, values, std_dev, correlation, true)
}

/// Propagates input standard deviations through [`super::cdd_single_sine`].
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
/// use ricemath_energy_basic::sine::cdd_single_sine_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(cdd_single_sine_u(Measured::exact(2.0_f64), Measured::exact(12.0_f64), Measured::exact(8.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::cdd_single_sine`] and [`crate::uncertain::Measured`].
pub fn cdd_single_sine_u<T: Float>(
    t_min: Measured<T>,
    t_max: Measured<T>,
    base: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(
        Kind::Cdd,
        false,
        [t_min.value(), t_max.value(), base.value()],
        [t_min.std_dev(), t_max.std_dev(), base.std_dev()],
        None,
        false,
    )?
    .output)
}

/// Propagates input standard deviations through [`super::cdd_single_sine`].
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
/// use ricemath_energy_basic::sine::cdd_single_sine_propagate;
/// assert!(cdd_single_sine_propagate([2.0, 12.0, 8.0], [0.0_f64; 3], None).is_ok());
/// ```
/// # See also
/// [`super::cdd_single_sine`] and [`crate::uncertain::Measured`].
pub fn cdd_single_sine_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    run(Kind::Cdd, false, values, std_dev, correlation, true)
}

/// Propagates input standard deviations through [`super::hdd_double_sine`].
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
/// use ricemath_energy_basic::sine::hdd_double_sine_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(hdd_double_sine_u(Measured::exact(2.0_f64), Measured::exact(12.0_f64), Measured::exact(3.0_f64), Measured::exact(8.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::hdd_double_sine`] and [`crate::uncertain::Measured`].
pub fn hdd_double_sine_u<T: Float>(
    t_min: Measured<T>,
    t_max: Measured<T>,
    t_min_next: Measured<T>,
    base: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(
        Kind::Hdd,
        true,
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

/// Propagates input standard deviations through [`super::hdd_double_sine`].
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
/// use ricemath_energy_basic::sine::hdd_double_sine_propagate;
/// assert!(hdd_double_sine_propagate([2.0, 12.0, 3.0, 8.0], [0.0_f64; 4], None).is_ok());
/// ```
/// # See also
/// [`super::hdd_double_sine`] and [`crate::uncertain::Measured`].
pub fn hdd_double_sine_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    run(Kind::Hdd, true, values, std_dev, correlation, true)
}

/// Propagates input standard deviations through [`super::cdd_double_sine`].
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
/// use ricemath_energy_basic::sine::cdd_double_sine_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(cdd_double_sine_u(Measured::exact(2.0_f64), Measured::exact(12.0_f64), Measured::exact(3.0_f64), Measured::exact(8.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::cdd_double_sine`] and [`crate::uncertain::Measured`].
pub fn cdd_double_sine_u<T: Float>(
    t_min: Measured<T>,
    t_max: Measured<T>,
    t_min_next: Measured<T>,
    base: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(
        Kind::Cdd,
        true,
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

/// Propagates input standard deviations through [`super::cdd_double_sine`].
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
/// use ricemath_energy_basic::sine::cdd_double_sine_propagate;
/// assert!(cdd_double_sine_propagate([2.0, 12.0, 3.0, 8.0], [0.0_f64; 4], None).is_ok());
/// ```
/// # See also
/// [`super::cdd_double_sine`] and [`crate::uncertain::Measured`].
pub fn cdd_double_sine_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    run(Kind::Cdd, true, values, std_dev, correlation, true)
}

/// Propagates input standard deviations through [`super::cdd_single_sine_horizontal`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_min, t_max, base, upper`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::sine::cdd_single_sine_horizontal_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(cdd_single_sine_horizontal_u(Measured::exact(2.0_f64), Measured::exact(12.0_f64), Measured::exact(8.0_f64), Measured::exact(10.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::cdd_single_sine_horizontal`] and [`crate::uncertain::Measured`].
pub fn cdd_single_sine_horizontal_u<T: Float>(
    t_min: Measured<T>,
    t_max: Measured<T>,
    base: Measured<T>,
    upper: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(
        Kind::Horizontal,
        false,
        [t_min.value(), t_max.value(), base.value(), upper.value()],
        [
            t_min.std_dev(),
            t_max.std_dev(),
            base.std_dev(),
            upper.std_dev(),
        ],
        None,
        false,
    )?
    .output)
}

/// Propagates input standard deviations through [`super::cdd_single_sine_horizontal`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_min, t_max, base, upper`.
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
/// use ricemath_energy_basic::sine::cdd_single_sine_horizontal_propagate;
/// assert!(cdd_single_sine_horizontal_propagate([2.0, 12.0, 8.0, 10.0], [0.0_f64; 4], None).is_ok());
/// ```
/// # See also
/// [`super::cdd_single_sine_horizontal`] and [`crate::uncertain::Measured`].
pub fn cdd_single_sine_horizontal_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    run(Kind::Horizontal, false, values, std_dev, correlation, true)
}

/// Propagates input standard deviations through [`super::cdd_single_sine_vertical`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_min, t_max, base, upper`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::sine::cdd_single_sine_vertical_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(cdd_single_sine_vertical_u(Measured::exact(2.0_f64), Measured::exact(12.0_f64), Measured::exact(8.0_f64), Measured::exact(10.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::cdd_single_sine_vertical`] and [`crate::uncertain::Measured`].
pub fn cdd_single_sine_vertical_u<T: Float>(
    t_min: Measured<T>,
    t_max: Measured<T>,
    base: Measured<T>,
    upper: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(
        Kind::Vertical,
        false,
        [t_min.value(), t_max.value(), base.value(), upper.value()],
        [
            t_min.std_dev(),
            t_max.std_dev(),
            base.std_dev(),
            upper.std_dev(),
        ],
        None,
        false,
    )?
    .output)
}

/// Propagates input standard deviations through [`super::cdd_single_sine_vertical`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_min, t_max, base, upper`.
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
/// use ricemath_energy_basic::sine::cdd_single_sine_vertical_propagate;
/// assert!(cdd_single_sine_vertical_propagate([2.0, 12.0, 8.0, 10.0], [0.0_f64; 4], None).is_ok());
/// ```
/// # See also
/// [`super::cdd_single_sine_vertical`] and [`crate::uncertain::Measured`].
pub fn cdd_single_sine_vertical_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    run(Kind::Vertical, false, values, std_dev, correlation, true)
}

/// Propagates input standard deviations through [`super::cdd_double_sine_horizontal`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_min, t_max, t_min_next, base, upper`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::sine::cdd_double_sine_horizontal_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(cdd_double_sine_horizontal_u(Measured::exact(2.0_f64), Measured::exact(12.0_f64), Measured::exact(3.0_f64), Measured::exact(8.0_f64), Measured::exact(10.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::cdd_double_sine_horizontal`] and [`crate::uncertain::Measured`].
pub fn cdd_double_sine_horizontal_u<T: Float>(
    t_min: Measured<T>,
    t_max: Measured<T>,
    t_min_next: Measured<T>,
    base: Measured<T>,
    upper: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(
        Kind::Horizontal,
        true,
        [
            t_min.value(),
            t_max.value(),
            t_min_next.value(),
            base.value(),
            upper.value(),
        ],
        [
            t_min.std_dev(),
            t_max.std_dev(),
            t_min_next.std_dev(),
            base.std_dev(),
            upper.std_dev(),
        ],
        None,
        false,
    )?
    .output)
}

/// Propagates input standard deviations through [`super::cdd_double_sine_horizontal`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_min, t_max, t_min_next, base, upper`.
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
/// use ricemath_energy_basic::sine::cdd_double_sine_horizontal_propagate;
/// assert!(cdd_double_sine_horizontal_propagate([2.0, 12.0, 3.0, 8.0, 10.0], [0.0_f64; 5], None).is_ok());
/// ```
/// # See also
/// [`super::cdd_double_sine_horizontal`] and [`crate::uncertain::Measured`].
pub fn cdd_double_sine_horizontal_propagate<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    run(Kind::Horizontal, true, values, std_dev, correlation, true)
}

/// Propagates input standard deviations through [`super::cdd_double_sine_vertical`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_min, t_max, t_min_next, base, upper`.
/// The nominal result retains the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching a limit or corner produce `near_limit`.
/// At a corner the largest whole-side covariance is used; a jump or missing slope
/// makes the output unavailable. Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors, invalid uncertainty or correlation errors, or unavailable output.
/// # Examples
/// ```
/// use ricemath_energy_basic::sine::cdd_double_sine_vertical_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// assert!(cdd_double_sine_vertical_u(Measured::exact(2.0_f64), Measured::exact(12.0_f64), Measured::exact(3.0_f64), Measured::exact(8.0_f64), Measured::exact(10.0_f64)).is_ok());
/// ```
/// # See also
/// [`super::cdd_double_sine_vertical`] and [`crate::uncertain::Measured`].
pub fn cdd_double_sine_vertical_u<T: Float>(
    t_min: Measured<T>,
    t_max: Measured<T>,
    t_min_next: Measured<T>,
    base: Measured<T>,
    upper: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(
        Kind::Vertical,
        true,
        [
            t_min.value(),
            t_max.value(),
            t_min_next.value(),
            base.value(),
            upper.value(),
        ],
        [
            t_min.std_dev(),
            t_max.std_dev(),
            t_min_next.std_dev(),
            base.std_dev(),
            upper.std_dev(),
        ],
        None,
        false,
    )?
    .output)
}

/// Propagates input standard deviations through [`super::cdd_double_sine_vertical`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order: `t_min, t_max, t_min_next, base, upper`.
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
/// use ricemath_energy_basic::sine::cdd_double_sine_vertical_propagate;
/// assert!(cdd_double_sine_vertical_propagate([2.0, 12.0, 3.0, 8.0, 10.0], [0.0_f64; 5], None).is_ok());
/// ```
/// # See also
/// [`super::cdd_double_sine_vertical`] and [`crate::uncertain::Measured`].
pub fn cdd_double_sine_vertical_propagate<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    run(Kind::Vertical, true, values, std_dev, correlation, true)
}
