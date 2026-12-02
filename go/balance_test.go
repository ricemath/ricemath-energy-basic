package energybasic

import (
	"errors"
	"math"
	"testing"
)

func balanceFunctions[T Float]() [3]func(T, T, T) (T, error) {
	return [3]func(T, T, T) (T, error){BalancePoint[T], DegreeDayEnergy[T], UaFromEnergy[T]}
}

func replayBalance[T Float](t *testing.T) {
	t.Helper()
	names := [3]string{"balance_point", "degree_day_energy", "ua_from_energy"}
	counts := [3][3]int{{46, 10, 36}, {37, 10, 27}, {29, 11, 18}}
	for i, f := range balanceFunctions[T]() {
		r := replay3(t, names[i], f)
		t.Logf("%s: %+v", names[i], r)
		require(t, [3]int{r.Rows, r.ErrorRows, r.XRows} == counts[i], "unexpected report: %+v", r)
	}
}
func TestReplayF64(t *testing.T) { replayBalance[float64](t) }
func TestReplayF32(t *testing.T) { replayBalance[float32](t) }
func balanceProperties[T Float](t *testing.T) {
	t.Helper()
	for _, a := range [][3]float64{{0, 1, 1}, {125, 1800, .85}, {.125, .75, 1.25}, {10000, .001, .3}} {
		ua, dd, eff := T(a[0]), T(a[1]), T(a[2])
		e, err := DegreeDayEnergy(ua, dd, eff)
		require(t, err == nil, "%v", err)
		got, err := UaFromEnergy(e, dd, eff)
		require(t, err == nil && abs(got-ua) <= 4*epsilon[T]()*ua, "inverse: %v %v", got, err)
		z, err := DegreeDayEnergy(ua, 0, eff)
		require(t, z == 0 && err == nil, "zero days: %v %v", z, err)
	}
	for _, v := range []T{-40, 0, 21.5, 100} {
		got, err := BalancePoint(v, 0, 125)
		require(t, got == v && err == nil, "zero gains: %v %v", got, err)
	}
}

func TestBalancePointInverseAndZeroIdentities(t *testing.T) {
	balanceProperties[float64](t)
	balanceProperties[float32](t)
}

func TestDegreeDayEnergyF32AgreesWithF64(t *testing.T) {
	for _, a := range [][3]float32{{21.5, 3.25, .85}, {.125, .75, 1.25}, {10000, .001, .3}, {0, 1, 1}} {
		for i, f := range balanceFunctions[float32]() {
			got, err := f(a[0], a[1], a[2])
			require(t, err == nil, "%v", err)
			want, err := balanceFunctions[float64]()[i](float64(a[0]), float64(a[1]), float64(a[2]))
			require(t, err == nil && math.Abs(float64(got)-want) <= 8*float64(epsilon[float32]())*math.Abs(want), "precision: %v %v %v", got, want, err)
		}
	}
}

func invalidBalance[T Float](t *testing.T) {
	t.Helper()
	nan := T(math.NaN())
	bad := [3][][3]T{{{1, 0, 0}, {nan, nan, 0}, {1, nan, 0}}, {{1, 1, 0}, {-1, -1, 0}, {1, -1, 0}}, {{1, 1, 0}, {-1, 0, 0}, {1, 0, 0}}}
	names := [3][3]string{{"ua", "t_set", "gains"}, {"efficiency", "ua", "degree_days"}, {"efficiency", "energy", "degree_days"}}
	for i, f := range balanceFunctions[T]() {
		for j, a := range bad[i] {
			_, err := f(a[0], a[1], a[2])
			var e *InvalidInputError
			require(t, errors.As(err, &e) && e.Name == names[i][j], "want %s, got %v", names[i][j], err)
		}
	}
	largest := T(math.MaxFloat32)
	if !is32[T]() {
		largest = fromF64[T](math.MaxFloat64)
	}
	a := [3][3]T{{largest, -largest, .5}, {largest, 1, 1}, {largest, 1, 2}}
	for i, f := range balanceFunctions[T]() {
		_, err := f(a[i][0], a[i][1], a[i][2])
		require(t, errors.Is(err, ErrNoValue), "expected NoValue: %v", err)
	}
}

func TestUaFromEnergyInvalidInputsAndNonfiniteResults(t *testing.T) {
	invalidBalance[float64](t)
	invalidBalance[float32](t)
}
