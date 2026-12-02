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
            assert_eq!(out[0].to_bits(), $core($($arg),+).unwrap().to_bits());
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
        check!(10, sine::cdd_double_sine_horizontal, (10.0, 20.0, 12.0, 0.0, 5.0));
        check!(11, sine::cdd_double_sine_vertical, (10.0, 20.0, 12.0, 0.0, 5.0));
        check!(12, monthly::hdd_monthly_erbs, (-12.0, 1.0, 18.0, 30.0));
        check!(13, monthly::cdd_monthly_erbs, (-12.0, 1.0, 18.0, 30.0));
        check!(14, balance::balance_point, (20.0, 500.0, 250.0));
        check!(15, balance::degree_day_energy, (250.0, 3000.0, 0.9));
        check!(16, balance::ua_from_energy, (2e6, 3000.0, 0.9));
        check!(17, rc1::rc1_time_constant, (0.01, 2e6));
        check!(18, rc1::rc1_steady, (0.01, 5.0, 1500.0));
        check!(19, rc1::rc1_step, (0.01, 2e6, 3600.0, 20.0, 5.0, 1500.0));
        check!(20, rc1::rc1_heat_for_setpoint, (0.01, 2e6, 3600.0, 20.0, 5.0, 21.0));
        check!(21, infiltration::sherman_grimsrud_flow, (0.1, -20.0, 4.0, 0.05, 0.1));
        check!(22, infiltration::enhanced_flow, (0.1, 0.65, -20.0, 4.0, 0.05, 0.1, 0.6));
        check!(23, infiltration::air_changes_per_hour, (0.05, 100.0));
        check!(24, power_law::stack_pressure, (1.2, 9.81, 3.0, 293.0, 273.0));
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
        let code = unsafe { capi::rm_energybasic_hdd_mean(10.0, 5.0, 18.0, &raw mut out, &raw mut expected) };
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
        String::from_utf8(chars.iter().take_while(|&&c| c != 0).map(|c| c.to_ne_bytes()[0]).collect()).unwrap()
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
        assert_eq!(FUNCTION_hdd_mean,cdd_mean,hdd_met_office,cdd_met_office,hdd_single_sine,cdd_single_sine,hdd_double_sine,cdd_double_sine,cdd_single_sine_horizontal,cdd_single_sine_vertical,cdd_double_sine_horizontal,cdd_double_sine_vertical,hdd_monthly_erbs,cdd_monthly_erbs,balance_point,degree_day_energy,ua_from_energy,rc1_time_constant,rc1_steady,rc1_step,rc1_heat_for_setpoint,sherman_grimsrud_flow,enhanced_flow,air_changes_per_hour,stack_pressure,wind_pressure,power_law_flow,leakage_area,superpose_flows.len(), 29);
        for (name, expected) in FUNCTION_hdd_mean,cdd_mean,hdd_met_office,cdd_met_office,hdd_single_sine,cdd_single_sine,hdd_double_sine,cdd_double_sine,cdd_single_sine_horizontal,cdd_single_sine_vertical,cdd_double_sine_horizontal,cdd_double_sine_vertical,hdd_monthly_erbs,cdd_monthly_erbs,balance_point,degree_day_energy,ua_from_energy,rc1_time_constant,rc1_steady,rc1_step,rc1_heat_for_setpoint,sherman_grimsrud_flow,enhanced_flow,air_changes_per_hour,stack_pressure,wind_pressure,power_law_flow,leakage_area,superpose_flows.iter().zip(names.split(',')) {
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
        assert_eq!(unsafe { CStr::from_ptr(capi::rm_energybasic_version()) }.to_str().unwrap(), ricemath_energy_basic::VERSION);
        assert_eq!(rm_energybasic_wasm_function_count(), 29);
        assert_eq!(rm_energybasic_wasm_function_name(29), 0);
        assert_eq!(rm_energybasic_wasm_function_name(u32::MAX), 0);
        assert_eq!(rm_energybasic_wasm_status_name(100), address(c"bad_call".as_ptr()));
        assert_eq!(rm_energybasic_wasm_version(), address(capi::rm_energybasic_version()));
    }
}
