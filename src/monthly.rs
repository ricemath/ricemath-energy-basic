//! Monthly degree days from the monthly mean temperature and the standard deviation of the
//! daily mean temperatures, by the method of Erbs, for heating and for cooling.
//!
//! Status: planned. Row `MONTHLY-ERBS` writes this module and its test file `tests/monthly.rs`, and
//! sets `status: implemented` in `spec/monthly.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn hdd_monthly_erbs<T: Float>(t_mean: T, sigma: T, base: T, days: T) -> Result<T, Error>
//! pub fn cdd_monthly_erbs<T: Float>(t_mean: T, sigma: T, base: T, days: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, functions `hdd_monthly_erbs`, `cdd_monthly_erbs`.
//! Inputs are checked first, in the order of the arguments, with
//! `crate::error::check(name, v, Rule::Finite | Rule::Positive | Rule::NonNegative)` (and
//! `crate::error::check_day(t_min, t_max)` for a day); a result that is not finite is
//! `Error::NoValue` through `crate::error::finite(v, reason)`. `c(x)` below is
//! `T::from_f64(x)`; `exp`, `exp_m1`, `ln`, `ln_1p`, `sqrt`, `asin`, `pow` (`powf`) and
//! `abs` are the `Float` methods (libm). Keep the operation order: the tolerance factors of
//! the fixture rows were measured for it (`tools/oracle/mirror.py`).
//!
//! `t_mean` is the mean temperature of the month, `sigma` the standard deviation of its daily
//! mean temperatures, `days` the number of days of the month (a real number). The form is
//! `DD = sigma N^(3/2) (h / 2 + ln(exp(-a h) + exp(a h)) / (2 a))` with `a = 1.698`,
//! `N = days`, `h = (base - t_mean) / (sigma sqrt(N))` (cooling: `(t_mean - base) / ...`).
//! Inputs: `t_mean` finite, `sigma` positive, `base` finite, `days` positive.
//!
//! Method (stable form: `h / 2 + ln(2 cosh(a h)) / (2 a)` is `h + x` for `h > 0` and `x`
//! otherwise, with `x = ln_1p(exp(-2 a |h|)) / (2 a)`; no cancellation for a large `|h|`):
//!
//! ```text
//! rn = sqrt(days);  h = (base - t_mean) / (sigma * rn)       (cdd: (t_mean - base) / ...)
//! x = ln_1p(exp(-(c(2) * c(1.698)) * abs(h))) / c(3.396)
//! br = if h > 0 { h + x } else { x }
//! dd = sigma * days * rn * br
//! ```
//!
//! Properties: for a large `h` the value tends to `days * (base - t_mean)`; the heating minus
//! the cooling value is `days * (base - t_mean)`.
