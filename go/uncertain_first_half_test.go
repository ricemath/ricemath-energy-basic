package energybasic

import (
	"errors"
	"math"
	"testing"
)

type firstHalfCase struct {
	name   string
	values []float64
	plain  func(v []float64) (float64, error)
	u      func(m []Measured[float64]) (Result[float64], error)
	prop   func(v, s []float64, c [][]float64) (Result[float64], error)
}

// firstHalfAdapt turns a variadic uncertain function into a slice function.
func firstHalfAdapt(f func(a ...Measured[float64]) (Result[float64], error)) func([]Measured[float64]) (Result[float64], error) {
	return func(x []Measured[float64]) (Result[float64], error) { return f(x...) }
}

func firstHalfTriangleCases() []firstHalfCase {
	return []firstHalfCase{
		{
			"cdd_single_triangle",
			[]float64{2, 12, 8},
			func(v []float64) (float64, error) { return CddSingleTriangle(v[0], v[1], v[2]) },
			firstHalfAdapt(func(a ...Measured[float64]) (Result[float64], error) { return CddSingleTriangleU(a[0], a[1], a[2]) }), CddSingleTrianglePropagate[float64],
		},
		{
			"hdd_double_triangle",
			[]float64{2, 12, 3, 8},
			func(v []float64) (float64, error) { return HddDoubleTriangle(v[0], v[1], v[2], v[3]) },
			firstHalfAdapt(func(a ...Measured[float64]) (Result[float64], error) {
				return HddDoubleTriangleU(a[0], a[1], a[2], a[3])
			}), HddDoubleTrianglePropagate[float64],
		},
		{
			"cdd_double_triangle",
			[]float64{2, 12, 3, 8},
			func(v []float64) (float64, error) { return CddDoubleTriangle(v[0], v[1], v[2], v[3]) },
			firstHalfAdapt(func(a ...Measured[float64]) (Result[float64], error) {
				return CddDoubleTriangleU(a[0], a[1], a[2], a[3])
			}), CddDoubleTrianglePropagate[float64],
		},
		{
			"hdd_mean",
			[]float64{2, 12, 8},
			func(v []float64) (float64, error) { return HddMean(v[0], v[1], v[2]) },
			firstHalfAdapt(func(a ...Measured[float64]) (Result[float64], error) { return HddMeanU(a[0], a[1], a[2]) }), HddMeanPropagate[float64],
		},
		{
			"cdd_mean",
			[]float64{2, 12, 5},
			func(v []float64) (float64, error) { return CddMean(v[0], v[1], v[2]) },
			firstHalfAdapt(func(a ...Measured[float64]) (Result[float64], error) { return CddMeanU(a[0], a[1], a[2]) }), CddMeanPropagate[float64],
		},
	}
}

func firstHalfSineCases() []firstHalfCase {
	return []firstHalfCase{
		{
			"cdd_met_office",
			[]float64{2, 12, 5},
			func(v []float64) (float64, error) { return CddMetOffice(v[0], v[1], v[2]) },
			firstHalfAdapt(func(a ...Measured[float64]) (Result[float64], error) { return CddMetOfficeU(a[0], a[1], a[2]) }), CddMetOfficePropagate[float64],
		},
		{
			"cdd_single_sine",
			[]float64{2, 12, 5},
			func(v []float64) (float64, error) { return CddSingleSine(v[0], v[1], v[2]) },
			firstHalfAdapt(func(a ...Measured[float64]) (Result[float64], error) { return CddSingleSineU(a[0], a[1], a[2]) }), CddSingleSinePropagate[float64],
		},
		{
			"hdd_double_sine",
			[]float64{2, 12, 3, 8},
			func(v []float64) (float64, error) { return HddDoubleSine(v[0], v[1], v[2], v[3]) },
			firstHalfAdapt(func(a ...Measured[float64]) (Result[float64], error) { return HddDoubleSineU(a[0], a[1], a[2], a[3]) }), HddDoubleSinePropagate[float64],
		},
		{
			"cdd_double_sine",
			[]float64{2, 12, 3, 8},
			func(v []float64) (float64, error) { return CddDoubleSine(v[0], v[1], v[2], v[3]) },
			firstHalfAdapt(func(a ...Measured[float64]) (Result[float64], error) { return CddDoubleSineU(a[0], a[1], a[2], a[3]) }), CddDoubleSinePropagate[float64],
		},
		{
			"cdd_single_sine_horizontal",
			[]float64{2, 12, 5, 9},
			func(v []float64) (float64, error) { return CddSingleSineHorizontal(v[0], v[1], v[2], v[3]) },
			firstHalfAdapt(func(a ...Measured[float64]) (Result[float64], error) {
				return CddSingleSineHorizontalU(a[0], a[1], a[2], a[3])
			}), CddSingleSineHorizontalPropagate[float64],
		},
	}
}

func firstHalfMonthlyCases() []firstHalfCase {
	return []firstHalfCase{
		{
			"cdd_single_sine_vertical",
			[]float64{2, 12, 5, 9},
			func(v []float64) (float64, error) { return CddSingleSineVertical(v[0], v[1], v[2], v[3]) },
			firstHalfAdapt(func(a ...Measured[float64]) (Result[float64], error) {
				return CddSingleSineVerticalU(a[0], a[1], a[2], a[3])
			}), CddSingleSineVerticalPropagate[float64],
		},
		{
			"cdd_double_sine_horizontal",
			[]float64{2, 12, 3, 5, 9},
			func(v []float64) (float64, error) { return CddDoubleSineHorizontal(v[0], v[1], v[2], v[3], v[4]) },
			firstHalfAdapt(func(a ...Measured[float64]) (Result[float64], error) {
				return CddDoubleSineHorizontalU(a[0], a[1], a[2], a[3], a[4])
			}), CddDoubleSineHorizontalPropagate[float64],
		},
		{
			"cdd_double_sine_vertical",
			[]float64{2, 12, 3, 5, 9},
			func(v []float64) (float64, error) { return CddDoubleSineVertical(v[0], v[1], v[2], v[3], v[4]) },
			firstHalfAdapt(func(a ...Measured[float64]) (Result[float64], error) {
				return CddDoubleSineVerticalU(a[0], a[1], a[2], a[3], a[4])
			}), CddDoubleSineVerticalPropagate[float64],
		},
		{
			"cdd_monthly_erbs",
			[]float64{12, 3, 15, 30},
			func(v []float64) (float64, error) { return CddMonthlyErbs(v[0], v[1], v[2], v[3]) },
			firstHalfAdapt(func(a ...Measured[float64]) (Result[float64], error) { return CddMonthlyErbsU(a[0], a[1], a[2], a[3]) }), CddMonthlyErbsPropagate[float64],
		},
		{
			"cdd_monthly_hitchin",
			[]float64{18, 15, 0.5, 30},
			func(v []float64) (float64, error) { return CddMonthlyHitchin(v[0], v[1], v[2], v[3]) },
			firstHalfAdapt(func(a ...Measured[float64]) (Result[float64], error) {
				return CddMonthlyHitchinU(a[0], a[1], a[2], a[3])
			}), CddMonthlyHitchinPropagate[float64],
		},
	}
}

func firstHalfCases() []firstHalfCase {
	out := firstHalfTriangleCases()
	out = append(out, firstHalfSineCases()...)
	return append(out, firstHalfMonthlyCases()...)
}

// The value of each uncertain result has the bits of the plain call, from U and from Propagate.
func TestFirstHalfValuesHavePlainBits(t *testing.T) {
	for _, c := range firstHalfCases() {
		want, err := c.plain(c.values)
		if err != nil {
			t.Fatalf("%s: %v", c.name, err)
		}
		ms := make([]Measured[float64], len(c.values))
		std := make([]float64, len(c.values))
		for i, v := range c.values {
			std[i] = 0.01 * math.Max(math.Abs(v), 1)
			ms[i] = Measured[float64]{Value: v, StdDev: std[i]}
		}
		r, err := c.u(ms)
		if err != nil || math.Float64bits(r.Value) != math.Float64bits(want) {
			t.Errorf("%s U: %v %v want %v", c.name, r.Value, err, want)
		}
		p, err := c.prop(c.values, std, nil)
		if err != nil || math.Float64bits(p.Value) != math.Float64bits(want) || p.StdDev != r.StdDev {
			t.Errorf("%s Propagate: %v %v", c.name, p, err)
		}
	}
}

// A full correlation matrix changes the variance as g' D R D g says, with the full gradient.
func TestFirstHalfCorrelatedVariance(t *testing.T) {
	for _, c := range firstHalfCases() {
		n := len(c.values)
		std := make([]float64, n)
		for i, v := range c.values {
			std[i] = 0.01 * math.Max(math.Abs(v), 1)
		}
		corr := make([][]float64, n)
		for i := range corr {
			corr[i] = make([]float64, n)
			for j := range corr[i] {
				corr[i][j] = 0
				if i == j {
					corr[i][j] = 1
				} else if i < 2 && j < 2 {
					corr[i][j] = 0.5
				}
			}
		}
		r, err := c.prop(c.values, std, corr)
		if err != nil {
			t.Fatalf("%s: %v", c.name, err)
		}
		v := 0.0
		for i := range corr {
			for j := range corr {
				v += r.Gradient[i] * std[i] * corr[i][j] * std[j] * r.Gradient[j]
			}
		}
		if got := r.StdDev; math.Abs(got-math.Sqrt(math.Max(v, 0))) > 1e-12*math.Max(1, got) {
			t.Errorf("%s: std_dev %v want %v", c.name, got, math.Sqrt(v))
		}
	}
}

// A base within two standard deviations of a seam gives near_limit, and a collapsed day is unavailable.
func TestFirstHalfSeamAndNearLimit(t *testing.T) {
	cases := []struct {
		f      func(v, s []float64, c [][]float64) (Result[float64], error)
		values []float64
	}{
		{CddSingleTrianglePropagate[float64], []float64{2, 12, 12}},
		{CddMeanPropagate[float64], []float64{2, 12, 7}},
		{CddMetOfficePropagate[float64], []float64{2, 12, 7}},
		{CddSingleSinePropagate[float64], []float64{2, 12, 12}},
		{CddMonthlyErbsPropagate[float64], []float64{12, 3, 12, 30}},
		{CddMonthlyHitchinPropagate[float64], []float64{18, 18, 0.5, 30}},
	}
	for i, c := range cases {
		std := make([]float64, len(c.values))
		for k := range std {
			std[k] = 0.1
		}
		r, err := c.f(c.values, std, nil)
		if err != nil || r.Warning == nil || r.Warning.Kind != "near_limit" {
			t.Errorf("case %d: %v %v", i, r, err)
		}
	}
	_, err := CddMeanPropagate([]float64{5, 5, 5}, []float64{0.1, 0.1, 0.1}, nil)
	var ue *UnavailableError
	_, err2 := CddMetOfficePropagate([]float64{5, 5, 5}, []float64{0.1, 0.1, 0.1}, nil)
	if err != nil {
		t.Errorf("mean collapsed day should stay available: %v", err)
	}
	if !errors.As(err2, &ue) {
		t.Errorf("Met Office collapsed day: %v", err2)
	}
	// Plain errors pass through unchanged.
	if _, err := CddSingleSinePropagate([]float64{12, 2, 5}, []float64{0, 0, 0}, nil); err == nil {
		t.Error("invalid day accepted")
	}
}
