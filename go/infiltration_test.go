package energybasic

import (
	"errors"
	"math"
	"os"
	"strings"
	"testing"
)

func infiltrationReplay[T Float](t *testing.T) {
	for _, tc := range []struct {
		name  string
		count [3]int
		f     func([]T) (T, error)
	}{
		{"sherman_grimsrud_flow", [3]int{207, 15, 192}, func(a []T) (T, error) { return ShermanGrimsrudFlow(a[0], a[1], a[2], a[3], a[4]) }},
		{"enhanced_flow", [3]int{165, 21, 0}, func(a []T) (T, error) { return EnhancedFlow(a[0], a[1], a[2], a[3], a[4], a[5], a[6]) }},
		{"air_changes_per_hour", [3]int{15, 7, 8}, func(a []T) (T, error) { return AirChangesPerHour(a[0], a[1]) }},
	} {
		r := replay(t, tc.name, func(_ string, a []T, _ [][]T) (T, error) { return tc.f(a) })
		t.Logf("%s: %+v", tc.name, r)
		require(t, [3]int{r.Rows, r.ErrorRows, r.XRows} == tc.count, "unexpected report: %+v", r)
	}
	dataReplay(t, "tracer_gas", func(name string, a [][]T) (T, error) {
		switch name {
		case "ach_from_decay":
			return AchFromDecay(a[0][0], a[1][0], a[2][0], a[3][0])
		case "ach_from_decay_series":
			return AchFromDecaySeries(a[0], a[1], a[2][0])
		default:
			return AchFromConstantInjection(a[0][0], a[1][0], a[2][0], a[3][0])
		}
	})
}

// dataReplay checks the separate tracer/Hitchin tables without changing the shared replay helper.
func dataReplay[T Float](t *testing.T, name string, f func(string, [][]T) (T, error)) {
	suffix := ".tsv"
	if is32[T]() {
		suffix = "_f32.tsv"
	}
	b, err := os.ReadFile("../tests/data/" + name + suffix)
	require(t, err == nil, "read references: %v", err)
	reports := make(map[string]replayReport)
	for _, line := range strings.Split(strings.TrimSpace(string(b)), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Split(line, "\t")
		a := parseFields(fields[1], ";", comma[T])
		got, callErr := f(fields[0], a)
		r := reports[fields[0]]
		r.Rows++
		status := fields[2]
		if status == "ok" {
			status = "-"
		} else if status != "NoValue" {
			status = "InvalidInput:" + strings.TrimPrefix(status, "InvalidInput:")
		}
		// Hitchin route X uses the coarse direct exponential, unstable near zero.
		x := fields[6]
		if name == "hitchin" && status == "-" {
			require(t, math.Abs(num(x)-num(fields[3])) <= 1e-5*num(fields[5]), "Hitchin route X: %s", line)
			x = "-"
		}
		cols := map[string]string{"error": status, "o": fields[3], "k": fields[4], "scale": fields[5], "x": x}
		failures := checkReplayRow(line, func(c string) string { return cols[c] }, got, callErr, &r)
		require(t, len(failures) == 0, "%v", failures)
		reports[fields[0]] = r
	}
	total := 0
	for fn, r := range reports {
		total += r.Rows
		t.Logf("%s %s: %+v", name, fn, r)
	}
	if name == "hitchin" {
		require(t, total == 11, "Hitchin rows: %d", total)
	} else {
		for fn, minCount := range map[string]int{"ach_from_decay": 20, "ach_from_decay_series": 15, "ach_from_constant_injection": 10} {
			require(t, reports[fn].Rows >= minCount, "missing tracer rows: %s", fn)
		}
	}
}

func invalidName(t *testing.T, err error, name string) {
	t.Helper()
	var e *InvalidInputError
	require(t, errors.As(err, &e) && e.Name == name, "want InvalidInput:%s, got %v", name, err)
}

func TestShermanGrimsrudFlowEnhancedFlowAirChangesPerHourAchFromDecayReplay(t *testing.T) {
	infiltrationReplay[float64](t)
	infiltrationReplay[float32](t)
}

func TestAchFromDecayAndAchFromDecaySeriesProperties(t *testing.T) {
	at := func(x float64) float64 { return 400 + 900*math.Exp(-.75*x) }
	pair, err := AchFromDecay(at(0), at(2), 400, 2)
	require(t, err == nil && math.Abs(pair-.75) < 1e-12, "exact pair: %v", err)
	times := []float64{0, .5, 1, 1.5, 2.5, 3}
	conc := make([]float64, len(times))
	for i, v := range times {
		conc[i] = at(v)
	}
	fit, err := AchFromDecaySeries(times, conc, 400)
	require(t, err == nil && math.Abs(fit-.75) < 1e-12, "exact fit: %v", err)
	pair, err = AchFromDecay(1000., 640, 420, 1.5)
	require(t, err == nil, "%v", err)
	fit, err = AchFromDecaySeries([]float64{0, 1.5}, []float64{1000, 640}, 420)
	require(t, err == nil && math.Abs(pair-fit) <= 1e-14*math.Abs(pair), "two point: %v", err)
	first, e1 := AchFromDecay(1500., 900, 400, .5)
	second, e2 := AchFromDecay(900., 600, 400, .5)
	whole, e3 := AchFromDecay(1500., 600, 400, 1)
	require(t, e1 == nil && e2 == nil && e3 == nil && math.Abs(first+second-2*whole) < 1e-12, "additive decay")
	fit, err = AchFromDecaySeries([]float64{0, 1}, []float64{500, 800}, 400)
	require(t, err == nil && fit < 0, "rising series: %v", err)
	for _, tc := range []struct {
		times, conc []float64
		name        string
	}{{[]float64{0}, []float64{900}, "times"}, {[]float64{0, 1}, []float64{900}, "conc"}, {[]float64{1, 1}, []float64{900, 800}, "times"}} {
		_, err = AchFromDecaySeries(tc.times, tc.conc, 400)
		invalidName(t, err, tc.name)
	}
}

func infiltrationErrors[T Float](t *testing.T) {
	nan := T(math.NaN())
	_, err := EnhancedFlow(T(1), T(1.5), nan, T(0), T(1), T(1), T(1))
	invalidName(t, err, "n")
	var e *InvalidInputError
	require(t, errors.As(err, &e) && e.Reason == "must be greater than 0 and at most 1", "exponent reason: %v", err)
	_, err = EnhancedFlow(T(-1), T(0), nan, T(0), T(1), T(1), T(1))
	invalidName(t, err, "c")
	_, err = ShermanGrimsrudFlow(T(1), nan, T(-1), T(0), T(0))
	invalidName(t, err, "dt")
	for _, tc := range []struct {
		flow, volume T
		name         string
	}{{1, 0, "volume"}, {-1, 0, "flow"}} {
		_, err = AirChangesPerHour(tc.flow, tc.volume)
		invalidName(t, err, tc.name)
	}
	largest := T(math.MaxFloat32)
	if !is32[T]() {
		largest = fromF64[T](math.MaxFloat64)
	}
	tiny := T(math.SmallestNonzeroFloat32)
	if !is32[T]() {
		tiny = fromF64[T](math.SmallestNonzeroFloat64)
	}
	for _, f := range []func() (T, error){
		func() (T, error) { return ShermanGrimsrudFlow(largest, 2, 0, 2, 0) },
		func() (T, error) { return EnhancedFlow(largest, 1, 2, 0, 1, 0, 1) },
		func() (T, error) { return AirChangesPerHour(largest, 1) },
		func() (T, error) { return AchFromDecay(T(2), T(1), T(0), tiny) },
		func() (T, error) { return AchFromConstantInjection(T(1), T(1), T(0), tiny) },
	} {
		_, err = f()
		require(t, errors.Is(err, ErrNoValue), "overflow: %v", err)
	}
	for _, tc := range []struct {
		a    [4]T
		name string
	}{{[4]T{nan, nan, nan, 0}, "c0"}, {[4]T{0, nan, nan, 0}, "c1"}, {[4]T{0, 0, nan, 0}, "c_out"}, {[4]T{0, 0, 0, 0}, "dt"}, {[4]T{0, 0, 0, 1}, "c0"}, {[4]T{1, 0, 0, 1}, "c1"}} {
		_, err = AchFromDecay(tc.a[0], tc.a[1], tc.a[2], tc.a[3])
		invalidName(t, err, tc.name)
	}
	for _, tc := range []struct {
		a    [4]T
		name string
	}{{[4]T{0, nan, nan, 0}, "rate"}, {[4]T{1, nan, nan, 0}, "conc"}, {[4]T{1, 0, nan, 0}, "c_out"}, {[4]T{1, 0, 0, 0}, "volume"}, {[4]T{1, 0, 0, 1}, "conc"}} {
		_, err = AchFromConstantInjection(tc.a[0], tc.a[1], tc.a[2], tc.a[3])
		invalidName(t, err, tc.name)
	}
	for _, tc := range []struct {
		times, conc []T
		out         T
		name        string
	}{{[]T{nan, 0}, []T{nan, 0}, nan, "times"}, {[]T{0, 1}, []T{nan, 0}, nan, "conc"}, {[]T{0, 1}, []T{0, 0}, nan, "c_out"}, {[]T{0, 1}, []T{0, 0}, 0, "conc"}} {
		_, err = AchFromDecaySeries(tc.times, tc.conc, tc.out)
		invalidName(t, err, tc.name)
	}
}

func TestShermanGrimsrudFlowEnhancedFlowAchFromDecayAchFromConstantInjectionInputOrderAndOverflow(t *testing.T) {
	infiltrationErrors[float64](t)
	infiltrationErrors[float32](t)
}
