//! Scalar WebAssembly interface over the C library, with no imports.
//! One instance is for one thread; a Rust panic is a trap. The module allocates its lists.

use core::ffi::{CStr, c_char};
use ricemath_energy_basic::Float;
use ricemath_energy_basic_capi::{self as capi, RmEnergybasicErrorDetail};
use std::cell::RefCell;

/// Invalid function number or argument count.
pub const RM_ENERGYBASIC_WASM_BAD_CALL: i32 = 100;

/// A dispatch error or the unchanged C status and detail.
#[derive(Debug)]
pub enum Fault {
    /// Invalid call shape, with a static explanation.
    BadCall(&'static str),
    /// C status and caller-owned error detail.
    Code(i32, RmEnergybasicErrorDetail),
}

const EMPTY_DETAIL: RmEnergybasicErrorDetail = RmEnergybasicErrorDetail {
    code: 0,
    set: 0,
    expected: 0,
    found: 0,
    index: 0,
    expected_value: 0.0,
    found_value: 0.0,
    field: [0; 32],
    reason: [0; 128],
};

macro_rules! functions {
    ($($n:literal, $name:literal, $f64:ident, $f32:ident, $count:literal, [$($arg:ident),+];)+) => {
        /// Scalar function names in call-number order.
        pub const FUNCTION_NAMES: [&CStr; 29] = [$($name),+];

        /// Calls a scalar C function in the precision selected by T.
        /// Clears out first and writes exactly one widened result on success.
        /// # Errors
        /// Returns a bad call for an unknown number or argument count, or the C error.
        pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
            out.clear();
            match function {
                $($n => {
                    if args.len() != $count {
                        return Err(Fault::BadCall("wrong argument count"));
                    }
                    let [$($arg),+] = args else {
                        return Err(Fault::BadCall("wrong argument count"));
                    };
                    let mut detail = EMPTY_DETAIL;
                    let (code, value) = if T::MANTISSA_DIGITS == 24 {
                        let mut value = 0.0_f32;
                        // SAFETY: outputs are distinct writable locals; all inputs are scalars.
                        let code = unsafe { capi::$f32($(f32::from_f64(T::from_f64(*$arg).to_f64())),+, &raw mut value, &raw mut detail) };
                        (code, value.to_f64())
                    } else {
                        let mut value = 0.0_f64;
                        // SAFETY: outputs are distinct writable locals; all inputs are scalars.
                        let code = unsafe { capi::$f64($(T::from_f64(*$arg).to_f64()),+, &raw mut value, &raw mut detail) };
                        (code, value)
                    };
                    if code != 0 { return Err(Fault::Code(code, detail)); }
                    out.push(value);
                    Ok(())
                },)+
                _ => Err(Fault::BadCall("unknown function number")),
            }
        }
    };
}

functions! {
    0, c"hdd_mean", rm_energybasic_hdd_mean, rm_energybasic_hdd_mean_f32, 3, [a, b, c];
    1, c"cdd_mean", rm_energybasic_cdd_mean, rm_energybasic_cdd_mean_f32, 3, [a, b, c];
    2, c"hdd_met_office", rm_energybasic_hdd_met_office, rm_energybasic_hdd_met_office_f32, 3, [a, b, c];
    3, c"cdd_met_office", rm_energybasic_cdd_met_office, rm_energybasic_cdd_met_office_f32, 3, [a, b, c];
    4, c"hdd_single_sine", rm_energybasic_hdd_single_sine, rm_energybasic_hdd_single_sine_f32, 3, [a, b, c];
    5, c"cdd_single_sine", rm_energybasic_cdd_single_sine, rm_energybasic_cdd_single_sine_f32, 3, [a, b, c];
    6, c"hdd_double_sine", rm_energybasic_hdd_double_sine, rm_energybasic_hdd_double_sine_f32, 4, [a, b, c, d];
    7, c"cdd_double_sine", rm_energybasic_cdd_double_sine, rm_energybasic_cdd_double_sine_f32, 4, [a, b, c, d];
    8, c"cdd_single_sine_horizontal", rm_energybasic_cdd_single_sine_horizontal, rm_energybasic_cdd_single_sine_horizontal_f32, 4, [a, b, c, d];
    9, c"cdd_single_sine_vertical", rm_energybasic_cdd_single_sine_vertical, rm_energybasic_cdd_single_sine_vertical_f32, 4, [a, b, c, d];
    10, c"cdd_double_sine_horizontal", rm_energybasic_cdd_double_sine_horizontal, rm_energybasic_cdd_double_sine_horizontal_f32, 5, [a, b, c, d, e];
    11, c"cdd_double_sine_vertical", rm_energybasic_cdd_double_sine_vertical, rm_energybasic_cdd_double_sine_vertical_f32, 5, [a, b, c, d, e];
    12, c"hdd_monthly_erbs", rm_energybasic_hdd_monthly_erbs, rm_energybasic_hdd_monthly_erbs_f32, 4, [a, b, c, d];
    13, c"cdd_monthly_erbs", rm_energybasic_cdd_monthly_erbs, rm_energybasic_cdd_monthly_erbs_f32, 4, [a, b, c, d];
    14, c"balance_point", rm_energybasic_balance_point, rm_energybasic_balance_point_f32, 3, [a, b, c];
    15, c"degree_day_energy", rm_energybasic_degree_day_energy, rm_energybasic_degree_day_energy_f32, 3, [a, b, c];
    16, c"ua_from_energy", rm_energybasic_ua_from_energy, rm_energybasic_ua_from_energy_f32, 3, [a, b, c];
    17, c"rc1_time_constant", rm_energybasic_rc1_time_constant, rm_energybasic_rc1_time_constant_f32, 2, [a, b];
    18, c"rc1_steady", rm_energybasic_rc1_steady, rm_energybasic_rc1_steady_f32, 3, [a, b, c];
    19, c"rc1_step", rm_energybasic_rc1_step, rm_energybasic_rc1_step_f32, 6, [a, b, c, d, e, f];
    20, c"rc1_heat_for_setpoint", rm_energybasic_rc1_heat_for_setpoint, rm_energybasic_rc1_heat_for_setpoint_f32, 6, [a, b, c, d, e, f];
    21, c"sherman_grimsrud_flow", rm_energybasic_sherman_grimsrud_flow, rm_energybasic_sherman_grimsrud_flow_f32, 5, [a, b, c, d, e];
    22, c"enhanced_flow", rm_energybasic_enhanced_flow, rm_energybasic_enhanced_flow_f32, 7, [a, b, c, d, e, f, g];
    23, c"air_changes_per_hour", rm_energybasic_air_changes_per_hour, rm_energybasic_air_changes_per_hour_f32, 2, [a, b];
    24, c"stack_pressure", rm_energybasic_stack_pressure, rm_energybasic_stack_pressure_f32, 5, [a, b, c, d, e];
    25, c"wind_pressure", rm_energybasic_wind_pressure, rm_energybasic_wind_pressure_f32, 3, [a, b, c];
    26, c"power_law_flow", rm_energybasic_power_law_flow, rm_energybasic_power_law_flow_f32, 3, [a, b, c];
    27, c"leakage_area", rm_energybasic_leakage_area, rm_energybasic_leakage_area_f32, 5, [a, b, c, d, e];
    28, c"superpose_flows", rm_energybasic_superpose_flows, rm_energybasic_superpose_flows_f32, 4, [a, b, c, d];
}

struct State {
    args: Vec<f64>,
    results: Vec<f64>,
    detail: RmEnergybasicErrorDetail,
}
std::thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State {
        args: Vec::new(), results: Vec::new(), detail: EMPTY_DETAIL,
    }) };
}

fn args_ptr(count: u32) -> *mut f64 {
    STATE.with_borrow_mut(|s| {
        s.args.clear();
        s.args
            .resize(usize::try_from(count).unwrap_or(usize::MAX), 0.0);
        s.args.as_mut_ptr()
    })
}

fn run<T: Float>(function: u32) -> i32 {
    STATE.with_borrow_mut(|s| {
        s.detail = match call::<T>(function, &s.args, &mut s.results) {
            Ok(()) => EMPTY_DETAIL,
            Err(Fault::Code(_, detail)) => detail,
            Err(Fault::BadCall(reason)) => {
                let mut detail = EMPTY_DETAIL;
                detail.code = RM_ENERGYBASIC_WASM_BAD_CALL;
                for (slot, byte) in detail.reason.iter_mut().take(127).zip(reason.bytes()) {
                    *slot = c_char::from_ne_bytes([byte]);
                }
                detail
            }
        };
        s.detail.code
    })
}

fn address<T>(ptr: *const T) -> u32 {
    u32::try_from(ptr as usize).unwrap_or(0)
}

fn status_name(code: i32) -> *const c_char {
    if code == RM_ENERGYBASIC_WASM_BAD_CALL {
        c"bad_call".as_ptr()
    } else {
        capi::rm_energybasic_error_kind_name(code)
    }
}

/// Allocates count zero arguments and returns their byte address.
#[unsafe(no_mangle)]
pub extern "C" fn rm_energybasic_wasm_args(count: u32) -> u32 {
    address(args_ptr(count))
}
/// Runs the numbered function in f64 precision.
#[unsafe(no_mangle)]
pub extern "C" fn rm_energybasic_wasm_call(function: u32) -> i32 {
    run::<f64>(function)
}
/// Runs the numbered function in f32 precision, widening its result.
#[unsafe(no_mangle)]
pub extern "C" fn rm_energybasic_wasm_call_f32(function: u32) -> i32 {
    run::<f32>(function)
}
/// Returns the byte address of the result list.
#[unsafe(no_mangle)]
pub extern "C" fn rm_energybasic_wasm_result_ptr() -> u32 {
    STATE.with_borrow(|s| address(s.results.as_ptr()))
}
/// Returns the result count (one on success, zero on failure).
#[unsafe(no_mangle)]
pub extern "C" fn rm_energybasic_wasm_result_len() -> u32 {
    STATE.with_borrow(|s| u32::try_from(s.results.len()).unwrap_or(0))
}
/// Returns the byte address of the detail of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_energybasic_wasm_error_ptr() -> u32 {
    STATE.with_borrow(|s| address(&raw const s.detail))
}
/// Returns the number of scalar functions.
#[unsafe(no_mangle)]
pub extern "C" fn rm_energybasic_wasm_function_count() -> u32 {
    29
}
/// Returns a static nul-terminated name, or zero for an unknown number.
#[unsafe(no_mangle)]
pub extern "C" fn rm_energybasic_wasm_function_name(function: u32) -> u32 {
    usize::try_from(function)
        .ok()
        .and_then(|n| FUNCTION_NAMES.get(n))
        .map_or(0, |name| address(name.as_ptr()))
}
/// Returns the static nul-terminated name of a full status code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_energybasic_wasm_status_name(code: i32) -> u32 {
    address(status_name(code))
}
/// Returns the static nul-terminated library version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_energybasic_wasm_version() -> u32 {
    address(capi::rm_energybasic_version())
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    use ricemath_energy_basic::{balance, daily, infiltration, monthly, power_law, rc1, sine};

    macro_rules! check {
        ($n:literal, $core:path, ($($arg:expr),+)) => {{
            let mut out = vec![123.0, 456.0];
            call::<f64>($n, &[$($arg),+], &mut out).unwrap();
            assert_eq!(out.len(), 1);
            let expected: f64 = $core($($arg),+).unwrap();
            assert_eq!(out[0].to_bits(), expected.to_bits());
            call::<f32>($n, &[$($arg),+], &mut out).unwrap();
            let expected = $core($(<f32 as Float>::from_f64($arg)),+).unwrap();
            assert_eq!(out.len(), 1);
            assert_eq!(out[0].to_bits(), f64::from(expected).to_bits());
        }};
    }
    #[test]
    fn all_scalar_bits_match_core() {
        check!(0, daily::hdd_mean, (5.0, 15.0, 18.0));
        check!(1, daily::cdd_mean, (5.0, 15.0, 18.0));
        check!(2, daily::hdd_met_office, (5.0, 20.0, 15.5));
        check!(3, daily::cdd_met_office, (6.0, 26.0, 18.0));
        check!(4, sine::hdd_single_sine, (5.0, 20.0, 15.5));
        check!(5, sine::cdd_single_sine, (5.0, 20.0, 15.5));
        check!(6, sine::hdd_double_sine, (5.0, 20.0, 7.0, 15.5));
        check!(7, sine::cdd_double_sine, (5.0, 20.0, 7.0, 15.5));
        check!(8, sine::cdd_single_sine_horizontal, (10.0, 20.0, 0.0, 5.0));
        check!(9, sine::cdd_single_sine_vertical, (10.0, 20.0, 0.0, 5.0));
        check!(
            10,
            sine::cdd_double_sine_horizontal,
            (10.0, 20.0, 12.0, 0.0, 5.0)
        );
        check!(
            11,
            sine::cdd_double_sine_vertical,
            (10.0, 20.0, 12.0, 0.0, 5.0)
        );
        check!(12, monthly::hdd_monthly_erbs, (-12.0, 1.0, 18.0, 30.0));
        check!(13, monthly::cdd_monthly_erbs, (-12.0, 1.0, 18.0, 30.0));
        check!(14, balance::balance_point, (20.0, 500.0, 250.0));
        check!(15, balance::degree_day_energy, (250.0, 3000.0, 0.9));
        check!(16, balance::ua_from_energy, (2e6, 3000.0, 0.9));
        check!(17, rc1::rc1_time_constant, (0.01, 2e6));
        check!(18, rc1::rc1_steady, (0.01, 5.0, 1500.0));
        check!(19, rc1::rc1_step, (0.01, 2e6, 3600.0, 20.0, 5.0, 1500.0));
        check!(
            20,
            rc1::rc1_heat_for_setpoint,
            (0.01, 2e6, 3600.0, 20.0, 5.0, 21.0)
        );
        check!(
            21,
            infiltration::sherman_grimsrud_flow,
            (0.1, -20.0, 4.0, 0.05, 0.1)
        );
        check!(
            22,
            infiltration::enhanced_flow,
            (0.1, 0.65, -20.0, 4.0, 0.05, 0.1, 0.6)
        );
        check!(23, infiltration::air_changes_per_hour, (0.05, 100.0));
        check!(
            24,
            power_law::stack_pressure,
            (1.2, 9.81, 3.0, 293.0, 273.0)
        );
        check!(25, power_law::wind_pressure, (1.2, 0.6, 5.0));
        check!(26, power_law::power_law_flow, (0.1, 0.65, -4.0));
        check!(27, power_law::leakage_area, (0.1, 0.65, 4.0, 1.2, 0.6));
        check!(28, power_law::superpose_flows, (0.03, 0.04, 0.65, -0.3));
    }

    fn load(args: &[f64]) {
        let _ = args_ptr(u32::try_from(args.len()).unwrap());
        STATE.with_borrow_mut(|s| s.args.copy_from_slice(args));
    }

    #[test]
    fn c_error_detail_and_state_reset() {
        let mut expected = EMPTY_DETAIL;
        let mut out = 123.0;
        // SAFETY: both output pointers refer to distinct writable locals.
        let code = unsafe {
            capi::rm_energybasic_hdd_mean(10.0, 5.0, 18.0, &raw mut out, &raw mut expected)
        };
        assert_eq!(code, 513);
        assert_eq!(text(&expected.field), "t_max");
        load(&[10.0, 5.0, 18.0]);
        assert_eq!(run::<f64>(0), code);
        STATE.with_borrow(|s| {
            assert_eq!(s.detail, expected);
            assert!(s.results.is_empty());
        });
        load(&[5.0, 15.0, 18.0]);
        assert_eq!(run::<f64>(0), 0);
        STATE.with_borrow(|s| {
            assert_eq!(s.detail, EMPTY_DETAIL);
            assert_eq!(s.results[0].to_bits(), 8.0_f64.to_bits());
        });
        assert_eq!(run::<f32>(0), 0);
        assert_eq!(rm_energybasic_wasm_result_len(), 1);
    }

    fn text(chars: &[core::ffi::c_char]) -> String {
        String::from_utf8(
            chars
                .iter()
                .take_while(|&&c| c != 0)
                .map(|c| c.to_ne_bytes()[0])
                .collect(),
        )
        .unwrap()
    }

    #[test]
    fn bad_calls_clear_results_and_explain_fault() {
        for (number, args, reason) in [
            (29, vec![5.0, 15.0, 18.0], "unknown function number"),
            (0, vec![5.0, 15.0], "wrong argument count"),
            (0, vec![], "wrong argument count"),
        ] {
            load(&[5.0, 15.0, 18.0]);
            assert_eq!(run::<f64>(0), 0);
            load(&args);
            assert_eq!(run::<f64>(number), 100);
            STATE.with_borrow(|s| {
                assert!(s.results.is_empty());
                let mut expected = EMPTY_DETAIL;
                expected.code = 100;
                for (slot, byte) in expected.reason.iter_mut().zip(reason.bytes()) {
                    *slot = core::ffi::c_char::from_ne_bytes([byte]);
                }
                assert_eq!(s.detail, expected);
            });
            assert_eq!(run::<f32>(number), 100);
        }
    }

    #[test]
    fn names_layout_status_and_version() {
        let names = "hdd_mean,cdd_mean,hdd_met_office,cdd_met_office,hdd_single_sine,cdd_single_sine,hdd_double_sine,cdd_double_sine,cdd_single_sine_horizontal,cdd_single_sine_vertical,cdd_double_sine_horizontal,cdd_double_sine_vertical,hdd_monthly_erbs,cdd_monthly_erbs,balance_point,degree_day_energy,ua_from_energy,rc1_time_constant,rc1_steady,rc1_step,rc1_heat_for_setpoint,sherman_grimsrud_flow,enhanced_flow,air_changes_per_hour,stack_pressure,wind_pressure,power_law_flow,leakage_area,superpose_flows";
        let header = include_str!("../../capi/include/ricemath_energybasic.h");
        let mut remainder = header;
        assert_eq!(FUNCTION_NAMES.len(), 29);
        for (name, expected) in FUNCTION_NAMES.iter().zip(names.split(',')) {
            assert_eq!(name.to_str().unwrap(), expected);
            let prototype = format!("rm_energybasic_{expected}(");
            let at = remainder.find(&prototype).unwrap();
            remainder = &remainder[at + prototype.len()..];
        }
        assert_eq!(size_of::<RmEnergybasicErrorDetail>(), 208);
        assert_eq!(offset_of!(RmEnergybasicErrorDetail, field), 48);
        assert_eq!(offset_of!(RmEnergybasicErrorDetail, reason), 80);
        // SAFETY: status_name returns a static nul-terminated C string.
        assert_eq!(unsafe { CStr::from_ptr(status_name(100)) }, c"bad_call");
        // SAFETY: the C version function returns a static nul-terminated string.
        assert_eq!(
            unsafe { CStr::from_ptr(capi::rm_energybasic_version()) }
                .to_str()
                .unwrap(),
            ricemath_energy_basic::VERSION
        );
        assert_eq!(rm_energybasic_wasm_function_count(), 29);
        assert_eq!(rm_energybasic_wasm_function_name(29), 0);
        assert_eq!(rm_energybasic_wasm_function_name(u32::MAX), 0);
        assert_eq!(
            rm_energybasic_wasm_status_name(100),
            address(c"bad_call".as_ptr())
        );
        assert_eq!(
            rm_energybasic_wasm_version(),
            address(capi::rm_energybasic_version())
        );
    }
}
