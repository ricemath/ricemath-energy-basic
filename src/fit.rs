//! The fit of the power law `q = c dp^n` to the points of a blower-door test, by least
//! squares in the logarithms.
//!
//! Status: planned. Row `BLOWER-DOOR-FIT` writes this module and its test file `tests/fit.rs`, and
//! sets `status: implemented` in `spec/fit.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn power_law_fit<T: Float>(dp: &[T], q: &[T]) -> Result<PowerLawFit<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, functions `power_law_fit`.
//! Inputs are checked first, in the order of the arguments, with
//! `crate::error::check(name, v, Rule::Finite | Rule::Positive | Rule::NonNegative)` (and
//! `crate::error::check_day(t_min, t_max)` for a day); a result that is not finite is
//! `Error::NoValue` through `crate::error::finite(v, reason)`. `c(x)` below is
//! `T::from_f64(x)`; `exp`, `exp_m1`, `ln`, `ln_1p`, `sqrt`, `asin`, `pow` (`powf`) and
//! `abs` are the `Float` methods (libm). Keep the operation order: the tolerance factors of
//! the fixture rows were measured for it (`tools/oracle/mirror.py`).
//!
//! `dp` are the pressure differences and `q` the measured flows of the test points, in the
//! same order; the result is `crate::PowerLawFit { c, n, r_squared }`. No allocation: two
//! passes over the slices.
//! Inputs, in this order: `dp.len() >= 2`, else `InvalidInput { name: "dp", reason: "needs at
//! least 2 points" }`; `q.len() == dp.len()`, else `InvalidInput { name: "q", reason: "must
//! have the length of dp" }`; each `dp` element positive (`check("dp", v, Rule::Positive)`),
//! then each `q` element positive (`"q"`). All `dp` equal (no spread): `Error::NoValue`.
//!
//! Method (two passes, centred sums; the count `m` is formed by adding `T::ONE` per point, no
//! cast):
//!
//! ```text
//! pass 1: m = m + 1;  sx = sx + ln(dp_i);  sy = sy + ln(q_i);      mx = sx / m;  my = sy / m
//! pass 2: du = ln(dp_i) - mx;  dv = ln(q_i) - my
//!         sxx = sxx + du * du;  sxy = sxy + du * dv;  syy = syy + dv * dv
//! sxx == 0: NoValue;  n = sxy / sxx;  c = exp(my - n * mx)
//! r_squared = if syy == 0 { 1 } else { min((sxy * sxy) / (sxx * syy), 1) }
//! ```
//!
//! The centred second pass keeps its accuracy for points with close pressures (a hard case of
//! the fixtures), where the one-pass form `sum x^2 - (sum x)^2 / m` cancels. Fixture
//! variants: `c`, `n`, `r2` (the field of the result).
