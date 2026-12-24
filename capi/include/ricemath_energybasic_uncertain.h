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
int32_t rm_energybasic_hdd_mean_u(rm_measured t_min, rm_measured t_max, rm_measured base, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_mean_f32_u(rm_measured_f32 t_min, rm_measured_f32 t_max, rm_measured_f32 base, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_mean_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_mean_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_mean_u(rm_measured t_min, rm_measured t_max, rm_measured base, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_mean_f32_u(rm_measured_f32 t_min, rm_measured_f32 t_max, rm_measured_f32 base, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_met_office_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_met_office_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_met_office_u(rm_measured t_min, rm_measured t_max, rm_measured base, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_met_office_f32_u(rm_measured_f32 t_min, rm_measured_f32 t_max, rm_measured_f32 base, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_met_office_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_met_office_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_met_office_u(rm_measured t_min, rm_measured t_max, rm_measured base, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_met_office_f32_u(rm_measured_f32 t_min, rm_measured_f32 t_max, rm_measured_f32 base, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_single_sine_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_single_sine_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_single_sine_u(rm_measured t_min, rm_measured t_max, rm_measured base, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_single_sine_f32_u(rm_measured_f32 t_min, rm_measured_f32 t_max, rm_measured_f32 base, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_single_sine_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_single_sine_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_single_sine_u(rm_measured t_min, rm_measured t_max, rm_measured base, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_single_sine_f32_u(rm_measured_f32 t_min, rm_measured_f32 t_max, rm_measured_f32 base, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_double_sine_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_double_sine_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_double_sine_u(rm_measured t_min, rm_measured t_max, rm_measured t_min_next, rm_measured base, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_double_sine_f32_u(rm_measured_f32 t_min, rm_measured_f32 t_max, rm_measured_f32 t_min_next, rm_measured_f32 base, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_double_sine_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_double_sine_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_double_sine_u(rm_measured t_min, rm_measured t_max, rm_measured t_min_next, rm_measured base, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_double_sine_f32_u(rm_measured_f32 t_min, rm_measured_f32 t_max, rm_measured_f32 t_min_next, rm_measured_f32 base, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_single_sine_horizontal_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_single_sine_horizontal_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_single_sine_horizontal_u(rm_measured t_min, rm_measured t_max, rm_measured base, rm_measured upper, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_single_sine_horizontal_f32_u(rm_measured_f32 t_min, rm_measured_f32 t_max, rm_measured_f32 base, rm_measured_f32 upper, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_single_sine_vertical_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_single_sine_vertical_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_single_sine_vertical_u(rm_measured t_min, rm_measured t_max, rm_measured base, rm_measured upper, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_single_sine_vertical_f32_u(rm_measured_f32 t_min, rm_measured_f32 t_max, rm_measured_f32 base, rm_measured_f32 upper, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_double_sine_horizontal_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_double_sine_horizontal_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_double_sine_horizontal_u(rm_measured t_min, rm_measured t_max, rm_measured t_min_next, rm_measured base, rm_measured upper, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_double_sine_horizontal_f32_u(rm_measured_f32 t_min, rm_measured_f32 t_max, rm_measured_f32 t_min_next, rm_measured_f32 base, rm_measured_f32 upper, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_double_sine_vertical_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_double_sine_vertical_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_double_sine_vertical_u(rm_measured t_min, rm_measured t_max, rm_measured t_min_next, rm_measured base, rm_measured upper, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_double_sine_vertical_f32_u(rm_measured_f32 t_min, rm_measured_f32 t_max, rm_measured_f32 t_min_next, rm_measured_f32 base, rm_measured_f32 upper, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_monthly_erbs_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_monthly_erbs_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_monthly_erbs_u(rm_measured t_mean, rm_measured sigma, rm_measured base, rm_measured days, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_monthly_erbs_f32_u(rm_measured_f32 t_mean, rm_measured_f32 sigma, rm_measured_f32 base, rm_measured_f32 days, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_monthly_erbs_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_monthly_erbs_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_monthly_erbs_u(rm_measured t_mean, rm_measured sigma, rm_measured base, rm_measured days, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_monthly_erbs_f32_u(rm_measured_f32 t_mean, rm_measured_f32 sigma, rm_measured_f32 base, rm_measured_f32 days, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_balance_point_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_balance_point_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_balance_point_u(rm_measured t_set, rm_measured gains, rm_measured ua, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_balance_point_f32_u(rm_measured_f32 t_set, rm_measured_f32 gains, rm_measured_f32 ua, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_degree_day_energy_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_degree_day_energy_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_degree_day_energy_u(rm_measured ua, rm_measured degree_days, rm_measured efficiency, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_degree_day_energy_f32_u(rm_measured_f32 ua, rm_measured_f32 degree_days, rm_measured_f32 efficiency, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_ua_from_energy_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_ua_from_energy_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_ua_from_energy_u(rm_measured energy, rm_measured degree_days, rm_measured efficiency, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_ua_from_energy_f32_u(rm_measured_f32 energy, rm_measured_f32 degree_days, rm_measured_f32 efficiency, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_rc1_time_constant_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_rc1_time_constant_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_rc1_time_constant_u(rm_measured r, rm_measured c, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_rc1_time_constant_f32_u(rm_measured_f32 r, rm_measured_f32 c, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_rc1_steady_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_rc1_steady_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_rc1_steady_u(rm_measured r, rm_measured t_out, rm_measured q, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_rc1_steady_f32_u(rm_measured_f32 r, rm_measured_f32 t_out, rm_measured_f32 q, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_rc1_step_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_rc1_step_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_rc1_step_u(rm_measured r, rm_measured c, rm_measured dt, rm_measured t0, rm_measured t_out, rm_measured q, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_rc1_step_f32_u(rm_measured_f32 r, rm_measured_f32 c, rm_measured_f32 dt, rm_measured_f32 t0, rm_measured_f32 t_out, rm_measured_f32 q, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_rc1_heat_for_setpoint_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_rc1_heat_for_setpoint_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_rc1_heat_for_setpoint_u(rm_measured r, rm_measured c, rm_measured dt, rm_measured t0, rm_measured t_out, rm_measured t_set, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_rc1_heat_for_setpoint_f32_u(rm_measured_f32 r, rm_measured_f32 c, rm_measured_f32 dt, rm_measured_f32 t0, rm_measured_f32 t_out, rm_measured_f32 t_set, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_sherman_grimsrud_flow_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_sherman_grimsrud_flow_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_sherman_grimsrud_flow_u(rm_measured ela, rm_measured dt, rm_measured wind, rm_measured c_stack, rm_measured c_wind, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_sherman_grimsrud_flow_f32_u(rm_measured_f32 ela, rm_measured_f32 dt, rm_measured_f32 wind, rm_measured_f32 c_stack, rm_measured_f32 c_wind, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_enhanced_flow_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_enhanced_flow_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_enhanced_flow_u(rm_measured c, rm_measured n, rm_measured dt, rm_measured wind, rm_measured c_stack, rm_measured c_wind, rm_measured shelter, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_enhanced_flow_f32_u(rm_measured_f32 c, rm_measured_f32 n, rm_measured_f32 dt, rm_measured_f32 wind, rm_measured_f32 c_stack, rm_measured_f32 c_wind, rm_measured_f32 shelter, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_air_changes_per_hour_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_air_changes_per_hour_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_air_changes_per_hour_u(rm_measured flow, rm_measured volume, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_air_changes_per_hour_f32_u(rm_measured_f32 flow, rm_measured_f32 volume, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_stack_pressure_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_stack_pressure_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_stack_pressure_u(rm_measured rho_out, rm_measured g, rm_measured height, rm_measured t_in, rm_measured t_out, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_stack_pressure_f32_u(rm_measured_f32 rho_out, rm_measured_f32 g, rm_measured_f32 height, rm_measured_f32 t_in, rm_measured_f32 t_out, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_pressure_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_pressure_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_pressure_u(rm_measured rho, rm_measured cp, rm_measured speed, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_pressure_f32_u(rm_measured_f32 rho, rm_measured_f32 cp, rm_measured_f32 speed, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_power_law_flow_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_power_law_flow_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_power_law_flow_u(rm_measured c, rm_measured n, rm_measured dp, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_power_law_flow_f32_u(rm_measured_f32 c, rm_measured_f32 n, rm_measured_f32 dp, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_leakage_area_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_leakage_area_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_leakage_area_u(rm_measured c, rm_measured n, rm_measured dp_ref, rm_measured rho, rm_measured cd, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_leakage_area_f32_u(rm_measured_f32 c, rm_measured_f32 n, rm_measured_f32 dp_ref, rm_measured_f32 rho, rm_measured_f32 cd, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_superpose_flows_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_superpose_flows_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_superpose_flows_u(rm_measured q_stack, rm_measured q_wind, rm_measured n, rm_measured b, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_superpose_flows_f32_u(rm_measured_f32 q_stack, rm_measured_f32 q_wind, rm_measured_f32 n, rm_measured_f32 b, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_single_triangle_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_single_triangle_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_single_triangle_u(rm_measured t_min, rm_measured t_max, rm_measured base, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_single_triangle_f32_u(rm_measured_f32 t_min, rm_measured_f32 t_max, rm_measured_f32 base, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_double_triangle_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_double_triangle_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_double_triangle_u(rm_measured t_min, rm_measured t_max, rm_measured t_min_next, rm_measured base, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_double_triangle_f32_u(rm_measured_f32 t_min, rm_measured_f32 t_max, rm_measured_f32 t_min_next, rm_measured_f32 base, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_single_triangle_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_single_triangle_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_single_triangle_u(rm_measured t_min, rm_measured t_max, rm_measured base, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_single_triangle_f32_u(rm_measured_f32 t_min, rm_measured_f32 t_max, rm_measured_f32 base, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_double_triangle_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_double_triangle_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_double_triangle_u(rm_measured t_min, rm_measured t_max, rm_measured t_min_next, rm_measured base, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_double_triangle_f32_u(rm_measured_f32 t_min, rm_measured_f32 t_max, rm_measured_f32 t_min_next, rm_measured_f32 base, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_ach_from_decay_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_ach_from_decay_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_ach_from_decay_u(rm_measured c0, rm_measured c1, rm_measured c_out, rm_measured dt, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_ach_from_decay_f32_u(rm_measured_f32 c0, rm_measured_f32 c1, rm_measured_f32 c_out, rm_measured_f32 dt, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_ach_from_constant_injection_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_ach_from_constant_injection_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_ach_from_constant_injection_u(rm_measured rate, rm_measured conc, rm_measured c_out, rm_measured volume, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_ach_from_constant_injection_f32_u(rm_measured_f32 rate, rm_measured_f32 conc, rm_measured_f32 c_out, rm_measured_f32 volume, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_monthly_hitchin_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_monthly_hitchin_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_monthly_hitchin_u(rm_measured t_mean, rm_measured base, rm_measured k, rm_measured days, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_hdd_monthly_hitchin_f32_u(rm_measured_f32 t_mean, rm_measured_f32 base, rm_measured_f32 k, rm_measured_f32 days, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_monthly_hitchin_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_monthly_hitchin_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_monthly_hitchin_u(rm_measured t_mean, rm_measured base, rm_measured k, rm_measured days, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_cdd_monthly_hitchin_f32_u(rm_measured_f32 t_mean, rm_measured_f32 base, rm_measured_f32 k, rm_measured_f32 days, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_speed_power_law_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_speed_power_law_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_speed_power_law_u(rm_measured speed_ref, rm_measured z_ref, rm_measured z, rm_measured alpha, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_speed_power_law_f32_u(rm_measured_f32 speed_ref, rm_measured_f32 z_ref, rm_measured_f32 z, rm_measured_f32 alpha, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_speed_log_law_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_speed_log_law_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_speed_log_law_u(rm_measured speed_ref, rm_measured z_ref, rm_measured z, rm_measured z0, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_speed_log_law_f32_u(rm_measured_f32 speed_ref, rm_measured_f32 z_ref, rm_measured_f32 z, rm_measured_f32 z0, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_speed_site_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_speed_site_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_speed_site_u(rm_measured speed_met, rm_measured z_met, rm_measured alpha_met, rm_measured delta_met, rm_measured z, rm_measured alpha, rm_measured delta, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_speed_site_f32_u(rm_measured_f32 speed_met, rm_measured_f32 z_met, rm_measured_f32 alpha_met, rm_measured_f32 delta_met, rm_measured_f32 z, rm_measured_f32 alpha, rm_measured_f32 delta, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_pressure_at_height_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_pressure_at_height_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_pressure_at_height_u(rm_measured rho, rm_measured cp, rm_measured speed_ref, rm_measured z_ref, rm_measured z, rm_measured alpha, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_wind_pressure_at_height_f32_u(rm_measured_f32 rho, rm_measured_f32 cp, rm_measured_f32 speed_ref, rm_measured_f32 z_ref, rm_measured_f32 z, rm_measured_f32 alpha, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_iso13790_gain_split_propagate(const double *value, const double *std_dev, const double *corr, double *out, double *out_std_dev, int32_t *out_note, double *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_iso13790_gain_split_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out, float *out_std_dev, int32_t *out_note, float *out_grad, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_iso13790_gain_split_u(rm_measured phi_int, rm_measured phi_sol, rm_measured air_fraction, rm_measured a_m, rm_measured a_t, rm_measured h_w, rm_measured h_surface, rm_measured_out *out, rm_energybasic_error_detail *detail);
int32_t rm_energybasic_iso13790_gain_split_f32_u(rm_measured_f32 phi_int, rm_measured_f32 phi_sol, rm_measured_f32 air_fraction, rm_measured_f32 a_m, rm_measured_f32 a_t, rm_measured_f32 h_w, rm_measured_f32 h_surface, rm_measured_out_f32 *out, rm_energybasic_error_detail *detail);
/* END propagate (generated) */
#ifdef __cplusplus
}
#endif
#endif
