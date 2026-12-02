package energybasic

import (
	"errors"
	"math"
	"testing"
)

func replayBalance[T Float](t *testing.T) {
	t.Helper()
	cases := []struct {
		name          string
		f             func(T, T, T) (T, error)
		rows, errs, x int
	}{
		{"balance_point", BalancePoint[T], 46, 10, 36}, {"degree_day_energy", DegreeDayEnergy[T], 37, 10, 27}, {"ua_from_energy", UaFromEnergy[T], 29, 11, 18},
	}
	for _, c := range cases {
		r := replay3(t, c.name, c.f)
		t.Logf("%s: %+v", c.name, r)
		if r.Rows != c.rows || r.ErrorRows != c.errs || r.XRows != c.x {
			t.Errorf("unexpected report: %+v", r)
		}
	}
}
func TestReplayF64(t *testing.T) { replayBalance[float64](t) }
func TestReplayF32(t *testing.T) { replayBalance[float32](t) }
func balanceProperties[T Float](t *testing.T) {
	t.Helper()
	for _, a := range [][3]float64{{0, 1, 1}, {125, 1800, .85}, {.125, .75, 1.25}, {10000, .001, .3}} {
		ua, dd, eff := T(a[0]), T(a[1]), T(a[2])
		e, err := DegreeDayEnergy(ua, dd, eff)
		if err != nil {
			t.Fatal(err)
		}
		got, err := UaFromEnergy(e, dd, eff)
		if err != nil || abs(got-ua) > 4*epsilon[T]()*ua {
			t.Fatalf("inverse: %v %v", got, err)
		}
		if z, err := DegreeDayEnergy(ua, 0, eff); z != 0 || err != nil {
			t.Fatalf("zero days: %v %v", z, err)
		}
	}
	for _, v := range []T{-40, 0, 21.5, 100} {
		if got, err := BalancePoint(v, 0, 125); got != v || err != nil {
			t.Fatalf("zero gains: %v %v", got, err)
		}
	}
}
func TestBalancePointInverseAndZeroIdentities(t *testing.T) {
	balanceProperties[float64](t)
	balanceProperties[float32](t)
}
func TestDegreeDayEnergyF32AgreesWithF64(t *testing.T) {
	for _, a := range [][3]float32{{21.5, 3.25, .85}, {.125, .75, 1.25}, {10000, .001, .3}, {0, 1, 1}} {
		for i, f := range []func(float32, float32, float32) (float32, error){BalancePoint[float32], DegreeDayEnergy[float32], UaFromEnergy[float32]} {
			got, err := f(a[0], a[1], a[2])
			if err != nil {
				t.Fatal(err)
			}
			want, err := []func(float64, float64, float64) (float64, error){BalancePoint[float64], DegreeDayEnergy[float64], UaFromEnergy[float64]}[i](float64(a[0]), float64(a[1]), float64(a[2]))
			if err != nil || math.Abs(float64(got)-want) > 8*float64(epsilon[float32]())*math.Abs(want) {
				t.Fatalf("precision: %v %v %v", got, want, err)
			}
		}
	}
}
func invalidBalance[T Float](t *testing.T) {
	t.Helper()
	nan := T(math.NaN())
	cases := []struct {
		f       func(T, T, T) (T, error)
		a, b, c T
		name    string
	}{
		{BalancePoint[T], 1, 0, 0, "ua"}, {BalancePoint[T], nan, nan, 0, "t_set"}, {BalancePoint[T], 1, nan, 0, "gains"},
		{DegreeDayEnergy[T], 1, 1, 0, "efficiency"}, {DegreeDayEnergy[T], -1, -1, 0, "ua"}, {DegreeDayEnergy[T], 1, -1, 0, "degree_days"},
		{UaFromEnergy[T], 1, 1, 0, "efficiency"}, {UaFromEnergy[T], -1, 0, 0, "energy"}, {UaFromEnergy[T], 1, 0, 0, "degree_days"},
	}
	for _, c := range cases {
		_, err := c.f(c.a, c.b, c.c)
		var e *InvalidInputError
		if !errors.As(err, &e) || e.Name != c.name {
			t.Errorf("want %s, got %v", c.name, err)
		}
	}
	max := T(math.MaxFloat32)
	if !is32[T]() {
		max = fromF64[T](math.MaxFloat64)
	}
	for _, c := range []struct {
		f       func(T, T, T) (T, error)
		a, b, c T
	}{{BalancePoint[T], max, -max, .5}, {DegreeDayEnergy[T], max, 1, 1}, {UaFromEnergy[T], max, 1, 2}} {
		if _, err := c.f(c.a, c.b, c.c); !errors.Is(err, ErrNoValue) {
			t.Errorf("expected NoValue: %v", err)
		}
	}
}
func TestUaFromEnergyInvalidInputsAndNonfiniteResults(t *testing.T) {
	invalidBalance[float64](t)
	invalidBalance[float32](t)
}
