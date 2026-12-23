//! Shared propagation for the part 2 uncertainty forms: limits, seams, variance, gradient.
use crate::Float;
use crate::uncertain::{Propagated, UncertainError, deviation, finish, near, prepare, unavailable};

/// Allowed interval of one real input, used for the `near_limit` warning.
#[derive(Clone, Copy)]
pub(crate) struct Lim {
    pub lo: f64,
    pub lo_open: bool,
    pub hi: f64,
    pub hi_open: bool,
}
impl Lim {
    pub(crate) const FREE: Self = Self::above(f64::NEG_INFINITY, false);
    /// Greater than zero.
    pub(crate) const POS: Self = Self::above(0.0, true);
    /// At least zero.
    pub(crate) const NONNEG: Self = Self::above(0.0, false);
    pub(crate) const fn above(lo: f64, open: bool) -> Self {
        Self {
            lo,
            lo_open: open,
            hi: f64::INFINITY,
            hi_open: false,
        }
    }
    pub(crate) const fn between(lo: f64, lo_open: bool, hi: f64, hi_open: bool) -> Self {
        Self {
            lo,
            lo_open,
            hi,
            hi_open,
        }
    }
    fn leaves(self, value: f64, u: f64) -> bool {
        let (lo, hi) = (value - 2.0 * u, value + 2.0 * u);
        (if self.lo_open {
            lo <= self.lo
        } else {
            lo < self.lo
        }) || (if self.hi_open {
            hi >= self.hi
        } else {
            hi > self.hi
        })
    }
}
/// A formula seam: both sides' full gradients, the quantity that decides the branch and the step.
pub(crate) struct Seam<const N: usize> {
    pub sides: [[f64; N]; 2],
    pub decider: [f64; N],
    pub value: f64,
    pub step: f64,
    /// Both sides have an unbounded slope at the seam (a cusp): within 2 standard deviations no linear spread is right.
    pub cusp: bool,
}
/// Gradient of one output in f64.
pub(crate) enum Slope<const N: usize> {
    Smooth([f64; N]),
    Seam(Seam<N>),
}
fn no_slope(name: &'static str) -> UncertainError {
    unavailable(match name {
        "dp" => "input dp has no finite single derivative",
        "n" => "input n has no finite single derivative",
        _ => "input has no finite single derivative",
    })
}
/// Shared propagation: limits, seams (corner or jump), variance and the full gradient.
pub(crate) fn drive<T: Float, const N: usize>(
    value: T,
    values: [T; N],
    std_dev: [T; N],
    correlation: Option<[[T; N]; N]>,
    names: [&'static str; N],
    limits: [Lim; N],
    slope: Slope<N>,
    full: bool,
) -> Result<Propagated<T, N>, UncertainError> {
    let (u, l) = prepare(std_dev, names, correlation)?;
    let mut warning = None;
    for (((v, &u), lim), name) in values.iter().zip(&u).zip(limits).zip(names) {
        if u > 0.0 && warning.is_none() && lim.leaves(v.to_f64(), u) {
            warning = near(name);
        }
    }
    match slope {
        Slope::Smooth(g) => finish(value, g, u, &l, warning, full),
        Slope::Seam(s) => {
            let spread = deviation(s.decider, u, &l);
            if !(spread > 0.0 && s.value.abs() <= 2.0 * spread) {
                let side = usize::from(s.value < 0.0);
                let g = s.sides.get(side).copied().unwrap_or([f64::NAN; N]);
                return finish(value, g, u, &l, warning, full);
            }
            let mut pick = 0;
            let mut top = -1.0;
            for (i, (d, u)) in s.decider.iter().zip(u).enumerate() {
                if (d * u).abs() > top {
                    top = (d * u).abs();
                    pick = i;
                }
            }
            if s.cusp {
                return Err(no_slope(names.get(pick).copied().unwrap_or("")));
            }
            for g in &s.sides {
                for (x, (name, u)) in g.iter().zip(names.iter().zip(u)) {
                    if !x.is_finite() && u > 0.0 {
                        return Err(no_slope(name));
                    }
                }
            }
            let widths = s.sides.map(|g| deviation(g, u, &l));
            let (best, width) = if widths[0] >= widths[1] {
                (0, widths[0])
            } else {
                (1, widths[1])
            };
            let step = s.step.abs();
            if step > 0.01 * width {
                return Err(unavailable("output jumps across a formula seam"));
            }
            let scale = if width > 0.0 {
                (width + step) / width
            } else {
                1.0
            };
            let g = s
                .sides
                .get(best)
                .copied()
                .unwrap_or([f64::NAN; N])
                .map(|x| x * scale);
            if warning.is_none() {
                warning = names.get(pick).copied().and_then(near);
            }
            finish(value, g, u, &l, warning, full)
        }
    }
}

fn slope_reason(name: &str) -> &'static str {
    match name {
        "q_stack" => "input q_stack has no finite single derivative",
        "q_wind" => "input q_wind has no finite single derivative",
        "n" => "input n has no finite single derivative",
        "b" => "input b has no finite single derivative",
        "r" => "input r has no finite single derivative",
        "c" => "input c has no finite single derivative",
        "dt" => "input dt has no finite single derivative",
        "t0" => "input t0 has no finite single derivative",
        "t_out" => "input t_out has no finite single derivative",
        "q" => "input q has no finite single derivative",
        "t_set" => "input t_set has no finite single derivative",
        "t_min" => "input t_min has no finite single derivative",
        "t_max" => "input t_max has no finite single derivative",
        "t_min_next" => "input t_min_next has no finite single derivative",
        "base" => "input base has no finite single derivative",
        "upper" => "input upper has no finite single derivative",
        _ => "input has no finite single derivative",
    }
}
/// Refuses a gradient with a non-finite part that is used: an input with a standard deviation,
/// or any input for the full gradient. The reason names the input.
pub(crate) fn require_slopes<const N: usize>(
    g: &[f64; N],
    u: &[f64; N],
    names: [&'static str; N],
    full: bool,
) -> Result<(), UncertainError> {
    for ((x, u), name) in g.iter().zip(u).zip(names) {
        if !x.is_finite() && (full || *u > 0.0) {
            return Err(unavailable(slope_reason(name)));
        }
    }
    Ok(())
}
