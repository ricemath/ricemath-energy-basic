package energybasic

import (
	"errors"
	"math"
	"testing"
)

type remainingCase struct {
	name   string
	values []float64
	plain  func(v []float64) (float64, error)
	u      func(m []Measured[float64]) (Result[float64], error)
	prop   func(v, s []float64, c [][]float64) (Result[float64], error)
}

//nolint:funlen // one table of cases, one row per function
func remainingCases() []remainingCase {
	m := func(f func(a ...Measured[float64]) (Result[float64], error)) func([]Measured[float64]) (Result[float64], error) {
		return func(x []Measured[float64]) (Result[float64], error) { return f(x...) }
	}
	return []remainingCase{
		{
			"hdd_single_triangle",
			[]float64{2, 12, 8},
			func(v []float64) (float64, error) { return HddSingleTriangle(v[0], v[1], v[2]) },
			m(func(a ...Measured[float64]) (Result[float64], error) { return HddSingleTriangleU(a[0], a[1], a[2]) }), HddSingleTrianglePropagate[float64],
		},
		{
			"hdd_met_office",
			[]float64{2, 12, 8},
			func(v []float64) (float64, error) { return HddMetOffice(v[0], v[1], v[2]) },
			m(func(a ...Measured[float64]) (Result[float64], error) { return HddMetOfficeU(a[0], a[1], a[2]) }), HddMetOfficePropagate[float64],
		},
		{
			"hdd_single_sine",
			[]float64{2, 12, 8},
			func(v []float64) (float64, error) { return HddSingleSine(v[0], v[1], v[2]) },
			m(func(a ...Measured[float64]) (Result[float64], error) { return HddSingleSineU(a[0], a[1], a[2]) }), HddSingleSinePropagate[float64],
		},
		{
			"sherman_grimsrud_flow",
			[]float64{100, 16, 3, 1, 1},
			func(v []float64) (float64, error) { return ShermanGrimsrudFlow(v[0], v[1], v[2], v[3], v[4]) },
			m(func(a ...Measured[float64]) (Result[float64], error) {
				return ShermanGrimsrudFlowU(a[0], a[1], a[2], a[3], a[4])
			}), ShermanGrimsrudFlowPropagate[float64],
		},
		{
			"stack_pressure",
			[]float64{1.2, 9.81, 10, 293, 273},
			func(v []float64) (float64, error) { return StackPressure(v[0], v[1], v[2], v[3], v[4]) },
			m(func(a ...Measured[float64]) (Result[float64], error) {
				return StackPressureU(a[0], a[1], a[2], a[3], a[4])
			}), StackPressurePropagate[float64],
		},
		{
			"wind_pressure",
			[]float64{1.2, 0.5, 5},
			func(v []float64) (float64, error) { return WindPressure(v[0], v[1], v[2]) },
			m(func(a ...Measured[float64]) (Result[float64], error) { return WindPressureU(a[0], a[1], a[2]) }), WindPressurePropagate[float64],
		},
		{
			"wind_speed_power_law",
			[]float64{5, 10, 20, 0.2},
			func(v []float64) (float64, error) { return WindSpeedPowerLaw(v[0], v[1], v[2], v[3]) },
			m(func(a ...Measured[float64]) (Result[float64], error) {
				return WindSpeedPowerLawU(a[0], a[1], a[2], a[3])
			}), WindSpeedPowerLawPropagate[float64],
		},
		{
			"wind_speed_log_law",
			[]float64{5, 10, 20, 0.1},
			func(v []float64) (float64, error) { return WindSpeedLogLaw(v[0], v[1], v[2], v[3]) },
			m(func(a ...Measured[float64]) (Result[float64], error) { return WindSpeedLogLawU(a[0], a[1], a[2], a[3]) }), WindSpeedLogLawPropagate[float64],
		},
		{
			"wind_speed_site",
			[]float64{5, 10, 0.15, 270, 20, 0.3, 460},
			func(v []float64) (float64, error) {
				return WindSpeedSite(v[0], v[1], v[2], v[3], v[4], v[5], v[6])
			},
			m(func(a ...Measured[float64]) (Result[float64], error) {
				return WindSpeedSiteU(a[0], a[1], a[2], a[3], a[4], a[5], a[6])
			}), WindSpeedSitePropagate[float64],
		},
		{
			"wind_pressure_at_height",
			[]float64{1.2, 0.5, 5, 10, 20, 0.2},
			func(v []float64) (float64, error) {
				return WindPressureAtHeight(v[0], v[1], v[2], v[3], v[4], v[5])
			},
			m(func(a ...Measured[float64]) (Result[float64], error) {
				return WindPressureAtHeightU(a[0], a[1], a[2], a[3], a[4], a[5])
			}), WindPressureAtHeightPropagate[float64],
		},
		{
			"power_law_flow",
			[]float64{0.01, 0.65, 4},
			func(v []float64) (float64, error) { return PowerLawFlow(v[0], v[1], v[2]) },
			m(func(a ...Measured[float64]) (Result[float64], error) { return PowerLawFlowU(a[0], a[1], a[2]) }), PowerLawFlowPropagate[float64],
		},
		{
			"leakage_area",
			[]float64{0.01, 0.65, 4, 1.2, 0.6},
			func(v []float64) (float64, error) { return LeakageArea(v[0], v[1], v[2], v[3], v[4]) },
			m(func(a ...Measured[float64]) (Result[float64], error) {
				return LeakageAreaU(a[0], a[1], a[2], a[3], a[4])
			}), LeakageAreaPropagate[float64],
		},
		{
			"superpose_flows",
			[]float64{0.02, 0.03, 0.65, 0.1},
			func(v []float64) (float64, error) { return SuperposeFlows(v[0], v[1], v[2], v[3]) },
			m(func(a ...Measured[float64]) (Result[float64], error) { return SuperposeFlowsU(a[0], a[1], a[2], a[3]) }), SuperposeFlowsPropagate[float64],
		},
	}
}

func stdFor(values []float64) []float64 {
	std := make([]float64, len(values))
	for i, v := range values {
		std[i] = 0.01 * math.Max(math.Abs(v), 1)
	}
	return std
}

// The value of each remaining uncertain result has the bits of the plain call, from U and Propagate.
func TestRemainingValuesHavePlainBits(t *testing.T) {
	for _, c := range remainingCases() {
		want, err := c.plain(c.values)
		if err != nil {
			t.Fatalf("%s: %v", c.name, err)
		}
		std := stdFor(c.values)
		ms := make([]Measured[float64], len(c.values))
		for i, v := range c.values {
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
		if _, err := c.prop(c.values[:len(c.values)-1], std, nil); err == nil {
			t.Errorf("%s: short input accepted", c.name)
		}
	}
}

// A correlation matrix changes the variance as g' D R D g says, with the full gradient.
func TestRemainingCorrelatedVariance(t *testing.T) {
	for _, c := range remainingCases() {
		n := len(c.values)
		std := stdFor(c.values)
		corr := make([][]float64, n)
		for i := range corr {
			corr[i] = make([]float64, n)
			for j := range corr[i] {
				switch {
				case i == j:
					corr[i][j] = 1
				case i < 2 && j < 2:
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
		bad := [][]float64{{1, 2}, {2, 1}}
		if _, err := c.prop(c.values, std, bad); !errors.Is(err, ErrBadCorrelation) {
			t.Errorf("%s: bad correlation: %v", c.name, err)
		}
	}
}

// Seam, limit and unavailable outputs follow the Rust core.
func TestRemainingSeamAndNearLimit(t *testing.T) {
	warn := []struct {
		name   string
		f      func(v, s []float64, c [][]float64) (Result[float64], error)
		values []float64
		input  string
	}{
		{"hdd_single_triangle", HddSingleTrianglePropagate[float64], []float64{2, 12, 12}, "base"},
		{"hdd_met_office", HddMetOfficePropagate[float64], []float64{2, 12, 7}, "base"},
		{"hdd_single_sine", HddSingleSinePropagate[float64], []float64{2, 12, 2}, "base"},
		{"sherman_grimsrud_flow", ShermanGrimsrudFlowPropagate[float64], []float64{100, 0.05, 3, 1, 1}, "ela"},
		{"wind_pressure", WindPressurePropagate[float64], []float64{1.2, 0.5, 0.05}, "speed"},
		{"stack_pressure", StackPressurePropagate[float64], []float64{0.05, 9.81, 10, 293, 273}, "rho_out"},
		{"power_law_flow", PowerLawFlowPropagate[float64], []float64{0.01, 1, 0}, "c"},
		{"leakage_area", LeakageAreaPropagate[float64], []float64{0.01, 0.99, 4, 1.2, 0.6}, "c"},
		{"superpose_flows", SuperposeFlowsPropagate[float64], []float64{0.05, 0.03, 0.65, 0.1}, "q_stack"},
		{"wind_speed_log_law", WindSpeedLogLawPropagate[float64], []float64{5, 10, 20, 9.99}, "z_ref"},
	}
	for _, c := range warn {
		std := make([]float64, len(c.values))
		for k := range std {
			std[k] = 0.1
		}
		r, err := c.f(c.values, std, nil)
		if err != nil || r.Warning == nil || r.Warning.Kind != "near_limit" {
			t.Errorf("%s: %v %v", c.name, r, err)
		}
	}
	// A cusp of the flow at dp = 0 (n < 1) has no finite slope; n = 1 stays available.
	var ue *UnavailableError
	_, err := PowerLawFlowPropagate([]float64{0.01, 0.65, 0}, []float64{0, 0, 0.1}, nil)
	if !errors.As(err, &ue) {
		t.Errorf("cusp: %v", err)
	}
	if _, err := PowerLawFlowPropagate([]float64{0.01, 1, 0}, []float64{0, 0, 0.1}, nil); err != nil {
		t.Errorf("n = 1 line: %v", err)
	}
	// An exact input with no finite slope is refused only by the full gradient form.
	if _, err := ShermanGrimsrudFlowU(Exact(1.0), Exact(1.0), Exact(0.0), Measured[float64]{Value: 0, StdDev: 0.1}, Exact(1.0)); err == nil {
		t.Error("zero radicand with a deviation on c_stack accepted")
	}
	// Plain errors pass through unchanged.
	if _, err := WindSpeedLogLawPropagate([]float64{5, 10, 20, 30}, make([]float64, 4), nil); err == nil {
		t.Error("z0 above z accepted")
	}
	if _, err := StackPressureU(Measured[float64]{Value: 1.2, StdDev: -1}, Exact(9.81), Exact(10.0), Exact(293.0), Exact(273.0)); !errors.Is(err, ErrBadStdDev) {
		t.Errorf("bad std_dev: %v", err)
	}
}

// The float32 instance of each generic form runs.
func TestRemainingFloat32(t *testing.T) {
	r, err := WindPressureU(Exact(float32(1.2)), Exact(float32(0.5)), Measured[float32]{Value: 5, StdDev: 0.1})
	want, _ := WindPressure(float32(1.2), float32(0.5), float32(5))
	if err != nil || r.Value != want || !(r.StdDev > 0) {
		t.Errorf("%v %v", r, err)
	}
}
