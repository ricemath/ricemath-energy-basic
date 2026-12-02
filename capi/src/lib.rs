//! Stateless C interface to `ricemath-energy-basic`.
//! Outputs are written as each function documents; returned texts are static.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_energy_basic::{Error, balance, daily, infiltration, monthly, rc1, sine};
use ricemath_energy_basic::power_law;

// Core functions return errors and do not panic. A static library is the last Rust
// artifact of a firmware image, so it must hold the handler. Firmware links one Rust static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop { core::hint::spin_loop(); }
}

/// Success.
pub const RM_ENERGYBASIC_OK: i32 = 0;
/// Invalid core input.
pub const RM_ENERGYBASIC_INVALID_INPUT: i32 = 1;
/// No finite result.
pub const RM_ENERGYBASIC_NO_VALUE: i32 = 2;
/// Null caller pointer.
pub const RM_ENERGYBASIC_NULL_POINTER: i32 = 3;
/// Caught panic.
pub const RM_ENERGYBASIC_PANIC: i32 = 4;
/// Core error variant unknown to this version.
pub const RM_ENERGYBASIC_UNKNOWN_ERROR: i32 = 5;

enum Fail { Null(&'static str), Core(Error) }

impl From<Error> for Fail {
    fn from(e: Error) -> Self { Self::Core(e) }
}

fn at(kind: i32, name: &str, params: &[&str]) -> i32 {
    params.iter().position(|p| *p == name)
        .and_then(|p| i32::try_from(p).ok())
        .and_then(|p| p.checked_add(1))
        .and_then(|p| p.checked_mul(256))
        .and_then(|p| p.checked_add(kind))
        .unwrap_or(kind)
}

/// Encodes a core error kind and its argument position in the C parameter list.
#[must_use]
pub fn error_code(e: &Error, params: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => at(RM_ENERGYBASIC_INVALID_INPUT, name, params),
        Error::NoValue { .. } => RM_ENERGYBASIC_NO_VALUE,
        _ => RM_ENERGYBASIC_UNKNOWN_ERROR,
    }
}

fn guard(params: &[&str], f: impl FnOnce() -> Result<(), Fail>) -> i32 {
    #[cfg(feature = "std")]
    let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f));
    #[cfg(not(feature = "std"))]
    let result = Ok::<_, core::convert::Infallible>(f());
    match result {
        Ok(Ok(())) => RM_ENERGYBASIC_OK,
        Ok(Err(Fail::Null(name))) => at(RM_ENERGYBASIC_NULL_POINTER, name, params),
        Ok(Err(Fail::Core(e))) => error_code(&e, params),
        Err(_) => RM_ENERGYBASIC_PANIC,
    }
}

fn not_null<T>(p: *const T, name: &'static str) -> Result<(), Fail> {
    if p.is_null() { Err(Fail::Null(name)) } else { Ok(()) }
}

macro_rules! kind {
    (real, $t:ty) => { $t };
}

macro_rules! direct {
    ($doc:literal, $f64:ident, $f32:ident, $path:path, ($($arg:ident: $kind:ident),+) -> $out:ident) => {
        direct!(@one $doc, $f64, f64, $path, ($($arg: $kind),+) -> $out);
        direct!(@one $doc, $f32, f32, $path, ($($arg: $kind),+) -> $out);
    };
    (@one $doc:literal, $name:ident, $t:ty, $path:path, ($($arg:ident: $kind:ident),+) -> $out:ident) => {
        #[doc = $doc]
        /// Writes `out` only on success (code 0); leaves it unchanged on error.
        ///
        /// # Safety
        /// A nonnull `out` must be aligned, writable and valid for one output value.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: kind!($kind, $t)),+, out: *mut kind!($out, $t)) -> i32 {
            guard(&[$(stringify!($arg)),+, "out"], || {
                not_null(out, "out")?;
                let value = $path($($arg),+)?;
                // SAFETY: the caller guarantees a valid output pointer, checked nonnull above.
                unsafe { *out = value; }
                Ok(())
            })
        }
    };
}

direct! { "The heating degree days of one day by the mean method, `max(base - (t_min + t_max) / 2, 0)`. One temperature unit throughout; the result is in degree days.", rm_energybasic_hdd_mean, rm_energybasic_hdd_mean_f32, daily::hdd_mean, (t_min: real, t_max: real, base: real) -> real }
direct! { "The cooling degree days of one day by the mean method, `max((t_min + t_max) / 2 - base, 0)`. One temperature unit throughout; the result is in degree days.", rm_energybasic_cdd_mean, rm_energybasic_cdd_mean_f32, daily::cdd_mean, (t_min: real, t_max: real, base: real) -> real }
direct! { "The heating degree days of one day by the four-case method of the UK Met Office. One temperature unit throughout; the result is in degree days.", rm_energybasic_hdd_met_office, rm_energybasic_hdd_met_office_f32, daily::hdd_met_office, (t_min: real, t_max: real, base: real) -> real }
direct! { "The cooling degree days of one day by the four-case method of the UK Met Office. One temperature unit throughout; the result is in degree days.", rm_energybasic_cdd_met_office, rm_energybasic_cdd_met_office_f32, daily::cdd_met_office, (t_min: real, t_max: real, base: real) -> real }
direct! { "Heating degree days: the period mean of `max(base - (mean + amp sin(theta)), 0)`. One temperature unit throughout; the result is in degree days.", rm_energybasic_hdd_single_sine, rm_energybasic_hdd_single_sine_f32, sine::hdd_single_sine, (t_min: real, t_max: real, base: real) -> real }
direct! { "Cooling degree days: the period mean of `max(mean + amp sin(theta) - base, 0)`. One temperature unit throughout; the result is in degree days.", rm_energybasic_cdd_single_sine, rm_energybasic_cdd_single_sine_f32, sine::cdd_single_sine, (t_min: real, t_max: real, base: real) -> real }
direct! { "Heating degree days by `0.5 * single(t_min, t_max) + 0.5 * single(t_min_next, t_max)`. One temperature unit throughout; the result is in degree days.", rm_energybasic_hdd_double_sine, rm_energybasic_hdd_double_sine_f32, sine::hdd_double_sine, (t_min: real, t_max: real, t_min_next: real, base: real) -> real }
direct! { "Cooling degree days by `0.5 * single(t_min, t_max) + 0.5 * single(t_min_next, t_max)`. One temperature unit throughout; the result is in degree days.", rm_energybasic_cdd_double_sine, rm_energybasic_cdd_double_sine_f32, sine::cdd_double_sine, (t_min: real, t_max: real, t_min_next: real, base: real) -> real }
direct! { "Cooling degree days with the temperature capped at `upper` (horizontal cutoff). One temperature unit throughout; the result is in degree days.", rm_energybasic_cdd_single_sine_horizontal, rm_energybasic_cdd_single_sine_horizontal_f32, sine::cdd_single_sine_horizontal, (t_min: real, t_max: real, base: real, upper: real) -> real }
direct! { "Cooling degree days with no contribution while temperature exceeds `upper`. One temperature unit throughout; the result is in degree days.", rm_energybasic_cdd_single_sine_vertical, rm_energybasic_cdd_single_sine_vertical_f32, sine::cdd_single_sine_vertical, (t_min: real, t_max: real, base: real, upper: real) -> real }
direct! { "Mean of horizontal cutoffs for `(t_min, t_max)` and `(t_min_next, t_max)`. One temperature unit throughout; the result is in degree days.", rm_energybasic_cdd_double_sine_horizontal, rm_energybasic_cdd_double_sine_horizontal_f32, sine::cdd_double_sine_horizontal, (t_min: real, t_max: real, t_min_next: real, base: real, upper: real) -> real }
direct! { "Mean of vertical cutoffs for `(t_min, t_max)` and `(t_min_next, t_max)`. One temperature unit throughout; the result is in degree days.", rm_energybasic_cdd_double_sine_vertical, rm_energybasic_cdd_double_sine_vertical_f32, sine::cdd_double_sine_vertical, (t_min: real, t_max: real, t_min_next: real, base: real, upper: real) -> real }
direct! { "The monthly heating degree days of Erbs, `sigma * N^(3/2) * (h / 2 + ln(exp(-a h) + exp(a h)) / (2 a))` with `a = 1.698`, `N = days` and `h = (base - t_mean) / (sigma * sqrt(days))`. One temperature unit throughout; the result is in degree days for the month.", rm_energybasic_hdd_monthly_erbs, rm_energybasic_hdd_monthly_erbs_f32, monthly::hdd_monthly_erbs, (t_mean: real, sigma: real, base: real, days: real) -> real }
direct! { "The monthly cooling degree days of Erbs, `sigma * N^(3/2) * (h / 2 + ln(exp(-a h) + exp(a h)) / (2 a))` with `a = 1.698`, `N = days` and `h = (t_mean - base) / (sigma * sqrt(days))`. One temperature unit throughout; the result is in degree days for the month.", rm_energybasic_cdd_monthly_erbs, rm_energybasic_cdd_monthly_erbs_f32, monthly::cdd_monthly_erbs, (t_mean: real, sigma: real, base: real, days: real) -> real }
direct! { "Returns the balance-point temperature, `t_set - gains / ua`. Use consistent temperature, power and energy units; one degree day is 24 degree hours.", rm_energybasic_balance_point, rm_energybasic_balance_point_f32, balance::balance_point, (t_set: real, gains: real, ua: real) -> real }
direct! { "Returns degree-day energy, `24 * ua * degree_days / efficiency`. Use consistent temperature, power and energy units; one degree day is 24 degree hours.", rm_energybasic_degree_day_energy, rm_energybasic_degree_day_energy_f32, balance::degree_day_energy, (ua: real, degree_days: real, efficiency: real) -> real }
direct! { "Returns the heat loss coefficient, `energy * efficiency / (24 * degree_days)`. Use consistent temperature, power and energy units; one degree day is 24 degree hours.", rm_energybasic_ua_from_energy, rm_energybasic_ua_from_energy_f32, balance::ua_from_energy, (energy: real, degree_days: real, efficiency: real) -> real }
direct! { "The time constant `r c` of the node. Use consistent energy, temperature and time units.", rm_energybasic_rc1_time_constant, rm_energybasic_rc1_time_constant_f32, rc1::rc1_time_constant, (r: real, c: real) -> real }
direct! { "The steady temperature `t_out + r q` of the node. Use consistent energy, temperature and time units.", rm_energybasic_rc1_steady, rm_energybasic_rc1_steady_f32, rc1::rc1_steady, (r: real, t_out: real, q: real) -> real }
direct! { "The node temperature after one time step `dt` from `t0`, with `t_out` and `q` constant over the step: `t_ss + (t0 - t_ss) exp(-dt / (r c))`. Use consistent energy, temperature and time units.", rm_energybasic_rc1_step, rm_energybasic_rc1_step_f32, rc1::rc1_step, (r: real, c: real, dt: real, t0: real, t_out: real, q: real) -> real }
direct! { "The constant heat input over one time step `dt` that takes the node from `t0` to `t_set` at the end of the step. Use consistent energy, temperature and time units.", rm_energybasic_rc1_heat_for_setpoint, rm_energybasic_rc1_heat_for_setpoint_f32, rc1::rc1_heat_for_setpoint, (r: real, c: real, dt: real, t0: real, t_out: real, t_set: real) -> real }
direct! { "Returns the Sherman-Grimsrud flow, `ela * sqrt(c_stack * |dt| + c_wind * wind²)`. Units must agree with the coefficients; flow is volume per second and air changes are per hour.", rm_energybasic_sherman_grimsrud_flow, rm_energybasic_sherman_grimsrud_flow_f32, infiltration::sherman_grimsrud_flow, (ela: real, dt: real, wind: real, c_stack: real, c_wind: real) -> real }
direct! { "Returns the enhanced flow, `sqrt(qs² + qw²)`, where `qs = c * c_stack * |dt|^n` and `qw = c * c_wind * (shelter * wind)^(2n)`. Units must agree with the coefficients; flow is volume per second and air changes are per hour.", rm_energybasic_enhanced_flow, rm_energybasic_enhanced_flow_f32, infiltration::enhanced_flow, (c: real, n: real, dt: real, wind: real, c_stack: real, c_wind: real, shelter: real) -> real }
direct! { "Returns air changes per hour, `3600 * flow / volume`. Units must agree with the coefficients; flow is volume per second and air changes are per hour.", rm_energybasic_air_changes_per_hour, rm_energybasic_air_changes_per_hour_f32, infiltration::air_changes_per_hour, (flow: real, volume: real) -> real }
direct! { "The stack pressure difference `rho_out g height (t_in - t_out) / t_in`. Use consistent units; stack temperatures are absolute.", rm_energybasic_stack_pressure, rm_energybasic_stack_pressure_f32, power_law::stack_pressure, (rho_out: real, g: real, height: real, t_in: real, t_out: real) -> real }
direct! { "The wind pressure difference `rho cp speed^2 / 2`. Use consistent units; stack temperatures are absolute.", rm_energybasic_wind_pressure, rm_energybasic_wind_pressure_f32, power_law::wind_pressure, (rho: real, cp: real, speed: real) -> real }
direct! { "The power-law flow `sign(dp) c |dp|^n`. Use consistent units; stack temperatures are absolute.", rm_energybasic_power_law_flow, rm_energybasic_power_law_flow_f32, power_law::power_law_flow, (c: real, n: real, dp: real) -> real }
direct! { "The leakage area `c dp_ref^n sqrt(rho / (2 dp_ref)) / cd` at a reference pressure. Use consistent units; stack temperatures are absolute.", rm_energybasic_leakage_area, rm_energybasic_leakage_area_f32, power_law::leakage_area, (c: real, n: real, dp_ref: real, rho: real, cd: real) -> real }
direct! { "The superposition `(q_stack^(1/n) + q_wind^(1/n) + b (q_stack q_wind)^(1/(2n)))^n`. Use consistent units; stack temperatures are absolute.", rm_energybasic_superpose_flows, rm_energybasic_superpose_flows_f32, power_law::superpose_flows, (q_stack: real, q_wind: real, n: real, b: real) -> real }

/// Returns the low-byte error kind from a full status code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_energybasic_error_kind(code: i32) -> i32 { code & 255 }

/// Returns the static, nul-terminated name of a full status code's kind.
#[unsafe(no_mangle)]
pub extern "C" fn rm_energybasic_error_kind_name(code: i32) -> *const c_char {
    match rm_energybasic_error_kind(code) {
        RM_ENERGYBASIC_OK => c"ok",
        RM_ENERGYBASIC_INVALID_INPUT => c"invalid_input",
        RM_ENERGYBASIC_NO_VALUE => c"no_value",
        RM_ENERGYBASIC_NULL_POINTER => c"null_pointer",
        RM_ENERGYBASIC_PANIC => c"panic",
        RM_ENERGYBASIC_UNKNOWN_ERROR => c"unknown_error",
        _ => c"unknown",
    }.as_ptr()
}

/// Returns the static, nul-terminated library version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_energybasic_version() -> *const c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast()
}

#[cfg(test)]
mod tests {
    use super::*;

    macro_rules! call {
        ($call:expr) => {{
            // SAFETY: test outputs are valid aligned locals or null; no other pointers are passed.
            unsafe { $call }
        }};
    }

    macro_rules! check {
        ($mode:ident, $f64:ident, $f32:ident, $expected:expr, ($($arg:expr),+)) => {
            check!(@one f64, $mode, $f64, $expected, ($($arg),+));
            check!(@one f32, $mode, $f32, $expected, ($($arg),+));
        };
        (@one $t:ty, bits, $f:ident, $core:expr, ($($arg:expr),+)) => {{
            type Real = $t;
            let mut out: Real = 123.0;
            let expected: Real = ($core)($($arg),+).unwrap();
            assert_eq!(call!($f($($arg),+, &raw mut out)), 0);
            assert_eq!(out.to_bits(), expected.to_bits());
        }};
        (@one $t:ty, value, $f:ident, $expected:expr, ($($arg:expr),+)) => {{
            type Real = $t;
            let mut out: Real = 123.0;
            let expected: Real = $expected;
            assert_eq!(call!($f($($arg),+, &raw mut out)), 0);
            assert_eq!(out.to_bits(), expected.to_bits());
        }};
        (@one $t:ty, code, $f:ident, $expected:expr, ($($arg:expr),+)) => {{
            type Real = $t;
            let mut out: Real = 123.0;
            assert_eq!(call!($f($($arg),+, &raw mut out)), $expected);
            assert_eq!(out.to_bits(), Real::to_bits(123.0));
        }};
        (@one $t:ty, null, $f:ident, $expected:expr, ($($arg:expr),+)) => {{
            type Real = $t;
            assert_eq!(call!($f($($arg),+, core::ptr::null_mut::<Real>())), $expected);
        }};
    }

    #[test]
    fn scalar_bits_match_core() {
        check! { bits, rm_energybasic_hdd_mean, rm_energybasic_hdd_mean_f32, ricemath_energy_basic::daily::hdd_mean, (5.0, 15.0, 18.0) }
        check! { bits, rm_energybasic_cdd_mean, rm_energybasic_cdd_mean_f32, ricemath_energy_basic::daily::cdd_mean, (5.0, 15.0, 18.0) }
        check! { bits, rm_energybasic_hdd_met_office, rm_energybasic_hdd_met_office_f32, ricemath_energy_basic::daily::hdd_met_office, (5.0, 20.0, 15.5) }
        check! { bits, rm_energybasic_cdd_met_office, rm_energybasic_cdd_met_office_f32, ricemath_energy_basic::daily::cdd_met_office, (6.0, 26.0, 18.0) }
        check! { bits, rm_energybasic_hdd_single_sine, rm_energybasic_hdd_single_sine_f32, ricemath_energy_basic::sine::hdd_single_sine, (5.0, 20.0, 15.5) }
        check! { bits, rm_energybasic_cdd_single_sine, rm_energybasic_cdd_single_sine_f32, ricemath_energy_basic::sine::cdd_single_sine, (5.0, 20.0, 15.5) }
        check! { bits, rm_energybasic_hdd_double_sine, rm_energybasic_hdd_double_sine_f32, ricemath_energy_basic::sine::hdd_double_sine, (5.0, 20.0, 7.0, 15.5) }
        check! { bits, rm_energybasic_cdd_double_sine, rm_energybasic_cdd_double_sine_f32, ricemath_energy_basic::sine::cdd_double_sine, (5.0, 20.0, 7.0, 15.5) }
        check! { bits, rm_energybasic_cdd_single_sine_horizontal, rm_energybasic_cdd_single_sine_horizontal_f32, ricemath_energy_basic::sine::cdd_single_sine_horizontal, (10.0, 20.0, 0.0, 5.0) }
        check! { bits, rm_energybasic_cdd_single_sine_vertical, rm_energybasic_cdd_single_sine_vertical_f32, ricemath_energy_basic::sine::cdd_single_sine_vertical, (10.0, 20.0, 0.0, 5.0) }
        check! { bits, rm_energybasic_cdd_double_sine_horizontal, rm_energybasic_cdd_double_sine_horizontal_f32, ricemath_energy_basic::sine::cdd_double_sine_horizontal, (10.0, 20.0, 12.0, 0.0, 5.0) }
        check! { bits, rm_energybasic_cdd_double_sine_vertical, rm_energybasic_cdd_double_sine_vertical_f32, ricemath_energy_basic::sine::cdd_double_sine_vertical, (10.0, 20.0, 12.0, 0.0, 5.0) }
        check! { bits, rm_energybasic_hdd_monthly_erbs, rm_energybasic_hdd_monthly_erbs_f32, ricemath_energy_basic::monthly::hdd_monthly_erbs, (-12.0, 1.0, 18.0, 30.0) }
        check! { bits, rm_energybasic_cdd_monthly_erbs, rm_energybasic_cdd_monthly_erbs_f32, ricemath_energy_basic::monthly::cdd_monthly_erbs, (-12.0, 1.0, 18.0, 30.0) }
        check! { bits, rm_energybasic_balance_point, rm_energybasic_balance_point_f32, ricemath_energy_basic::balance::balance_point, (20.0, 500.0, 250.0) }
        check! { bits, rm_energybasic_degree_day_energy, rm_energybasic_degree_day_energy_f32, ricemath_energy_basic::balance::degree_day_energy, (250.0, 3000.0, 0.9) }
        check! { bits, rm_energybasic_ua_from_energy, rm_energybasic_ua_from_energy_f32, ricemath_energy_basic::balance::ua_from_energy, (2e6, 3000.0, 0.9) }
        check! { bits, rm_energybasic_rc1_time_constant, rm_energybasic_rc1_time_constant_f32, ricemath_energy_basic::rc1::rc1_time_constant, (0.01, 2e6) }
        check! { bits, rm_energybasic_rc1_steady, rm_energybasic_rc1_steady_f32, ricemath_energy_basic::rc1::rc1_steady, (0.01, 5.0, 1500.0) }
        check! { bits, rm_energybasic_rc1_step, rm_energybasic_rc1_step_f32, ricemath_energy_basic::rc1::rc1_step, (0.01, 2e6, 3600.0, 20.0, 5.0, 1500.0) }
        check! { bits, rm_energybasic_rc1_heat_for_setpoint, rm_energybasic_rc1_heat_for_setpoint_f32, ricemath_energy_basic::rc1::rc1_heat_for_setpoint, (0.01, 2e6, 3600.0, 20.0, 5.0, 21.0) }
        check! { bits, rm_energybasic_sherman_grimsrud_flow, rm_energybasic_sherman_grimsrud_flow_f32, ricemath_energy_basic::infiltration::sherman_grimsrud_flow, (0.1, -20.0, 4.0, 0.05, 0.1) }
        check! { bits, rm_energybasic_enhanced_flow, rm_energybasic_enhanced_flow_f32, ricemath_energy_basic::infiltration::enhanced_flow, (0.1, 0.65, -20.0, 4.0, 0.05, 0.1, 0.6) }
        check! { bits, rm_energybasic_air_changes_per_hour, rm_energybasic_air_changes_per_hour_f32, ricemath_energy_basic::infiltration::air_changes_per_hour, (0.05, 100.0) }
        check! { bits, rm_energybasic_stack_pressure, rm_energybasic_stack_pressure_f32, ricemath_energy_basic::power_law::stack_pressure, (1.2, 9.81, 3.0, 293.0, 273.0) }
        check! { bits, rm_energybasic_wind_pressure, rm_energybasic_wind_pressure_f32, ricemath_energy_basic::power_law::wind_pressure, (1.2, 0.6, 5.0) }
        check! { bits, rm_energybasic_power_law_flow, rm_energybasic_power_law_flow_f32, ricemath_energy_basic::power_law::power_law_flow, (0.1, 0.65, -4.0) }
        check! { bits, rm_energybasic_leakage_area, rm_energybasic_leakage_area_f32, ricemath_energy_basic::power_law::leakage_area, (0.1, 0.65, 4.0, 1.2, 0.6) }
        check! { bits, rm_energybasic_superpose_flows, rm_energybasic_superpose_flows_f32, ricemath_energy_basic::power_law::superpose_flows, (0.03, 0.04, 0.65, -0.3) }
    }

    #[test]
    fn exact_values() {
        check! { value, rm_energybasic_hdd_mean, rm_energybasic_hdd_mean_f32, 8.0, (5.0, 15.0, 18.0) }
        check! { value, rm_energybasic_hdd_met_office, rm_energybasic_hdd_met_office_f32, 4.125, (5.0, 20.0, 15.5) }
        check! { value, rm_energybasic_cdd_met_office, rm_energybasic_cdd_met_office_f32, 2.0, (6.0, 26.0, 18.0) }
        check! { value, rm_energybasic_cdd_single_sine_horizontal, rm_energybasic_cdd_single_sine_horizontal_f32, 5.0, (10.0, 20.0, 0.0, 5.0) }
        check! { value, rm_energybasic_cdd_double_sine_horizontal, rm_energybasic_cdd_double_sine_horizontal_f32, 5.0, (10.0, 20.0, 12.0, 0.0, 5.0) }
        check! { value, rm_energybasic_cdd_single_sine_vertical, rm_energybasic_cdd_single_sine_vertical_f32, 0.0, (10.0, 20.0, 0.0, 5.0) }
        check! { value, rm_energybasic_cdd_double_sine_vertical, rm_energybasic_cdd_double_sine_vertical_f32, 0.0, (10.0, 20.0, 12.0, 0.0, 5.0) }
    }

    #[test]
    fn errors_preserve_output() {
        check! { code, rm_energybasic_hdd_mean, rm_energybasic_hdd_mean_f32, 257, (Real::NAN, 15.0, 18.0) }
        check! { code, rm_energybasic_hdd_mean, rm_energybasic_hdd_mean_f32, 513, (10.0, 5.0, 18.0) }
        check! { code, rm_energybasic_cdd_single_sine, rm_energybasic_cdd_single_sine_f32, 769, (5.0, 15.0, Real::INFINITY) }
        check! { code, rm_energybasic_hdd_double_sine, rm_energybasic_hdd_double_sine_f32, 769, (5.0, 15.0, 20.0, 18.0) }
        check! { code, rm_energybasic_cdd_single_sine_horizontal, rm_energybasic_cdd_single_sine_horizontal_f32, 1025, (5.0, 15.0, 10.0, 10.0) }
        check! { code, rm_energybasic_cdd_single_sine_vertical, rm_energybasic_cdd_single_sine_vertical_f32, 1025, (5.0, 15.0, 10.0, Real::NAN) }
        check! { code, rm_energybasic_cdd_double_sine_vertical, rm_energybasic_cdd_double_sine_vertical_f32, 1281, (5.0, 15.0, 8.0, 10.0, 9.0) }
        check! { code, rm_energybasic_hdd_monthly_erbs, rm_energybasic_hdd_monthly_erbs_f32, 513, (-12.0, 0.0, 18.0, 30.0) }
        check! { code, rm_energybasic_hdd_monthly_erbs, rm_energybasic_hdd_monthly_erbs_f32, 1025, (-12.0, 1.0, 18.0, Real::NAN) }
        check! { code, rm_energybasic_balance_point, rm_energybasic_balance_point_f32, 769, (20.0, 500.0, 0.0) }
        check! { code, rm_energybasic_degree_day_energy, rm_energybasic_degree_day_energy_f32, 769, (250.0, 3000.0, 0.0) }
        check! { code, rm_energybasic_rc1_step, rm_energybasic_rc1_step_f32, 769, (0.01, 2e6, -1.0, 20.0, 5.0, 1500.0) }
        check! { code, rm_energybasic_rc1_heat_for_setpoint, rm_energybasic_rc1_heat_for_setpoint_f32, 769, (0.01, 2e6, 0.0, 15.0, 5.0, 20.0) }
        check! { code, rm_energybasic_enhanced_flow, rm_energybasic_enhanced_flow_f32, 513, (0.1, 1.5, -20.0, 4.0, 0.05, 0.1, 0.6) }
        check! { code, rm_energybasic_air_changes_per_hour, rm_energybasic_air_changes_per_hour_f32, 513, (0.05, 0.0) }
        check! { code, rm_energybasic_wind_pressure, rm_energybasic_wind_pressure_f32, 257, (0.0, 0.6, 5.0) }
        check! { code, rm_energybasic_superpose_flows, rm_energybasic_superpose_flows_f32, 257, (-1.0, 0.0, 0.65, 0.0) }
        check! { code, rm_energybasic_balance_point, rm_energybasic_balance_point_f32, 2, (0.0, Real::MAX, 0.5) }
    }

    #[test]
    fn null_outputs_precede_input_checks() {
        check! { null, rm_energybasic_hdd_mean, rm_energybasic_hdd_mean_f32, 1027, (5.0, 15.0, 18.0) }
        check! { null, rm_energybasic_hdd_mean, rm_energybasic_hdd_mean_f32, 1027, (Real::NAN, 15.0, 18.0) }
        check! { null, rm_energybasic_cdd_single_sine_horizontal, rm_energybasic_cdd_single_sine_horizontal_f32, 1283, (5.0, 15.0, 10.0, 20.0) }
        check! { null, rm_energybasic_cdd_single_sine_horizontal, rm_energybasic_cdd_single_sine_horizontal_f32, 1283, (Real::NAN, 15.0, 10.0, 20.0) }
        check! { null, rm_energybasic_cdd_double_sine_vertical, rm_energybasic_cdd_double_sine_vertical_f32, 1539, (5.0, 15.0, 8.0, 10.0, 20.0) }
        check! { null, rm_energybasic_cdd_double_sine_vertical, rm_energybasic_cdd_double_sine_vertical_f32, 1539, (Real::NAN, 15.0, 8.0, 10.0, 20.0) }
        check! { null, rm_energybasic_enhanced_flow, rm_energybasic_enhanced_flow_f32, 2051, (0.1, 0.65, -20.0, 4.0, 0.05, 0.1, 0.6) }
        check! { null, rm_energybasic_enhanced_flow, rm_energybasic_enhanced_flow_f32, 2051, (Real::NAN, 0.65, -20.0, 4.0, 0.05, 0.1, 0.6) }
    }

    #[test]
    fn error_metadata_and_version() {
        assert_eq!(error_code(&Error::InvalidInput { name: "zz", reason: "test" }, &["x"]), 1);
        assert_eq!(error_code(&Error::NoValue { reason: "test" }, &[]), 2);
        assert_eq!(rm_energybasic_error_kind(1027), 3);
        for (code, expected) in [(0, c"ok"), (1, c"invalid_input"), (2, c"no_value"),
            (3, c"null_pointer"), (4, c"panic"), (5, c"unknown_error"),
            (1027, c"null_pointer"), (99, c"unknown")] {
            assert_eq!(rm_energybasic_error_kind_name(code), expected.as_ptr());
        }
        let expected = concat!(env!("CARGO_PKG_VERSION"), "\0");
        assert_eq!(rm_energybasic_version(), expected.as_ptr().cast());
        assert_eq!(expected.strip_suffix('\0'), Some(ricemath_energy_basic::VERSION));
    }
}
