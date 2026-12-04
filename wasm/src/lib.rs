//! WebAssembly interface over the C library, with no imports.
//! One instance is for one thread; a Rust panic is a trap. The module allocates its lists.
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_energy_basic::Float;
use ricemath_energy_basic_capi::{self as capi, RmEnergybasicErrorDetail};
/// Invalid function number or argument count.
pub const RM_ENERGYBASIC_WASM_BAD_CALL: i32 = 100;
/// A dispatch error or the unchanged C status and detail.
#[derive(Debug)]
pub enum Fault {
    /// Invalid call shape, with a static explanation.
    BadCall(&'static str),
    /// C status and caller-owned error detail.
    Code(i32, Box<RmEnergybasicErrorDetail>),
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
        /// Function names in call-number order.
<<<<<<< HEAD
        pub const FUNCTION_NAMES: [&CStr; 60] = {
            let mut names = [c""; 60];
=======
        pub const FUNCTION_NAMES: [&CStr; 48] = {
            let mut names = [c""; 48];
>>>>>>> b657b6101a79620aef28fee07445090fe240b503
            $(names[$n] = $name;)+
            names[29] = c"two_node_steady";
            names[30] = c"two_node_time_constants";
            names[31] = c"two_node_step";
            names[32] = c"power_law_fit";
            names[33] = c"hdd_hourly";
            names[34] = c"cdd_hourly";
            names[48] = c"degree_days_hitchin_months";
            names[49] = c"ach_from_decay_series";
            names[50] = c"degree_day_regression";
            names[51] = c"variable_base_fit";
            names[52] = c"neutral_level";
            names[53] = c"stack_flows";
            names[54] = c"rc1_simulate";
            names[55] = c"rc1_heat_for_setpoints";
            names[56] = c"two_node_simulate";
            names[57] = c"temperature_bins";
            names[58] = c"degree_days_from_bins";
            names[59] = c"bin_energy";
            names[35] = c"degree_day_sum";
            names[40] = c"neutral_level";
            names[41] = c"stack_flows";
            names[42] = c"rc1_simulate";
            names[43] = c"rc1_heat_for_setpoints";
            names[44] = c"two_node_simulate";
            names[45] = c"temperature_bins";
            names[46] = c"degree_days_from_bins";
            names[47] = c"bin_energy";
            names
        };
        /// Calls a C function in the precision selected by T.
        /// Clears out first and writes the widened results on success.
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
                    if code != 0 { return Err(Fault::Code(code, Box::new(detail))); }
                    out.push(value);
                    Ok(())
                },)+
                _ => if T::MANTISSA_DIGITS == 24 { extended_f32::call(function, args, out) } else { extended_f64::call(function, args, out) },
            }
        }
    };
}
functions! {
<<<<<<< HEAD
    47, c"ach_from_constant_injection", rm_energybasic_ach_from_constant_injection, rm_energybasic_ach_from_constant_injection_f32, 4, [a, b, c, d];
    46, c"ach_from_decay", rm_energybasic_ach_from_decay, rm_energybasic_ach_from_decay_f32, 4, [a, b, c, d];
    45, c"wind_pressure_at_height", rm_energybasic_wind_pressure_at_height, rm_energybasic_wind_pressure_at_height_f32, 6, [a, b, c, d, e, f];
    44, c"wind_speed_site", rm_energybasic_wind_speed_site, rm_energybasic_wind_speed_site_f32, 7, [a, b, c, d, e, f, g];
    43, c"wind_speed_log_law", rm_energybasic_wind_speed_log_law, rm_energybasic_wind_speed_log_law_f32, 4, [a, b, c, d];
    42, c"wind_speed_power_law", rm_energybasic_wind_speed_power_law, rm_energybasic_wind_speed_power_law_f32, 4, [a, b, c, d];
    41, c"cdd_monthly_hitchin", rm_energybasic_cdd_monthly_hitchin, rm_energybasic_cdd_monthly_hitchin_f32, 4, [a, b, c, d];
    40, c"hdd_monthly_hitchin", rm_energybasic_hdd_monthly_hitchin, rm_energybasic_hdd_monthly_hitchin_f32, 4, [a, b, c, d];
    39, c"cdd_double_triangle", rm_energybasic_cdd_double_triangle, rm_energybasic_cdd_double_triangle_f32, 4, [a, b, c, d];
    38, c"hdd_double_triangle", rm_energybasic_hdd_double_triangle, rm_energybasic_hdd_double_triangle_f32, 4, [a, b, c, d];
    37, c"cdd_single_triangle", rm_energybasic_cdd_single_triangle, rm_energybasic_cdd_single_triangle_f32, 3, [a, b, c];
=======
    37, c"cdd_single_triangle", rm_energybasic_cdd_single_triangle, rm_energybasic_cdd_single_triangle_f32, 3, [a, b, c];
    38, c"hdd_double_triangle", rm_energybasic_hdd_double_triangle, rm_energybasic_hdd_double_triangle_f32, 4, [a, b, c, d];
    39, c"cdd_double_triangle", rm_energybasic_cdd_double_triangle, rm_energybasic_cdd_double_triangle_f32, 4, [a, b, c, d];
>>>>>>> b657b6101a79620aef28fee07445090fe240b503
    36, c"hdd_single_triangle", rm_energybasic_hdd_single_triangle, rm_energybasic_hdd_single_triangle_f32, 3, [a, b, c];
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
fn whole<I: core::str::FromStr>(value: f64) -> Result<I, Fault> {
    if !value.is_finite() || value.fract() != 0.0 {
        return Err(Fault::BadCall("expected a whole number"));
    }
    let text = if value == 0.0 {
        String::from("0")
    } else {
        value.to_string()
    };
    text.parse()
        .map_err(|_| Fault::BadCall("integer out of range"))
}
macro_rules! extended {
<<<<<<< HEAD
    ($name:ident, $t:ty; $steady:ident, $tau:ident, $step:ident, $fit:ident, $hdd:ident, $cdd:ident, $sum:ident, $degree_days_hitchin_months:ident, $ach_from_decay_series:ident, $degree_day_regression:ident, $variable_base_fit:ident, $neutral_level:ident, $stack_flows:ident, $rc1_simulate:ident, $rc1_heat_for_setpoints:ident, $two_node_simulate:ident, $temperature_bins:ident, $degree_days_from_bins:ident, $bin_energy:ident) => {
        mod $name {
            use super::*;

            fn take<'a>(args: &mut &'a [f64], count: usize) -> Result<&'a [f64], Fault> {
                let (head, tail) = args
                    .split_at_checked(count)
                    .ok_or(Fault::BadCall("wrong argument count"))?;
                *args = tail;
                Ok(head)
            }
            fn list(args: &mut &[f64], width: usize) -> Result<Vec<$t>, Fault> {
                let count: usize = whole(
                    *take(args, 1)?
                        .first()
                        .ok_or(Fault::BadCall("missing length"))?,
                )?;
                let count = count
                    .checked_mul(width)
                    .ok_or(Fault::BadCall("length overflow"))?;
                Ok(take(args, count)?
                    .iter()
                    .map(|v| <$t>::from_f64(*v))
                    .collect())
            }
            fn catalog_48(
                mut args: &[f64],
                result: &mut [$t; 4],
                _output: &mut [$t],
                detail: &mut RmEnergybasicErrorDetail,
            ) -> Result<i32, Fault> {
                let raw: [f64; 3] = take(&mut args, 3)?
                    .try_into()
                    .map_err(|_| Fault::BadCall("wrong argument count"))?;
                let v = raw.map(<$t>::from_f64);
                let a = list(&mut args, 2)?;
                if !args.is_empty() {
                    return Err(Fault::BadCall("wrong argument count"));
                }
                // SAFETY: validated owned buffers and distinct outputs remain live throughout the C call.
                Ok(unsafe {
                    capi::$degree_days_hitchin_months(
                        a.as_ptr().cast(),
                        a.len() / 2,
                        v[0],
                        v[1],
                        whole(raw[2])?,
                        &raw mut result[0],
                        detail,
                    )
                })
            }
            fn catalog_49(
                mut args: &[f64],
                result: &mut [$t; 4],
                _output: &mut [$t],
                detail: &mut RmEnergybasicErrorDetail,
            ) -> Result<i32, Fault> {
                let raw: [f64; 1] = take(&mut args, 1)?
                    .try_into()
                    .map_err(|_| Fault::BadCall("wrong argument count"))?;
                let v = raw.map(<$t>::from_f64);
                let a = list(&mut args, 1)?;
                let b = list(&mut args, 1)?;
                if !args.is_empty() {
                    return Err(Fault::BadCall("wrong argument count"));
                }
                // SAFETY: validated owned buffers and distinct outputs remain live throughout the C call.
                Ok(unsafe {
                    capi::$ach_from_decay_series(
                        a.as_ptr(),
                        a.len(),
                        b.as_ptr(),
                        b.len(),
                        v[0],
                        &raw mut result[0],
                        detail,
                    )
                })
            }
            fn catalog_50(
                mut args: &[f64],
                result: &mut [$t; 4],
                _output: &mut [$t],
                detail: &mut RmEnergybasicErrorDetail,
            ) -> Result<i32, Fault> {
                let raw: [f64; 2] = take(&mut args, 2)?
                    .try_into()
                    .map_err(|_| Fault::BadCall("wrong argument count"))?;
                let v = raw.map(<$t>::from_f64);
                let a = list(&mut args, 1)?;
                let b = list(&mut args, 1)?;
                if !args.is_empty() {
                    return Err(Fault::BadCall("wrong argument count"));
                }
                // SAFETY: validated owned buffers and distinct outputs remain live throughout the C call.
                Ok(unsafe {
                    capi::$degree_day_regression(
                        a.as_ptr(),
                        a.len(),
                        b.as_ptr(),
                        b.len(),
                        v[0],
                        whole(raw[1])?,
                        &raw mut result[0],
                        &raw mut result[1],
                        &raw mut result[2],
                        detail,
                    )
                })
            }
            fn catalog_51(
                mut args: &[f64],
                result: &mut [$t; 4],
                _output: &mut [$t],
                detail: &mut RmEnergybasicErrorDetail,
            ) -> Result<i32, Fault> {
                let raw: [f64; 4] = take(&mut args, 4)?
                    .try_into()
                    .map_err(|_| Fault::BadCall("wrong argument count"))?;
                let v = raw.map(<$t>::from_f64);
                let a = list(&mut args, 1)?;
                let b = list(&mut args, 1)?;
                if !args.is_empty() {
                    return Err(Fault::BadCall("wrong argument count"));
                }
                // SAFETY: validated owned buffers and distinct outputs remain live throughout the C call.
                Ok(unsafe {
                    capi::$variable_base_fit(
                        a.as_ptr(),
                        a.len(),
                        b.as_ptr(),
                        b.len(),
                        whole(raw[0])?,
                        v[1],
                        v[2],
                        whole(raw[3])?,
                        &raw mut result[0],
                        &raw mut result[1],
                        &raw mut result[2],
                        &raw mut result[3],
                        detail,
                    )
                })
            }
            fn catalog_52(
                mut args: &[f64],
                result: &mut [$t; 4],
                _output: &mut [$t],
                detail: &mut RmEnergybasicErrorDetail,
            ) -> Result<i32, Fault> {
                let raw: [f64; 4] = take(&mut args, 4)?
                    .try_into()
                    .map_err(|_| Fault::BadCall("wrong argument count"))?;
                let v = raw.map(<$t>::from_f64);
                let a = list(&mut args, 3)?;
                if !args.is_empty() {
                    return Err(Fault::BadCall("wrong argument count"));
                }
                // SAFETY: validated owned buffers and distinct outputs remain live throughout the C call.
                Ok(unsafe {
                    capi::$neutral_level(
                        a.as_ptr().cast(),
                        a.len() / 3,
                        v[0],
                        v[1],
                        v[2],
                        v[3],
                        &raw mut result[0],
                        detail,
                    )
                })
            }
            fn catalog_53(
                mut args: &[f64],
                result: &mut [$t; 4],
                output: &mut Vec<$t>,
                detail: &mut RmEnergybasicErrorDetail,
            ) -> Result<i32, Fault> {
                let raw: [f64; 4] = take(&mut args, 4)?
                    .try_into()
                    .map_err(|_| Fault::BadCall("wrong argument count"))?;
                let v = raw.map(<$t>::from_f64);
                let a = list(&mut args, 3)?;
                *output = list(&mut args, 1)?;
                if !args.is_empty() {
                    return Err(Fault::BadCall("wrong argument count"));
                }
                // SAFETY: validated owned buffers and distinct outputs remain live throughout the C call.
                Ok(unsafe {
                    capi::$stack_flows(
                        a.as_ptr().cast(),
                        a.len() / 3,
                        v[0],
                        v[1],
                        v[2],
                        v[3],
                        output.as_mut_ptr(),
                        output.len(),
                        &raw mut result[0],
                        detail,
                    )
                })
            }
            fn catalog_54(
                mut args: &[f64],
                _result: &mut [$t; 4],
                output: &mut Vec<$t>,
                detail: &mut RmEnergybasicErrorDetail,
            ) -> Result<i32, Fault> {
                let raw: [f64; 4] = take(&mut args, 4)?
                    .try_into()
                    .map_err(|_| Fault::BadCall("wrong argument count"))?;
                let v = raw.map(<$t>::from_f64);
                let a = list(&mut args, 1)?;
                let b = list(&mut args, 1)?;
                *output = list(&mut args, 1)?;
                if !args.is_empty() {
                    return Err(Fault::BadCall("wrong argument count"));
                }
                // SAFETY: validated owned buffers and distinct outputs remain live throughout the C call.
                Ok(unsafe {
                    capi::$rc1_simulate(
                        v[0],
                        v[1],
                        v[2],
                        v[3],
                        a.as_ptr(),
                        a.len(),
                        b.as_ptr(),
                        b.len(),
                        output.as_mut_ptr(),
                        output.len(),
                        detail,
                    )
                })
            }
            fn catalog_55(
                mut args: &[f64],
                _result: &mut [$t; 4],
                output: &mut Vec<$t>,
                detail: &mut RmEnergybasicErrorDetail,
            ) -> Result<i32, Fault> {
                let raw: [f64; 4] = take(&mut args, 4)?
                    .try_into()
                    .map_err(|_| Fault::BadCall("wrong argument count"))?;
                let v = raw.map(<$t>::from_f64);
                let a = list(&mut args, 1)?;
                let b = list(&mut args, 1)?;
                *output = list(&mut args, 1)?;
                if !args.is_empty() {
                    return Err(Fault::BadCall("wrong argument count"));
                }
                // SAFETY: validated owned buffers and distinct outputs remain live throughout the C call.
                Ok(unsafe {
                    capi::$rc1_heat_for_setpoints(
                        v[0],
                        v[1],
                        v[2],
                        v[3],
                        a.as_ptr(),
                        a.len(),
                        b.as_ptr(),
                        b.len(),
                        output.as_mut_ptr(),
                        output.len(),
                        detail,
                    )
                })
            }
            fn catalog_56(
                mut args: &[f64],
                _result: &mut [$t; 4],
                output: &mut Vec<$t>,
                detail: &mut RmEnergybasicErrorDetail,
            ) -> Result<i32, Fault> {
                let raw: [f64; 8] = take(&mut args, 8)?
                    .try_into()
                    .map_err(|_| Fault::BadCall("wrong argument count"))?;
                let v = raw.map(<$t>::from_f64);
                let a = list(&mut args, 1)?;
                let b = list(&mut args, 1)?;
                let c = list(&mut args, 1)?;
                *output = list(&mut args, 2)?;
                let net = capi::RmEnergybasicTwoNode {
                    c_air: v[0],
                    c_mass: v[1],
                    g_air_out: v[2],
                    g_air_mass: v[3],
                    g_mass_out: v[4],
                };
                let state = [v[6], v[7]];
                if !args.is_empty() {
                    return Err(Fault::BadCall("wrong argument count"));
                }
                // SAFETY: validated owned buffers and distinct outputs remain live throughout the C call.
                Ok(unsafe {
                    capi::$two_node_simulate(
                        &raw const net,
                        v[5],
                        &raw const state,
                        a.as_ptr(),
                        a.len(),
                        b.as_ptr(),
                        b.len(),
                        c.as_ptr(),
                        c.len(),
                        output.as_mut_ptr().cast(),
                        output.len() / 2,
                        detail,
                    )
                })
            }
            fn catalog_57(
                mut args: &[f64],
                _result: &mut [$t; 4],
                output: &mut Vec<$t>,
                detail: &mut RmEnergybasicErrorDetail,
            ) -> Result<i32, Fault> {
                let raw: [f64; 2] = take(&mut args, 2)?
                    .try_into()
                    .map_err(|_| Fault::BadCall("wrong argument count"))?;
                let v = raw.map(<$t>::from_f64);
                let a = list(&mut args, 1)?;
                *output = list(&mut args, 1)?;
                if !args.is_empty() {
                    return Err(Fault::BadCall("wrong argument count"));
                }
                // SAFETY: validated owned buffers and distinct outputs remain live throughout the C call.
                Ok(unsafe {
                    capi::$temperature_bins(
                        a.as_ptr(),
                        a.len(),
                        v[0],
                        v[1],
                        output.as_mut_ptr(),
                        output.len(),
                        detail,
                    )
                })
            }
            fn catalog_58(
                mut args: &[f64],
                result: &mut [$t; 4],
                _output: &mut [$t],
                detail: &mut RmEnergybasicErrorDetail,
            ) -> Result<i32, Fault> {
                let raw: [f64; 2] = take(&mut args, 2)?
                    .try_into()
                    .map_err(|_| Fault::BadCall("wrong argument count"))?;
                let v = raw.map(<$t>::from_f64);
                let a = list(&mut args, 1)?;
                let b = list(&mut args, 1)?;
                if !args.is_empty() {
                    return Err(Fault::BadCall("wrong argument count"));
                }
                // SAFETY: validated owned buffers and distinct outputs remain live throughout the C call.
                Ok(unsafe {
                    capi::$degree_days_from_bins(
                        a.as_ptr(),
                        a.len(),
                        b.as_ptr(),
                        b.len(),
                        v[0],
                        whole(raw[1])?,
                        &raw mut result[0],
                        detail,
                    )
                })
            }
            fn catalog_59(
                mut args: &[f64],
                result: &mut [$t; 4],
                _output: &mut [$t],
                detail: &mut RmEnergybasicErrorDetail,
            ) -> Result<i32, Fault> {
                let raw: [f64; 3] = take(&mut args, 3)?
                    .try_into()
                    .map_err(|_| Fault::BadCall("wrong argument count"))?;
                let v = raw.map(<$t>::from_f64);
                let a = list(&mut args, 1)?;
                let b = list(&mut args, 1)?;
                if !args.is_empty() {
                    return Err(Fault::BadCall("wrong argument count"));
                }
                // SAFETY: validated owned buffers and distinct outputs remain live throughout the C call.
                Ok(unsafe {
                    capi::$bin_energy(
                        a.as_ptr(),
                        a.len(),
                        b.as_ptr(),
                        b.len(),
                        v[0],
                        v[1],
                        v[2],
                        &raw mut result[0],
                        detail,
                    )
                })
            }
            fn catalog(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
                let mut detail = EMPTY_DETAIL;
                let mut result = [0.0; 4];
                let mut output = Vec::<$t>::new();
                let code = match function {
                    48 => catalog_48(args, &mut result, &mut output, &mut detail)?,
                    49 => catalog_49(args, &mut result, &mut output, &mut detail)?,
                    50 => catalog_50(args, &mut result, &mut output, &mut detail)?,
                    51 => catalog_51(args, &mut result, &mut output, &mut detail)?,
                    52 => catalog_52(args, &mut result, &mut output, &mut detail)?,
                    53 => catalog_53(args, &mut result, &mut output, &mut detail)?,
                    54 => catalog_54(args, &mut result, &mut output, &mut detail)?,
                    55 => catalog_55(args, &mut result, &mut output, &mut detail)?,
                    56 => catalog_56(args, &mut result, &mut output, &mut detail)?,
                    57 => catalog_57(args, &mut result, &mut output, &mut detail)?,
                    58 => catalog_58(args, &mut result, &mut output, &mut detail)?,
                    59 => catalog_59(args, &mut result, &mut output, &mut detail)?,
                    _ => return Err(Fault::BadCall("unknown function number")),
                };
                if code != 0 {
                    return Err(Fault::Code(code, Box::new(detail)));
                }
                match function {
                    50 => out.extend(result[..3].iter().map(|v| v.to_f64())),
                    51 => out.extend(result.map(Float::to_f64)),
                    53 => {
                        out.push(result[0].to_f64());
                        out.extend(output.iter().map(|v| v.to_f64()));
                    }
                    54..=57 => out.extend(output.iter().map(|v| v.to_f64())),
                    _ => out.push(result[0].to_f64()),
                }
                Ok(())
            }
=======
    ($name:ident, $t:ty; $steady:ident, $tau:ident, $step:ident, $fit:ident, $hdd:ident, $cdd:ident, $sum:ident; $neutral:ident, $stack:ident, $sim:ident, $sets:ident, $sim2:ident, $bins:ident, $ddbins:ident, $energy:ident) => {
        mod $name {
            use super::*;
            fn more(args: &[f64], function: u32, out: &mut Vec<f64>) -> Result<(), Fault> {
                let (scalars, lengths) = match function {
                    40 | 41 => (4, 1),
                    42 | 43 => (4, 2),
                    44 => (8, 3),
                    45 | 46 => (2, 2),
                    47 => (3, 2),
                    _ => return Err(Fault::BadCall("unknown function number")),
                };
                let (raw, tail) = args
                    .split_at_checked(scalars)
                    .ok_or(Fault::BadCall("wrong argument count"))?;
                let (sizes, mut values) = tail
                    .split_at_checked(lengths)
                    .ok_or(Fault::BadCall("wrong argument count"))?;
                let mut lists: [Vec<$t>; 3] = core::array::from_fn(|_| Vec::new());
                for (slot, size) in lists.iter_mut().zip(sizes) {
                    let (head, tail) = values
                        .split_at_checked(whole(*size)?)
                        .ok_or(Fault::BadCall("length mismatch"))?;
                    *slot = head.iter().map(|v| <$t>::from_f64(*v)).collect();
                    values = tail;
                }
                if !values.is_empty() {
                    return Err(Fault::BadCall("length mismatch"));
                }
                if function == 46 {
                    let _: i32 = whole(*raw.get(1).ok_or(Fault::BadCall("missing kind"))?)?;
                }
                let mut a = [0.0; 8];
                for (slot, value) in a.iter_mut().zip(raw) {
                    *slot = <$t>::from_f64(*value);
                }
                let mut detail = EMPTY_DETAIL;
                let mut scalar = 0.0;
                let mut result = vec![0.0; lists[0].len()];
                let code = more_code(function, &a, &lists, &mut result, &mut scalar, &mut detail)?;
                if code != 0 {
                    return Err(Fault::Code(code, Box::new(detail)));
                }
                if matches!(function, 40 | 41 | 46 | 47) {
                    out.push(scalar.to_f64());
                }
                if matches!(function, 41..=45) {
                    out.extend(result.into_iter().map(Float::to_f64));
                }
                Ok(())
            }
            fn more_code(
                function: u32,
                a: &[$t; 8],
                lists: &[Vec<$t>; 3],
                result: &mut Vec<$t>,
                scalar: &mut $t,
                detail: &mut RmEnergybasicErrorDetail,
            ) -> Result<i32, Fault> {
                Ok(match function {
                    40 | 41 => {
                        if lists[0].len() % 3 != 0 {
                            return Err(Fault::BadCall("expected leak triples"));
                        }
                        let leaks: Vec<[$t; 3]> = lists[0]
                            .chunks_exact(3)
                            .filter_map(|v| <[$t; 3]>::try_from(v).ok())
                            .collect();
                        result.resize(leaks.len(), 0.0);
                        // SAFETY: all lists and outputs are valid, distinct storage, including empty lists.
                        unsafe {
                            if function == 40 {
                                capi::$neutral(
                                    leaks.as_ptr(),
                                    leaks.len(),
                                    a[0],
                                    a[1],
                                    a[2],
                                    a[3],
                                    scalar,
                                    detail,
                                )
                            } else {
                                capi::$stack(
                                    leaks.as_ptr(),
                                    leaks.len(),
                                    a[0],
                                    a[1],
                                    a[2],
                                    a[3],
                                    result.as_mut_ptr(),
                                    result.len(),
                                    scalar,
                                    detail,
                                )
                            }
                        }
                    }
                    42 | 43 => {
                        let f = if function == 42 {
                            capi::$sim
                        } else {
                            capi::$sets
                        };
                        // SAFETY: lists and output are valid, nonnull, and do not overlap.
                        unsafe {
                            f(
                                a[0],
                                a[1],
                                a[2],
                                a[3],
                                lists[0].as_ptr(),
                                lists[0].len(),
                                lists[1].as_ptr(),
                                lists[1].len(),
                                result.as_mut_ptr(),
                                result.len(),
                                detail,
                            )
                        }
                    }
                    _ => return bins_code(function, a, lists, result, scalar, detail),
                })
            }
            fn bins_code(
                function: u32,
                a: &[$t; 8],
                lists: &[Vec<$t>; 3],
                result: &mut Vec<$t>,
                scalar: &mut $t,
                detail: &mut RmEnergybasicErrorDetail,
            ) -> Result<i32, Fault> {
                Ok(match function {
                    44 => {
                        let net = capi::RmEnergybasicTwoNode {
                            c_air: a[0],
                            c_mass: a[1],
                            g_air_out: a[2],
                            g_air_mass: a[3],
                            g_mass_out: a[4],
                        };
                        let state = [a[6], a[7]];
                        let mut pairs = vec![[0.0; 2]; lists[0].len()];
                        // SAFETY: network, state, lists and output are valid, distinct storage.
                        let code = unsafe {
                            capi::$sim2(
                                &raw const net,
                                a[5],
                                &raw const state,
                                lists[0].as_ptr(),
                                lists[0].len(),
                                lists[1].as_ptr(),
                                lists[1].len(),
                                lists[2].as_ptr(),
                                lists[2].len(),
                                pairs.as_mut_ptr(),
                                pairs.len(),
                                detail,
                            )
                        };
                        *result = pairs.into_iter().flatten().collect();
                        code
                    }
                    45 => {
                        result.clone_from(&lists[1]);
                        // SAFETY: lists and output are valid, nonnull, and do not overlap.
                        unsafe {
                            capi::$bins(
                                lists[0].as_ptr(),
                                lists[0].len(),
                                a[0],
                                a[1],
                                result.as_mut_ptr(),
                                result.len(),
                                detail,
                            )
                        }
                    }
                    46 => {
                        let kind: i32 = whole(a[1].to_f64())?;
                        // SAFETY: lists and scalar output are valid, nonnull, and do not overlap.
                        unsafe {
                            capi::$ddbins(
                                lists[0].as_ptr(),
                                lists[0].len(),
                                lists[1].as_ptr(),
                                lists[1].len(),
                                a[0],
                                kind,
                                scalar,
                                detail,
                            )
                        }
                    }
                    47 => {
                        // SAFETY: lists and scalar output are valid, nonnull, and do not overlap.
                        unsafe {
                            capi::$energy(
                                lists[0].as_ptr(),
                                lists[0].len(),
                                lists[1].as_ptr(),
                                lists[1].len(),
                                a[0],
                                a[1],
                                a[2],
                                scalar,
                                detail,
                            )
                        }
                    }
                    _ => return Err(Fault::BadCall("unknown function number")),
                })
            }
>>>>>>> b657b6101a79620aef28fee07445090fe240b503
            fn network(
                function: u32,
                args: &[$t],
                pair: &mut [$t; 2],
                detail: &mut RmEnergybasicErrorDetail,
            ) -> Result<i32, Fault> {
                let [c_air, c_mass, g_air_out, g_air_mass, g_mass_out, tail @ ..] = args else {
                    return Err(Fault::BadCall("wrong argument count"));
                };
                let net = capi::RmEnergybasicTwoNode {
                    c_air: *c_air,
                    c_mass: *c_mass,
                    g_air_out: *g_air_out,
                    g_air_mass: *g_air_mass,
                    g_mass_out: *g_mass_out,
                };
                let code = match (function, tail) {
                    // SAFETY: network and outputs are distinct valid locals or exclusive borrows.
                    (29, [t_out, q_air, q_mass]) => unsafe {
                        capi::$steady(&raw const net, *t_out, *q_air, *q_mass, pair, detail)
                    },
                    // SAFETY: network and outputs are distinct valid locals or exclusive borrows.
                    (30, []) => unsafe { capi::$tau(&raw const net, pair, detail) },
                    (31, [dt, air, mass, t_out, q_air, q_mass]) => {
                        let state = [*air, *mass];
                        // SAFETY: network, state, and outputs are distinct valid locals or exclusive borrows.
                        unsafe {
                            capi::$step(
                                &raw const net,
                                *dt,
                                &raw const state,
                                *t_out,
                                *q_air,
                                *q_mass,
                                pair,
                                detail,
                            )
                        }
                    }
                    _ => return Err(Fault::BadCall("wrong argument count")),
                };
                Ok(code)
            }
            fn sum(
                args: &[f64],
                scalar: &mut $t,
                detail: &mut RmEnergybasicErrorDetail,
            ) -> Result<i32, Fault> {
                let [base, kind, method, values @ ..] = args else {
                    return Err(Fault::BadCall("wrong argument count"));
                };
                let kind: i32 = whole(*kind)?;
                let method: i32 = whole(*method)?;
                if values.len() % 2 != 0 {
                    return Err(Fault::BadCall("expected daily pairs"));
                }
                let days: Vec<[$t; 2]> = values
                    .chunks_exact(2)
                    .filter_map(|day| match day {
                        [low, high] => Some([<$t>::from_f64(*low), <$t>::from_f64(*high)]),
                        _ => None,
                    })
                    .collect();
                // SAFETY: days is valid and nonnull even when empty; outputs are distinct exclusive borrows.
                let code = unsafe {
                    capi::$sum(
                        days.as_ptr(),
                        days.len(),
                        <$t>::from_f64(*base),
                        kind,
                        method,
                        scalar,
                        detail,
                    )
                };
                Ok(code)
            }
            pub(super) fn call(
                function: u32,
                args: &[f64],
                out: &mut Vec<f64>,
            ) -> Result<(), Fault> {
                let mut detail = EMPTY_DETAIL;
                let mut pair = [0.0; 2];
                let mut scalar = 0.0;
                let mut fit = capi::RmEnergybasicPowerLawFit {
                    c: 0.0,
                    n: 0.0,
                    r_squared: 0.0,
                };
                let code = match function {
                    29..=31 => {
                        let args: Vec<$t> = args.iter().map(|v| <$t>::from_f64(*v)).collect();
                        network(function, &args, &mut pair, &mut detail)?
                    }
                    32 => {
                        let [dp_len, q_len, values @ ..] = args else {
                            return Err(Fault::BadCall("wrong argument count"));
                        };
                        let dp_len: usize = whole(*dp_len)?;
                        let q_len: usize = whole(*q_len)?;
                        if dp_len.checked_add(q_len) != Some(values.len()) {
                            return Err(Fault::BadCall("lengths do not match values"));
                        }
                        let values: Vec<$t> = values.iter().map(|v| <$t>::from_f64(*v)).collect();
                        let (dp, q) = values.split_at(dp_len);
                        // SAFETY: slices have validated lengths and aligned nonnull pointers, even if empty; outputs are distinct locals.
                        unsafe {
                            capi::$fit(
                                dp.as_ptr(),
                                dp.len(),
                                q.as_ptr(),
                                q.len(),
                                &raw mut fit,
                                &raw mut detail,
                            )
                        }
                    }
                    33 | 34 => {
                        let [base, temps @ ..] = args else {
                            return Err(Fault::BadCall("wrong argument count"));
                        };
                        let temps: Vec<$t> = temps.iter().map(|v| <$t>::from_f64(*v)).collect();
                        let base = <$t>::from_f64(*base);
                        let hourly = if function == 33 {
                            capi::$hdd
                        } else {
                            capi::$cdd
                        };
                        // SAFETY: temps is valid and nonnull even when empty; outputs are distinct writable locals.
                        unsafe {
                            hourly(
                                temps.as_ptr(),
                                temps.len(),
                                base,
                                &raw mut scalar,
                                &raw mut detail,
                            )
                        }
                    }
                    35 => sum(args, &mut scalar, &mut detail)?,
<<<<<<< HEAD
                    _ => return catalog(function, args, out),
=======
                    40..=47 => return more(args, function, out),
                    _ => return Err(Fault::BadCall("unknown function number")),
>>>>>>> b657b6101a79620aef28fee07445090fe240b503
                };
                if code != 0 {
                    return Err(Fault::Code(code, Box::new(detail)));
                }
                match function {
                    29..=31 => out.extend(pair.map(Float::to_f64)),
                    32 => out.extend([fit.c, fit.n, fit.r_squared].map(Float::to_f64)),
                    _ => out.push(scalar.to_f64()),
                }
                Ok(())
            }
        }
    };
}
<<<<<<< HEAD
extended! { extended_f64, f64; rm_energybasic_two_node_steady, rm_energybasic_two_node_time_constants, rm_energybasic_two_node_step, rm_energybasic_power_law_fit, rm_energybasic_hdd_hourly, rm_energybasic_cdd_hourly, rm_energybasic_degree_day_sum, rm_energybasic_degree_days_hitchin_months, rm_energybasic_ach_from_decay_series, rm_energybasic_degree_day_regression, rm_energybasic_variable_base_fit, rm_energybasic_neutral_level, rm_energybasic_stack_flows, rm_energybasic_rc1_simulate, rm_energybasic_rc1_heat_for_setpoints, rm_energybasic_two_node_simulate, rm_energybasic_temperature_bins, rm_energybasic_degree_days_from_bins, rm_energybasic_bin_energy }
extended! { extended_f32, f32; rm_energybasic_two_node_steady_f32, rm_energybasic_two_node_time_constants_f32, rm_energybasic_two_node_step_f32, rm_energybasic_power_law_fit_f32, rm_energybasic_hdd_hourly_f32, rm_energybasic_cdd_hourly_f32, rm_energybasic_degree_day_sum_f32, rm_energybasic_degree_days_hitchin_months_f32, rm_energybasic_ach_from_decay_series_f32, rm_energybasic_degree_day_regression_f32, rm_energybasic_variable_base_fit_f32, rm_energybasic_neutral_level_f32, rm_energybasic_stack_flows_f32, rm_energybasic_rc1_simulate_f32, rm_energybasic_rc1_heat_for_setpoints_f32, rm_energybasic_two_node_simulate_f32, rm_energybasic_temperature_bins_f32, rm_energybasic_degree_days_from_bins_f32, rm_energybasic_bin_energy_f32 }
=======
extended! { extended_f64, f64; rm_energybasic_two_node_steady, rm_energybasic_two_node_time_constants, rm_energybasic_two_node_step, rm_energybasic_power_law_fit, rm_energybasic_hdd_hourly, rm_energybasic_cdd_hourly, rm_energybasic_degree_day_sum; rm_energybasic_neutral_level, rm_energybasic_stack_flows, rm_energybasic_rc1_simulate, rm_energybasic_rc1_heat_for_setpoints, rm_energybasic_two_node_simulate, rm_energybasic_temperature_bins, rm_energybasic_degree_days_from_bins, rm_energybasic_bin_energy }
extended! { extended_f32, f32; rm_energybasic_two_node_steady_f32, rm_energybasic_two_node_time_constants_f32, rm_energybasic_two_node_step_f32, rm_energybasic_power_law_fit_f32, rm_energybasic_hdd_hourly_f32, rm_energybasic_cdd_hourly_f32, rm_energybasic_degree_day_sum_f32; rm_energybasic_neutral_level_f32, rm_energybasic_stack_flows_f32, rm_energybasic_rc1_simulate_f32, rm_energybasic_rc1_heat_for_setpoints_f32, rm_energybasic_two_node_simulate_f32, rm_energybasic_temperature_bins_f32, rm_energybasic_degree_days_from_bins_f32, rm_energybasic_bin_energy_f32 }
>>>>>>> b657b6101a79620aef28fee07445090fe240b503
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
            Err(Fault::Code(_, detail)) => *detail,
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
macro_rules! exports {
    ($($doc:literal, $name:ident($($arg:ident: $t:ty),*) -> $out:ty $body:block;)+) => {$(
        #[doc = $doc]
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: $t),*) -> $out $body
    )+};
}
exports! {
    "Allocates count zero arguments and returns their byte address.", rm_energybasic_wasm_args(count: u32) -> u32 { address(args_ptr(count)) };
    "Runs the numbered function in f64 precision.", rm_energybasic_wasm_call(function: u32) -> i32 { run::<f64>(function) };
    "Runs the numbered function in f32 precision, widening its result.", rm_energybasic_wasm_call_f32(function: u32) -> i32 { run::<f32>(function) };
    "Returns the byte address of the result list.", rm_energybasic_wasm_result_ptr() -> u32 { STATE.with_borrow(|s| address(s.results.as_ptr())) };
    "Returns the result count on success, zero on failure.", rm_energybasic_wasm_result_len() -> u32 { STATE.with_borrow(|s| u32::try_from(s.results.len()).unwrap_or(0)) };
    "Returns the byte address of the detail of the last call.", rm_energybasic_wasm_error_ptr() -> u32 { STATE.with_borrow(|s| address(&raw const s.detail)) };
<<<<<<< HEAD
    "Returns the number of functions.", rm_energybasic_wasm_function_count() -> u32 { 60 };
=======
    "Returns the number of functions.", rm_energybasic_wasm_function_count() -> u32 { 48 };
>>>>>>> b657b6101a79620aef28fee07445090fe240b503
    "Returns a static nul-terminated name, or zero past the end.", rm_energybasic_wasm_function_name(function: u32) -> u32 {
        usize::try_from(function).ok().and_then(|n| FUNCTION_NAMES.get(n)).map_or(0, |name| address(name.as_ptr()))
    };
    "Returns the static nul-terminated name of a full status code.", rm_energybasic_wasm_status_name(code: i32) -> u32 { address(status_name(code)) };
    "Returns the static nul-terminated library version.", rm_energybasic_wasm_version() -> u32 { address(capi::rm_energybasic_version()) };
}
#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    use ricemath_energy_basic::{balance, daily, infiltration, monthly, power_law, rc1, sine};
    macro_rules! checks {
        ($($n:literal, $module:ident::$core:ident, ($($arg:expr),+);)+) => {$(
            #[test]
            fn $core() {
                let mut out = vec![123.0, 456.0];
                call::<f64>($n, &[$($arg),+], &mut out).unwrap();
                let expected: f64 = $module::$core($($arg),+).unwrap();
                assert_eq!(out.len(), 1);
                assert_eq!(out[0].to_bits(), expected.to_bits());
                call::<f32>($n, &[$($arg),+], &mut out).unwrap();
                let expected = $module::$core($(<f32 as Float>::from_f64($arg)),+).unwrap();
                assert_eq!(out.len(), 1);
                assert_eq!(out[0].to_bits(), f64::from(expected).to_bits());
            }
        )+};
    }
    checks! {
        36, daily::hdd_single_triangle, (5.1, 15.2, 10.3);
        0, daily::hdd_mean, (5.0, 15.0, 18.0);
        1, daily::cdd_mean, (5.0, 15.0, 18.0);
        2, daily::hdd_met_office, (5.0, 20.0, 15.5);
        3, daily::cdd_met_office, (6.0, 26.0, 18.0);
        4, sine::hdd_single_sine, (5.0, 20.0, 15.5);
        5, sine::cdd_single_sine, (5.0, 20.0, 15.5);
        6, sine::hdd_double_sine, (5.0, 20.0, 7.0, 15.5);
        7, sine::cdd_double_sine, (5.0, 20.0, 7.0, 15.5);
        8, sine::cdd_single_sine_horizontal, (10.0, 20.0, 0.0, 5.0);
        9, sine::cdd_single_sine_vertical, (10.0, 20.0, 0.0, 5.0);
        10, sine::cdd_double_sine_horizontal, (10.0, 20.0, 12.0, 0.0, 5.0);
        11, sine::cdd_double_sine_vertical, (10.0, 20.0, 12.0, 0.0, 5.0);
        12, monthly::hdd_monthly_erbs, (-12.0, 1.0, 18.0, 30.0);
        13, monthly::cdd_monthly_erbs, (-12.0, 1.0, 18.0, 30.0);
        14, balance::balance_point, (20.0, 500.0, 250.0);
        15, balance::degree_day_energy, (250.0, 3000.0, 0.9);
        16, balance::ua_from_energy, (2e6, 3000.0, 0.9);
        17, rc1::rc1_time_constant, (0.01, 2e6);
        18, rc1::rc1_steady, (0.01, 5.0, 1500.0);
        19, rc1::rc1_step, (0.01, 2e6, 3600.0, 20.0, 5.0, 1500.0);
        20, rc1::rc1_heat_for_setpoint, (0.01, 2e6, 3600.0, 20.0, 5.0, 21.0);
        21, infiltration::sherman_grimsrud_flow, (0.1, -20.0, 4.0, 0.05, 0.1);
        22, infiltration::enhanced_flow, (0.1, 0.65, -20.0, 4.0, 0.05, 0.1, 0.6);
        23, infiltration::air_changes_per_hour, (0.05, 100.0);
        24, power_law::stack_pressure, (1.2, 9.81, 3.0, 293.0, 273.0);
        25, power_law::wind_pressure, (1.2, 0.6, 5.0);
        26, power_law::power_law_flow, (0.1, 0.65, -4.0);
        27, power_law::leakage_area, (0.1, 0.65, 4.0, 1.2, 0.6);
        28, power_law::superpose_flows, (0.03, 0.04, 0.65, -0.3);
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
        let mut results = vec![123.0];
        let fault = call::<f64>(0, &[10.0, 5.0, 18.0], &mut results).unwrap_err();
        assert!(size_of::<Fault>() < size_of::<RmEnergybasicErrorDetail>());
        assert_eq!(results.len(), 0);
        assert!(
            matches!(fault, Fault::Code(status, detail) if status == code && *detail == expected)
        );
        load(&[10.0, 5.0, 18.0]);
        assert_eq!(run::<f64>(0), code);
        STATE.with_borrow(|s| {
            assert_eq!(s.detail, expected);
            assert_eq!(s.results.len(), 0);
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
    fn text(chars: &[c_char]) -> String {
        let bytes: Vec<_> = chars.iter().map(|c| c.to_ne_bytes()[0]).collect();
        CStr::from_bytes_until_nul(&bytes)
            .unwrap()
            .to_str()
            .unwrap()
            .into()
    }
    fn network_cases<T: Float>() {
        use ricemath_energy_basic::{DailyMethod, DegreeDayKind, TwoNode, fit, rc2, series};
        let args = [
            1e6, 2e7, 100.1, 500.2, 20.3, 3600.1, 20.2, 19.3, 5.4, 1000.5, 200.6,
        ];
        let a = args.map(T::from_f64);
        let net = TwoNode {
            c_air: a[0],
            c_mass: a[1],
            g_air_out: a[2],
            g_air_mass: a[3],
            g_mass_out: a[4],
        };
        let mut out = Vec::new();
        for (number, input, expected) in [
            (
                29,
                [&args[..5], &args[8..]].concat(),
                rc2::two_node_steady(&net, a[8], a[9], a[10]).unwrap(),
            ),
            (
                30,
                args[..5].to_vec(),
                rc2::two_node_time_constants(&net).unwrap(),
            ),
            (
                31,
                args.to_vec(),
                rc2::two_node_step(&net, a[5], [a[6], a[7]], a[8], a[9], a[10]).unwrap(),
            ),
        ] {
            call::<T>(number, &input, &mut out).unwrap();
            assert_eq!(
                out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
                expected.map(|v| v.to_f64().to_bits())
            );
        }
        let pressures = [10.0, 20.0, 30.0, 50.0];
        let flows = [0.4, 0.62, 0.8, 1.1];
        let fit = fit::power_law_fit(&pressures.map(T::from_f64), &flows.map(T::from_f64)).unwrap();
        call::<T>(
            32,
            &[&[4.0, 4.0], &pressures[..], &flows[..]].concat(),
            &mut out,
        )
        .unwrap();
        assert_eq!(
            out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            [fit.c, fit.n, fit.r_squared].map(|v| v.to_f64().to_bits())
        );
        let base = T::from_f64(15.5);
        let temperatures = [5.1, 16.2, 20.3];
        let temps = temperatures.map(T::from_f64);
        for (number, expected) in [
            (33, series::hdd_hourly(&temps, base)),
            (34, series::cdd_hourly(&temps, base)),
        ] {
            call::<T>(number, &[&[15.5], &temperatures[..]].concat(), &mut out).unwrap();
            assert_eq!(
                out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
                vec![expected.unwrap().to_f64().to_bits()]
            );
        }
        let days = [[5.1, 15.2], [8.3, 22.4], [12.5, 30.6]];
        let typed_days = days.map(|day| day.map(T::from_f64));
        for (kind_code, kind) in [(0.0, DegreeDayKind::Heating), (1.0, DegreeDayKind::Cooling)] {
            for (method_code, method) in [
                (0.0, DailyMethod::Mean),
                (1.0, DailyMethod::MetOffice),
                (2.0, DailyMethod::SingleSine),
            ] {
                let input = [&[15.5, kind_code, method_code], days.as_flattened()].concat();
                call::<T>(35, &input, &mut out).unwrap();
                let expected = series::degree_day_sum(&typed_days, base, kind, method).unwrap();
                assert_eq!(out[0].to_bits(), expected.to_f64().to_bits());
                assert_eq!(out.len(), 1);
            }
        }
    }
    #[test]
    fn network_slice_selector_bits_match_core() {
        network_cases::<f64>();
        network_cases::<f32>();
    }
    macro_rules! examples {
        ($($number:literal, $name:literal, $args:expr;)+) => {
            #[test]
            fn c_example_results_match_document() {
                let document = include_str!("../../docs/c-api.md");
                $(
                    let prefix = concat!($name, " ");
                    let line = document.lines().find(|line| line.starts_with(prefix)).unwrap();
                    let expected: Vec<f64> = line.split_whitespace().skip(1).map(|v| v.parse().unwrap()).collect();
                    let mut out = Vec::new();
                    call::<f64>($number, &$args, &mut out).unwrap();
                    assert_eq!(out, expected);
                )+
            }
        };
    }
    examples! {
        31, "two_node_step", [1e6, 2e7, 100.0, 500.0, 20.0, 3600.0, 20.0, 19.0, 5.0, 1000.0, 200.0];
        32, "power_law_fit", [4.0, 4.0, 10.0, 20.0, 30.0, 50.0, 0.4, 0.62, 0.8, 1.1];
        35, "degree_day_sum", [15.5, 0.0, 2.0, 5.0, 15.0, 8.0, 22.0, 12.0, 30.0];
    }
    fn extended_errors<T: Float>() {
        for (number, args, code, field) in [
            (
                29,
                vec![0.0, 2e7, 100.0, 500.0, 20.0, 5.0, 1000.0, 200.0],
                257,
                "c_air",
            ),
            (32, vec![4.0, 0.0, 10.0, 20.0, 30.0], 100, ""),
            (32, vec![0.5, 0.0], 100, ""),
            (32, vec![0.0, -1.0], 100, ""),
            (32, vec![f64::INFINITY, 0.0], 100, ""),
            (32, vec![f64::MAX, 0.0], 100, ""),
            (35, vec![15.5, 0.5, 2.0], 100, ""),
            (35, vec![15.5, 0.0, 0.5], 100, ""),
            (35, vec![15.5, f64::NAN, 2.0], 100, ""),
            (35, vec![15.5, 2_147_483_648.0, 2.0], 100, ""),
            (35, vec![15.5, 0.0, -2_147_483_649.0], 100, ""),
            (35, vec![15.5, 0.0, 2.0, 5.0], 100, ""),
            (35, vec![15.5, 7.0, 2.0], 1025, "kind"),
            (35, vec![15.5, 0.0, 7.0], 1281, "method"),
            (32, vec![0.0, 0.0], 257, "dp"),
            (35, vec![15.5, 0.0, 2.0], 257, "days"),
            (29, vec![], 100, ""),
            (30, vec![1.0; 6], 100, ""),
            (31, vec![1.0; 10], 100, ""),
            (32, vec![0.0], 100, ""),
            (33, vec![], 100, ""),
            (34, vec![], 100, ""),
            (35, vec![15.5], 100, ""),
        ] {
            load(&[5.0, 15.0, 18.0]);
            assert_eq!(run::<T>(0), 0);
            load(&args);
            assert_eq!(run::<T>(number), code);
            STATE.with_borrow(|s| {
                assert_eq!(s.results.len(), 0);
                assert_eq!(text(&s.detail.field), field);
            });
        }
    }
    #[test]
    fn extended_call_errors_and_empty_slices() {
        macro_rules! empty_hourly {
            ($t:ty, $($number:literal => $function:ident),+) => {$(
                let mut expected = EMPTY_DETAIL;
                let mut value: $t = 0.0;
                let temps: [$t; 0] = [];
                // SAFETY: empty array supplies an aligned nonnull pointer; outputs are distinct writable locals.
                let code = unsafe { capi::$function(temps.as_ptr(), 0, 15.5, &raw mut value, &raw mut expected) };
                load(&[15.5]);
                assert_eq!(run::<$t>($number), code);
                STATE.with_borrow(|s| assert_eq!(s.detail, expected));
            )+};
        }
        empty_hourly!(f64, 33 => rm_energybasic_hdd_hourly, 34 => rm_energybasic_cdd_hourly);
        empty_hourly!(f32, 33 => rm_energybasic_hdd_hourly_f32, 34 => rm_energybasic_cdd_hourly_f32);
        extended_errors::<f64>();
        extended_errors::<f32>();
    }
    #[test]
    fn bad_calls_clear_results_and_explain_fault() {
        for (number, args, reason) in [
<<<<<<< HEAD
            (60, vec![5.0, 15.0, 18.0], "unknown function number"),
=======
            (48, vec![5.0, 15.0, 18.0], "unknown function number"),
            (40, vec![], "wrong argument count"),
            (
                41,
                vec![1.2, 9.81, 300.0, 280.0, 1.0, 0.0],
                "expected leak triples",
            ),
            (42, vec![1.0, 1.0, 1.0, 20.0, 2.0, 1.0], "length mismatch"),
            (
                43,
                vec![1.0, 1.0, 1.0, 20.0, 0.5, 0.0],
                "expected a whole number",
            ),
            (44, vec![], "wrong argument count"),
            (45, vec![0.0, 1.0, 0.0, 0.0, 3.0], "length mismatch"),
            (46, vec![10.0, 0.5, 0.0, 0.0], "expected a whole number"),
            (47, vec![], "wrong argument count"),
>>>>>>> b657b6101a79620aef28fee07445090fe240b503
            (0, vec![5.0, 15.0], "wrong argument count"),
            (0, vec![], "wrong argument count"),
        ] {
            load(&[5.0, 15.0, 18.0]);
            assert_eq!(run::<f64>(0), 0);
            load(&args);
            assert_eq!(run::<f64>(number), 100);
            STATE.with_borrow(|s| {
                assert_eq!(s.results.len(), 0);
                let mut expected = EMPTY_DETAIL;
                expected.code = 100;
                for (slot, byte) in expected.reason.iter_mut().zip(reason.bytes()) {
                    *slot = c_char::from_ne_bytes([byte]);
                }
                assert_eq!(s.detail, expected);
            });
            assert_eq!(run::<f32>(number), 100);
        }
    }
    #[test]
    fn names_layout_status_and_version() {
<<<<<<< HEAD
        let names = "hdd_mean,cdd_mean,hdd_met_office,cdd_met_office,hdd_single_sine,cdd_single_sine,hdd_double_sine,cdd_double_sine,cdd_single_sine_horizontal,cdd_single_sine_vertical,cdd_double_sine_horizontal,cdd_double_sine_vertical,hdd_monthly_erbs,cdd_monthly_erbs,balance_point,degree_day_energy,ua_from_energy,rc1_time_constant,rc1_steady,rc1_step,rc1_heat_for_setpoint,sherman_grimsrud_flow,enhanced_flow,air_changes_per_hour,stack_pressure,wind_pressure,power_law_flow,leakage_area,superpose_flows,two_node_steady,two_node_time_constants,two_node_step,power_law_fit,hdd_hourly,cdd_hourly,degree_day_sum,hdd_single_triangle,cdd_single_triangle,hdd_double_triangle,cdd_double_triangle,hdd_monthly_hitchin,cdd_monthly_hitchin,wind_speed_power_law,wind_speed_log_law,wind_speed_site,wind_pressure_at_height,ach_from_decay,ach_from_constant_injection,degree_days_hitchin_months,ach_from_decay_series,degree_day_regression,variable_base_fit,neutral_level,stack_flows,rc1_simulate,rc1_heat_for_setpoints,two_node_simulate,temperature_bins,degree_days_from_bins,bin_energy";
        let header = include_str!("../../capi/include/ricemath_energybasic.h");
        let mut remainder = header;
        assert_eq!(FUNCTION_NAMES.len(), 60);
=======
        let names = "hdd_mean,cdd_mean,hdd_met_office,cdd_met_office,hdd_single_sine,cdd_single_sine,hdd_double_sine,cdd_double_sine,cdd_single_sine_horizontal,cdd_single_sine_vertical,cdd_double_sine_horizontal,cdd_double_sine_vertical,hdd_monthly_erbs,cdd_monthly_erbs,balance_point,degree_day_energy,ua_from_energy,rc1_time_constant,rc1_steady,rc1_step,rc1_heat_for_setpoint,sherman_grimsrud_flow,enhanced_flow,air_changes_per_hour,stack_pressure,wind_pressure,power_law_flow,leakage_area,superpose_flows,two_node_steady,two_node_time_constants,two_node_step,power_law_fit,hdd_hourly,cdd_hourly,degree_day_sum,hdd_single_triangle,cdd_single_triangle,hdd_double_triangle,cdd_double_triangle,neutral_level,stack_flows,rc1_simulate,rc1_heat_for_setpoints,two_node_simulate,temperature_bins,degree_days_from_bins,bin_energy";
        let header = include_str!("../../capi/include/ricemath_energybasic.h");
        let mut remainder = header;
        assert_eq!(FUNCTION_NAMES.len(), 48);
>>>>>>> b657b6101a79620aef28fee07445090fe240b503
        for (number, (name, expected)) in FUNCTION_NAMES.iter().zip(names.split(',')).enumerate() {
            if number == 29 || number >= 36 {
                remainder = header;
            }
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
        let version = unsafe { CStr::from_ptr(capi::rm_energybasic_version()) };
        assert_eq!(version.to_str().unwrap(), ricemath_energy_basic::VERSION);
<<<<<<< HEAD
        assert_eq!(rm_energybasic_wasm_function_count(), 60);
        assert_eq!(rm_energybasic_wasm_function_name(60), 0);
=======
        assert_eq!(rm_energybasic_wasm_function_count(), 48);
        assert_eq!(rm_energybasic_wasm_function_name(48), 0);
>>>>>>> b657b6101a79620aef28fee07445090fe240b503
    }
}
