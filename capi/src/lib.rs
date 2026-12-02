//! Stateless C interface tests.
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
        (@one $t:ty, bits, $f:ident, $core:path, ($($arg:expr),+)) => {{
            type Real = $t;
            let mut out: Real = 123.0;
            let expected: Real = $core($($arg),+).unwrap();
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
            assert_eq!(out.to_bits(), (123.0 as Real).to_bits());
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
