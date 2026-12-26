//! Uncertainty forms of the sine degree-day calls.
//!
//! Every join of the sine formulas (`base` or `upper` at the day minimum or maximum) is smooth:
//! the value and the first derivatives are the same on both sides. A join gives the
//! `near_limit` warning within 2 standard deviations. The vertical cutoff has a one-sided
//! infinite slope at `upper` equal to the minimum or maximum: no single slope exists there.
use crate::Float;
use crate::propagate::require_slopes;
use crate::uncertain::{
    Measured, Propagated, Uncertain, UncertainError, Warning, deviation, finish, near, prepare,
    unavailable,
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

type Candidates<const N: usize> = [Option<[f64; N]>; 3];
/// The point, its deviations and the correlation factor of one call.
struct Ctx<'a, const N: usize> {
    kind: Kind,
    double: bool,
    full: bool,
    x: [f64; N],
    u: [f64; N],
    l: &'a [[f64; N]; N],
}
/// One day: the positions of (min, max, base, upper) among the inputs.
type Places = [Option<usize>; 4];

impl<const N: usize> Ctx<'_, N> {
    fn get(&self, i: usize) -> f64 {
        self.x.get(i).copied().unwrap_or(f64::NAN)
    }
    fn at(&self, at: Places, k: usize) -> f64 {
        at.get(k)
            .copied()
            .flatten()
            .map_or(f64::NAN, |i| self.get(i))
    }
    fn dev(&self, g: [f64; 4], at: Places) -> f64 {
        deviation(embed::<N>(g, at, 1.0), self.u, self.l)
    }
    fn cut(&self) -> bool {
        matches!(self.kind, Kind::Horizontal | Kind::Vertical)
    }
    /// Warnings for the joins of one day; the joins of `upper` that are reached; a collapsed day.
    fn joins(
        &self,
        half: usize,
        at: Places,
        warning: &mut Option<Warning>,
    ) -> Result<[bool; 2], UncertainError> {
        let (lo, hi, base, upper) = (
            self.at(at, 0),
            self.at(at, 1),
            self.at(at, 2),
            self.at(at, 3),
        );
        let (width, mean) = (hi - lo, 0.5 * lo + 0.5 * hi);
        let width_u = self.dev([-1.0, 1.0, 0.0, 0.0], at);
        if width_u > 0.0 && width <= 2.0 * width_u {
            *warning = warning.or(near(if half == 0 { "t_max" } else { "t_min_next" }));
        }
        let mut reach = [false; 2];
        let points = [
            (
                base,
                2,
                "base",
                [-1.0, 0.0, 1.0, 0.0],
                [0.0, -1.0, 1.0, 0.0],
            ),
            (
                upper,
                3,
                "upper",
                [-1.0, 0.0, 0.0, 1.0],
                [0.0, -1.0, 0.0, 1.0],
            ),
        ];
        for (p, slot, name, to_lo, to_hi) in points {
            if slot == 3 && !self.cut() {
                continue;
            }
            for (k, (seam, decider)) in [(lo, to_lo), (hi, to_hi)].into_iter().enumerate() {
                let du = self.dev(decider, at);
                if du > 0.0 && (p - seam).abs() <= 2.0 * du {
                    *warning = warning.or(near(name));
                    if let (3, Some(r)) = (slot, reach.get_mut(k)) {
                        *r = true;
                    }
                }
            }
            let mut to_mean = [-0.5, -0.5, 0.0, 0.0];
            if let Some(v) = to_mean.get_mut(slot) {
                *v = 1.0;
            }
            let mean_u = self.dev(to_mean, at);
            if width <= 2.0 * width_u
                && (p - mean).abs() <= 2.0 * mean_u
                && (self.full || width_u > 0.0 || mean_u > 0.0)
            {
                return Err(unavailable(
                    "t_min, t_max and the base or upper limit have direction-dependent slopes at a collapsed day",
                ));
            }
        }
        let gap_u = self.dev([0.0, 0.0, -1.0, 1.0], at);
        if self.cut() && gap_u > 0.0 && upper - base <= 2.0 * gap_u {
            *warning = warning.or(near("upper"));
        }
        Ok(reach)
    }
    /// The gradients to compare for one day: one, or one for each side of a reached join.
    fn half(
        &self,
        half: usize,
        warning: &mut Option<Warning>,
    ) -> Result<Candidates<N>, UncertainError> {
        let lo_at = if half == 0 { 0 } else { 2 };
        let base_at = if self.double { 3 } else { 2 };
        let upper_at = if self.cut() { Some(base_at + 1) } else { None };
        let at = [Some(lo_at), Some(1), Some(base_at), upper_at];
        let reach = self.joins(half, at, warning)?;
        let (lo, hi, base, upper) = (
            self.at(at, 0),
            self.at(at, 1),
            self.at(at, 2),
            self.at(at, 3),
        );
        let weight = if self.double { 0.5 } else { 1.0 };
        let mut slot: Candidates<N> = [None; 3];
        if self.kind == Kind::Vertical {
            let nominal = if upper >= hi {
                2
            } else {
                usize::from(upper >= lo)
            };
            let low = reach[0] && nominal <= 1;
            let high = reach[1] && nominal >= 1;
            // Near a join the gradient of each side is taken at the join itself.
            let at_join = if reach[0] {
                lo
            } else if reach[1] {
                hi
            } else {
                upper
            };
            for (region, cell) in slot.iter_mut().enumerate() {
                let wanted = region == nominal
                    || match region {
                        0 => low,
                        1 => low || high,
                        _ => high,
                    };
                if wanted {
                    let g = cutoff(true, region, lo, hi, base, at_join);
                    *cell = Some(embed(g, at, weight));
                }
            }
        } else if let Some(cell) = slot.first_mut() {
            let g = if self.cut() {
                cutoff(false, 2, lo, hi, base, upper)
            } else {
                let [g0, g1, g2] = day(self.kind == Kind::Hdd, lo, hi, base);
                [g0, g1, g2, 0.0]
            };
            *cell = Some(embed(g, at, weight));
        }
        Ok(slot)
    }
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
    let ctx = Ctx {
        kind,
        double,
        full,
        x: values.map(Float::to_f64),
        u,
        l: &l,
    };
    let mut warning = None;
    let first = ctx.half(0, &mut warning)?;
    let second = if double {
        ctx.half(1, &mut warning)?
    } else {
        [Some([0.0; N]), None, None]
    };
    let mut best = [0.0; N];
    let mut largest = -1.0;
    for one in first.into_iter().flatten() {
        for other in second.into_iter().flatten() {
            let mut g = one;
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
///
/// # References
///
/// - Same method as [`hdd_single_sine`].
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
///
/// # References
///
/// - Same method as [`hdd_single_sine`].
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
///
/// # References
///
/// - Same method as [`cdd_single_sine`].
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
///
/// # References
///
/// - Same method as [`cdd_single_sine`].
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
///
/// # References
///
/// - Same method as [`hdd_double_sine`].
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
///
/// # References
///
/// - Same method as [`hdd_double_sine`].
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
///
/// # References
///
/// - Same method as [`cdd_double_sine`].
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
///
/// # References
///
/// - Same method as [`cdd_double_sine`].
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
///
/// # References
///
/// - Same method as [`cdd_single_sine_horizontal`].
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
///
/// # References
///
/// - Same method as [`cdd_single_sine_horizontal`].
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
///
/// # References
///
/// - Same method as [`cdd_single_sine_vertical`].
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
///
/// # References
///
/// - Same method as [`cdd_single_sine_vertical`].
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
///
/// # References
///
/// - Same method as [`cdd_double_sine_horizontal`].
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
///
/// # References
///
/// - Same method as [`cdd_double_sine_horizontal`].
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
///
/// # References
///
/// - Same method as [`cdd_double_sine_vertical`].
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
///
/// # References
///
/// - Same method as [`cdd_double_sine_vertical`].
pub fn cdd_double_sine_vertical_propagate<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    run(Kind::Vertical, true, values, std_dev, correlation, true)
}
