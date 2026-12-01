//! The power law of a leaky envelope: the stack and the wind pressure differences, the flow
//! through the envelope, the leakage area at a reference pressure, and the superposition of
//! the stack and the wind flows.
//!
//! Status: planned. Row `POWER-LAW-LEAKAGE` writes this module and its test file `tests/power_law.rs`, and
//! sets `status: implemented` in `spec/power_law.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn stack_pressure<T: Float>(rho_out: T, g: T, height: T, t_in: T, t_out: T) -> Result<T, Error>
//! pub fn wind_pressure<T: Float>(rho: T, cp: T, speed: T) -> Result<T, Error>
//! pub fn power_law_flow<T: Float>(c: T, n: T, dp: T) -> Result<T, Error>
//! pub fn leakage_area<T: Float>(c: T, n: T, dp_ref: T, rho: T, cd: T) -> Result<T, Error>
//! pub fn superpose_flows<T: Float>(q_stack: T, q_wind: T, n: T, b: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, functions `stack_pressure`, `wind_pressure`, `power_law_flow`, `leakage_area`, `superpose_flows`.
//! Inputs are checked first, in the order of the arguments, with
//! `crate::error::check(name, v, Rule::Finite | Rule::Positive | Rule::NonNegative)` (and
//! `crate::error::check_day(t_min, t_max)` for a day); a result that is not finite is
//! `Error::NoValue` through `crate::error::finite(v, reason)`. `c(x)` below is
//! `T::from_f64(x)`; `exp`, `exp_m1`, `ln`, `ln_1p`, `sqrt`, `asin`, `pow` (`powf`) and
//! `abs` are the `Float` methods (libm). Keep the operation order: the tolerance factors of
//! the fixture rows were measured for it (`tools/oracle/mirror.py`).
//!
//! Units are the caller's, one consistent set (for example SI: kg/m^3, m/s^2, m, K, Pa,
//! m^3/s). `height` is measured from the neutral pressure plane (it may be negative); `t_in`
//! and `t_out` are absolute temperatures. `cp` is the wind pressure coefficient (any sign).
//! `dp` may be negative: the flow then is negative. `cd` is the discharge coefficient of the
//! leakage area (1 for the effective leakage area, about 0.61 for the equivalent area: a caller
//! input). `b` is the interaction factor of the superposition (a caller input).
//! Inputs: `stack_pressure`: `rho_out`, `g` positive, `height` finite, `t_in`, `t_out`
//! positive. `wind_pressure`: `rho` positive, `cp` finite, `speed` at least 0.
//! `power_law_flow`: `c` at least 0; `n` finite with `0 < n <= 1`, else
//! `InvalidInput { name: "n", reason: "must be greater than 0 and at most 1" }`; `dp` finite.
//! `leakage_area`: `c` at least 0, `n` as above, `dp_ref`, `rho`, `cd` positive.
//! `superpose_flows`: `q_stack`, `q_wind` at least 0, `n` as above, `b` finite.
//!
//! Method:
//!
//! ```text
//! stack:      rho_out * g * height * ((t_in - t_out) / t_in)
//! wind:       c(0.5) * rho * cp * (speed * speed)
//! flow:       dp == 0: 0;  else v = c * pow(abs(dp), n);  dp > 0: v, else -v
//! leakage:    c * pow(dp_ref, n) * sqrt(rho / (c(2) * dp_ref)) / cd
//! superpose:  inv = 1 / n;  inner = pow(q_stack, inv) + pow(q_wind, inv)
//!                 + b * pow(q_stack * q_wind, inv * c(0.5))
//!             inner < 0: NoValue;  pow(inner, n)
//! ```
//!
//! Properties: with `b = 0` and `q_wind = 0` the superposition gives `q_stack`; the flow is odd
//! in `dp`; `power_law_flow(c, n, dp_ref)` through `leakage_area` with `cd = 1` gives the
//! area of an orifice that passes that flow.
