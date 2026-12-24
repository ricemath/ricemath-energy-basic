#ifndef RICEMATH_ENERGYBASIC_UNCERTAIN_H
#define RICEMATH_ENERGYBASIC_UNCERTAIN_H
#include <stddef.h>
#include <stdint.h>
#include "ricemath_energybasic.h"
/*
 * Optional uncertainty interface. The plain header ricemath_energybasic.h is
 * unchanged and does not include this file.
 *
 * Measured types are frozen and equal in every library that defines them.
 * Each type has its own guard, and the guard name is defined inside it, so
 * the headers of several libraries can be included in any order.
 * Inputs are rm_measured (double) and rm_measured_f32 (float), with value
 * then std_dev. Outputs add int32_t note last: rm_measured_out and
 * rm_measured_out_f32.
 *
 * Reading note: 0 means nothing to report. Otherwise
 *   note = kind + 256 * (input position + 1)
 * so kind = note & 255 and the zero-based input position is (note >> 8) - 1.
 * Kind alone (note < 256) is a seam with no named input.
 * Kind 1 is near_limit: the value is valid but an input is near a limit.
 * Kind 2 is unavailable: value and std_dev are NaN.
 * A call that sets a note returns status 0.
 * The note text function returns static text; do not free.
 *
 * Propagation: rm_energybasic_<name>_propagate[_f32] takes the inputs of the
 * plain call in plain order as value[n] and std_dev[n] (real inputs only; no
 * non-real argument is flattened), and an optional corr[n*n] in row-major
 * order (NULL means the identity). It writes out[k], out_std_dev[k] and
 * out_note[k] for each of the k outputs, and, when out_grad is not NULL,
 * out_grad[k*n] in row-major order (output, then input) with every partial
 * derivative, including those of exact inputs. Nothing is written when the
 * status is not 0. A std_dev error names std_dev, a corr error names corr, a
 * plain input error keeps its field and reason, and an output with no finite
 * uncertainty is status 2 (no_value). All pointers except corr, out_grad and
 * detail must be nonnull.
 * The kinds of a note are not error kinds; error numbers 1 to 5 of the plain
 * header are unchanged and this header adds no error number.
 */
#ifdef __cplusplus
extern "C" {
#endif
#define RM_ENERGYBASIC_NOTE_NONE 0
#define RM_ENERGYBASIC_NOTE_NEAR_LIMIT 1
#define RM_ENERGYBASIC_NOTE_UNAVAILABLE 2
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif
const char *rm_energybasic_note_text(int32_t note);
/* BEGIN propagate (generated) */
int32_t rm_energybasic_hdd_mean_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_mean_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_mean_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_mean_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_met_office_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_met_office_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_met_office_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_met_office_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_single_sine_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_single_sine_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_single_sine_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_single_sine_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_double_sine_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_double_sine_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_double_sine_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_double_sine_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_single_sine_horizontal_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_single_sine_horizontal_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_single_sine_vertical_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_single_sine_vertical_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_double_sine_horizontal_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_double_sine_horizontal_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_double_sine_vertical_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_double_sine_vertical_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_monthly_erbs_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_monthly_erbs_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_monthly_erbs_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_monthly_erbs_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_balance_point_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_balance_point_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_degree_day_energy_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_degree_day_energy_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_ua_from_energy_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_ua_from_energy_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_rc1_time_constant_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_rc1_time_constant_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_rc1_steady_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_rc1_steady_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_rc1_step_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_rc1_step_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_rc1_heat_for_setpoint_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_rc1_heat_for_setpoint_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_sherman_grimsrud_flow_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_sherman_grimsrud_flow_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_enhanced_flow_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_enhanced_flow_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_air_changes_per_hour_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_air_changes_per_hour_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_stack_pressure_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_stack_pressure_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_pressure_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_pressure_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_power_law_flow_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_power_law_flow_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_leakage_area_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_leakage_area_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_superpose_flows_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_superpose_flows_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_single_triangle_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_single_triangle_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_double_triangle_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_double_triangle_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_single_triangle_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_single_triangle_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_double_triangle_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_double_triangle_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_ach_from_decay_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_ach_from_decay_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_ach_from_constant_injection_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_ach_from_constant_injection_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_monthly_hitchin_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_monthly_hitchin_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_monthly_hitchin_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_monthly_hitchin_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_speed_power_law_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_speed_power_law_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_speed_log_law_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_speed_log_law_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_speed_site_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_speed_site_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_pressure_at_height_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_pressure_at_height_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_iso13790_gain_split_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_iso13790_gain_split_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
/* END propagate (generated) */
#ifdef __cplusplus
}
#endif
#endif
