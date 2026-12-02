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

// Given invalid stack inputs, validation returns the first Rust input name.
func TestStackPressureInputOrder(t *testing.T) {
	for _, tc := range []struct {
		a    [5]float64
		name string
	}{
		{[5]float64{-1, math.NaN(), 0, 0, 0}, "rho_out"},
		{[5]float64{1, 0, 0, 0, 0}, "g"},
		{[5]float64{1, 1, math.Inf(1), 0, 0}, "height"},
		{[5]float64{1, 1, 1, 0, 0}, "t_in"},
		{[5]float64{1, 1, 1, 300, -1}, "t_out"},
	} {
		_, err := StackPressure(tc.a[0], tc.a[1], tc.a[2], tc.a[3], tc.a[4])
		invalidName(t, err, tc.name)
	}
}
