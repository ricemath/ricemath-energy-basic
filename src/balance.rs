//! The balance-point temperature and the degree-day energy of a building, and the heat loss
//! coefficient from a measured energy.
//!
//! Status: planned. Row `BALANCE-POINT-ENERGY` writes this module and its test file `tests/balance.rs`, and
//! sets `status: implemented` in `spec/balance.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn balance_point<T: Float>(t_set: T, gains: T, ua: T) -> Result<T, Error>
//! pub fn degree_day_energy<T: Float>(ua: T, degree_days: T, efficiency: T) -> Result<T, Error>
//! pub fn ua_from_energy<T: Float>(energy: T, degree_days: T, efficiency: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, functions `balance_point`, `degree_day_energy`, `ua_from_energy`.
//! Inputs are checked first, in the order of the arguments, with
//! `crate::error::check(name, v, Rule::Finite | Rule::Positive | Rule::NonNegative)` (and
//! `crate::error::check_day(t_min, t_max)` for a day); a result that is not finite is
//! `Error::NoValue` through `crate::error::finite(v, reason)`. `c(x)` below is
//! `T::from_f64(x)`; `exp`, `exp_m1`, `ln`, `ln_1p`, `sqrt`, `asin`, `pow` (`powf`) and
//! `abs` are the `Float` methods (libm). Keep the operation order: the tolerance factors of
//! the fixture rows were measured for it (`tools/oracle/mirror.py`).
//!
//! `ua` is the heat loss coefficient (for example W/K), `gains` the mean internal and solar
//! gains (W), `t_set` the set temperature. The energy is in the unit of `ua` times one hour
//! times the temperature unit (for example Wh): one degree day is 24 degree hours.
//! Inputs: `balance_point`: `t_set` finite, `gains` finite, `ua` positive.
//! `degree_day_energy`: `ua` and `degree_days` at least 0, `efficiency` positive.
//! `ua_from_energy`: `energy` at least 0, `degree_days` positive, `efficiency` positive.
//!
//! Method:
//!
//! ```text
//! balance_point:     t_set - gains / ua
//! degree_day_energy: c(24) * ua * degree_days / efficiency
//! ua_from_energy:    energy * efficiency / (c(24) * degree_days)
//! ```
//!
//! Property: `ua_from_energy(degree_day_energy(ua, dd, eff), dd, eff)` gives `ua` back.
