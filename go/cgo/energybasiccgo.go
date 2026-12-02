//go:build cgo

package energybasiccgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_energy_basic_capi.a -ldl -lpthread -lm
#include "ricemath_energybasic.h"

// Each scalar shape is dispatched inside C to keep one cgo transition per call.
enum {
op_hdd_mean, op_cdd_mean, op_hdd_met_office, op_cdd_met_office, op_hdd_single_sine, op_cdd_single_sine, op_hdd_double_sine, op_cdd_double_sine, op_cdd_single_sine_horizontal, op_cdd_single_sine_vertical, op_cdd_double_sine_horizontal, op_cdd_double_sine_vertical, op_hdd_monthly_erbs, op_cdd_monthly_erbs, op_balance_point, op_degree_day_energy, op_ua_from_energy, op_rc1_time_constant, op_rc1_steady, op_rc1_step, op_rc1_heat_for_setpoint, op_sherman_grimsrud_flow, op_enhanced_flow, op_air_changes_per_hour, op_stack_pressure, op_wind_pressure, op_power_law_flow, op_leakage_area, op_superpose_flows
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
 case op_superpose_flows: return rm_energybasic_superpose_flows##S(a[0], a[1], a[2], a[3], out, detail);
#define SCALAR(NAME, REAL, SUFFIX) \
static int32_t NAME(int op, const REAL *a, REAL *out, rm_energybasic_error_detail *detail) { \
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

func scalar[T energybasic.Float](op C.int, args ...T) (T, error) {
	var detail C.rm_energybasic_error_detail
	var zero T
	if _, f32 := any(zero).(float32); f32 {
		var a [7]C.float
		for i, v := range args {
			a[i] = C.float(v)
		}
		var out C.float
		code := C.scalar32(op, &a[0], &out, &detail)
		return T(out), status(code, &detail)
	}
	var a [7]C.double
	for i, v := range args {
		a[i] = C.double(v)
	}
	var out C.double
	code := C.scalar64(op, &a[0], &out, &detail)
	return T(out), status(code, &detail)
}

// HddMean calls the Rust hdd_mean calculation in float64.
func HddMean(tMin, tMax, base float64) (float64, error) {
	return scalar(C.op_hdd_mean, tMin, tMax, base)
}

// HddMeanF32 calls the Rust hdd_mean calculation in float32.
func HddMeanF32(tMin, tMax, base float32) (float32, error) {
	return scalar(C.op_hdd_mean, tMin, tMax, base)
}

// CddMean calls the Rust cdd_mean calculation in float64.
func CddMean(tMin, tMax, base float64) (float64, error) {
	return scalar(C.op_cdd_mean, tMin, tMax, base)
}

// CddMeanF32 calls the Rust cdd_mean calculation in float32.
func CddMeanF32(tMin, tMax, base float32) (float32, error) {
	return scalar(C.op_cdd_mean, tMin, tMax, base)
}

// HddMetOffice calls the Rust hdd_met_office calculation in float64.
func HddMetOffice(tMin, tMax, base float64) (float64, error) {
	return scalar(C.op_hdd_met_office, tMin, tMax, base)
}

// HddMetOfficeF32 calls the Rust hdd_met_office calculation in float32.
func HddMetOfficeF32(tMin, tMax, base float32) (float32, error) {
	return scalar(C.op_hdd_met_office, tMin, tMax, base)
}

// CddMetOffice calls the Rust cdd_met_office calculation in float64.
func CddMetOffice(tMin, tMax, base float64) (float64, error) {
	return scalar(C.op_cdd_met_office, tMin, tMax, base)
}

// CddMetOfficeF32 calls the Rust cdd_met_office calculation in float32.
func CddMetOfficeF32(tMin, tMax, base float32) (float32, error) {
	return scalar(C.op_cdd_met_office, tMin, tMax, base)
}

// HddSingleSine calls the Rust hdd_single_sine calculation in float64.
func HddSingleSine(tMin, tMax, base float64) (float64, error) {
	return scalar(C.op_hdd_single_sine, tMin, tMax, base)
}

// HddSingleSineF32 calls the Rust hdd_single_sine calculation in float32.
func HddSingleSineF32(tMin, tMax, base float32) (float32, error) {
	return scalar(C.op_hdd_single_sine, tMin, tMax, base)
}

// CddSingleSine calls the Rust cdd_single_sine calculation in float64.
func CddSingleSine(tMin, tMax, base float64) (float64, error) {
	return scalar(C.op_cdd_single_sine, tMin, tMax, base)
}

// CddSingleSineF32 calls the Rust cdd_single_sine calculation in float32.
func CddSingleSineF32(tMin, tMax, base float32) (float32, error) {
	return scalar(C.op_cdd_single_sine, tMin, tMax, base)
}

// HddDoubleSine calls the Rust hdd_double_sine calculation in float64.
func HddDoubleSine(tMin, tMax, tMinNext, base float64) (float64, error) {
	return scalar(C.op_hdd_double_sine, tMin, tMax, tMinNext, base)
}

// HddDoubleSineF32 calls the Rust hdd_double_sine calculation in float32.
func HddDoubleSineF32(tMin, tMax, tMinNext, base float32) (float32, error) {
	return scalar(C.op_hdd_double_sine, tMin, tMax, tMinNext, base)
}

// CddDoubleSine calls the Rust cdd_double_sine calculation in float64.
func CddDoubleSine(tMin, tMax, tMinNext, base float64) (float64, error) {
	return scalar(C.op_cdd_double_sine, tMin, tMax, tMinNext, base)
}

// CddDoubleSineF32 calls the Rust cdd_double_sine calculation in float32.
func CddDoubleSineF32(tMin, tMax, tMinNext, base float32) (float32, error) {
	return scalar(C.op_cdd_double_sine, tMin, tMax, tMinNext, base)
}

// CddSingleSineHorizontal calls the Rust cdd_single_sine_horizontal calculation in float64.
func CddSingleSineHorizontal(tMin, tMax, base, upper float64) (float64, error) {
	return scalar(C.op_cdd_single_sine_horizontal, tMin, tMax, base, upper)
}

// CddSingleSineHorizontalF32 calls the Rust cdd_single_sine_horizontal calculation in float32.
func CddSingleSineHorizontalF32(tMin, tMax, base, upper float32) (float32, error) {
	return scalar(C.op_cdd_single_sine_horizontal, tMin, tMax, base, upper)
}

// CddSingleSineVertical calls the Rust cdd_single_sine_vertical calculation in float64.
func CddSingleSineVertical(tMin, tMax, base, upper float64) (float64, error) {
	return scalar(C.op_cdd_single_sine_vertical, tMin, tMax, base, upper)
}

// CddSingleSineVerticalF32 calls the Rust cdd_single_sine_vertical calculation in float32.
func CddSingleSineVerticalF32(tMin, tMax, base, upper float32) (float32, error) {
	return scalar(C.op_cdd_single_sine_vertical, tMin, tMax, base, upper)
}

// CddDoubleSineHorizontal calls the Rust cdd_double_sine_horizontal calculation in float64.
func CddDoubleSineHorizontal(tMin, tMax, tMinNext, base, upper float64) (float64, error) {
	return scalar(C.op_cdd_double_sine_horizontal, tMin, tMax, tMinNext, base, upper)
}

// CddDoubleSineHorizontalF32 calls the Rust cdd_double_sine_horizontal calculation in float32.
func CddDoubleSineHorizontalF32(tMin, tMax, tMinNext, base, upper float32) (float32, error) {
	return scalar(C.op_cdd_double_sine_horizontal, tMin, tMax, tMinNext, base, upper)
}

// CddDoubleSineVertical calls the Rust cdd_double_sine_vertical calculation in float64.
func CddDoubleSineVertical(tMin, tMax, tMinNext, base, upper float64) (float64, error) {
	return scalar(C.op_cdd_double_sine_vertical, tMin, tMax, tMinNext, base, upper)
}

// CddDoubleSineVerticalF32 calls the Rust cdd_double_sine_vertical calculation in float32.
func CddDoubleSineVerticalF32(tMin, tMax, tMinNext, base, upper float32) (float32, error) {
	return scalar(C.op_cdd_double_sine_vertical, tMin, tMax, tMinNext, base, upper)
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

// HddHourly sums hourly degree days through Rust.
func HddHourly(temps []float64, base float64) (float64, error) {
	a := buffer[float64, C.double](temps)
	var out C.double
	var detail C.rm_energybasic_error_detail
	code := C.rm_energybasic_hdd_hourly(&a[0], C.size_t(len(temps)), C.double(base), &out, &detail)
	return float64(out), status(code, &detail)
}

// CddHourly sums hourly degree days through Rust.
func CddHourly(temps []float64, base float64) (float64, error) {
	a := buffer[float64, C.double](temps)
	var out C.double
	var detail C.rm_energybasic_error_detail
	code := C.rm_energybasic_cdd_hourly(&a[0], C.size_t(len(temps)), C.double(base), &out, &detail)
	return float64(out), status(code, &detail)
}

// DegreeDaySum sums daily pairs using the selected Rust method.
func DegreeDaySum(days [][2]float64, base float64, kind energybasic.DegreeDayKind, method energybasic.DailyMethod) (float64, error) {
	// Check selectors before narrowing Go's int to the C int32 representation.
	if kind < 0 || kind > energybasic.DegreeDayKindCooling {
		return 0, &energybasic.InvalidInputError{Name: "kind", Reason: "unknown degree-day kind"}
	}
	if method < 0 || method > energybasic.DailyMethodSingleSine {
		return 0, &energybasic.InvalidInputError{Name: "method", Reason: "unknown daily method"}
	}
	a := make([]C.double, max(1, 2*len(days)))
	for i, day := range days {
		a[2*i], a[2*i+1] = C.double(day[0]), C.double(day[1])
	}
	var out C.double
	var detail C.rm_energybasic_error_detail
	code := C.rm_energybasic_degree_day_sum(&a[0], C.size_t(len(days)), C.double(base), C.int32_t(kind), C.int32_t(method), &out, &detail)
	return float64(out), status(code, &detail)
}

// NewPowerLawFit fits the pressure and flow samples through Rust.
func NewPowerLawFit(dp, q []float64) (energybasic.PowerLawFit[float64], error) {
	a, b := buffer[float64, C.double](dp), buffer[float64, C.double](q)
	var out C.rm_energybasic_fit_result
	var detail C.rm_energybasic_error_detail
	code := C.rm_energybasic_power_law_fit(&a[0], C.size_t(len(dp)), &b[0], C.size_t(len(q)), &out, &detail)
	return energybasic.PowerLawFit[float64]{C: float64(out.c), N: float64(out.n), RSquared: float64(out.r_squared)}, status(code, &detail)
}

func network(net *energybasic.TwoNode[float64]) (C.rm_energybasic_two_node, error) {
	if net == nil {
		return C.rm_energybasic_two_node{}, &energybasic.InvalidInputError{Name: "net", Reason: "must not be nil"}
	}
	return C.rm_energybasic_two_node{c_air: C.double(net.CAir), c_mass: C.double(net.CMass), g_air_out: C.double(net.GAirOut), g_air_mass: C.double(net.GAirMass), g_mass_out: C.double(net.GMassOut)}, nil
}

// TwoNodeSteady returns the Rust two-node result in the documented pair order.
func TwoNodeSteady(net *energybasic.TwoNode[float64], tOut, qAir, qMass float64) ([2]float64, error) {
	n, err := network(net)
	if err != nil {
		return [2]float64{}, err
	}
	var out [2]C.double
	var detail C.rm_energybasic_error_detail
	code := C.rm_energybasic_two_node_steady(&n, C.double(tOut), C.double(qAir), C.double(qMass), &out[0], &detail)
	return [2]float64{float64(out[0]), float64(out[1])}, status(code, &detail)
}

// TwoNodeTimeConstants returns the Rust two-node result in the documented pair order.
func TwoNodeTimeConstants(net *energybasic.TwoNode[float64]) ([2]float64, error) {
	n, err := network(net)
	if err != nil {
		return [2]float64{}, err
	}
	var out [2]C.double
	var detail C.rm_energybasic_error_detail
	code := C.rm_energybasic_two_node_time_constants(&n, &out[0], &detail)
	return [2]float64{float64(out[0]), float64(out[1])}, status(code, &detail)
}

// TwoNodeStep returns the Rust two-node result in the documented pair order.
func TwoNodeStep(net *energybasic.TwoNode[float64], dt float64, state [2]float64, tOut, qAir, qMass float64) ([2]float64, error) {
	n, err := network(net)
	if err != nil {
		return [2]float64{}, err
	}
	var out [2]C.double
	var detail C.rm_energybasic_error_detail
	stateC := [2]C.double{C.double(state[0]), C.double(state[1])}
	code := C.rm_energybasic_two_node_step(&n, C.double(dt), &stateC[0], C.double(tOut), C.double(qAir), C.double(qMass), &out[0], &detail)
	return [2]float64{float64(out[0]), float64(out[1])}, status(code, &detail)
}

// HddHourlyF32 sums hourly degree days through Rust.
func HddHourlyF32(temps []float32, base float32) (float32, error) {
	a := buffer[float32, C.float](temps)
	var out C.float
	var detail C.rm_energybasic_error_detail
	code := C.rm_energybasic_hdd_hourly_f32(&a[0], C.size_t(len(temps)), C.float(base), &out, &detail)
	return float32(out), status(code, &detail)
}

// CddHourlyF32 sums hourly degree days through Rust.
func CddHourlyF32(temps []float32, base float32) (float32, error) {
	a := buffer[float32, C.float](temps)
	var out C.float
	var detail C.rm_energybasic_error_detail
	code := C.rm_energybasic_cdd_hourly_f32(&a[0], C.size_t(len(temps)), C.float(base), &out, &detail)
	return float32(out), status(code, &detail)
}

// DegreeDaySumF32 sums daily pairs using the selected Rust method.
func DegreeDaySumF32(days [][2]float32, base float32, kind energybasic.DegreeDayKind, method energybasic.DailyMethod) (float32, error) {
	// Check selectors before narrowing Go's int to the C int32 representation.
	if kind < 0 || kind > energybasic.DegreeDayKindCooling {
		return 0, &energybasic.InvalidInputError{Name: "kind", Reason: "unknown degree-day kind"}
	}
	if method < 0 || method > energybasic.DailyMethodSingleSine {
		return 0, &energybasic.InvalidInputError{Name: "method", Reason: "unknown daily method"}
	}
	a := make([]C.float, max(1, 2*len(days)))
	for i, day := range days {
		a[2*i], a[2*i+1] = C.float(day[0]), C.float(day[1])
	}
	var out C.float
	var detail C.rm_energybasic_error_detail
	code := C.rm_energybasic_degree_day_sum_f32(&a[0], C.size_t(len(days)), C.float(base), C.int32_t(kind), C.int32_t(method), &out, &detail)
	return float32(out), status(code, &detail)
}

// NewPowerLawFitF32 fits the pressure and flow samples through Rust.
func NewPowerLawFitF32(dp, q []float32) (energybasic.PowerLawFit[float32], error) {
	a, b := buffer[float32, C.float](dp), buffer[float32, C.float](q)
	var out C.rm_energybasic_fit_result_f32
	var detail C.rm_energybasic_error_detail
	code := C.rm_energybasic_power_law_fit_f32(&a[0], C.size_t(len(dp)), &b[0], C.size_t(len(q)), &out, &detail)
	return energybasic.PowerLawFit[float32]{C: float32(out.c), N: float32(out.n), RSquared: float32(out.r_squared)}, status(code, &detail)
}

func networkF32(net *energybasic.TwoNode[float32]) (C.rm_energybasic_two_node_f32, error) {
	if net == nil {
		return C.rm_energybasic_two_node_f32{}, &energybasic.InvalidInputError{Name: "net", Reason: "must not be nil"}
	}
	return C.rm_energybasic_two_node_f32{c_air: C.float(net.CAir), c_mass: C.float(net.CMass), g_air_out: C.float(net.GAirOut), g_air_mass: C.float(net.GAirMass), g_mass_out: C.float(net.GMassOut)}, nil
}

// TwoNodeSteadyF32 returns the Rust two-node result in the documented pair order.
func TwoNodeSteadyF32(net *energybasic.TwoNode[float32], tOut, qAir, qMass float32) ([2]float32, error) {
	n, err := networkF32(net)
	if err != nil {
		return [2]float32{}, err
	}
	var out [2]C.float
	var detail C.rm_energybasic_error_detail
	code := C.rm_energybasic_two_node_steady_f32(&n, C.float(tOut), C.float(qAir), C.float(qMass), &out[0], &detail)
	return [2]float32{float32(out[0]), float32(out[1])}, status(code, &detail)
}

// TwoNodeTimeConstantsF32 returns the Rust two-node result in the documented pair order.
func TwoNodeTimeConstantsF32(net *energybasic.TwoNode[float32]) ([2]float32, error) {
	n, err := networkF32(net)
	if err != nil {
		return [2]float32{}, err
	}
	var out [2]C.float
	var detail C.rm_energybasic_error_detail
	code := C.rm_energybasic_two_node_time_constants_f32(&n, &out[0], &detail)
	return [2]float32{float32(out[0]), float32(out[1])}, status(code, &detail)
}

// TwoNodeStepF32 returns the Rust two-node result in the documented pair order.
func TwoNodeStepF32(net *energybasic.TwoNode[float32], dt float32, state [2]float32, tOut, qAir, qMass float32) ([2]float32, error) {
	n, err := networkF32(net)
	if err != nil {
		return [2]float32{}, err
	}
	var out [2]C.float
	var detail C.rm_energybasic_error_detail
	stateC := [2]C.float{C.float(state[0]), C.float(state[1])}
	code := C.rm_energybasic_two_node_step_f32(&n, C.float(dt), &stateC[0], C.float(tOut), C.float(qAir), C.float(qMass), &out[0], &detail)
	return [2]float32{float32(out[0]), float32(out[1])}, status(code, &detail)
}
