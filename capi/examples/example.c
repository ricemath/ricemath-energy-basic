#include "ricemath_energybasic.h"
#include <inttypes.h>
#include <stdio.h>

static void print_error(int32_t code, const rm_energybasic_error_detail *detail)
{
    printf("error code=%" PRId32 " kind=%" PRId32 " name=%s",
           code, rm_energybasic_error_kind(code), rm_energybasic_error_kind_name(code));
    if (code / 256 != 0) { printf(" position=%" PRId32, code / 256 - 1); }
    printf(" field=%s reason=%s\n", detail->field, detail->reason);
}

int main(void)
{
    double value = 0;
    float single = 0;
    double pair[2] = {0, 0};
    const double days[] = {5, 15, 8, 22, 12, 30};
    const double dp[] = {10, 20, 30, 50};
    const double q[] = {0.4, 0.62, 0.8, 1.1};
    const double state[] = {20, 19};
    rm_energybasic_two_node net = {1e6, 2e7, 100, 500, 20};
    rm_energybasic_fit_result fit;
    rm_energybasic_error_detail detail;
    int32_t code;

    if (rm_energybasic_hdd_met_office(5, 20, 15.5, &value, NULL) != 0) { return 1; }
    printf("hdd_met_office %.17g\n", value);
    if (rm_energybasic_hdd_single_sine(5, 20, 15.5, &value, NULL) != 0) { return 1; }
    printf("hdd_single_sine %.17g\n", value);
    if (rm_energybasic_degree_day_sum(days, 3, 15.5, RM_ENERGYBASIC_KIND_HEATING,
        RM_ENERGYBASIC_METHOD_SINGLE_SINE, &value, NULL) != 0) { return 1; }
    printf("degree_day_sum %.17g\n", value);
    if (rm_energybasic_balance_point(20, 500, 250, &value, NULL) != 0) { return 1; }
    printf("balance_point %.17g\n", value);
    if (rm_energybasic_enhanced_flow(0.1, 0.65, -20, 4, 0.05, 0.1, 0.6,
        &value, NULL) != 0) { return 1; }
    printf("enhanced_flow %.17g\n", value);
    if (rm_energybasic_power_law_fit(dp, 4, q, 4, &fit, NULL) != 0) { return 1; }
    printf("power_law_fit %.17g %.17g %.17g\n", fit.c, fit.n, fit.r_squared);
    if (rm_energybasic_rc1_step(0.01, 2e6, 3600, 20, 5, 1500, &value, NULL) != 0) { return 1; }
    printf("rc1_step %.17g\n", value);
    if (rm_energybasic_two_node_step(&net, 3600, state, 5, 1000, 200, pair, NULL) != 0) { return 1; }
    printf("two_node_step %.17g %.17g\n", pair[0], pair[1]);
    if (rm_energybasic_hdd_single_sine_f32(5, 20, 15.5f, &single, NULL) != 0) { return 1; }
    printf("hdd_single_sine_f32 %.9g\n", (double)single);
    code = rm_energybasic_hdd_mean(10, 5, 18, &value, &detail);
    print_error(code, &detail);
    net.c_air = 0;
    code = rm_energybasic_two_node_steady(&net, 5, 1000, 200, pair, &detail);
    print_error(code, &detail);
    return 0;
}
