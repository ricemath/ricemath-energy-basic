//go:build cgo

package energybasiccgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_energy_basic_capi.a -ldl -lpthread -lm
#include "ricemath_energybasic.h"

// Each scalar shape is dispatched inside C to keep one cgo transition per call.
enum {
hddMean, cddMean, hddMetOffice, cddMetOffice, hddSingleSine, cddSingleSine, hddDoubleSine, cddDoubleSine, cddSingleSineHorizontal, cddSingleSineVertical, cddDoubleSineHorizontal, cddDoubleSineVertical, hddMonthlyErbs, cddMonthlyErbs, balancePoint, degreeDayEnergy, uaFromEnergy, rc1TimeConstant, rc1Steady, rc1Step, rc1HeatForSetpoint, shermanGrimsrudFlow, enhancedFlow, airChangesPerHour, stackPressure, windPressure, powerLawFlow, leakageArea, superposeFlows, hddHourly, cddHourly, degreeDaySum, powerLawFit, twoNodeSteady, twoNodeTimeConstants, twoNodeStep
};
#define SCALAR_CASES(S) \
 case hddMean: return rm_energybasic_hdd_mean##S(a[0], a[1], a[2], out, detail); \
 case cddMean: return rm_energybasic_cdd_mean##S(a[0], a[1], a[2], out, detail); \
 case hddMetOffice: return rm_energybasic_hdd_met_office##S(a[0], a[1], a[2], out, detail); \
 case cddMetOffice: return rm_energybasic_cdd_met_office##S(a[0], a[1], a[2], out, detail); \
 case hddSingleSine: return rm_energybasic_hdd_single_sine##S(a[0], a[1], a[2], out, detail); \
 case cddSingleSine: return rm_energybasic_cdd_single_sine##S(a[0], a[1], a[2], out, detail); \
 case hddDoubleSine: return rm_energybasic_hdd_double_sine##S(a[0], a[1], a[2], a[3], out, detail); \
 case cddDoubleSine: return rm_energybasic_cdd_double_sine##S(a[0], a[1], a[2], a[3], out, detail); \
 case cddSingleSineHorizontal: return rm_energybasic_cdd_single_sine_horizontal##S(a[0], a[1], a[2], a[3], out, detail); \
 case cddSingleSineVertical: return rm_energybasic_cdd_single_sine_vertical##S(a[0], a[1], a[2], a[3], out, detail); \
 case cddDoubleSineHorizontal: return rm_energybasic_cdd_double_sine_horizontal##S(a[0], a[1], a[2], a[3], a[4], out, detail); \
 case cddDoubleSineVertical: return rm_energybasic_cdd_double_sine_vertical##S(a[0], a[1], a[2], a[3], a[4], out, detail); \
 case hddMonthlyErbs: return rm_energybasic_hdd_monthly_erbs##S(a[0], a[1], a[2], a[3], out, detail); \
 case cddMonthlyErbs: return rm_energybasic_cdd_monthly_erbs##S(a[0], a[1], a[2], a[3], out, detail); \
 case balancePoint: return rm_energybasic_balance_point##S(a[0], a[1], a[2], out, detail); \
 case degreeDayEnergy: return rm_energybasic_degree_day_energy##S(a[0], a[1], a[2], out, detail); \
 case uaFromEnergy: return rm_energybasic_ua_from_energy##S(a[0], a[1], a[2], out, detail); \
 case rc1TimeConstant: return rm_energybasic_rc1_time_constant##S(a[0], a[1], out, detail); \
 case rc1Steady: return rm_energybasic_rc1_steady##S(a[0], a[1], a[2], out, detail); \
 case rc1Step: return rm_energybasic_rc1_step##S(a[0], a[1], a[2], a[3], a[4], a[5], out, detail); \
 case rc1HeatForSetpoint: return rm_energybasic_rc1_heat_for_setpoint##S(a[0], a[1], a[2], a[3], a[4], a[5], out, detail); \
 case shermanGrimsrudFlow: return rm_energybasic_sherman_grimsrud_flow##S(a[0], a[1], a[2], a[3], a[4], out, detail); \
 case enhancedFlow: return rm_energybasic_enhanced_flow##S(a[0], a[1], a[2], a[3], a[4], a[5], a[6], out, detail); \
 case airChangesPerHour: return rm_energybasic_air_changes_per_hour##S(a[0], a[1], out, detail); \
 case stackPressure: return rm_energybasic_stack_pressure##S(a[0], a[1], a[2], a[3], a[4], out, detail); \
 case windPressure: return rm_energybasic_wind_pressure##S(a[0], a[1], a[2], out, detail); \
 case powerLawFlow: return rm_energybasic_power_law_flow##S(a[0], a[1], a[2], out, detail); \
 case leakageArea: return rm_energybasic_leakage_area##S(a[0], a[1], a[2], a[3], a[4], out, detail); \
 case superposeFlows: return rm_energybasic_superpose_flows##S(a[0], a[1], a[2], a[3], out, detail); \
 case hddHourly: return rm_energybasic_hdd_hourly##S(x, nx, a[0], out, detail); \
 case cddHourly: return rm_energybasic_cdd_hourly##S(x, nx, a[0], out, detail); \
 case degreeDaySum: return rm_energybasic_degree_day_sum##S(x, nx/2, a[0], (int32_t)a[1], (int32_t)a[2], out, detail); \
 case powerLawFit: { rm_energybasic_fit_result##S fit = {0}; \
  int32_t code = rm_energybasic_power_law_fit##S(x, nx, y, ny, &fit, detail); \
  if (!code) { out[0] = fit.c; out[1] = fit.n; out[2] = fit.r_squared; } return code; } \
 case twoNodeSteady: return rm_energybasic_two_node_steady##S(&net, a[5], a[6], a[7], out, detail); \
 case twoNodeTimeConstants: return rm_energybasic_two_node_time_constants##S(&net, out, detail); \
 case twoNodeStep: return rm_energybasic_two_node_step##S(&net, a[5], a+6, a[8], a[9], a[10], out, detail);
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

func calc[T energybasic.Float](op C.int, args ...T) (T, error) {
	out, err := call(op, args, nil, nil)
	return out[0], err
}

// HddMean calls the Rust hdd_mean calculation in float64.
func HddMean(lo, hi, b float64) (float64, error) { return calc(C.hddMean, lo, hi, b) }

// HddMeanF32 calls the Rust hdd_mean calculation in float32.
func HddMeanF32(lo, hi, b float32) (float32, error) { return calc(C.hddMean, lo, hi, b) }

// CddMean calls the Rust cdd_mean calculation in float64.
func CddMean(lo, hi, b float64) (float64, error) { return calc(C.cddMean, lo, hi, b) }

// CddMeanF32 calls the Rust cdd_mean calculation in float32.
func CddMeanF32(lo, hi, b float32) (float32, error) { return calc(C.cddMean, lo, hi, b) }

// HddMetOffice calls the Rust hdd_met_office calculation in float64.
func HddMetOffice(lo, hi, b float64) (float64, error) { return calc(C.hddMetOffice, lo, hi, b) }

// HddMetOfficeF32 calls the Rust hdd_met_office calculation in float32.
func HddMetOfficeF32(lo, hi, b float32) (float32, error) { return calc(C.hddMetOffice, lo, hi, b) }

// CddMetOffice calls the Rust cdd_met_office calculation in float64.
func CddMetOffice(lo, hi, b float64) (float64, error) { return calc(C.cddMetOffice, lo, hi, b) }

// CddMetOfficeF32 calls the Rust cdd_met_office calculation in float32.
func CddMetOfficeF32(lo, hi, b float32) (float32, error) { return calc(C.cddMetOffice, lo, hi, b) }

// HddSingleSine calls the Rust hdd_single_sine calculation in float64.
func HddSingleSine(lo, hi, b float64) (float64, error) { return calc(C.hddSingleSine, lo, hi, b) }

// HddSingleSineF32 calls the Rust hdd_single_sine calculation in float32.
func HddSingleSineF32(lo, hi, b float32) (float32, error) { return calc(C.hddSingleSine, lo, hi, b) }

// CddSingleSine calls the Rust cdd_single_sine calculation in float64.
func CddSingleSine(lo, hi, b float64) (float64, error) { return calc(C.cddSingleSine, lo, hi, b) }

// CddSingleSineF32 calls the Rust cdd_single_sine calculation in float32.
func CddSingleSineF32(lo, hi, b float32) (float32, error) { return calc(C.cddSingleSine, lo, hi, b) }

// HddDoubleSine calls the Rust hdd_double_sine calculation in float64.
func HddDoubleSine(lo, hi, next, b float64) (float64, error) {
	return calc(C.hddDoubleSine, lo, hi, next, b)
}

// HddDoubleSineF32 calls the Rust hdd_double_sine calculation in float32.
func HddDoubleSineF32(lo, hi, next, b float32) (float32, error) {
	return calc(C.hddDoubleSine, lo, hi, next, b)
}

// CddDoubleSine calls the Rust cdd_double_sine calculation in float64.
func CddDoubleSine(lo, hi, next, b float64) (float64, error) {
	return calc(C.cddDoubleSine, lo, hi, next, b)
}

// CddDoubleSineF32 calls the Rust cdd_double_sine calculation in float32.
func CddDoubleSineF32(lo, hi, next, b float32) (float32, error) {
	return calc(C.cddDoubleSine, lo, hi, next, b)
}

// CddSingleSineHorizontal calls the Rust cdd_single_sine_horizontal calculation in float64.
func CddSingleSineHorizontal(lo, hi, b, upper float64) (float64, error) {
	return calc(C.cddSingleSineHorizontal, lo, hi, b, upper)
}

// CddSingleSineHorizontalF32 calls the Rust cdd_single_sine_horizontal calculation in float32.
func CddSingleSineHorizontalF32(lo, hi, b, upper float32) (float32, error) {
	return calc(C.cddSingleSineHorizontal, lo, hi, b, upper)
}

// CddSingleSineVertical calls the Rust cdd_single_sine_vertical calculation in float64.
func CddSingleSineVertical(lo, hi, b, upper float64) (float64, error) {
	return calc(C.cddSingleSineVertical, lo, hi, b, upper)
}

// CddSingleSineVerticalF32 calls the Rust cdd_single_sine_vertical calculation in float32.
func CddSingleSineVerticalF32(lo, hi, b, upper float32) (float32, error) {
	return calc(C.cddSingleSineVertical, lo, hi, b, upper)
}

// CddDoubleSineHorizontal calls the Rust cdd_double_sine_horizontal calculation in float64.
func CddDoubleSineHorizontal(lo, hi, next, b, upper float64) (float64, error) {
	return calc(C.cddDoubleSineHorizontal, lo, hi, next, b, upper)
}

// CddDoubleSineHorizontalF32 calls the Rust cdd_double_sine_horizontal calculation in float32.
func CddDoubleSineHorizontalF32(lo, hi, next, b, upper float32) (float32, error) {
	return calc(C.cddDoubleSineHorizontal, lo, hi, next, b, upper)
}

// CddDoubleSineVertical calls the Rust cdd_double_sine_vertical calculation in float64.
func CddDoubleSineVertical(lo, hi, next, b, upper float64) (float64, error) {
	return calc(C.cddDoubleSineVertical, lo, hi, next, b, upper)
}

// CddDoubleSineVerticalF32 calls the Rust cdd_double_sine_vertical calculation in float32.
func CddDoubleSineVerticalF32(lo, hi, next, b, upper float32) (float32, error) {
	return calc(C.cddDoubleSineVertical, lo, hi, next, b, upper)
}

// HddMonthlyErbs calls the Rust hdd_monthly_erbs calculation in float64.
func HddMonthlyErbs(tMean, sigma, b, days float64) (float64, error) {
	return calc(C.hddMonthlyErbs, tMean, sigma, b, days)
}

// HddMonthlyErbsF32 calls the Rust hdd_monthly_erbs calculation in float32.
func HddMonthlyErbsF32(tMean, sigma, b, days float32) (float32, error) {
	return calc(C.hddMonthlyErbs, tMean, sigma, b, days)
}

// CddMonthlyErbs calls the Rust cdd_monthly_erbs calculation in float64.
func CddMonthlyErbs(tMean, sigma, b, days float64) (float64, error) {
	return calc(C.cddMonthlyErbs, tMean, sigma, b, days)
}

// CddMonthlyErbsF32 calls the Rust cdd_monthly_erbs calculation in float32.
func CddMonthlyErbsF32(tMean, sigma, b, days float32) (float32, error) {
	return calc(C.cddMonthlyErbs, tMean, sigma, b, days)
}

// BalancePoint calls the Rust balance_point calculation in float64.
func BalancePoint(tSet, gains, ua float64) (float64, error) {
	return calc(C.balancePoint, tSet, gains, ua)
}

// BalancePointF32 calls the Rust balance_point calculation in float32.
func BalancePointF32(tSet, gains, ua float32) (float32, error) {
	return calc(C.balancePoint, tSet, gains, ua)
}

// DegreeDayEnergy calls the Rust degree_day_energy calculation in float64.
func DegreeDayEnergy(ua, degreeDays, efficiency float64) (float64, error) {
	return calc(C.degreeDayEnergy, ua, degreeDays, efficiency)
}

// DegreeDayEnergyF32 calls the Rust degree_day_energy calculation in float32.
func DegreeDayEnergyF32(ua, degreeDays, efficiency float32) (float32, error) {
	return calc(C.degreeDayEnergy, ua, degreeDays, efficiency)
}

// UaFromEnergy calls the Rust ua_from_energy calculation in float64.
func UaFromEnergy(energy, degreeDays, efficiency float64) (float64, error) {
	return calc(C.uaFromEnergy, energy, degreeDays, efficiency)
}

// UaFromEnergyF32 calls the Rust ua_from_energy calculation in float32.
func UaFromEnergyF32(energy, degreeDays, efficiency float32) (float32, error) {
	return calc(C.uaFromEnergy, energy, degreeDays, efficiency)
}

// Rc1TimeConstant calls the Rust rc1_time_constant calculation in float64.
func Rc1TimeConstant(r, c float64) (float64, error) { return calc(C.rc1TimeConstant, r, c) }

// Rc1TimeConstantF32 calls the Rust rc1_time_constant calculation in float32.
func Rc1TimeConstantF32(r, c float32) (float32, error) { return calc(C.rc1TimeConstant, r, c) }

// Rc1Steady calls the Rust rc1_steady calculation in float64.
func Rc1Steady(r, tOut, q float64) (float64, error) { return calc(C.rc1Steady, r, tOut, q) }

// Rc1SteadyF32 calls the Rust rc1_steady calculation in float32.
func Rc1SteadyF32(r, tOut, q float32) (float32, error) { return calc(C.rc1Steady, r, tOut, q) }

// Rc1Step calls the Rust rc1_step calculation in float64.
func Rc1Step(r, c, dt, t0, tOut, q float64) (float64, error) {
	return calc(C.rc1Step, r, c, dt, t0, tOut, q)
}

// Rc1StepF32 calls the Rust rc1_step calculation in float32.
func Rc1StepF32(r, c, dt, t0, tOut, q float32) (float32, error) {
	return calc(C.rc1Step, r, c, dt, t0, tOut, q)
}

// Rc1HeatForSetpoint calls the Rust rc1_heat_for_setpoint calculation in float64.
func Rc1HeatForSetpoint(r, c, dt, t0, tOut, tSet float64) (float64, error) {
	return calc(C.rc1HeatForSetpoint, r, c, dt, t0, tOut, tSet)
}

// Rc1HeatForSetpointF32 calls the Rust rc1_heat_for_setpoint calculation in float32.
func Rc1HeatForSetpointF32(r, c, dt, t0, tOut, tSet float32) (float32, error) {
	return calc(C.rc1HeatForSetpoint, r, c, dt, t0, tOut, tSet)
}

// ShermanGrimsrudFlow calls the Rust sherman_grimsrud_flow calculation in float64.
func ShermanGrimsrudFlow(ela, dt, wind, cStack, cWind float64) (float64, error) {
	return calc(C.shermanGrimsrudFlow, ela, dt, wind, cStack, cWind)
}

// ShermanGrimsrudFlowF32 calls the Rust sherman_grimsrud_flow calculation in float32.
func ShermanGrimsrudFlowF32(ela, dt, wind, cStack, cWind float32) (float32, error) {
	return calc(C.shermanGrimsrudFlow, ela, dt, wind, cStack, cWind)
}

// EnhancedFlow calls the Rust enhanced_flow calculation in float64.
func EnhancedFlow(c, n, dt, wind, cStack, cWind, shelter float64) (float64, error) {
	return calc(C.enhancedFlow, c, n, dt, wind, cStack, cWind, shelter)
}

// EnhancedFlowF32 calls the Rust enhanced_flow calculation in float32.
func EnhancedFlowF32(c, n, dt, wind, cStack, cWind, shelter float32) (float32, error) {
	return calc(C.enhancedFlow, c, n, dt, wind, cStack, cWind, shelter)
}

// AirChangesPerHour calls the Rust air_changes_per_hour calculation in float64.
func AirChangesPerHour(flow, volume float64) (float64, error) {
	return calc(C.airChangesPerHour, flow, volume)
}

// AirChangesPerHourF32 calls the Rust air_changes_per_hour calculation in float32.
func AirChangesPerHourF32(flow, volume float32) (float32, error) {
	return calc(C.airChangesPerHour, flow, volume)
}

// StackPressure calls the Rust stack_pressure calculation in float64.
func StackPressure(rhoOut, g, height, tIn, tOut float64) (float64, error) {
	return calc(C.stackPressure, rhoOut, g, height, tIn, tOut)
}

// StackPressureF32 calls the Rust stack_pressure calculation in float32.
func StackPressureF32(rhoOut, g, height, tIn, tOut float32) (float32, error) {
	return calc(C.stackPressure, rhoOut, g, height, tIn, tOut)
}

// WindPressure calls the Rust wind_pressure calculation in float64.
func WindPressure(rho, cp, speed float64) (float64, error) {
	return calc(C.windPressure, rho, cp, speed)
}

// WindPressureF32 calls the Rust wind_pressure calculation in float32.
func WindPressureF32(rho, cp, speed float32) (float32, error) {
	return calc(C.windPressure, rho, cp, speed)
}

// PowerLawFlow calls the Rust power_law_flow calculation in float64.
func PowerLawFlow(c, n, dp float64) (float64, error) { return calc(C.powerLawFlow, c, n, dp) }

// PowerLawFlowF32 calls the Rust power_law_flow calculation in float32.
func PowerLawFlowF32(c, n, dp float32) (float32, error) { return calc(C.powerLawFlow, c, n, dp) }

// LeakageArea calls the Rust leakage_area calculation in float64.
func LeakageArea(c, n, dpRef, rho, cd float64) (float64, error) {
	return calc(C.leakageArea, c, n, dpRef, rho, cd)
}

// LeakageAreaF32 calls the Rust leakage_area calculation in float32.
func LeakageAreaF32(c, n, dpRef, rho, cd float32) (float32, error) {
	return calc(C.leakageArea, c, n, dpRef, rho, cd)
}

// SuperposeFlows calls the Rust superpose_flows calculation in float64.
func SuperposeFlows(qStack, qWind, n, b float64) (float64, error) {
	return calc(C.superposeFlows, qStack, qWind, n, b)
}

// SuperposeFlowsF32 calls the Rust superpose_flows calculation in float32.
func SuperposeFlowsF32(qStack, qWind, n, b float32) (float32, error) {
	return calc(C.superposeFlows, qStack, qWind, n, b)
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
	out, err := call(C.degreeDaySum, []T{base, T(kind), T(method)}, flat, nil)
	return out[0], err
}

func fit[T energybasic.Float](dp, q []T) (energybasic.PowerLawFit[T], error) {
	out, err := call[T](C.powerLawFit, nil, dp, q)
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
func HddHourly(temps []float64, b float64) (float64, error) {
	return hourly(C.hddHourly, temps, b)
}

// CddHourly sums hourly degree days through Rust.
func CddHourly(temps []float64, b float64) (float64, error) {
	return hourly(C.cddHourly, temps, b)
}

// DegreeDaySum sums daily pairs using the selected Rust method.
func DegreeDaySum(days [][2]float64, base float64, kind energybasic.DegreeDayKind, method energybasic.DailyMethod) (float64, error) {
	return sum(days, base, kind, method)
}

// NewPowerLawFit fits pressure and flow samples through Rust.
func NewPowerLawFit(dp, q []float64) (energybasic.PowerLawFit[float64], error) { return fit(dp, q) }

// TwoNodeSteady returns Rust steady temperatures in air, mass order.
func TwoNodeSteady(net *energybasic.TwoNode[float64], tOut, qAir, qMass float64) ([2]float64, error) {
	return node(C.twoNodeSteady, net, tOut, qAir, qMass)
}

// TwoNodeTimeConstants returns Rust time constants in long, short order.
func TwoNodeTimeConstants(net *energybasic.TwoNode[float64]) ([2]float64, error) {
	return node(C.twoNodeTimeConstants, net)
}

// TwoNodeStep returns Rust temperatures after one step in air, mass order.
func TwoNodeStep(net *energybasic.TwoNode[float64], dt float64, state [2]float64, tOut, qAir, qMass float64) ([2]float64, error) {
	return node(C.twoNodeStep, net, dt, state[0], state[1], tOut, qAir, qMass)
}

// HddHourlyF32 sums hourly degree days through Rust.
func HddHourlyF32(temps []float32, b float32) (float32, error) {
	return hourly(C.hddHourly, temps, b)
}

// CddHourlyF32 sums hourly degree days through Rust.
func CddHourlyF32(temps []float32, b float32) (float32, error) {
	return hourly(C.cddHourly, temps, b)
}

// DegreeDaySumF32 sums daily pairs using the selected Rust method.
func DegreeDaySumF32(days [][2]float32, base float32, kind energybasic.DegreeDayKind, method energybasic.DailyMethod) (float32, error) {
	return sum(days, base, kind, method)
}

// NewPowerLawFitF32 fits pressure and flow samples through Rust.
func NewPowerLawFitF32(dp, q []float32) (energybasic.PowerLawFit[float32], error) { return fit(dp, q) }

// TwoNodeSteadyF32 returns Rust steady temperatures in air, mass order.
func TwoNodeSteadyF32(net *energybasic.TwoNode[float32], tOut, qAir, qMass float32) ([2]float32, error) {
	return node(C.twoNodeSteady, net, tOut, qAir, qMass)
}

// TwoNodeTimeConstantsF32 returns Rust time constants in long, short order.
func TwoNodeTimeConstantsF32(net *energybasic.TwoNode[float32]) ([2]float32, error) {
	return node(C.twoNodeTimeConstants, net)
}

// TwoNodeStepF32 returns Rust temperatures after one step in air, mass order.
func TwoNodeStepF32(net *energybasic.TwoNode[float32], dt float32, state [2]float32, tOut, qAir, qMass float32) ([2]float32, error) {
	return node(C.twoNodeStep, net, dt, state[0], state[1], tOut, qAir, qMass)
}
