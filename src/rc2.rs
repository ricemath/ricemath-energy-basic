//! The two-node thermal network (2R2C, 3R2C): the steady temperatures, the two time
//! constants, and the exact step of both node temperatures over a time step.
//!
//! Status: planned. Row `RC-TWO-NODE` writes this module and its test file `tests/rc2.rs`, and
//! sets `status: implemented` in `spec/rc2.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn two_node_steady<T: Float>(net: &TwoNode<T>, t_out: T, q_air: T, q_mass: T) -> Result<[T; 2], Error>
//! pub fn two_node_time_constants<T: Float>(net: &TwoNode<T>) -> Result<[T; 2], Error>
//! pub fn two_node_step<T: Float>(net: &TwoNode<T>, dt: T, state: [T; 2], t_out: T, q_air: T, q_mass: T) -> Result<[T; 2], Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, functions `two_node_steady`, `two_node_time_constants`, `two_node_step`.
//! Inputs are checked first, in the order of the arguments, with
//! `crate::error::check(name, v, Rule::Finite | Rule::Positive | Rule::NonNegative)` (and
//! `crate::error::check_day(t_min, t_max)` for a day); a result that is not finite is
//! `Error::NoValue` through `crate::error::finite(v, reason)`. `c(x)` below is
//! `T::from_f64(x)`; `exp`, `exp_m1`, `ln`, `ln_1p`, `sqrt`, `asin`, `pow` (`powf`) and
//! `abs` are the `Float` methods (libm). Keep the operation order: the tolerance factors of
//! the fixture rows were measured for it (`tools/oracle/mirror.py`).
//!
//! `net` is `crate::TwoNode` (units in its doc). The model:
//! `c_air dTa/dt = g_air_out (t_out - Ta) + g_air_mass (Tm - Ta) + q_air`,
//! `c_mass dTm/dt = g_air_mass (Ta - Tm) + g_mass_out (t_out - Tm) + q_mass`, that is
//! `dx/dt = A x + b`. Results are `[air, mass]`; the time constants are `[long, short]`.
//! Inputs, in this order: the fields of `net` (`c_air`, `c_mass` positive; `g_air_out`,
//! `g_air_mass`, `g_mass_out` at least 0; the error name is the field name); then for the
//! step `dt` at least 0 and both elements of `state` finite (name `"state"`); then `t_out`,
//! `q_air`, `q_mass` finite. `det = gao * gam + gao * gmo + gam * gmo` (the short names of
//! the three conductances) not greater than 0 (a node with no path to the outside):
//! `Error::NoValue`.
//!
//! Method:
//!
//! ```text
//! det = gao * gam + gao * gmo + gam * gmo
//! a11 = -(gao + gam) / c_air;  a12 = gam / c_air;  a21 = gam / c_mass;  a22 = -(gam + gmo) / c_mass
//! d = a11 - a22;  s = sqrt(d * d + c(4) * (a12 * a21))
//! lam_fast = (a11 + a22 - s) * c(0.5);   lam_slow = (det / (c_air * c_mass)) / lam_fast
//! steady:  x_air  = t_out + ((gam + gmo) * q_air + gam * q_mass) / det
//!          x_mass = t_out + (gam * q_air + (gao + gam) * q_mass) / det
//! tau:     long = -lam_fast * ((c_air * c_mass) / det);   short = -(1 / lam_fast)
//! step:    (x_air, x_mass) from steady;  y0 = state[0] - x_air;  y1 = state[1] - x_mass
//!          mu1 = lam_slow * dt;  mu2 = lam_fast * dt;  delta = s * dt;  e1 = exp_m1(mu1)
//!          dd = delta == 0: exp(mu2);  delta < 1: exp(mu2) * (exp_m1(delta) / delta);
//!               else: (exp(mu1) - exp(mu2)) / delta
//!          z0 = dt * (a11 * y0 + a12 * y1);  z1 = dt * (a21 * y0 + a22 * y1)
//!          air  = state[0] + (e1 * y0 + dd * (z0 - mu1 * y0))
//!          mass = state[1] + (e1 * y1 + dd * (z1 - mu1 * y1))
//! ```
//!
//! This is `x + (exp(A dt) - I) (x - x_ss)` with `exp(A dt) - I` from the divided difference
//! of `exp_m1` at the two eigenvalues: no cancellation for a small step, for equal or nearly
//! equal eigenvalues (`delta` near 0) or for a stiff network (`exp(mu2)` underflows). The
//! eigenvalues are real (an RC network). Fixture variants: `air`, `mass` (steady, step),
//! `long`, `short` (time constants).
