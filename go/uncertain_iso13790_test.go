package energybasic

import (
	"math"
	"testing"
)

func TestIso13790GainSplitUncertain(t *testing.T) {
	x := []float64{300, 200, 0.4, 60, 120, 20, 3}
	plain, err := Iso13790GainSplit(x[0], x[1], x[2], x[3], x[4], x[5], x[6])
	if err != nil {
		t.Fatal(err)
	}
	m := make([]Measured[float64], 7)
	sd := make([]float64, 7)
	for i := range m {
		m[i] = Measured[float64]{x[i], 0.01 * x[i]}
		sd[i] = m[i].StdDev
	}
	r, err := Iso13790GainSplitU(m[0], m[1], m[2], m[3], m[4], m[5], m[6])
	if err != nil {
		t.Fatal(err)
	}
	for k := range r {
		if math.Float64bits(r[k].Value) != math.Float64bits(plain[k]) {
			t.Fatalf("output %d nominal bits differ", k)
		}
		for i := range x {
			h := 1e-6 * x[i]
			a, b := append([]float64{}, x...), append([]float64{}, x...)
			a[i] += h
			b[i] -= h
			fa := noErr(Iso13790GainSplit(a[0], a[1], a[2], a[3], a[4], a[5], a[6]))
			fb := noErr(Iso13790GainSplit(b[0], b[1], b[2], b[3], b[4], b[5], b[6]))
			if want := (fa[k] - fb[k]) / (2 * h); math.Abs(r[k].Gradient[i]-want) > 1e-6*(math.Abs(want)+1e-9) {
				t.Errorf("output %d gradient %d: %v want %v", k, i, r[k].Gradient[i], want)
			}
		}
	}
	p, err := Iso13790GainSplitPropagate(x, sd, nil)
	if err != nil || p[1].StdDev != r[1].StdDev {
		t.Fatal("U and Propagate differ")
	}
}

func TestIso13790GainSplitUncertainLimits(t *testing.T) {
	e := Exact[float64]
	// air_fraction 0.99 with deviation 0.01 reaches the upper limit at two deviations
	r, err := Iso13790GainSplitU(e(300), e(200), Measured[float64]{0.99, 0.01}, e(60), e(120), e(20), e(3))
	if err != nil || r[0].Warning == nil || r[0].Warning.Input != "air_fraction" {
		t.Fatalf("%v %v", r, err)
	}
	if _, err := Iso13790GainSplitU(e(300), e(200), e(1.5), e(60), e(120), e(20), e(3)); err == nil {
		t.Fatal("plain error expected")
	}
	z := noErr(Iso13790GainSplitU(e(300), e(200), e(0.4), e(60), e(120), e(20), e(3)))
	if z[0].StdDev != 0 || z[1].StdDev != 0 || z[2].StdDev != 0 {
		t.Fatal("exact inputs give zero deviation")
	}
}
