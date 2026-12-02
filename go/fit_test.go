package energybasic

import (
	"math"
	"slices"
	"testing"
)

func fitTests[T Float](t *testing.T) {
	r := replay(t, "power_law_fit", func(v string, _ []T, l [][]T) (T, error) {
		f, e := NewPowerLawFit(l[0], l[1])
		return map[string]T{"c": f.C, "n": f.N, "r2": f.RSquared}[v], e
	})
	t.Logf("power_law_fit: %+v", r)
	require(t, r.Rows == 27 && r.ErrorRows == 12 && r.XRows == 15, "report %+v", r)
	n := map[bool]int{false: 74, true: 66}[is32[T]()]
	replayData[T](t, "variable_base", n)
	tol := max(T(1e-12), 32*epsilon[T]())
	for _, c := range []T{.3, .6} {
		dp, q := []T{10, 20, 30, 40, 50}, make([]T, 5)
		for i, p := range dp {
			q[i] = T(float64(c) * math.Pow(float64(p), .6))
		}
		for range 2 {
			f := must(NewPowerLawFit(dp, q))
			require(t, abs(f.C-c) < tol && abs(f.N-.6) < tol && abs(f.RSquared-1) < tol, "exact/scaled/reversed %+v", f)
			slices.Reverse(dp)
			slices.Reverse(q)
		}
	}
	for _, kind := range []DegreeDayKind{DegreeDayKindHeating, DegreeDayKindCooling} {
		temps, energy := make([]T, 41), make([]T, 41)
		for i := range temps {
			temps[i] = T(i) - 5
			gap := 15 - temps[i]
			if kind == DegreeDayKindCooling {
				gap = -gap
			}
			energy[i] = T(2*max(gap, 0)) + 3
		}
		v := must(DegreeDayRegression(temps, energy, 15, kind))
		require(t, abs(v[0]-3) <= 1e-4 && abs(v[1]-2) <= 1e-4 && abs(v[2]-1) <= 1e-4, "line %v", v)
		b := must(VariableBaseFit(temps, energy, kind, 5, 25, 40))
		require(t, abs(b[0]-15) <= .5 && abs(b[2]-2) <= .1 && abs(b[3]-1) <= 1e-3, "search %v", b)
	}
}

func TestNewPowerLawFitDegreeDayRegressionVariableBaseFit(t *testing.T) {
	fitTests[float64](t)
	fitTests[float32](t)
}
