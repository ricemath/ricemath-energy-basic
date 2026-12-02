package energybasic

import (
	"errors"
	"math"
	"testing"
)

func fitReplay[T Float](t *testing.T) {
	r := replay(t, "power_law_fit", func(v string, _ []T, l [][]T) (T, error) {
		f, err := NewPowerLawFit(l[0], l[1])
		return map[string]T{"c": f.C, "n": f.N, "r2": f.RSquared}[v], err
	})
	t.Logf("power_law_fit: %+v", r)
	require(t, r.Rows == 27 && r.ErrorRows == 12 && r.XRows == 15, "report %+v", r)
	n := 74
	if is32[T]() {
		n = 66
	}
	replayData[T](t, "variable_base", n)
}

func TestNewPowerLawFitDegreeDayRegressionVariableBaseFitReplay(t *testing.T) {
	fitReplay[float64](t)
	fitReplay[float32](t)
}

func fitProperties[T Float](t *testing.T) {
	tol := T(1e-12)
	if is32[T]() {
		tol = 1e-5
	}
	dp, q := []T{10, 20, 30, 40, 50}, make([]T, 5)
	for i, p := range dp {
		q[i] = T(.3 * math.Pow(float64(p), .6))
	}
	f, err := NewPowerLawFit(dp, q)
	require(t, err == nil && abs(f.C-.3) < tol && abs(f.N-.6) < tol && abs(f.RSquared-1) < tol, "exact %+v %v", f, err)
	for i := range q {
		q[i] *= 2
	}
	scaled, err := NewPowerLawFit(dp, q)
	require(t, err == nil && abs(scaled.C-2*f.C) < tol && abs(scaled.N-f.N) < tol, "scaling")
	for i := 0; i < 2; i++ {
		dp[i], dp[4-i] = dp[4-i], dp[i]
		q[i], q[4-i] = q[4-i], q[i]
	}
	rev, err := NewPowerLawFit(dp, q)
	require(t, err == nil && abs(rev.C-scaled.C) < tol && abs(rev.N-scaled.N) < tol && abs(rev.RSquared-scaled.RSquared) < tol, "reverse")
}

func regressionProperties[T Float](t *testing.T) {
	for _, kind := range []DegreeDayKind{DegreeDayKindHeating, DegreeDayKindCooling} {
		temps, e := make([]T, 41), make([]T, 41)
		for i := range temps {
			temps[i] = T(i) - 5
			gap := 15 - temps[i]
			if kind == DegreeDayKindCooling {
				gap = -gap
			}
			e[i] = T(2*max(gap, 0)) + 3
		}
		line, err := DegreeDayRegression(temps, e, 15, kind)
		require(t, err == nil && abs(line[0]-3) <= 1e-4 && abs(line[1]-2) <= 1e-4 && abs(line[2]-1) <= 1e-4, "line %v %v", line, err)
		found, err := VariableBaseFit(temps, e, kind, 5, 25, 40)
		require(t, err == nil && abs(found[0]-15) <= .5 && abs(found[2]-2) <= .1 && abs(found[3]-1) <= 1e-3, "search %v %v", found, err)
	}
}

func TestNewPowerLawFitDegreeDayRegressionVariableBaseFitProperties(t *testing.T) {
	fitProperties[float64](t)
	fitProperties[float32](t)
	regressionProperties[float64](t)
	regressionProperties[float32](t)
}

func TestNewPowerLawFitF32AgreesWithF64(t *testing.T) {
	dp, q := []float64{10, 20, 30, 40, 50}, make([]float64, 5)
	p32, q32 := make([]float32, 5), make([]float32, 5)
	for i, p := range dp {
		q[i] = .3 * math.Pow(p, .6)
		p32[i], q32[i] = float32(p), float32(q[i])
	}
	w, e := NewPowerLawFit(dp, q)
	v, err := NewPowerLawFit(p32, q32)
	require(t, e == nil && err == nil, "fit errors")
	for i, a := range []float32{v.C, v.N, v.RSquared} {
		b := []float64{w.C, w.N, w.RSquared}[i]
		require(t, math.Abs(float64(a)-b) <= 1e-4*math.Abs(b), "precision")
	}
}

func TestNewPowerLawFitRejectedInputs(t *testing.T) {
	for i, pair := range [][2][]float64{{{4}, {1}}, {nil, nil}, {{4, 10}, {1}}, {{4, 10}, {1, 2, 3}}, {{0, 10}, {-1, 1}}} {
		_, err := NewPowerLawFit(pair[0], pair[1])
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == []string{"dp", "dp", "q", "q", "dp"}[i], "input order: %v", err)
	}
	_, err := NewPowerLawFit([]float64{10, 10, 10}, []float64{1, 2, 3})
	require(t, errors.Is(err, ErrNoValue), "equal pressures: %v", err)
}
