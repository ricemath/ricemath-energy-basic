package energybasic

import (
	"errors"
	"io/fs"
	"math"
	"os"
	"strings"
	"testing"
)

func powerCalls[T Float]() map[string]func([]T) (T, error) {
	return map[string]func([]T) (T, error){
		"stack_pressure":          func(a []T) (T, error) { return StackPressure(a[0], a[1], a[2], a[3], a[4]) },
		"wind_pressure":           func(a []T) (T, error) { return WindPressure(a[0], a[1], a[2]) },
		"power_law_flow":          func(a []T) (T, error) { return PowerLawFlow(a[0], a[1], a[2]) },
		"leakage_area":            func(a []T) (T, error) { return LeakageArea(a[0], a[1], a[2], a[3], a[4]) },
		"superpose_flows":         func(a []T) (T, error) { return SuperposeFlows(a[0], a[1], a[2], a[3]) },
		"wind_speed_power_law":    func(a []T) (T, error) { return WindSpeedPowerLaw(a[0], a[1], a[2], a[3]) },
		"wind_speed_log_law":      func(a []T) (T, error) { return WindSpeedLogLaw(a[0], a[1], a[2], a[3]) },
		"wind_speed_site":         func(a []T) (T, error) { return WindSpeedSite(a[0], a[1], a[2], a[3], a[4], a[5], a[6]) },
		"wind_pressure_at_height": func(a []T) (T, error) { return WindPressureAtHeight(a[0], a[1], a[2], a[3], a[4], a[5]) },
	}
}

func powerReplay[T Float](t *testing.T) {
	calls := powerCalls[T]()
	total := 0
	for name, count := range map[string][3]int{"stack_pressure": {43, 19, 24}, "wind_pressure": {28, 10, 18}, "power_law_flow": {45, 9, 36}, "leakage_area": {54, 18, 36}, "superpose_flows": {67, 13, 0}} {
		r := replay(t, name, func(_ string, a []T, _ [][]T) (T, error) { return calls[name](a) })
		t.Logf("%s: %+v", name, r)
		require(t, [3]int{r.Rows, r.ErrorRows, r.XRows} == count, "report: %+v", r)
		total += r.Rows
	}
	require(t, total == 237, "power rows: %d", total)
	windReplay[T](t, calls)
	neutralReplay[T](t)
}

func powerData[T Float](t *testing.T, name string) []string {
	suffix := ""
	if is32[T]() {
		suffix = "_f32"
	}
	b, err := fs.ReadFile(os.DirFS("../tests/data"), name+suffix+".tsv")
	require(t, err == nil, "read data: %v", err)
	return strings.Split(strings.TrimSpace(string(b)), "\n")
}

func windReplay[T Float](t *testing.T, calls map[string]func([]T) (T, error)) {
	reports := make(map[string]replayReport)
	for _, line := range powerData[T](t, "wind_profile") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		got, err := calls[f[0]](args[T](f[1]))
		r := reports[f[0]]
		r.Rows++
		status := f[2]
		if status == "ok" {
			status = "-"
		}
		cols := map[string]string{"error": status, "o": f[3], "k": f[4], "scale": f[5], "x": f[6]}
		failures := checkReplayRow(line, func(c string) string { return cols[c] }, got, err, &r)
		require(t, len(failures) == 0, "%v", failures)
		reports[f[0]] = r
	}
	for _, name := range []string{"wind_speed_power_law", "wind_speed_log_law", "wind_speed_site", "wind_pressure_at_height"} {
		r := reports[name]
		t.Logf("%s: %+v", name, r)
		require(t, r.Rows >= 24, "missing wind rows: %s", name)
	}
}

func neutralReplay[T Float](t *testing.T) {
	r := replayReport{}
	for _, line := range powerData[T](t, "neutral_level") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		r.Rows++
		f := strings.Split(line, "\t")
		a := args[T](f[1])
		leaks := make([][3]T, (len(a)-4)/3)
		for i := range leaks {
			copy(leaks[i][:], a[4+3*i:7+3*i])
		}
		level, e1 := NeutralLevel(leaks, a[0], a[1], a[2], a[3])
		out := make([]T, len(leaks))
		total, e2 := StackFlows(leaks, a[0], a[1], a[2], a[3], out)
		if f[2] != "ok" {
			r.ErrorRows++
			for _, err := range []error{e1, e2} {
				if strings.HasPrefix(f[2], "InvalidInput:") {
					invalidName(t, err, strings.TrimPrefix(f[2], "InvalidInput:"))
				} else {
					require(t, errors.Is(err, ErrNoValue), "%s: %v", line, err)
				}
			}
			continue
		}
		require(t, e1 == nil && e2 == nil, "neutral errors: %v %v", e1, e2)
		got := append([]T{level, total}, out...)
		oracle, k, scale, x := args[float64](f[3]), args[float64](f[4]), args[float64](f[5]), args[float64](f[6])
		flowBound := 0.
		sum := 0.
		for i, y := range got {
			bound := k[i] * float64(epsilon[T]()) * scale[i]
			require(t, math.Abs(float64(y)-oracle[i]) <= bound, "%s component %d: %v", line, i, y)
			require(t, math.Abs(x[i]-oracle[i]) <= bound, "neutral route X: %s", line)
			if i >= 2 {
				flowBound += bound
				sum += float64(y)
			}
		}
		r.XRows++
		require(t, math.Abs(sum) <= flowBound, "volume balance: %g", sum)
	}
	t.Logf("neutral_level and stack_flows: %+v", r)
	require(t, r.Rows == 17, "neutral rows: %+v", r)
}

func TestStackPressureWindPressurePowerLawFlowLeakageAreaSuperposeFlowsNeutralLevelStackFlowsReplay(t *testing.T) {
	powerReplay[float64](t)
	powerReplay[float32](t)
}

func powerProperties[T Float](t *testing.T) {
	for _, a := range [][3]T{{.1, .65, 4}, {.01, .5, 50}, {1, 1, 1e-6}, {0, .5, 10}, {2, .75, 0}, {3, .5, -4}, {.25, .5, 4}, {0, 1, -8}, {1.5, .75, 0}} {
		pos := must(PowerLawFlow(a[0], a[1], a[2]))
		neg := must(PowerLawFlow(a[0], a[1], -a[2]))
		require(t, neg == -pos, "odd flow")
	}
	for _, n := range []T{.5, .75, 1} {
		for _, q := range []T{0, .01, .25, 2, 3, 100} {
			for _, b := range []T{-.5, -.25, 0, .5} {
				y := must(SuperposeFlows(q, 0, n, b))
				require(t, abs(y-q) <= 4*epsilon[T]()*q, "zero wind")
			}
		}
	}
	for _, a := range [][4]T{{1, 2, 4, 300}, {1.25, 9.5, -3.5, 280}, {1, 9.5, 0, 250}, {1, 2, -4, 200}} {
		require(t, must(StackPressure(a[0], a[1], a[2], a[3], a[3])) == 0, "equal temperatures")
	}
	require(t, must(StackPressure(T(1), T(1), T(-4), T(200), T(100))) == -2, "negative height")
	require(t, must(WindPressure(T(2), T(-.5), T(2))) == -2, "negative coefficient")
	for _, a := range [][3]T{{2, 4, 2}, {1, 16, 8}, {.25, 4, 1}, {0, 10, 1.25}, {.5, 50, 1}, {.1, 4, 1.2}, {.25, 16, 8}, {.5, 9, 2}} {
		got := must(LeakageArea(a[0], .5, a[1], a[2], 1))
		want := a[0] * sqrt(a[2]/2)
		require(t, abs(got-want) <= 4*epsilon[T]()*abs(want), "orifice")
	}
}

func TestPowerLawFlowSuperposeFlowsStackPressureLeakageAreaProperties(t *testing.T) {
	powerProperties[float64](t)
	powerProperties[float32](t)
}

func neutralProperties[T Float](t *testing.T) {
	leaks := [][3]T{{0, .02, .65}, {4, .02, .65}}
	rho, g, ti, to := T(1.2), T(9.81), T(300), T(280)
	h := must(NeutralLevel(leaks, rho, g, ti, to))
	require(t, abs(h-2) <= 32*epsilon[T](), "symmetric level")
	unequal := [][3]T{leaks[0], {7, .03, .65}}
	h = must(NeutralLevel(unequal, rho, g, ti, to))
	reverse := must(NeutralLevel(unequal, rho, g, to, ti))
	scaled := [][3]T{unequal[0], unequal[1]}
	for i := range scaled {
		scaled[i][1] *= 2
	}
	require(t, abs(h-reverse) <= 64*epsilon[T](), "temperature reversal")
	require(t, abs(h-must(NeutralLevel(scaled, rho, g, ti, to))) <= 64*epsilon[T](), "coefficient scaling")
	q, r := make([]T, 2), []T{1, 1, 1}
	must(StackFlows(unequal, rho, g, ti, to, q))
	must(StackFlows(unequal, rho, g, to, ti, r))
	require(t, r[2] == 1 && q[0]*r[0] < 0 && q[1]*r[1] < 0, "reversal and buffer tail")
	_, err := StackFlows(leaks, rho, g, ti, to, nil)
	invalidName(t, err, "out")
}

func TestNeutralLevelStackFlowsProperties(t *testing.T) {
	neutralProperties[float64](t)
	neutralProperties[float32](t)
}

func TestWindPressureAtHeightWindSpeedIdentitiesAndSquareScaling(t *testing.T) {
	require(t, must(WindSpeedPowerLaw(7., 15, 15, .2)) == 7, "reference height")
	require(t, must(WindSpeedLogLaw(7., 15, 15, .1)) == 7, "log reference height")
	require(t, must(WindSpeedSite(7., 12, .17, 2, 12, .17, 2)) == 7, "site identity")
	p1 := must(WindPressureAtHeight(1.2, .5, 4, 10, 20, .2))
	p2 := must(WindPressureAtHeight(1.2, .5, 8, 10, 20, .2))
	require(t, math.Abs(p2/p1-4) < 1e-14, "square scaling")
}

func powerErrors[T Float](t *testing.T) {
	calls := powerCalls[T]()
	nan := T(math.NaN())
	for _, tc := range []struct {
		name   string
		values []T
		names  []string
	}{
		{"stack_pressure", []T{1.2, 9.81, 2, 300, 280}, []string{"rho_out", "g", "height", "t_in", "t_out"}},
		{"wind_pressure", []T{1.2, .5, 4}, []string{"rho", "cp", "speed"}},
		{"power_law_flow", []T{.1, .65, 4}, []string{"c", "n", "dp"}},
		{"leakage_area", []T{.1, .5, 4, 1.2, 1}, []string{"c", "n", "dp_ref", "rho", "cd"}},
		{"superpose_flows", []T{.01, .02, .5, 0}, []string{"q_stack", "q_wind", "n", "b"}},
		{"wind_speed_power_law", []T{4, 10, 20, .2}, []string{"speed_ref", "z_ref", "z", "alpha"}},
		{"wind_speed_log_law", []T{4, 10, 20, .1}, []string{"speed_ref", "z_ref", "z", "z0"}},
		{"wind_speed_site", []T{4, 10, .2, 2, 20, .3, 3}, []string{"speed_met", "z_met", "alpha_met", "delta_met", "z", "alpha", "delta"}},
		{"wind_pressure_at_height", []T{1.2, .5, 4, 10, 20, .2}, []string{"rho", "cp", "speed_ref", "z_ref", "z", "alpha"}},
	} {
		for i, name := range tc.names {
			a := append([]T(nil), tc.values...)
			for j := i; j < len(a); j++ {
				a[j] = nan
			}
			_, err := calls[tc.name](a)
			invalidName(t, err, name)
		}
	}
	for _, n := range []T{0, -1, nan, T(math.Inf(1)), 1.5} {
		for _, call := range []func() (T, error){
			func() (T, error) { return PowerLawFlow(T(.1), n, T(4)) },
			func() (T, error) { return LeakageArea(T(.1), n, T(4), T(1.2), T(1)) },
			func() (T, error) { return SuperposeFlows(T(.01), T(.02), n, T(0)) },
		} {
			_, err := call()
			invalidName(t, err, "n")
			if n > 1 && isFinite(n) {
				var e *InvalidInputError
				require(t, errors.As(err, &e) && e.Reason == "must be greater than 0 and at most 1", "exponent reason: %v", err)
			}
		}
	}
	_, err := SuperposeFlows(T(.01), T(.01), T(1), T(-3))
	var noValue *NoValueError
	require(t, errors.As(err, &noValue) && noValue.Reason == "negative sum", "negative sum: %v", err)
	_, err = WindSpeedLogLaw(T(4), T(10), T(20), T(10))
	invalidName(t, err, "z0")
	for _, a := range [][5]T{{-1, nan, nan, nan, nan}, {1, 0, nan, nan, nan}, {1, 1, T(math.Inf(1)), 300, 280}, {1, 1, 1, 0, 0}, {1, 1, 1, 300, -1}} {
		_, err = calls["stack_pressure"](a[:])
		require(t, errors.As(err, new(*InvalidInputError)), "stack domain: %v", err)
	}
}

func powerOverflow[T Float](t *testing.T) {
	largest := fromF64[T](math.MaxFloat64)
	if is32[T]() {
		largest = T(math.MaxFloat32)
	}
	for _, call := range []func() (T, error){
		func() (T, error) { return StackPressure(largest, largest, largest, 2, 1) },
		func() (T, error) { return WindPressure(T(1), T(1), largest) },
		func() (T, error) { return PowerLawFlow(largest, 1, 2) },
		func() (T, error) { return LeakageArea(largest, 1, 4, 2, 1) },
		func() (T, error) { return SuperposeFlows(largest, largest, 1, 0) },
		func() (T, error) { return WindSpeedPowerLaw(largest, 1, 2, 1) },
		func() (T, error) { return WindSpeedLogLaw(largest, 2, 4, 1) },
		func() (T, error) { return WindSpeedSite(largest, 1, 1, 2, 1, 0, 1) },
		func() (T, error) { return WindPressureAtHeight(T(1), T(1), largest, T(1), T(1), T(0)) },
		func() (T, error) {
			return NeutralLevel([][3]T{{-largest, 1, 1}, {largest, 1, 1}}, largest, largest, 2, 1)
		},
	} {
		_, err := call()
		require(t, errors.Is(err, ErrNoValue), "overflow: %v", err)
	}
}

func TestStackPressureWindPressurePowerLawFlowLeakageAreaSuperposeFlowsInputOrderAndOverflow(t *testing.T) {
	powerErrors[float64](t)
	powerErrors[float32](t)
	powerOverflow[float64](t)
	powerOverflow[float32](t)
}

func TestPowerLawFlowStackPressureWindPressureLeakageAreaSuperposeFlowsF32AgreesWithF64(t *testing.T) {
	narrow, wide := powerCalls[float32](), powerCalls[float64]()
	for name, rows := range map[string][][]float32{
		"stack_pressure":  {{1.25, 9.5, -3.5, 300, 280}, {1, 2, 4, 293, 293}},
		"wind_pressure":   {{1.25, -.5, 4}, {1.5, .25, 0}},
		"power_law_flow":  {{.25, .5, 4}, {1, .75, -8}, {0, 1, 3}, {2, 1, 0}},
		"leakage_area":    {{.25, .5, 4, 2, 1}, {.5, .75, 16, 1.25, .5}, {0, 1, 10, 1, 1}},
		"superpose_flows": {{.25, 0, .5, -.25}, {.25, .5, .75, 0}, {1, .25, 1, .5}, {0, 0, .5, -.5}},
	} {
		for _, a := range rows {
			b := make([]float64, len(a))
			for i, v := range a {
				b[i] = float64(v)
			}
			y, x := float64(must(narrow[name](a))), must(wide[name](b))
			require(t, math.Abs(y-x) <= 16*float64(epsilon[float32]())*math.Abs(x), "%s narrow %g wide %g", name, y, x)
		}
	}
}

func TestNeutralLevelStackFlowsValidationOrderAndUnchangedBuffer(t *testing.T) {
	leaks := [][3]float64{{0, .02, .5}, {4, .02, .5}}
	out := []float64{9, 8, 7}
	_, err := StackFlows(leaks, 1.2, 9.81, 300, 300, out)
	require(t, errors.Is(err, ErrNoValue) && out[0] == 9 && out[1] == 8 && out[2] == 7, "no writes before solve")
	for _, tc := range []struct {
		leaks [][3]float64
		rho   float64
		out   []float64
		name  string
	}{
		{nil, math.NaN(), nil, "leaks"},
		{[][3]float64{{math.NaN(), -1, 0}}, -1, nil, "z"},
		{[][3]float64{{0, -1, 0}}, -1, nil, "c"},
		{[][3]float64{{0, 1, 0}}, -1, nil, "n"},
		{[][3]float64{leaks[0], {4, -1, .5}}, -1, nil, "c"},
		{leaks, -1, nil, "rho_out"},
		{leaks, 1.2, nil, "out"},
	} {
		_, err = StackFlows(tc.leaks, tc.rho, 9.81, 300, 280, tc.out)
		invalidName(t, err, tc.name)
	}
	_, err = StackFlows(leaks, 1.2, 9.81, 300, 300, nil)
	invalidName(t, err, "out")
}
