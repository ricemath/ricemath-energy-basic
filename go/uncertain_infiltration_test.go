package energybasic

import (
	"math"
	"testing"
)

func TestInfiltrationUncertainForms(t *testing.T) {
	plain := noErr(AirChangesPerHour(0.05, 250.0))
	r, err := AirChangesPerHourU(Measured[float64]{0.05, 0.005}, Measured[float64]{250, 10})
	if err != nil || math.Float64bits(r.Value) != math.Float64bits(plain) {
		t.Fatalf("%v %v", r, err)
	}
	want := math.Hypot(3600/250.0*0.005, 3600*0.05/250/250*10)
	if !near64(r.StdDev, want) {
		t.Fatalf("got %v want %v", r.StdDev, want)
	}
	d0 := noErr(AchFromDecay(1000.0, 600.0, 400.0, 3600.0))
	d, err := AchFromDecayU(Measured[float64]{1000, 10}, Measured[float64]{600, 10}, Exact(400.0), Measured[float64]{3600, 60})
	if err != nil || d.Value != d0 || d.StdDev <= 0 || d.Warning != nil {
		t.Fatalf("%v %v", d, err)
	}
	p, err := AchFromDecayPropagate([]float64{1000, 600, 400, 3600}, []float64{10, 10, 0, 60}, [][]float64{{1, .5, 0, 0}, {.5, 1, 0, 0}, {0, 0, 1, 0}, {0, 0, 0, 1}})
	if err != nil || p.StdDev == d.StdDev {
		t.Fatalf("correlation must change the deviation: %v %v", p, err)
	}
	// dt in a numerical derivative check for the injection form
	i, err := AchFromConstantInjectionU(Measured[float64]{1e-3, 1e-5}, Exact(500.0), Exact(400.0), Measured[float64]{250, 5})
	if err != nil || i.Gradient[0] == 0 || i.Gradient[3] >= 0 {
		t.Fatalf("%v %v", i, err)
	}
}

func TestInfiltrationUncertainBoundaries(t *testing.T) {
	// c1 - c_out within two deviations: near_limit names the concentration
	d, err := AchFromDecayU(Exact(1000.0), Measured[float64]{410, 10}, Exact(400.0), Exact(3600.0))
	if err != nil || d.Warning == nil || d.Warning.Input != "c1" {
		t.Fatalf("%v %v", d, err)
	}
	d = noErr(AchFromDecayU(Exact(1000.0), Measured[float64]{421, 10}, Exact(400.0), Exact(3600.0)))
	if d.Warning != nil {
		t.Fatal("outside two deviations gives no warning")
	}
	i, err := AchFromConstantInjectionU(Exact(1e-3), Measured[float64]{410, 5}, Exact(400.0), Exact(250.0))
	if err != nil || i.Warning == nil || i.Warning.Input != "conc" {
		t.Fatalf("%v %v", i, err)
	}
	if _, err := AirChangesPerHourU(Exact(0.05), Exact(0.0)); err == nil {
		t.Fatal("plain error expected")
	}
	if _, err := AchFromDecayU(Exact(1.0), Exact(1.0), Exact(1.0), Exact(1.0)); err == nil {
		t.Fatal("plain error expected")
	}
	e := noErr(AirChangesPerHourU(Exact(0.05), Exact(250.0)))
	if e.StdDev != 0 {
		t.Fatal("exact inputs give zero deviation")
	}
}
