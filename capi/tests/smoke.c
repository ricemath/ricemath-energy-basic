/* C99 ABI, results, and errors for both real types. */
#include "ricemath_energybasic.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>

static unsigned checks;
static int failed;
static void check(int condition, const char *name, const char *group)
{
    ++checks;
    if (!condition) {
        printf("FAIL: %s: %s\n", group, name);
        failed = 1;
    }
}
#define CHECK(expr) check((expr), #expr, __func__)
#define API(name) rm_energybasic_##name
#define FN_JOIN(name, suffix) API(name##suffix)
#define FN(name, suffix) FN_JOIN(name, suffix)
#define EXACT(name, expected, ...) do { \
    x = 123; \
    CHECK(FN(name, S)(__VA_ARGS__, &x, NULL) == 0 && (double)x == (double)(expected)); \
} while (0)
#define FINITE(name, ...) do { \
    x = 123; \
    CHECK(FN(name, S)(__VA_ARGS__, &x, NULL) == 0 && isfinite(x)); \
} while (0)
#define ERROR(code, expr) do { \
    x = 123; pair[0] = 123; pair[1] = 123; \
    CHECK((expr) == (code) && x == 123 && pair[0] == 123 && pair[1] == 123); \
} while (0)

/* One macro writes all typed checks, including argument and layout checks. */
#define DEFINE_TESTS(T, S, EPS) \
static void FN(layout, S)(void) \
{ \
    CHECK(sizeof(FN(two_node, S)) == 5 * sizeof(T)); \
    CHECK(offsetof(FN(two_node, S), c_air) == 0); \
    CHECK(offsetof(FN(two_node, S), c_mass) == sizeof(T)); \
    CHECK(offsetof(FN(two_node, S), g_air_out) == 2 * sizeof(T)); \
    CHECK(offsetof(FN(two_node, S), g_air_mass) == 3 * sizeof(T)); \
    CHECK(offsetof(FN(two_node, S), g_mass_out) == 4 * sizeof(T)); \
    CHECK(sizeof(FN(fit_result, S)) == 3 * sizeof(T)); \
    CHECK(offsetof(FN(fit_result, S), c) == 0); \
    CHECK(offsetof(FN(fit_result, S), n) == sizeof(T)); \
    CHECK(offsetof(FN(fit_result, S), r_squared) == 2 * sizeof(T)); \
} \
static void FN(triangles, S)(void) \
{ \
    T x; \
    EXACT(hdd_single_triangle, 8, 5, 15, 18); \
    EXACT(cdd_single_triangle, 0, 5, 15, 18); \
    EXACT(hdd_double_triangle, 7.5, 5, 15, 7, 18); \
    EXACT(cdd_double_triangle, 0, 5, 15, 7, 18); \
    x = 123; \
    CHECK(FN(hdd_single_triangle, S)(10, 5, 18, &x, NULL) == 513 && x == 123); \
    CHECK(FN(cdd_single_triangle, S)(10, 5, 18, &x, NULL) == 513 && x == 123); \
    CHECK(FN(hdd_double_triangle, S)(10, 5, 7, 18, &x, NULL) == 513 && x == 123); \
    CHECK(FN(cdd_double_triangle, S)(10, 5, 7, 18, &x, NULL) == 513 && x == 123); \
} \
static void FN(tracers, S)(void) \
{ \
    T x; \
    const T times[] = {0, 1, 2}; \
    const T conc[] = {8, 8, 8}; \
    EXACT(ach_from_decay, 0, 1000, 1000, 0, 2); \
    EXACT(ach_from_constant_injection, 1, 2, 2, 0, 1); \
    EXACT(ach_from_decay_series, 0, times, 3, conc, 3, 0); \
    x = 123; \
    CHECK(FN(ach_from_decay_series, S)(times, 0, conc, 3, 0, &x, NULL) == 257 && x == 123); \
    CHECK(FN(ach_from_decay, S)(1000, 500, 0, 0, &x, NULL) == 1025 && x == 123); \
    CHECK(FN(ach_from_constant_injection, S)(0, 2, 0, 1, &x, NULL) == 257 && x == 123); \
} \
static void FN(hitchin, S)(void) \
{ \
    T x; \
    const T months[] = {18, 30}; \
    EXACT(hdd_monthly_hitchin, 60, 18, 18, (T)0.5, 30); \
    EXACT(cdd_monthly_hitchin, 60, 18, 18, (T)0.5, 30); \
    EXACT(degree_days_hitchin_months, 60, months, 1, 18, (T)0.5, 0); \
    x = 123; \
    CHECK(FN(degree_days_hitchin_months, S)(months, 0, 18, (T)0.5, 0, &x, NULL) == 257 && x == 123); \
    CHECK(FN(hdd_monthly_hitchin, S)(18, 18, 0, 30, &x, NULL) == 769 && x == 123); \
    CHECK(FN(cdd_monthly_hitchin, S)(18, 18, 0, 30, &x, NULL) == 769 && x == 123); \
} \
static void FN(regressions, S)(void) \
{ \
    T x; T y; T z; T w; \
    const T t[] = {5, 10, 20}; \
    const T e[] = {23, 13, 3}; \
    const T flat[] = {3, 3, 3}; \
    CHECK(FN(degree_day_regression, S)(t, 3, e, 3, 15, 0, &x, &y, &z, NULL) == 0 && x == 3 && y == 2 && z == 1); \
    CHECK(FN(variable_base_fit, S)(t, 3, flat, 3, 0, 5, 25, 40, &x, &y, &z, &w, NULL) == 0 && isfinite(x) && y == 3 && z == 0 && w == 1); \
    x = 123; y = 123; z = 123; w = 123; \
    CHECK(FN(degree_day_regression, S)(t, 0, e, 3, 15, 0, &x, &y, &z, NULL) == 257 && x == 123 && y == 123 && z == 123); \
    CHECK(FN(variable_base_fit, S)(t, 0, e, 3, 0, 5, 25, 40, &x, &y, &z, &w, NULL) == 257 && x == 123 && y == 123 && z == 123 && w == 123); \
} \
static void FN(exact, S)(void) \
{ \
    T x; \
    EXACT(hdd_mean, 8, 5, 15, 18); \
    EXACT(hdd_met_office, 4.125, 5, 20, (T)15.5); \
    EXACT(cdd_met_office, 2, 6, 26, 18); \
    EXACT(cdd_single_sine_horizontal, 5, 10, 20, 0, 5); \
    EXACT(cdd_double_sine_horizontal, 5, 10, 20, 12, 0, 5); \
    EXACT(cdd_single_sine_vertical, 0, 10, 20, 0, 5); \
    EXACT(cdd_double_sine_vertical, 0, 10, 20, 12, 0, 5); \
} \
static void FN(series_exact, S)(void) \
{ \
    T x; \
    const T days[] = {5, 15, 8, 22}; \
    const T temps[24] = {10,10,10,10,10,10,10,10,10,10,10,10, \
                        10,10,10,10,10,10,10,10,10,10,10,10}; \
    EXACT(balance_point, 18, 20, 500, 250); \
    EXACT(rc1_steady, 10, (T)0.5, 5, 10); \
    EXACT(rc1_time_constant, 5, (T)0.5, 10); \
    EXACT(degree_day_sum, 11, days, 2, 18, RM_ENERGYBASIC_KIND_HEATING, RM_ENERGYBASIC_METHOD_MEAN); \
    EXACT(hdd_hourly, 8, temps, 24, 18); \
    CHECK(FN(air_changes_per_hour, S)((T)0.05, 250, &x, NULL) == 0 && fabs((double)x - 0.72) <= (EPS)); \
} \
static void FN(finite, S)(void) \
{ \
    T x; \
    FINITE(cdd_mean, 5, 20, (T)15.5); \
    FINITE(hdd_single_sine, 5, 20, (T)15.5); \
    FINITE(cdd_single_sine, 5, 20, (T)15.5); \
    FINITE(hdd_double_sine, 5, 20, 7, (T)15.5); \
    FINITE(cdd_double_sine, 5, 20, 7, (T)15.5); \
    FINITE(hdd_monthly_erbs, -12, 1, 18, 30); \
    FINITE(cdd_monthly_erbs, -12, 1, 18, 30); \
    FINITE(degree_day_energy, 250, 3000, (T)0.9); \
    FINITE(ua_from_energy, 2e6, 3000, (T)0.9); \
} \
static void FN(flows, S)(void) \
{ \
    T x; \
    FINITE(rc1_step, (T)0.01, 2e6, 3600, 20, 5, 1500); \
    FINITE(rc1_heat_for_setpoint, (T)0.01, 2e6, 3600, 20, 5, 21); \
    FINITE(sherman_grimsrud_flow, (T)0.1, -20, 4, (T)0.05, (T)0.1); \
    FINITE(enhanced_flow, (T)0.1, (T)0.65, -20, 4, (T)0.05, (T)0.1, (T)0.6); \
    FINITE(stack_pressure, (T)1.2, (T)9.81, 3, 293, 273); \
    FINITE(wind_pressure, (T)1.2, (T)0.6, 5); \
    FINITE(power_law_flow, (T)0.1, (T)0.65, -4); \
    FINITE(leakage_area, (T)0.1, (T)0.65, 4, (T)1.2, (T)0.6); \
    FINITE(superpose_flows, (T)0.03, (T)0.04, (T)0.65, (T)-0.3); \
} \
static void FN(general, S)(void) \
{ \
    T x; T pair[2]; \
    const T state[] = {20, 19}; const T dp[] = {10, 20, 30, 50}; \
    const T q[] = {(T)0.4, (T)0.62, (T)0.8, (T)1.1}; \
    const T temps[] = {10, 12, 18, 20}; \
    const FN(two_node, S) net = {1e6, 2e7, 100, 500, 20}; \
    FN(fit_result, S) fit; \
    FINITE(cdd_hourly, temps, 4, 15); \
    CHECK(FN(two_node_steady, S)(&net, 5, 1000, 200, pair, NULL) == 0 && isfinite(pair[0]) && isfinite(pair[1])); \
    CHECK(FN(two_node_time_constants, S)(&net, pair, NULL) == 0 && isfinite(pair[0]) && isfinite(pair[1])); \
    CHECK(FN(two_node_step, S)(&net, 3600, state, 5, 1000, 200, pair, NULL) == 0 && isfinite(pair[0]) && isfinite(pair[1])); \
    CHECK(FN(power_law_fit, S)(dp, 4, q, 4, &fit, NULL) == 0 && isfinite(fit.c) && isfinite(fit.n) && isfinite(fit.r_squared)); \
} \
static void FN(errors, S)(void) \
{ \
    T x; T pair[2]; \
    FN(two_node, S) net = {0, 2e7, 100, 500, 20}; \
    ERROR(513, FN(hdd_mean, S)(10, 5, 18, &x, NULL)); \
    ERROR(1025, FN(cdd_single_sine_vertical, S)(5, 15, 10, 10, &x, NULL)); \
    ERROR(1281, FN(cdd_double_sine_horizontal, S)(5, 15, 8, 10, 10, &x, NULL)); \
    ERROR(513, FN(enhanced_flow, S)((T)0.1, (T)1.5, -20, 4, (T)0.05, (T)0.1, (T)0.6, &x, NULL)); \
    ERROR(257, FN(two_node_steady, S)(&net, 5, 1000, 200, pair, NULL)); \
    net.c_air = 1e6; net.g_air_out = 0; net.g_air_mass = 0; net.g_mass_out = 0; \
    ERROR(2, FN(two_node_time_constants, S)(&net, pair, NULL)); \
} \
static void FN(part3, S)(void) \
{ \
    T x; \
    T out[2] = {0, 0}; T states[2][2]; \
    const T leaks[6] = {0, (T)0.02, (T)0.5, 4, (T)0.02, (T)0.5}; \
    const T ambient[2] = {5, 6}; const T heat[2] = {1000, 900}; \
    const T state[2] = {20, 19}; \
    const FN(two_node, S) net = {1e6, 2e7, 100, 500, 20}; \
    FINITE(wind_speed_power_law, 5, 10, 20, (T)0.2); \
    FINITE(wind_speed_log_law, 5, 10, 20, (T)0.1); \
    FINITE(wind_speed_site, 5, 10, (T)0.2, 300, 20, (T)0.3, 400); \
    FINITE(wind_pressure_at_height, (T)1.2, (T)0.6, 5, 10, 20, (T)0.2); \
    FINITE(neutral_level, leaks, 2, (T)1.2, (T)9.81, 300, 280); \
    FINITE(stack_flows, leaks, 2, (T)1.2, (T)9.81, 300, 280, out, 2); \
    CHECK(FN(rc1_simulate, S)((T)0.01, 2e6, 3600, 20, ambient, 2, heat, 2, out, 2, NULL) == 0); \
    CHECK(FN(rc1_heat_for_setpoints, S)((T)0.01, 2e6, 3600, 20, ambient, 2, heat, 2, out, 2, NULL) == 0); \
    CHECK(FN(two_node_simulate, S)(&net, 3600, state, ambient, 2, heat, 2, heat, 2, states[0], 2, NULL) == 0); \
    out[0] = 0; out[1] = 0; \
    CHECK(FN(temperature_bins, S)(ambient, 2, 0, 10, out, 2, NULL) == 0 && out[0] == 2 && out[1] == 0); \
    FINITE(degree_days_from_bins, ambient, 2, heat, 2, 18, 0); \
    FINITE(bin_energy, ambient, 2, heat, 2, 100, 18, (T)0.8); \
} \
static void FN(appended, S)(void) \
{ \
    T x; \
    FN(part3, S)(); \
    const T a[3] = {0, 5, 10}; \
    const T b[3] = {45, 35, 25}; \
    T r3[3]; \
    T r4[4]; \
    const T times[3] = {0, 1, 2}; \
    const T conc[3] = {8, 4, 2}; \
    const T months[2] = {18, 30}; \
    FINITE(hdd_single_triangle, 0, 20, 10); \
    FINITE(cdd_single_triangle, 0, 20, 10); \
    FINITE(hdd_double_triangle, 0, 20, 0, 10); \
    FINITE(cdd_double_triangle, 0, 20, 0, 10); \
    FINITE(ach_from_decay, 8, 4, 0, 1); \
    FINITE(ach_from_constant_injection, 2, 5, 1, 100); \
    FINITE(hdd_monthly_hitchin, 18, 18, 0.5, 30); \
    FINITE(cdd_monthly_hitchin, 18, 18, 0.5, 30); \
      CHECK(FN(degree_day_regression, S)(a, 3, b, 3, 20, 0, &r3[0], &r3[1], &r3[2], NULL) == 0); \
      CHECK(FN(variable_base_fit, S)(a, 3, b, 3, 0, 10, 20, 10, &r4[0], &r4[1], &r4[2], &r4[3], NULL) == 0); \
      CHECK(FN(ach_from_decay_series, S)(times, 3, conc, 3, 0, &x, NULL) == 0); \
      CHECK(FN(degree_days_hitchin_months, S)(months, 1, 18, 0.5, 0, &x, NULL) == 0); \
} \
static void FN(remaining, S)(void) \
{ \
    T x; T out[2] = {0, 0}; T pair[2]; \
    const T dh = sizeof(T) == sizeof(float) ? (T)0x1p-23 : (T)0x1p-52; \
    const T leaks[] = {1 - dh, 1, 1, 1 + dh, 1, 1}; \
    const T t[] = {10, 10}; const T q[] = {0, 0}; const T hours[] = {24, 24}; \
    const FN(two_node, S) net = {1, 1, 1, 0, 1}; \
    EXACT(wind_speed_power_law, 5, 5, 10, 10, (T)0.2); \
    EXACT(wind_speed_log_law, 5, 5, 10, 10, (T)0.1); \
    EXACT(wind_speed_site, 5, 5, 10, 0, 300, 10, 0, 300); \
    EXACT(wind_pressure_at_height, 25, 2, 1, 5, 10, 10, 0); \
    EXACT(neutral_level, 1, leaks, 2, 1, 1, 2, 1); \
    EXACT(degree_days_from_bins, 16, t, 2, hours, 2, 18, 0); \
    EXACT(bin_energy, 1536, t, 2, hours, 2, 2, 18, (T)0.5); \
    CHECK(FN(stack_flows, S)(leaks, 2, 1, 1, 2, 1, out, 2, &x, NULL) == 0 && x == dh / 2 && out[0] == -dh / 2 && out[1] == dh / 2); \
    CHECK(FN(rc1_simulate, S)(1, 10, 0, 20, t, 2, q, 2, out, 2, NULL) == 0 && out[0] == 20 && out[1] == 20); \
    CHECK(FN(rc1_heat_for_setpoints, S)(1, 10, 1, 10, t, 2, t, 2, out, 2, NULL) == 0 && out[0] == 0 && out[1] == 0); \
    CHECK(FN(two_node_simulate, S)(&net, 0, t, t, 1, q, 1, q, 1, pair, 1, NULL) == 0 && pair[0] == 10 && pair[1] == 10); \
    out[0] = 0; out[1] = 0; \
    CHECK(FN(temperature_bins, S)(t, 2, 0, 10, out, 2, NULL) == 0 && out[0] == 0 && out[1] == 2); \
    CHECK(FN(wind_speed_power_law, S)(-1, 10, 10, 0, &x, NULL) == 257); \
    CHECK(FN(wind_speed_log_law, S)(-1, 10, 10, 1, &x, NULL) == 257); \
    CHECK(FN(wind_speed_site, S)(-1, 10, 0, 300, 10, 0, 300, &x, NULL) == 257); \
    CHECK(FN(wind_pressure_at_height, S)(0, 1, 5, 10, 10, 0, &x, NULL) == 257); \
    CHECK(FN(neutral_level, S)(leaks, 0, 1, 1, 280, 280, &x, NULL) == 257); \
    CHECK(FN(stack_flows, S)(leaks, 0, 1, 1, 280, 280, out, 2, &x, NULL) == 257); \
    CHECK(FN(rc1_simulate, S)(0, 10, 1, 10, t, 2, q, 2, out, 2, NULL) == 257); \
    CHECK(FN(rc1_heat_for_setpoints, S)(0, 10, 1, 10, t, 2, t, 2, out, 2, NULL) == 257); \
    CHECK(FN(two_node_simulate, S)(&net, -1, t, t, 1, q, 1, q, 1, pair, 1, NULL) == 513); \
    CHECK(FN(temperature_bins, S)(t, 0, 0, 10, out, 2, NULL) == 257); \
    CHECK(FN(degree_days_from_bins, S)(t, 0, hours, 2, 18, 0, &x, NULL) == 257); \
    CHECK(FN(bin_energy, S)(t, 0, hours, 2, 2, 18, 1, &x, NULL) == 257); \
} \
static void FN(buffer_errors, S)(void) \
{ \
    T x; T pair[2]; \
    const FN(two_node, S) net = {1e6, 2e7, 100, 500, 20}; \
    FN(fit_result, S) fit = {123, 123, 123}; \
    const T dp[] = {10, 20, 30}; const T q[] = {(T)0.4, (T)0.62}; \
    const T days[] = {5, 15}; const T bad_day[] = {15, 5}; \
    CHECK(FN(power_law_fit, S)(dp, 3, q, 2, &fit, NULL) == 769 && fit.c == 123 && fit.n == 123 && fit.r_squared == 123); \
    ERROR(1025, FN(degree_day_sum, S)(days, 1, 18, 2, 0, &x, NULL)); \
    ERROR(1281, FN(degree_day_sum, S)(days, 1, 18, 0, 3, &x, NULL)); \
    ERROR(257, FN(degree_day_sum, S)(bad_day, 1, 18, 0, 0, &x, NULL)); \
    ERROR(1027, FN(hdd_mean, S)(5, 15, 18, NULL, NULL)); \
    ERROR(259, FN(two_node_steady, S)(NULL, 5, 1000, 200, pair, NULL)); \
    ERROR(771, FN(two_node_step, S)(&net, 1, NULL, 5, 1000, 200, pair, NULL)); \
    ERROR(259, FN(hdd_hourly, S)(NULL, 0, 18, &x, NULL)); \
}

/* The helper macros use the same suffix as each outer expansion. */
#define S
DEFINE_TESTS(double, , 1e-15)
#undef S
#define S _f32
DEFINE_TESTS(float, _f32, 1e-6)
#undef S

static void metadata(void)
{
    const char *names[] = {"ok", "invalid_input", "no_value", "null_pointer", "panic", "unknown_error"};
    int32_t i;
    CHECK(rm_energybasic_error_kind(1027) == 3);
    for (i = 0; i < 6; ++i) {
        CHECK(strcmp(rm_energybasic_error_kind_name(i), names[i]) == 0);
    }
    CHECK(strcmp(rm_energybasic_error_kind_name(1027), "null_pointer") == 0);
    CHECK(strcmp(rm_energybasic_error_kind_name(99), "unknown") == 0);
    CHECK(rm_energybasic_version()[0] != '\0');
}

static void details(void)
{
    rm_energybasic_error_detail detail;
    const unsigned char *bytes = (const unsigned char *)&detail;
    size_t i;
    int cleared = 1;
    double x = 123;
    double pair[2] = {123, 123};
    CHECK(sizeof(detail) == 208);
    CHECK(offsetof(rm_energybasic_error_detail, code) == 0);
    CHECK(offsetof(rm_energybasic_error_detail, set) == 4);
    CHECK(offsetof(rm_energybasic_error_detail, expected) == 8);
    CHECK(offsetof(rm_energybasic_error_detail, found) == 16);
    CHECK(offsetof(rm_energybasic_error_detail, index) == 24);
    CHECK(offsetof(rm_energybasic_error_detail, expected_value) == 32);
    CHECK(offsetof(rm_energybasic_error_detail, found_value) == 40);
    CHECK(offsetof(rm_energybasic_error_detail, field) == 48);
    CHECK(offsetof(rm_energybasic_error_detail, reason) == 80);
    CHECK(RM_ENERGYBASIC_DETAIL_INDEX == 4);
    memset(&detail, 0x5A, sizeof(detail));
    CHECK(rm_energybasic_hdd_mean(10, 5, 18, &x, &detail) == 513);
    CHECK(detail.code == 513 && strcmp(detail.field, "t_max") == 0 && detail.reason[0] != '\0' && detail.set == 0);
    CHECK(rm_energybasic_two_node_steady(NULL, 5, 1000, 200, pair, &detail) == 259);
    CHECK(detail.code == 259 && strcmp(detail.field, "net") == 0);
    CHECK(rm_energybasic_hdd_mean(5, 15, 18, &x, &detail) == 0);
    for (i = 0; i < sizeof(detail); ++i) {
        if (bytes[i] != 0) { cleared = 0; }
    }
    CHECK(cleared);
}

int main(void)
{
    rm_energybasic_remaining(); rm_energybasic_remaining_f32();
    rm_energybasic_layout(); rm_energybasic_layout_f32();
    rm_energybasic_exact(); rm_energybasic_exact_f32();
    rm_energybasic_finite(); rm_energybasic_finite_f32();
    rm_energybasic_errors(); rm_energybasic_errors_f32();
    rm_energybasic_series_exact(); rm_energybasic_series_exact_f32();
    rm_energybasic_flows(); rm_energybasic_flows_f32();
    rm_energybasic_general(); rm_energybasic_general_f32();
    rm_energybasic_buffer_errors(); rm_energybasic_buffer_errors_f32();
    rm_energybasic_triangles(); rm_energybasic_triangles_f32();
    rm_energybasic_tracers(); rm_energybasic_tracers_f32();
    rm_energybasic_hitchin(); rm_energybasic_hitchin_f32();
    rm_energybasic_regressions(); rm_energybasic_regressions_f32();
    rm_energybasic_appended(); rm_energybasic_appended_f32();
    metadata(); details();
    printf("%u checks\n", checks);
    return failed;
}
