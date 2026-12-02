package energybasic

import (
	"math"
	"slices"
	"testing"
)

func TestDegreeDayKindAndDailyMethod(t *testing.T) {
	require(t, DegreeDayKindHeating.String() == "heating" && DegreeDayKindCooling.String() == "cooling" && DegreeDayKind(-1).String() == "unknown", "degree-day names")
	require(t, DailyMethodMean.String() == "mean" && DailyMethodMetOffice.String() == "met_office" && DailyMethodSingleSine.String() == "single_sine" && DailyMethod(-1).String() == "unknown", "daily method names")
}

func TestTwoNodeAndPowerLawFit(t *testing.T) {
	n := TwoNode[float32]{CAir: 1, CMass: 2, GAirOut: 3, GAirMass: 4, GMassOut: 0}
	f := PowerLawFit[float64]{C: 2, N: .65, RSquared: 1}
	require(t, n.CAir == 1 && n.CMass == 2 && n.GAirOut == 3 && n.GAirMass == 4 && n.GMassOut == 0 && f.C == 2 && f.N == .65 && f.RSquared == 1, "shared fields")
}

func require(t *testing.T, ok bool, format string, a ...any) {
	t.Helper()
	if !ok {
		t.Fatalf(format, a...)
	}
}

func floatHelpers[T Float](t *testing.T) {
	t.Helper()
	require(t, slices.Equal([]T{abs(T(-2)), sqrt(T(4)), cbrt(T(8)), powf(T(2), T(3)), exp(T(0)), expM1(T(0)), ln(T(1)), ln1p(T(0)), sin(T(0)), cos(T(0)), asin(T(0))}, []T{2, 2, 2, 8, 1, 0, 0, 0, 0, 1, 0}), "math wrappers")
	require(t, isNaN(T(math.NaN())) && !isFinite(T(math.Inf(1))), "classification")
	require(t, checkDay(T(1), T(1)) == nil && checkDay(T(2), T(1)) != nil && checkDay(T(math.NaN()), T(0)) != nil, "daily validation")
}

func TestDailyMethodFloatHelpers(t *testing.T) { floatHelpers[float64](t); floatHelpers[float32](t) }
