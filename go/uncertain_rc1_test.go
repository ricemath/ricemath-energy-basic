package energybasic

import (
	"math"
	"testing"
)

func TestRc1UncertainGradientsMatchDifferences(t *testing.T) {
	x := []float64{0.01, 1e6, 3600, 15, 5, 800}
	step := noErr(Rc1Step(x[0], x[1], x[2], x[3], x[4], x[5]))
	m := make([]Measured[float64], 6)
	for i := range m {
		m[i] = Measured[float64]{x[i], 0.01 * math.Abs(x[i])}
	}
	r, err := Rc1StepU(m[0], m[1], m[2], m[3], m[4], m[5])
	if err != nil || math.Float64bits(r.Value) != math.Float64bits(step) {
		t.Fatalf("%v %v", r, err)
	}
	for i := range x {
		h := 1e-6 * math.Abs(x[i])
		a, b := append([]float64{}, x...), append([]float64{}, x...)
		a[i] += h
		b[i] -= h
		fa := noErr(Rc1Step(a[0], a[1], a[2], a[3], a[4], a[5]))
		fb := noErr(Rc1Step(b[0], b[1], b[2], b[3], b[4], b[5]))
		if want := (fa - fb) / (2 * h); math.Abs(r.Gradient[i]-want) > 1e-5*(math.Abs(want)+1e-9) {
			t.Errorf("step gradient %d: %v want %v", i, r.Gradient[i], want)
		}
	}
	sd := make([]float64, 6)
	for i := range sd {
		sd[i] = m[i].StdDev
	}
	p, err := Rc1StepPropagate(x, sd, nil)
	if err != nil || p.StdDev != r.StdDev {
		t.Fatal("U and Propagate differ")
	}
	h := noErr(Rc1HeatForSetpoint(x[0], x[1], x[2], x[3], x[4], 21))
	hr, err := Rc1HeatForSetpointU(m[0], m[1], m[2], m[3], m[4], Exact(21.0))
	if err != nil || hr.Value != h || hr.Gradient[5] == 0 {
		t.Fatalf("heat %v %v", hr, err)
	}
}

func TestRc1UncertainLimitsAndErrors(t *testing.T) {
	if _, err := Rc1TimeConstantU(Exact(0.0), Exact(1.0)); err == nil {
		t.Fatal("plain error expected")
	}
	r, err := Rc1StepU(Exact(0.01), Exact(1e6), Measured[float64]{1800, 1000}, Exact(15.0), Exact(5.0), Exact(0.0))
	if err != nil || r.Warning == nil || r.Warning.Input != "dt" {
		t.Fatalf("want near_limit for dt: %v %v", r, err)
	}
	s, err := Rc1SteadyU(Exact(0.01), Measured[float64]{5, 0.5}, Exact(800.0))
	if err != nil || s.Warning != nil || !near64(s.StdDev, 0.5) {
		t.Fatalf("%v %v", s, err)
	}
	e := noErr(Rc1SteadyU(Exact(0.01), Exact(5.0), Exact(800.0)))
	if e.StdDev != 0 {
		t.Fatal("exact inputs give zero deviation")
	}
}
