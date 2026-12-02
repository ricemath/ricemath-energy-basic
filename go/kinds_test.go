package energybasic

import (
	"errors"
	"math"
	"testing"
)

func TestDegreeDayKindAndDailyMethod(t *testing.T) {
	require(t, !(DegreeDayKindHeating.String() != "heating" || DegreeDayKindCooling.String() != "cooling" || DegreeDayKind(-1).String() != "unknown"), "degree-day names")
	require(t, !(DailyMethodMean.String() != "mean" || DailyMethodMetOffice.String() != "met_office" || DailyMethodSingleSine.String() != "single_sine" || DailyMethod(-1).String() != "unknown"), "daily method names")
}

func TestTwoNodeAndPowerLawFit(t *testing.T) {
	n := TwoNode[float32]{CAir: 1, CMass: 2, GAirOut: 3, GAirMass: 4, GMassOut: 0}
	f := PowerLawFit[float64]{C: 2, N: .65, RSquared: 1}
	require(t, !(n.CAir != 1 || n.CMass != 2 || n.GAirOut != 3 || n.GAirMass != 4 || n.GMassOut != 0 || f.C != 2 || f.N != .65 || f.RSquared != 1), "shared fields")
}

func require(t *testing.T, ok bool, format string, a ...any) {
	t.Helper()
	if !ok {
		t.Fatalf(format, a...)
	}
}

func floatHelpers[T Float](t *testing.T) {
	t.Helper()
	for _, c := range []struct {
		f    func(T) T
		x, w T
	}{
		{abs[T], -2, 2}, {sqrt[T], 4, 2}, {cbrt[T], 8, 2}, {exp[T], 0, 1}, {exp_m1[T], 0, 0}, {ln[T], 1, 0}, {ln_1p[T], 0, 0}, {sin[T], 0, 0}, {cos[T], 0, 1}, {asin[T], 0, 0},
	} {
		require(t, c.f(c.x) == c.w, "math helper: %v", c)
	}
	require(t, powf(T(2), T(3)) == 8 && isNaN(T(math.NaN())) && !isFinite(T(math.Inf(1))), "power/classification")
	require(t, checkDay(T(1), T(1)) == nil, "equal daily extrema")
	for _, c := range []struct {
		a, b         T
		name, reason string
	}{{2, 1, "t_max", "must be at least t_min"}, {T(math.NaN()), T(math.NaN()), "t_min", "must be finite"}, {1, T(math.Inf(1)), "t_max", "must be finite"}} {
		var e *InvalidInputError
		require(t, errors.As(checkDay(c.a, c.b), &e) && e.Name == c.name && e.Reason == c.reason, "daily validation: %v", e)
	}
}
func TestDailyMethodFloatHelpers(t *testing.T) { floatHelpers[float64](t); floatHelpers[float32](t) }
