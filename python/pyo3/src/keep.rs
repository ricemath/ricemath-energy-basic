//! Pointers to every exported C function, so that the linker keeps them in the module file.
//!
//! Made by `tools/gen_keep.py` from the C headers. Do not edit by hand.

use core::sync::atomic::AtomicPtr;

/// One pointer to each exported C function.
#[used]
pub(crate) static KEEP: [AtomicPtr<()>; 308] = [
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_ach_from_constant_injection as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_ach_from_constant_injection_f32 as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_ach_from_constant_injection_f32_u as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_ach_from_constant_injection_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_ach_from_constant_injection_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_ach_from_constant_injection_u as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_ach_from_decay as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_ach_from_decay_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_ach_from_decay_f32_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_ach_from_decay_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_ach_from_decay_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_ach_from_decay_series as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_ach_from_decay_series_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_ach_from_decay_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_air_changes_per_hour as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_air_changes_per_hour_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_air_changes_per_hour_f32_u as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_air_changes_per_hour_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_air_changes_per_hour_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_air_changes_per_hour_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_balance_point as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_balance_point_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_balance_point_f32_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_balance_point_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_balance_point_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_balance_point_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_bin_energy as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_bin_energy_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_double_sine as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_double_sine_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_double_sine_f32_u as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_double_sine_horizontal as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_double_sine_horizontal_f32 as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_double_sine_horizontal_f32_u as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_double_sine_horizontal_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_double_sine_horizontal_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_double_sine_horizontal_u as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_double_sine_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_double_sine_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_double_sine_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_double_sine_vertical as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_double_sine_vertical_f32 as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_double_sine_vertical_f32_u as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_double_sine_vertical_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_double_sine_vertical_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_double_sine_vertical_u as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_double_triangle as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_double_triangle_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_double_triangle_f32_u as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_double_triangle_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_double_triangle_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_double_triangle_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_hourly as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_hourly_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_mean as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_mean_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_mean_f32_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_mean_propagate as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_mean_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_mean_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_met_office as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_met_office_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_met_office_f32_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_met_office_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_met_office_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_met_office_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_monthly_erbs as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_monthly_erbs_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_monthly_erbs_f32_u as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_monthly_erbs_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_monthly_erbs_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_monthly_erbs_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_monthly_hitchin as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_monthly_hitchin_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_monthly_hitchin_f32_u as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_monthly_hitchin_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_monthly_hitchin_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_monthly_hitchin_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_single_sine as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_single_sine_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_single_sine_f32_u as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_single_sine_horizontal as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_single_sine_horizontal_f32 as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_single_sine_horizontal_f32_u as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_single_sine_horizontal_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_single_sine_horizontal_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_single_sine_horizontal_u as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_single_sine_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_single_sine_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_single_sine_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_single_sine_vertical as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_single_sine_vertical_f32 as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_single_sine_vertical_f32_u as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_single_sine_vertical_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_single_sine_vertical_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_single_sine_vertical_u as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_single_triangle as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_single_triangle_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_single_triangle_f32_u as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_single_triangle_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_cdd_single_triangle_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_cdd_single_triangle_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_degree_day_energy as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_degree_day_energy_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_degree_day_energy_f32_u as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_degree_day_energy_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_degree_day_energy_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_degree_day_energy_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_degree_day_regression as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_degree_day_regression_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_degree_day_sum as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_degree_day_sum_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_degree_days_from_bins as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_degree_days_from_bins_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_degree_days_hitchin_months as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_degree_days_hitchin_months_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_enhanced_flow as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_enhanced_flow_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_enhanced_flow_f32_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_enhanced_flow_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_enhanced_flow_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_enhanced_flow_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_error_kind as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_error_kind_name as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_double_sine as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_double_sine_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_double_sine_f32_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_double_sine_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_hdd_double_sine_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_double_sine_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_double_triangle as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_double_triangle_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_double_triangle_f32_u as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_hdd_double_triangle_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_hdd_double_triangle_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_double_triangle_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_hourly as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_hourly_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_mean as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_mean_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_mean_f32_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_mean_propagate as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_mean_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_mean_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_met_office as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_met_office_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_met_office_f32_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_met_office_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_hdd_met_office_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_met_office_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_monthly_erbs as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_monthly_erbs_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_monthly_erbs_f32_u as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_hdd_monthly_erbs_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_hdd_monthly_erbs_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_monthly_erbs_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_monthly_hitchin as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_monthly_hitchin_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_monthly_hitchin_f32_u as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_hdd_monthly_hitchin_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_hdd_monthly_hitchin_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_monthly_hitchin_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_single_sine as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_single_sine_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_single_sine_f32_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_single_sine_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_hdd_single_sine_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_single_sine_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_single_triangle as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_single_triangle_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_single_triangle_f32_u as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_hdd_single_triangle_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_hdd_single_triangle_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_hdd_single_triangle_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_iso13790_5r1c_demand_cn as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_iso13790_5r1c_demand_cn_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_iso13790_5r1c_step_cn as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_iso13790_5r1c_step_cn_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_iso13790_5r1c_step_exact as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_iso13790_5r1c_step_exact_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_iso13790_gain_split as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_iso13790_gain_split_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_iso13790_gain_split_f32_u as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_iso13790_gain_split_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_iso13790_gain_split_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_iso13790_gain_split_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_leakage_area as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_leakage_area_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_leakage_area_f32_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_leakage_area_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_leakage_area_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_leakage_area_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_neutral_level as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_neutral_level_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_note_text as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_power_law_fit as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_power_law_fit_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_power_law_flow as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_power_law_flow_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_power_law_flow_f32_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_power_law_flow_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_power_law_flow_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_power_law_flow_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_rc1_heat_for_setpoint as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_rc1_heat_for_setpoint_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_rc1_heat_for_setpoint_f32_u as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_rc1_heat_for_setpoint_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_rc1_heat_for_setpoint_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_rc1_heat_for_setpoint_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_rc1_heat_for_setpoints as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_rc1_heat_for_setpoints_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_rc1_simulate as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_rc1_simulate_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_rc1_steady as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_rc1_steady_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_rc1_steady_f32_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_rc1_steady_propagate as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_rc1_steady_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_rc1_steady_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_rc1_step as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_rc1_step_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_rc1_step_f32_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_rc1_step_propagate as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_rc1_step_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_rc1_step_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_rc1_time_constant as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_rc1_time_constant_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_rc1_time_constant_f32_u as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_rc1_time_constant_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_rc1_time_constant_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_rc1_time_constant_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_rc_network_steady as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_rc_network_steady_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_rc_network_step_cn as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_rc_network_step_cn_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_rc_network_step_exact as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_rc_network_step_exact_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_rc_network_time_constants as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_rc_network_time_constants_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_sherman_grimsrud_flow as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_sherman_grimsrud_flow_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_sherman_grimsrud_flow_f32_u as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_sherman_grimsrud_flow_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_sherman_grimsrud_flow_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_sherman_grimsrud_flow_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_stack_flows as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_stack_flows_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_stack_pressure as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_stack_pressure_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_stack_pressure_f32_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_stack_pressure_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_stack_pressure_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_stack_pressure_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_superpose_flows as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_superpose_flows_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_superpose_flows_f32_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_superpose_flows_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_superpose_flows_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_superpose_flows_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_temperature_bins as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_temperature_bins_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_two_node_simulate as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_two_node_simulate_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_two_node_steady as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_two_node_steady_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_two_node_step as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_two_node_step_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_two_node_time_constants as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_two_node_time_constants_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_ua_from_energy as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_ua_from_energy_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_ua_from_energy_f32_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_ua_from_energy_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_ua_from_energy_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_ua_from_energy_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_variable_base_fit as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_variable_base_fit_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_version as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_wind_pressure as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_wind_pressure_at_height as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_wind_pressure_at_height_f32 as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_wind_pressure_at_height_f32_u as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_wind_pressure_at_height_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_wind_pressure_at_height_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_wind_pressure_at_height_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_wind_pressure_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_wind_pressure_f32_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_wind_pressure_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_wind_pressure_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_wind_pressure_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_wind_speed_log_law as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_wind_speed_log_law_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_wind_speed_log_law_f32_u as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_wind_speed_log_law_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_wind_speed_log_law_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_wind_speed_log_law_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_wind_speed_power_law as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_wind_speed_power_law_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_wind_speed_power_law_f32_u as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_wind_speed_power_law_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_wind_speed_power_law_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_wind_speed_power_law_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_wind_speed_site as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_wind_speed_site_f32 as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_wind_speed_site_f32_u as *mut ()),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_wind_speed_site_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_energy_basic_capi::rm_energybasic_wind_speed_site_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_energy_basic_capi::rm_energybasic_wind_speed_site_u as *mut ()),
];
