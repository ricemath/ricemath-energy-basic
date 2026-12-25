package energybasic

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// referenceClose applies the table's stated tolerance: relative 1e-9, absolute 1e-12.
func referenceClose(got, want float64) bool {
	return math.Abs(got-want) <= 1e-12+1e-9*math.Abs(want)
}

func floatList(t *testing.T, text string) []float64 {
	t.Helper()
	parts := strings.Split(text, ",")
	out := make([]float64, len(parts))
	for i, p := range parts {
		v, err := strconv.ParseFloat(p, 64)
		if err != nil {
			t.Fatal(err)
		}
		out[i] = v
	}
	return out
}

type referenceRun func(v, u []float64) ([]Result[float64], error)

// referenceFuncs maps a reference row name to the Propagate form that replays it.
//
//nolint:funlen // one table of functions
func referenceFuncs() map[string]referenceRun {
	one := func(f func(v, u []float64, c [][]float64) (Result[float64], error)) referenceRun {
		return func(v, u []float64) ([]Result[float64], error) {
			r, err := f(v, u, nil)
			return []Result[float64]{r}, err
		}
	}
	iso := func(k int) referenceRun {
		return func(v, u []float64) ([]Result[float64], error) {
			r, err := Iso13790GainSplitPropagate(v, u, nil)
			return []Result[float64]{r[k]}, err
		}
	}
	funcs := map[string]referenceRun{
		"balance_point":               one(BalancePointPropagate[float64]),
		"degree_day_energy":           one(DegreeDayEnergyPropagate[float64]),
		"ua_from_energy":              one(UaFromEnergyPropagate[float64]),
		"air_changes_per_hour":        one(AirChangesPerHourPropagate[float64]),
		"ach_from_decay":              one(AchFromDecayPropagate[float64]),
		"ach_from_constant_injection": one(AchFromConstantInjectionPropagate[float64]),
		"rc1_time_constant":           one(Rc1TimeConstantPropagate[float64]),
		"rc1_steady":                  one(Rc1SteadyPropagate[float64]),
		"rc1_step":                    one(Rc1StepPropagate[float64]),
		"rc1_heat_for_setpoint":       one(Rc1HeatForSetpointPropagate[float64]),
		"iso13790_gain_split_air":     iso(0),
		"iso13790_gain_split_surface": iso(1),
		"iso13790_gain_split_mass":    iso(2),
		"cdd_double_sine":             one(CddDoubleSinePropagate[float64]),
		"cdd_double_sine_horizontal":  one(CddDoubleSineHorizontalPropagate[float64]),
		"cdd_double_sine_vertical":    one(CddDoubleSineVerticalPropagate[float64]),
		"cdd_double_triangle":         one(CddDoubleTrianglePropagate[float64]),
		"cdd_mean":                    one(CddMeanPropagate[float64]),
		"cdd_met_office":              one(CddMetOfficePropagate[float64]),
		"cdd_monthly_erbs":            one(CddMonthlyErbsPropagate[float64]),
		"cdd_monthly_hitchin":         one(CddMonthlyHitchinPropagate[float64]),
		"cdd_single_sine":             one(CddSingleSinePropagate[float64]),
		"cdd_single_sine_horizontal":  one(CddSingleSineHorizontalPropagate[float64]),
		"cdd_single_sine_vertical":    one(CddSingleSineVerticalPropagate[float64]),
		"cdd_single_triangle":         one(CddSingleTrianglePropagate[float64]),
		"enhanced_flow":               one(EnhancedFlowPropagate[float64]),
		"hdd_double_sine":             one(HddDoubleSinePropagate[float64]),
		"hdd_double_triangle":         one(HddDoubleTrianglePropagate[float64]),
		"hdd_mean":                    one(HddMeanPropagate[float64]),
		"hdd_met_office":              one(HddMetOfficePropagate[float64]),
		"hdd_single_sine":             one(HddSingleSinePropagate[float64]),
		"hdd_single_triangle":         one(HddSingleTrianglePropagate[float64]),
		"leakage_area":                one(LeakageAreaPropagate[float64]),
		"power_law_flow":              one(PowerLawFlowPropagate[float64]),
		"sherman_grimsrud_flow":       one(ShermanGrimsrudFlowPropagate[float64]),
		"stack_pressure":              one(StackPressurePropagate[float64]),
		"superpose_flows":             one(SuperposeFlowsPropagate[float64]),
		"wind_pressure":               one(WindPressurePropagate[float64]),
		"wind_pressure_at_height":     one(WindPressureAtHeightPropagate[float64]),
		"wind_speed_log_law":          one(WindSpeedLogLawPropagate[float64]),
		"wind_speed_power_law":        one(WindSpeedPowerLawPropagate[float64]),
		"wind_speed_site":             one(WindSpeedSitePropagate[float64]),
	}
	return funcs
}

func TestUncertainReferenceReplay(t *testing.T) {
	data, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	funcs := referenceFuncs()
	replayed := 0
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		fn, ok := funcs[f[0]]
		if !ok {
			continue // function not yet in the Go uncertainty API
		}
		v, u, grad := floatList(t, f[1]), floatList(t, f[2]), floatList(t, f[3])
		sd := floatList(t, f[4])[0]
		res, err := fn(v, u)
		if err != nil {
			t.Fatalf("%s: %v", f[0], err)
		}
		r := res[0]
		if !referenceClose(r.StdDev, sd) {
			t.Errorf("%s std_dev %v want %v", f[0], r.StdDev, sd)
		}
		if len(r.Gradient) != len(grad) {
			t.Fatalf("%s gradient length %d want %d", f[0], len(r.Gradient), len(grad))
		}
		for i := range grad {
			if !referenceClose(r.Gradient[i], grad[i]) {
				t.Errorf("%s gradient %d: %v want %v", f[0], i, r.Gradient[i], grad[i])
			}
		}
		replayed++
	}
	if replayed < len(funcs) {
		t.Fatalf("replayed %d rows for %d functions", replayed, len(funcs))
	}
}

// The standalone copy of the reference table is byte-identical to the original.
func TestUncertainReferenceCopyIsIdentical(t *testing.T) {
	want := repoFile(t, "tests/data/uncertain_reference.tsv")
	got, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	if string(got) != string(want) {
		t.Error("go/testdata copy differs from tests/data/uncertain_reference.tsv")
	}
}

func TestRustDiagnosticParity(t *testing.T) {
	for _, bad := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := NewMeasured(1.0, bad)
		var be *BadStdDevError
		if !errors.As(err, &be) || be.Input != "" || !errors.Is(err, ErrBadStdDev) {
			t.Errorf("std_dev %v: %v", bad, err)
		}
	}
	if _, err := NewMeasured(math.NaN(), 0); err != nil {
		t.Error(err)
	}
	p, err := BalancePointU(Exact(20.0), Exact(1.0), Measured[float64]{1, 0.6})
	if err != nil || p.Warning == nil || !strings.Contains(p.String(), "warning: near_limit: ua") {
		t.Errorf("warning %v %v", p, err)
	}
	_, err = BalancePointPropagate([]float64{20, 1, 1}, []float64{0, -1, 0}, nil)
	var be *BadStdDevError
	if !errors.As(err, &be) || be.Input != "gains" {
		t.Errorf("named input: %v", err)
	}
	values, u := []float64{20, 1, 1}, []float64{1, 1, 0}
	good := [][]float64{{1, 1, 0}, {1, 1, 0}, {0, 0, 1}}
	if p, err := BalancePointPropagate(values, u, good); err != nil || p.StdDev != 0 {
		t.Errorf("cancellation %v %v", p, err)
	}
	nan := math.NaN()
	for _, r := range [][][]float64{
		{{1, 0.2, 0}, {0.1, 1, 0}, {0, 0, 1}},
		{{0.9, 0, 0}, {0, 1, 0}, {0, 0, 1}},
		{{1, 1.1, 0}, {1.1, 1, 0}, {0, 0, 1}},
		{{1, 0.9, 0.9}, {0.9, 1, -0.9}, {0.9, -0.9, 1}},
		{{1, nan, 0}, {nan, 1, 0}, {0, 0, 1}},
	} {
		_, err := BalancePointPropagate(values, u, r)
		var ce *BadCorrelationError
		if !errors.As(err, &ce) || !errors.Is(err, ErrBadCorrelation) {
			t.Errorf("correlation %v: %v", r, err)
		}
	}
}

func TestRustLimitWarningsParity(t *testing.T) {
	cases := []struct {
		name   string
		values []float64
		inputs []int
		f      func(v, u []float64, c [][]float64) (Result[float64], error)
	}{
		{"balance_point", []float64{20, 1, 1}, []int{2}, BalancePointPropagate[float64]},
		{"degree_day_energy", []float64{1, 1, 1}, []int{0, 1, 2}, DegreeDayEnergyPropagate[float64]},
		{"ua_from_energy", []float64{1, 1, 1}, []int{0, 1, 2}, UaFromEnergyPropagate[float64]},
		{"air_changes_per_hour", []float64{1, 1}, []int{0, 1}, AirChangesPerHourPropagate[float64]},
		{"ach_from_decay", []float64{150, 125, 100, 2}, []int{0, 1, 2, 3}, AchFromDecayPropagate[float64]},
		{"ach_from_constant_injection", []float64{1, 125, 100, 2}, []int{0, 1, 2, 3}, AchFromConstantInjectionPropagate[float64]},
	}
	for _, c := range cases {
		for _, i := range c.inputs {
			u := make([]float64, len(c.values))
			u[i] = 0.6 * math.Max(math.Abs(c.values[i]), 1)
			r, err := c.f(c.values, u, nil)
			if err != nil {
				t.Errorf("%s input %d: %v", c.name, i, err)
			} else if r.Warning == nil || r.Warning.Kind != "near_limit" {
				t.Errorf("%s input %d: warning %v", c.name, i, r.Warning)
			}
		}
	}
}

func TestUnavailableOutputParity(t *testing.T) {
	// An output with no finite uncertainty carries NaN and an *UnavailableError; the call error stays nil.
	rs, err := Propagate([]Input[float64]{{Name: "x", Measured: Measured[float64]{0, 1}}}, nil,
		[]Output[float64]{{Value: math.NaN(), Gradient: []float64{math.NaN()}}, {Value: 1, Gradient: []float64{1}}})
	if err != nil {
		t.Fatal(err)
	}
	var ue *UnavailableError
	if !errors.As(rs[0].Err, &ue) || !errors.Is(rs[0].Err, ErrUnavailable) ||
		!math.IsNaN(rs[0].StdDev) || !math.IsNaN(rs[0].Gradient[0]) {
		t.Errorf("%+v", rs[0])
	}
}
