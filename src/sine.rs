//! Degree days of one day by the single sine and the double sine methods, for heating and
//! for cooling.
//!
//! Status: planned. Row `SINE-DEGREE-DAYS` writes this module and its test file `tests/sine.rs`, and
//! sets `status: implemented` in `spec/sine.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn hdd_single_sine<T: Float>(t_min: T, t_max: T, base: T) -> Result<T, Error>
//! pub fn cdd_single_sine<T: Float>(t_min: T, t_max: T, base: T) -> Result<T, Error>
//! pub fn hdd_double_sine<T: Float>(t_min: T, t_max: T, t_min_next: T, base: T) -> Result<T, Error>
//! pub fn cdd_double_sine<T: Float>(t_min: T, t_max: T, t_min_next: T, base: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, functions `hdd_single_sine`, `cdd_single_sine`, `hdd_double_sine`, `cdd_double_sine`.
//! Inputs are checked first, in the order of the arguments, with
//! `crate::error::check(name, v, Rule::Finite | Rule::Positive | Rule::NonNegative)` (and
//! `crate::error::check_day(t_min, t_max)` for a day); a result that is not finite is
//! `Error::NoValue` through `crate::error::finite(v, reason)`. `c(x)` below is
//! `T::from_f64(x)`; `exp`, `exp_m1`, `ln`, `ln_1p`, `sqrt`, `asin`, `pow` (`powf`) and
//! `abs` are the `Float` methods (libm). Keep the operation order: the tolerance factors of
//! the fixture rows were measured for it (`tools/oracle/mirror.py`).
//!
//! The temperature of the day is `mean + amp sin(theta)` over one period; the degree days are
//! the mean over the period of the part below (heating) or above (cooling) the base. The
//! double sine method takes the mean of two single sine values: the day from `t_min` to
//! `t_max`, and the day from `t_min_next` (the minimum of the next day) to `t_max`.
//! Inputs: `t_min`, `t_max` finite with `t_max >= t_min` (`check_day`); for the double sine
//! then `t_min_next` finite (`Rule::Finite`) and `t_min_next <= t_max`, else
//! `InvalidInput { name: "t_min_next", reason: "must be at most t_max" }`; then `base` finite.
//!
//! Method:
//!
//! ```text
//! mean = c(0.5) * t_min + c(0.5) * t_max;  amp = c(0.5) * t_max - c(0.5) * t_min
//! hdd: base >= t_max: base - mean;  base <= t_min: 0;  else
//!      s = (base - mean) / amp;  th = asin(s);  cs = sqrt((1 - s) * (1 + s))
//!      hdd = ((base - mean) * (half_pi + th) + amp * cs) / pi
//! cdd: base <= t_min: mean - base;  base >= t_max: 0;  else (s, th, cs as above)
//!      cdd = ((mean - base) * (half_pi - th) + amp * cs) / pi
//! pi = T::PI, half_pi = T::PI * T::HALF
//! double: c(0.5) * single(t_min, t_max, base) + c(0.5) * single(t_min_next, t_max, base)
//! ```
//!
//! `sqrt((1 - s) * (1 + s))` is `cos(asin(s))` without the cancellation of `sqrt(1 - s * s)`
//! when the base is near `t_min` or `t_max` (a hard case of the fixtures). Property: for every
//! day `hdd - cdd = base - mean` (single sine).
