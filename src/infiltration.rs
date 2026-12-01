//! Air infiltration of a building: the Sherman-Grimsrud model (the basic model with an
//! effective leakage area), the enhanced model (flow coefficient and exponent), and the air
//! changes per hour.
//!
//! Status: planned. Row `INFILTRATION-MODELS` writes this module and its test file `tests/infiltration.rs`, and
//! sets `status: implemented` in `spec/infiltration.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn sherman_grimsrud_flow<T: Float>(ela: T, dt: T, wind: T, c_stack: T, c_wind: T) -> Result<T, Error>
//! pub fn enhanced_flow<T: Float>(c: T, n: T, dt: T, wind: T, c_stack: T, c_wind: T, shelter: T) -> Result<T, Error>
//! pub fn air_changes_per_hour<T: Float>(flow: T, volume: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, functions `sherman_grimsrud_flow`, `enhanced_flow`, `air_changes_per_hour`.
//! Inputs are checked first, in the order of the arguments, with
//! `crate::error::check(name, v, Rule::Finite | Rule::Positive | Rule::NonNegative)` (and
//! `crate::error::check_day(t_min, t_max)` for a day); a result that is not finite is
//! `Error::NoValue` through `crate::error::finite(v, reason)`. `c(x)` below is
//! `T::from_f64(x)`; `exp`, `exp_m1`, `ln`, `ln_1p`, `sqrt`, `asin`, `pow` (`powf`) and
//! `abs` are the `Float` methods (libm). Keep the operation order: the tolerance factors of
//! the fixture rows were measured for it (`tools/oracle/mirror.py`).
//!
//! The stack coefficient `c_stack`, the wind coefficient `c_wind` and the shelter factor are
//! caller inputs (the tables of a handbook are not in this crate, owner decision D13). The
//! units must agree with those of the coefficients (for example `ela` in cm^2, `dt` in K,
//! `wind` in m/s and the flow in L/s with the coefficients of the same tables). `dt` is the
//! indoor-outdoor temperature difference (its sign does not matter). `flow` in
//! `air_changes_per_hour` is a volume per second; the result is per hour (`3600 flow / volume`).
//! Inputs: `sherman_grimsrud_flow`: `ela` at least 0, `dt` finite, `wind`, `c_stack`,
//! `c_wind` at least 0. `enhanced_flow`: `c` at least 0; `n` finite with `0 < n <= 1`, else
//! `InvalidInput { name: "n", reason: "must be greater than 0 and at most 1" }`; `dt` finite;
//! `wind`, `c_stack`, `c_wind`, `shelter` at least 0. `air_changes_per_hour`: `flow` at least
//! 0, `volume` positive.
//!
//! Method:
//!
//! ```text
//! sherman_grimsrud: ela * sqrt(c_stack * abs(dt) + c_wind * (wind * wind))
//! enhanced:         qs = c * c_stack * pow(abs(dt), n);  qw = c * c_wind * pow(shelter * wind, c(2) * n)
//!                   sqrt(qs * qs + qw * qw)
//! air_changes:      c(3600) * flow / volume
//! ```
//!
//! Property: with `n = 0.5` and `c_wind = 0`, the enhanced flow is `c * c_stack * sqrt(|dt|)`.
