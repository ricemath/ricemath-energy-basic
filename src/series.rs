//! Degree days from many values: hourly temperatures, and the sum of the daily degree days
//! of many days by a chosen method.
//!
//! Status: planned. Row `DEGREE-DAY-SERIES` writes this module and its test file `tests/series.rs`, and
//! sets `status: implemented` in `spec/series.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn hdd_hourly<T: Float>(temps: &[T], base: T) -> Result<T, Error>
//! pub fn cdd_hourly<T: Float>(temps: &[T], base: T) -> Result<T, Error>
//! pub fn degree_day_sum<T: Float>(days: &[[T; 2]], base: T, kind: DegreeDayKind, method: DailyMethod) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, functions `hdd_hourly`, `cdd_hourly`, `degree_day_sum`.
//! Inputs are checked first, in the order of the arguments, with
//! `crate::error::check(name, v, Rule::Finite | Rule::Positive | Rule::NonNegative)` (and
//! `crate::error::check_day(t_min, t_max)` for a day); a result that is not finite is
//! `Error::NoValue` through `crate::error::finite(v, reason)`. `c(x)` below is
//! `T::from_f64(x)`; `exp`, `exp_m1`, `ln`, `ln_1p`, `sqrt`, `asin`, `pow` (`powf`) and
//! `abs` are the `Float` methods (libm). Keep the operation order: the tolerance factors of
//! the fixture rows were measured for it (`tools/oracle/mirror.py`).
//!
//! `temps` are hourly temperatures (any count); the result is in degree days (the sum of the
//! hourly degree hours over 24). `days` holds `[t_min, t_max]` per day; `kind` and `method`
//! are `crate::DegreeDayKind` and `crate::DailyMethod`.
//! Inputs: `hdd_hourly`, `cdd_hourly`: `temps` not empty, else
//! `InvalidInput { name: "temps", reason: "must not be empty" }`; each element finite
//! (`check("temps", t, Rule::Finite)`), in slice order; then `base` finite.
//! `degree_day_sum`: `days` not empty, else `InvalidInput { name: "days", .. }`; then each day
//! in order goes through the daily function of the method (`crate::daily::hdd_mean`,
//! `cdd_mean`, `hdd_met_office`, `cdd_met_office`, `crate::sine::hdd_single_sine`,
//! `cdd_single_sine`), which checks `t_min`, `t_max`, `base` and gives its error unchanged.
//!
//! Method (left-to-right sums in `T`, no compensation):
//!
//! ```text
//! hourly: acc = 0;  for t in temps { d = base - t (cdd: t - base); if d > 0 { acc = acc + d } }
//!         result = acc / c(24)
//! sum:    acc = 0;  for [t_min, t_max] in days { acc = acc + daily(t_min, t_max, base)? }
//! ```
//!
//! Property: the sum over one day equals the daily function; the hourly degree days of 24
//! equal values `t` are `max(base - t, 0)`.
