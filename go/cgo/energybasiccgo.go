//go:build cgo

package energybasiccgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_energy_basic_capi.a -ldl -lpthread -lm
#include "ricemath_energybasic.h"

// Each scalar shape is dispatched inside C to keep one cgo transition per call.
enum {
op_hdd_mean, op_cdd_mean, op_hdd_met_office, op_cdd_met_office, op_hdd_single_sine, op_cdd_single_sine, op_hdd_double_sine, op_cdd_double_sine, op_cdd_single_sine_horizontal, op_cdd_single_sine_vertical, op_cdd_double_sine_horizontal, op_cdd_double_sine_vertical, op_hdd_monthly_erbs, op_cdd_monthly_erbs, op_balance_point, op_degree_day_energy, op_ua_from_energy, op_rc1_time_constant, op_rc1_steady, op_rc1_step, op_rc1_heat_for_setpoint, op_sherman_grimsrud_flow, op_enhanced_flow, op_air_changes_per_hour, op_stack_pressure, op_wind_pressure, op_power_law_flow, op_leakage_area, op_superpose_flows, op_hdd_hourly, op_cdd_hourly, op_degree_day_sum, op_power_law_fit, op_two_node_steady, op_two_node_time_constants, op_two_node_step
};
#define SCALAR_CASES(S) \
 case op_hdd_mean: return rm_energybasic_hdd_mean##S(a[0], a[1], a[2], out, detail); \
 case op_cdd_mean: return rm_energybasic_cdd_mean##S(a[0], a[1], a[2], out, detail); \
 case op_hdd_met_office: return rm_energybasic_hdd_met_office##S(a[0], a[1], a[2], out, detail); \
 case op_cdd_met_office: return rm_energybasic_cdd_met_office##S(a[0], a[1], a[2], out, detail); \
 case op_hdd_single_sine: return rm_energybasic_hdd_single_sine##S(a[0], a[1], a[2], out, detail); \
 case op_cdd_single_sine: return rm_energybasic_cdd_single_sine##S(a[0], a[1], a[2], out, detail); \
 case op_hdd_double_sine: return rm_energybasic_hdd_double_sine##S(a[0], a[1], a[2], a[3], out, detail); \
 case op_cdd_double_sine: return rm_energybasic_cdd_double_sine##S(a[0], a[1], a[2], a[3], out, detail); \
 case op_cdd_single_sine_horizontal: return rm_energybasic_cdd_single_sine_horizontal##S(a[0], a[1], a[2], a[3], out, detail); \
 case op_cdd_single_sine_vertical: return rm_energybasic_cdd_single_sine_vertical##S(a[0], a[1], a[2], a[3], out, detail); \
 case op_cdd_double_sine_horizontal: return rm_energybasic_cdd_double_sine_horizontal##S(a[0], a[1], a[2], a[3], a[4], out, detail); \
 case op_cdd_double_sine_vertical: return rm_energybasic_cdd_double_sine_vertical##S(a[0], a[1], a[2], a[3], a[4], out, detail); \
 case op_hdd_monthly_erbs: return rm_energybasic_hdd_monthly_erbs##S(a[0], a[1], a[2], a[3], out, detail); \
 case op_cdd_monthly_erbs: return rm_energybasic_cdd_monthly_erbs##S(a[0], a[1], a[2], a[3], out, detail); \
 case op_balance_point: return rm_energybasic_balance_point##S(a[0], a[1], a[2], out, detail); \
 case op_degree_day_energy: return rm_energybasic_degree_day_energy##S(a[0], a[1], a[2], out, detail); \
 case op_ua_from_energy: return rm_energybasic_ua_from_energy##S(a[0], a[1], a[2], out, detail); \
 case op_rc1_time_constant: return rm_energybasic_rc1_time_constant##S(a[0], a[1], out, detail); \
 case op_rc1_steady: return rm_energybasic_rc1_steady##S(a[0], a[1], a[2], out, detail); \
 case op_rc1_step: return rm_energybasic_rc1_step##S(a[0], a[1], a[2], a[3], a[4], a[5], out, detail); \
 case op_rc1_heat_for_setpoint: return rm_energybasic_rc1_heat_for_setpoint##S(a[0], a[1], a[2], a[3], a[4], a[5], out, detail); \
 case op_sherman_grimsrud_flow: return rm_energybasic_sherman_grimsrud_flow##S(a[0], a[1], a[2], a[3], a[4], out, detail); \
 case op_enhanced_flow: return rm_energybasic_enhanced_flow##S(a[0], a[1], a[2], a[3], a[4], a[5], a[6], out, detail); \
 case op_air_changes_per_hour: return rm_energybasic_air_changes_per_hour##S(a[0], a[1], out, detail); \
 case op_stack_pressure: return rm_energybasic_stack_pressure##S(a[0], a[1], a[2], a[3], a[4], out, detail); \
 case op_wind_pressure: return rm_energybasic_wind_pressure##S(a[0], a[1], a[2], out, detail); \
 case op_power_law_flow: return rm_energybasic_power_law_flow##S(a[0], a[1], a[2], out, detail); \
 case op_leakage_area: return rm_energybasic_leakage_area##S(a[0], a[1], a[2], a[3], a[4], out, detail); \
 case op_superpose_flows: return rm_energybasic_superpose_flows##S(a[0], a[1], a[2], a[3], out, detail); \
 case op_hdd_hourly: return rm_energybasic_hdd_hourly##S(x, nx, a[0], out, detail); \
 case op_cdd_hourly: return rm_energybasic_cdd_hourly##S(x, nx, a[0], out, detail); \
 case op_degree_day_sum: return rm_energybasic_degree_day_sum##S(x, nx/2, a[0], (int32_t)a[1], (int32_t)a[2], out, detail); \
 case op_power_law_fit: { rm_energybasic_fit_result##S fit = {0}; \
  int32_t code = rm_energybasic_power_law_fit##S(x, nx, y, ny, &fit, detail); \
  if (!code) { out[0] = fit.c; out[1] = fit.n; out[2] = fit.r_squared; } return code; } \
 case op_two_node_steady: return rm_energybasic_two_node_steady##S(&net, a[5], a[6], a[7], out, detail); \
 case op_two_node_time_constants: return rm_energybasic_two_node_time_constants##S(&net, out, detail); \
 case op_two_node_step: return rm_energybasic_two_node_step##S(&net, a[5], a+6, a[8], a[9], a[10], out, detail);
#define SCALAR(NAME, REAL, SUFFIX) \
static int32_t NAME(int op, const REAL *a, const REAL *x, size_t nx, const REAL *y, size_t ny, REAL *out, rm_energybasic_error_detail *detail) { \
 rm_energybasic_two_node##SUFFIX net = {a[0], a[1], a[2], a[3], a[4]}; \
 switch (op) { SCALAR_CASES(SUFFIX) default: return RM_ENERGYBASIC_UNKNOWN_ERROR; } \
}
SCALAR(scalar64, double, )
SCALAR(scalar32, float, _f32)
*/
import "C"

import (
	"fmt"

	energybasic "github.com/ricemath/ricemath-energy-basic-rust/go"
)

// status reads only this call's caller-owned detail, never thread-local state.
func status(code C.int32_t, d *C.rm_energybasic_error_detail) error {
	if code == C.RM_ENERGYBASIC_OK {
		return nil
	}
	reason := C.GoString(&d.reason[0])
	switch C.rm_energybasic_error_kind(code) {
	case C.RM_ENERGYBASIC_INVALID_INPUT:
		return &energybasic.InvalidInputError{Name: C.GoString(&d.field[0]), Reason: reason}
	case C.RM_ENERGYBASIC_NO_VALUE:
		return &energybasic.NoValueError{Reason: reason}
	default:
		return fmt.Errorf("energybasic cgo: status %s (%d): %s", C.GoString(C.rm_energybasic_error_kind_name(code)), int32(code), reason)
	}
}

// call copies all inputs into pointer-free C-compatible buffers for one transition.
func call[T energybasic.Float](op C.int, args, x, y []T) ([3]T, error) {
	var detail C.rm_energybasic_error_detail
	var result [3]T
	var zero T
	if _, f32 := any(zero).(float32); f32 {
		var a [11]C.float
		for i, v := range args {
			a[i] = C.float(v)
		}
		bx, by := buffer[T, C.float](x), buffer[T, C.float](y)
		var out [3]C.float
		code := C.scalar32(op, &a[0], &bx[0], C.size_t(len(x)), &by[0], C.size_t(len(y)), &out[0], &detail)
		for i, v := range out {
			result[i] = T(v)
		}
		return result, status(code, &detail)
	}
	var a [11]C.double
	for i, v := range args {
		a[i] = C.double(v)
	}
	bx, by := buffer[T, C.double](x), buffer[T, C.double](y)
	var out [3]C.double
	code := C.scalar64(op, &a[0], &bx[0], C.size_t(len(x)), &by[0], C.size_t(len(y)), &out[0], &detail)
	for i, v := range out {
		result[i] = T(v)
	}
	return result, status(code, &detail)
}

func scalar[T energybasic.Float](op C.int, args ...T) (T, error) {
	out, err := call(op, args, nil, nil)
	return out[0], err
}

// HddMean calls the Rust hdd_mean calculation in float64.
func HddMean(lo, hi, base float64) (float64, error) {
	return scalar(C.op_hdd_mean, lo, hi, base)
}

// HddMeanF32 calls the Rust hdd_mean calculation in float32.
func HddMeanF32(lo, hi, base float32) (float32, error) {
	return scalar(C.op_hdd_mean, lo, hi, base)
}

// CddMean calls the Rust cdd_mean calculation in float64.
func CddMean(lo, hi, base float64) (float64, error) {
	return scalar(C.op_cdd_mean, lo, hi, base)
}

// CddMeanF32 calls the Rust cdd_mean calculation in float32.
func CddMeanF32(lo, hi, base float32) (float32, error) {
	return scalar(C.op_cdd_mean, lo, hi, base)
}

// HddMetOffice calls the Rust hdd_met_office calculation in float64.
func HddMetOffice(lo, hi, base float64) (float64, error) {
	return scalar(C.op_hdd_met_office, lo, hi, base)
}

// HddMetOfficeF32 calls the Rust hdd_met_office calculation in float32.
func HddMetOfficeF32(lo, hi, base float32) (float32, error) {
	return scalar(C.op_hdd_met_office, lo, hi, base)
}

// CddMetOffice calls the Rust cdd_met_office calculation in float64.
func CddMetOffice(lo, hi, base float64) (float64, error) {
	return scalar(C.op_cdd_met_office, lo, hi, base)
}

// CddMetOfficeF32 calls the Rust cdd_met_office calculation in float32.
func CddMetOfficeF32(lo, hi, base float32) (float32, error) {
	return scalar(C.op_cdd_met_office, lo, hi, base)
}

// HddSingleSine calls the Rust hdd_single_sine calculation in float64.
func HddSingleSine(lo, hi, base float64) (float64, error) {
	return scalar(C.op_hdd_single_sine, lo, hi, base)
}

// HddSingleSineF32 calls the Rust hdd_single_sine calculation in float32.
func HddSingleSineF32(lo, hi, base float32) (float32, error) {
	return scalar(C.op_hdd_single_sine, lo, hi, base)
}

// CddSingleSine calls the Rust cdd_single_sine calculation in float64.
func CddSingleSine(lo, hi, base float64) (float64, error) {
	return scalar(C.op_cdd_single_sine, lo, hi, base)
}

// CddSingleSineF32 calls the Rust cdd_single_sine calculation in float32.
func CddSingleSineF32(lo, hi, base float32) (float32, error) {
	return scalar(C.op_cdd_single_sine, lo, hi, base)
}

// HddDoubleSine calls the Rust hdd_double_sine calculation in float64.
func HddDoubleSine(lo, hi, next, base float64) (float64, error) {
	return scalar(C.op_hdd_double_sine, lo, hi, next, base)
}

// HddDoubleSineF32 calls the Rust hdd_double_sine calculation in float32.
func HddDoubleSineF32(lo, hi, next, base float32) (float32, error) {
	return scalar(C.op_hdd_double_sine, lo, hi, next, base)
}

// CddDoubleSine calls the Rust cdd_double_sine calculation in float64.
func CddDoubleSine(lo, hi, next, base float64) (float64, error) {
	return scalar(C.op_cdd_double_sine, lo, hi, next, base)
}

// CddDoubleSineF32 calls the Rust cdd_double_sine calculation in float32.
func CddDoubleSineF32(lo, hi, next, base float32) (float32, error) {
	return scalar(C.op_cdd_double_sine, lo, hi, next, base)
}

// CddSingleSineHorizontal calls the Rust cdd_single_sine_horizontal calculation in float64.
func CddSingleSineHorizontal(lo, hi, base, upper float64) (float64, error) {
	return scalar(C.op_cdd_single_sine_horizontal, lo, hi, base, upper)
}

// CddSingleSineHorizontalF32 calls the Rust cdd_single_sine_horizontal calculation in float32.
func CddSingleSineHorizontalF32(lo, hi, base, upper float32) (float32, error) {
	return scalar(C.op_cdd_single_sine_horizontal, lo, hi, base, upper)
}

// CddSingleSineVertical calls the Rust cdd_single_sine_vertical calculation in float64.
func CddSingleSineVertical(lo, hi, base, upper float64) (float64, error) {
	return scalar(C.op_cdd_single_sine_vertical, lo, hi, base, upper)
}

// CddSingleSineVerticalF32 calls the Rust cdd_single_sine_vertical calculation in float32.
func CddSingleSineVerticalF32(lo, hi, base, upper float32) (float32, error) {
	return scalar(C.op_cdd_single_sine_vertical, lo, hi, base, upper)
}

// CddDoubleSineHorizontal calls the Rust cdd_double_sine_horizontal calculation in float64.
func CddDoubleSineHorizontal(lo, hi, next, base, upper float64) (float64, error) {
	return scalar(C.op_cdd_double_sine_horizontal, lo, hi, next, base, upper)
}

// CddDoubleSineHorizontalF32 calls the Rust cdd_double_sine_horizontal calculation in float32.
func CddDoubleSineHorizontalF32(lo, hi, next, base, upper float32) (float32, error) {
	return scalar(C.op_cdd_double_sine_horizontal, lo, hi, next, base, upper)
}

// CddDoubleSineVertical calls the Rust cdd_double_sine_vertical calculation in float64.
func CddDoubleSineVertical(lo, hi, next, base, upper float64) (float64, error) {
	return scalar(C.op_cdd_double_sine_vertical, lo, hi, next, base, upper)
}

// CddDoubleSineVerticalF32 calls the Rust cdd_double_sine_vertical calculation in float32.
func CddDoubleSineVerticalF32(lo, hi, next, base, upper float32) (float32, error) {
	return scalar(C.op_cdd_double_sine_vertical, lo, hi, next, base, upper)
}

// HddMonthlyErbs calls the Rust hdd_monthly_erbs calculation in float64.
func HddMonthlyErbs(tMean, sigma, base, days float64) (float64, error) {
	return scalar(C.op_hdd_monthly_erbs, tMean, sigma, base, days)
}

// HddMonthlyErbsF32 calls the Rust hdd_monthly_erbs calculation in float32.
func HddMonthlyErbsF32(tMean, sigma, base, days float32) (float32, error) {
	return scalar(C.op_hdd_monthly_erbs, tMean, sigma, base, days)
}

// CddMonthlyErbs calls the Rust cdd_monthly_erbs calculation in float64.
func CddMonthlyErbs(tMean, sigma, base, days float64) (float64, error) {
	return scalar(C.op_cdd_monthly_erbs, tMean, sigma, base, days)
}

// CddMonthlyErbsF32 calls the Rust cdd_monthly_erbs calculation in float32.
func CddMonthlyErbsF32(tMean, sigma, base, days float32) (float32, error) {
	return scalar(C.op_cdd_monthly_erbs, tMean, sigma, base, days)
}

// BalancePoint calls the Rust balance_point calculation in float64.
func BalancePoint(tSet, gains, ua float64) (float64, error) {
	return scalar(C.op_balance_point, tSet, gains, ua)
}

// BalancePointF32 calls the Rust balance_point calculation in float32.
func BalancePointF32(tSet, gains, ua float32) (float32, error) {
	return scalar(C.op_balance_point, tSet, gains, ua)
}

// DegreeDayEnergy calls the Rust degree_day_energy calculation in float64.
func DegreeDayEnergy(ua, degreeDays, efficiency float64) (float64, error) {
	return scalar(C.op_degree_day_energy, ua, degreeDays, efficiency)
}

// DegreeDayEnergyF32 calls the Rust degree_day_energy calculation in float32.
func DegreeDayEnergyF32(ua, degreeDays, efficiency float32) (float32, error) {
	return scalar(C.op_degree_day_energy, ua, degreeDays, efficiency)
}

// UaFromEnergy calls the Rust ua_from_energy calculation in float64.
func UaFromEnergy(energy, degreeDays, efficiency float64) (float64, error) {
	return scalar(C.op_ua_from_energy, energy, degreeDays, efficiency)
}

// UaFromEnergyF32 calls the Rust ua_from_energy calculation in float32.
func UaFromEnergyF32(energy, degreeDays, efficiency float32) (float32, error) {
	return scalar(C.op_ua_from_energy, energy, degreeDays, efficiency)
}

// Rc1TimeConstant calls the Rust rc1_time_constant calculation in float64.
func Rc1TimeConstant(r, c float64) (float64, error) { return scalar(C.op_rc1_time_constant, r, c) }

// Rc1TimeConstantF32 calls the Rust rc1_time_constant calculation in float32.
func Rc1TimeConstantF32(r, c float32) (float32, error) { return scalar(C.op_rc1_time_constant, r, c) }

// Rc1Steady calls the Rust rc1_steady calculation in float64.
func Rc1Steady(r, tOut, q float64) (float64, error) { return scalar(C.op_rc1_steady, r, tOut, q) }

// Rc1SteadyF32 calls the Rust rc1_steady calculation in float32.
func Rc1SteadyF32(r, tOut, q float32) (float32, error) { return scalar(C.op_rc1_steady, r, tOut, q) }

// Rc1Step calls the Rust rc1_step calculation in float64.
func Rc1Step(r, c, dt, t0, tOut, q float64) (float64, error) {
	return scalar(C.op_rc1_step, r, c, dt, t0, tOut, q)
}

// Rc1StepF32 calls the Rust rc1_step calculation in float32.
func Rc1StepF32(r, c, dt, t0, tOut, q float32) (float32, error) {
	return scalar(C.op_rc1_step, r, c, dt, t0, tOut, q)
}

// Rc1HeatForSetpoint calls the Rust rc1_heat_for_setpoint calculation in float64.
func Rc1HeatForSetpoint(r, c, dt, t0, tOut, tSet float64) (float64, error) {
	return scalar(C.op_rc1_heat_for_setpoint, r, c, dt, t0, tOut, tSet)
}

// Rc1HeatForSetpointF32 calls the Rust rc1_heat_for_setpoint calculation in float32.
func Rc1HeatForSetpointF32(r, c, dt, t0, tOut, tSet float32) (float32, error) {
	return scalar(C.op_rc1_heat_for_setpoint, r, c, dt, t0, tOut, tSet)
}

// ShermanGrimsrudFlow calls the Rust sherman_grimsrud_flow calculation in float64.
func ShermanGrimsrudFlow(ela, dt, wind, cStack, cWind float64) (float64, error) {
	return scalar(C.op_sherman_grimsrud_flow, ela, dt, wind, cStack, cWind)
}

// ShermanGrimsrudFlowF32 calls the Rust sherman_grimsrud_flow calculation in float32.
func ShermanGrimsrudFlowF32(ela, dt, wind, cStack, cWind float32) (float32, error) {
	return scalar(C.op_sherman_grimsrud_flow, ela, dt, wind, cStack, cWind)
}

// EnhancedFlow calls the Rust enhanced_flow calculation in float64.
func EnhancedFlow(c, n, dt, wind, cStack, cWind, shelter float64) (float64, error) {
	return scalar(C.op_enhanced_flow, c, n, dt, wind, cStack, cWind, shelter)
}

// EnhancedFlowF32 calls the Rust enhanced_flow calculation in float32.
func EnhancedFlowF32(c, n, dt, wind, cStack, cWind, shelter float32) (float32, error) {
	return scalar(C.op_enhanced_flow, c, n, dt, wind, cStack, cWind, shelter)
}

// AirChangesPerHour calls the Rust air_changes_per_hour calculation in float64.
func AirChangesPerHour(flow, volume float64) (float64, error) {
	return scalar(C.op_air_changes_per_hour, flow, volume)
}

// AirChangesPerHourF32 calls the Rust air_changes_per_hour calculation in float32.
func AirChangesPerHourF32(flow, volume float32) (float32, error) {
	return scalar(C.op_air_changes_per_hour, flow, volume)
}

// StackPressure calls the Rust stack_pressure calculation in float64.
func StackPressure(rhoOut, g, height, tIn, tOut float64) (float64, error) {
	return scalar(C.op_stack_pressure, rhoOut, g, height, tIn, tOut)
}

// StackPressureF32 calls the Rust stack_pressure calculation in float32.
func StackPressureF32(rhoOut, g, height, tIn, tOut float32) (float32, error) {
	return scalar(C.op_stack_pressure, rhoOut, g, height, tIn, tOut)
}

// WindPressure calls the Rust wind_pressure calculation in float64.
func WindPressure(rho, cp, speed float64) (float64, error) {
	return scalar(C.op_wind_pressure, rho, cp, speed)
}

// WindPressureF32 calls the Rust wind_pressure calculation in float32.
func WindPressureF32(rho, cp, speed float32) (float32, error) {
	return scalar(C.op_wind_pressure, rho, cp, speed)
}

// PowerLawFlow calls the Rust power_law_flow calculation in float64.
func PowerLawFlow(c, n, dp float64) (float64, error) { return scalar(C.op_power_law_flow, c, n, dp) }

// PowerLawFlowF32 calls the Rust power_law_flow calculation in float32.
func PowerLawFlowF32(c, n, dp float32) (float32, error) { return scalar(C.op_power_law_flow, c, n, dp) }

// LeakageArea calls the Rust leakage_area calculation in float64.
func LeakageArea(c, n, dpRef, rho, cd float64) (float64, error) {
	return scalar(C.op_leakage_area, c, n, dpRef, rho, cd)
}

// LeakageAreaF32 calls the Rust leakage_area calculation in float32.
func LeakageAreaF32(c, n, dpRef, rho, cd float32) (float32, error) {
	return scalar(C.op_leakage_area, c, n, dpRef, rho, cd)
}

// SuperposeFlows calls the Rust superpose_flows calculation in float64.
func SuperposeFlows(qStack, qWind, n, b float64) (float64, error) {
	return scalar(C.op_superpose_flows, qStack, qWind, n, b)
}

// SuperposeFlowsF32 calls the Rust superpose_flows calculation in float32.
func SuperposeFlowsF32(qStack, qWind, n, b float32) (float32, error) {
	return scalar(C.op_superpose_flows, qStack, qWind, n, b)
}

// buffer copies input values into C-compatible storage and keeps empty slices nonnull.
func buffer[T energybasic.Float, R interface{ ~float32 | ~float64 }](in []T) []R {
	out := make([]R, max(1, len(in)))
	for i, v := range in {
		out[i] = R(v)
	}
	return out
}

func hourly[T energybasic.Float](op C.int, temps []T, base T) (T, error) {
	out, err := call(op, []T{base}, temps, nil)
	return out[0], err
}

func sum[T energybasic.Float](days [][2]T, base T, kind energybasic.DegreeDayKind, method energybasic.DailyMethod) (T, error) {
	// Validate selectors before narrowing to the C int32 representation.
	if kind < 0 || kind > energybasic.DegreeDayKindCooling {
		return 0, &energybasic.InvalidInputError{Name: "kind", Reason: "unknown degree-day kind"}
	}
	if method < 0 || method > energybasic.DailyMethodSingleSine {
		return 0, &energybasic.InvalidInputError{Name: "method", Reason: "unknown daily method"}
	}
	flat := make([]T, 2*len(days))
	for i, day := range days {
		flat[2*i], flat[2*i+1] = day[0], day[1]
	}
	out, err := call(C.op_degree_day_sum, []T{base, T(kind), T(method)}, flat, nil)
	return out[0], err
}

func fit[T energybasic.Float](dp, q []T) (energybasic.PowerLawFit[T], error) {
	out, err := call[T](C.op_power_law_fit, nil, dp, q)
	return energybasic.PowerLawFit[T]{C: out[0], N: out[1], RSquared: out[2]}, err
}

func node[T energybasic.Float](op C.int, net *energybasic.TwoNode[T], args ...T) ([2]T, error) {
	if net == nil {
		return [2]T{}, &energybasic.InvalidInputError{Name: "net", Reason: "must not be nil"}
	}
	a := []T{net.CAir, net.CMass, net.GAirOut, net.GAirMass, net.GMassOut}
	out, err := call(op, append(a, args...), nil, nil)
	return [2]T{out[0], out[1]}, err
}

// HddHourly sums hourly degree days through Rust.
func HddHourly(temps []float64, base float64) (float64, error) {
	return hourly(C.op_hdd_hourly, temps, base)
}

// CddHourly sums hourly degree days through Rust.
func CddHourly(temps []float64, base float64) (float64, error) {
	return hourly(C.op_cdd_hourly, temps, base)
}

// DegreeDaySum sums daily pairs using the selected Rust method.
func DegreeDaySum(days [][2]float64, base float64, kind energybasic.DegreeDayKind, method energybasic.DailyMethod) (float64, error) {
	return sum(days, base, kind, method)
}

// NewPowerLawFit fits pressure and flow samples through Rust.
func NewPowerLawFit(dp, q []float64) (energybasic.PowerLawFit[float64], error) { return fit(dp, q) }

// TwoNodeSteady returns Rust steady temperatures in air, mass order.
func TwoNodeSteady(net *energybasic.TwoNode[float64], tOut, qAir, qMass float64) ([2]float64, error) {
	return node(C.op_two_node_steady, net, tOut, qAir, qMass)
}

// TwoNodeTimeConstants returns Rust time constants in long, short order.
func TwoNodeTimeConstants(net *energybasic.TwoNode[float64]) ([2]float64, error) {
	return node(C.op_two_node_time_constants, net)
}

// TwoNodeStep returns Rust temperatures after one step in air, mass order.
func TwoNodeStep(net *energybasic.TwoNode[float64], dt float64, state [2]float64, tOut, qAir, qMass float64) ([2]float64, error) {
	return node(C.op_two_node_step, net, dt, state[0], state[1], tOut, qAir, qMass)
}

// HddHourlyF32 sums hourly degree days through Rust.
func HddHourlyF32(temps []float32, base float32) (float32, error) {
	return hourly(C.op_hdd_hourly, temps, base)
}

// CddHourlyF32 sums hourly degree days through Rust.
func CddHourlyF32(temps []float32, base float32) (float32, error) {
	return hourly(C.op_cdd_hourly, temps, base)
}

// DegreeDaySumF32 sums daily pairs using the selected Rust method.
func DegreeDaySumF32(days [][2]float32, base float32, kind energybasic.DegreeDayKind, method energybasic.DailyMethod) (float32, error) {
	return sum(days, base, kind, method)
}

// NewPowerLawFitF32 fits pressure and flow samples through Rust.
func NewPowerLawFitF32(dp, q []float32) (energybasic.PowerLawFit[float32], error) { return fit(dp, q) }

// TwoNodeSteadyF32 returns Rust steady temperatures in air, mass order.
func TwoNodeSteadyF32(net *energybasic.TwoNode[float32], tOut, qAir, qMass float32) ([2]float32, error) {
	return node(C.op_two_node_steady, net, tOut, qAir, qMass)
}

// TwoNodeTimeConstantsF32 returns Rust time constants in long, short order.
func TwoNodeTimeConstantsF32(net *energybasic.TwoNode[float32]) ([2]float32, error) {
	return node(C.op_two_node_time_constants, net)
}

// TwoNodeStepF32 returns Rust temperatures after one step in air, mass order.
func TwoNodeStepF32(net *energybasic.TwoNode[float32], dt float32, state [2]float32, tOut, qAir, qMass float32) ([2]float32, error) {
	return node(C.op_two_node_step, net, dt, state[0], state[1], tOut, qAir, qMass)
}
