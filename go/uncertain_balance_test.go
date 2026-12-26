package energybasic

import (
	"math"
	"testing"
)

func TestBalanceUncertainForms(t *testing.T) {
	plain := noErr(BalancePoint(21.0, 600.0, 200.0))
	r, err := BalancePointU(Measured[float64]{21, 0.5}, Measured[float64]{600, 30}, Measured[float64]{200, 4})
	if err != nil {
		t.Fatal(err)
	}
	if math.Float64bits(r.Value) != math.Float64bits(plain) {
		t.Fatal("nominal bits differ")
	}
	p, err := BalancePointPropagate([]float64{21, 600, 200}, []float64{0.5, 30, 4}, [][]float64{{1, 0, 0}, {0, 1, 0}, {0, 0, 1}})
	if err != nil || p.StdDev != r.StdDev {
		t.Fatalf("U and Propagate differ: %v %v", p, err)
	}
	if want := math.Sqrt(0.25 + (30.0/200)*(30.0/200) + (600.0/(200*200)*4)*(600.0/(200*200)*4)); !near64(r.StdDev, want) {
		t.Fatalf("got %v want %v", r.StdDev, want)
	}
	ex := noErr(BalancePointU(Exact(21.0), Exact(600.0), Exact(200.0)))
	if ex.StdDev != 0 || ex.Warning != nil {
		t.Fatal("exact inputs must give zero deviation")
	}
}

func TestBalanceUncertainEdges(t *testing.T) {
	if _, err := DegreeDayEnergyU(Exact(200.0), Exact(2000.0), Exact(0.0)); err == nil {
		t.Fatal("plain error expected")
	}
	if _, err := UaFromEnergyPropagate([]float64{1, 2}, []float64{0, 0}, nil); err == nil {
		t.Fatal("length error expected")
	}
	if _, err := UaFromEnergyU(Exact(1.0), Exact(2.0), Measured[float64]{1, -1}); err == nil {
		t.Fatal("bad std_dev expected")
	}
	// two standard deviations reach the limit: warning at equality and below
	r, err := DegreeDayEnergyU(Measured[float64]{200, 0}, Measured[float64]{10, 5}, Exact(0.8))
	if err != nil || r.Warning == nil || r.Warning.Input != "degree_days" {
		t.Fatalf("want near_limit, got %v %v", r, err)
	}
	r = noErr(DegreeDayEnergyU(Measured[float64]{200, 0}, Measured[float64]{10.5, 5}, Exact(0.8)))
	if r.Warning != nil {
		t.Fatal("no warning expected above two deviations")
	}
	// float32 forms compile and agree on the nominal bits
	f, err := BalancePointU(Exact(float32(21)), Exact(float32(600)), Exact(float32(200)))
	g := noErr(BalancePoint(float32(21), 600, 200))
	if err != nil || f.Value != g {
		t.Fatal("float32 nominal differs")
	}
}

// noErr returns v and stops the test run with a panic when err is not nil. A test that
// uses a valid input needs no error path of its own.
func noErr[V any](v V, err error) V {
	if err != nil {
		panic(err)
	}
	return v
}
