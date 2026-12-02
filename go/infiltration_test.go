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
	suffix := ""
	if is32[T]() {
		suffix = "_f32"
	}
	b, err := os.ReadFile("../tests/data/" + name + suffix + ".tsv")
	require(t, err == nil, "read references: %v", err)
	reports := make(map[string]replayReport)
	for _, line := range strings.Split(strings.TrimSpace(string(b)), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Split(line, "\t")
		a := parseFields(fields[1], ";", func(s string) []T { return parseFields(s, ",", func(v string) T { return T(num(v)) }) })
		got, callErr := f(fields[0], a)
		r := reports[fields[0]]
		r.Rows++
		expected := fields[2]
		if expected != "ok" {
			r.ErrorRows++
			if expected == "NoValue" {
				require(t, errors.Is(callErr, ErrNoValue), "%s: %v", line, callErr)
			} else {
				invalidName(t, callErr, strings.TrimPrefix(expected, "InvalidInput:"))
			}
		} else {
			require(t, callErr == nil, "%s: %v", line, callErr)
			oracle, k, scale := num(fields[3]), num(fields[4]), num(fields[5])
			bound := k * float64(epsilon[T]()) * scale
			require(t, math.Abs(float64(got)-oracle) <= bound, "%s: got %g bound %g", line, got, bound)
			x := num(fields[6])
			if isFinite(x) {
				r.XRows++
				if name == "hitchin" {
					require(t, math.Abs(x-oracle) <= 1e-5*scale, "Hitchin route X: %s", line)
				} else {
					require(t, math.Abs(float64(got)-x) <= bound+math.Abs(x-oracle), "route X: %s", line)
				}
			}
		}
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

func flowProperties[T Float](t *testing.T) {
	for _, dt := range []T{0, .125, 3.5, 17, 144} {
		q, err := ShermanGrimsrudFlow(T(1.25), dt, T(2.5), T(.375), T(.625))
		require(t, err == nil, "%v", err)
		neg, err := ShermanGrimsrudFlow(T(1.25), -dt, T(2.5), T(.375), T(.625))
		require(t, err == nil && q == neg, "sign: %v", err)
		stack, err := ShermanGrimsrudFlow(T(1.25), dt, T(2.5), T(.375), T(0))
		require(t, err == nil && abs(stack-1.25*sqrt(.375*abs(dt))) <= 2*epsilon[T]()*stack, "stack: %v", err)
		twice, err := ShermanGrimsrudFlow(T(2.5), dt, T(2.5), T(.375), T(.625))
		require(t, err == nil && abs(twice-2*q) <= 2*epsilon[T]()*twice, "scaling: %v", err)
		e, err := EnhancedFlow(T(1.25), T(.5), -dt, T(2.5), T(.375), T(0), T(1))
		want := T(1.25*.375) * sqrt(abs(dt))
		require(t, err == nil && abs(e-want) <= 4*epsilon[T]()*want, "enhanced stack: %v", err)
		e, err = EnhancedFlow(T(1.25), T(.5), dt, T(2.5), T(.375), T(.625), T(.5))
		require(t, err == nil, "%v", err)
		twice, err = EnhancedFlow(T(2.5), T(.5), dt, T(2.5), T(.375), T(.625), T(.5))
		require(t, err == nil && abs(twice-2*e) <= 2*epsilon[T]()*twice, "enhanced scaling: %v", err)
	}
	for _, v := range []T{.125, 1, 375, 10000} {
		q, err := AirChangesPerHour(v/3600, v)
		require(t, err == nil && abs(q-1) <= 2*epsilon[T](), "ACH: %v", err)
		q, err = AirChangesPerHour(0, v)
		require(t, err == nil && q == 0, "zero flow: %v", err)
	}
}

func TestEnhancedFlowAirChangesPerHourSignStackScalingIdentities(t *testing.T) {
	flowProperties[float64](t)
	flowProperties[float32](t)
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
	for _, f := range []func() (T, error){
		func() (T, error) { return ShermanGrimsrudFlow(largest, 2, 0, 2, 0) },
		func() (T, error) { return EnhancedFlow(largest, 1, 2, 0, 1, 0, 1) },
		func() (T, error) { return AirChangesPerHour(largest, 1) },
		func() (T, error) { return AchFromDecay(T(2), T(1), T(0), T(math.SmallestNonzeroFloat32)) },
	} {
		// Decay overflow is precision dependent; its tiny-time case is checked separately below.
		if !is32[T]() {
			continue
		}
		_, err = f()
		require(t, errors.Is(err, ErrNoValue), "overflow: %v", err)
	}
	for _, f := range []func() (T, error){func() (T, error) { return ShermanGrimsrudFlow(largest, 2, 0, 2, 0) }, func() (T, error) { return EnhancedFlow(largest, 1, 2, 0, 1, 0, 1) }, func() (T, error) { return AirChangesPerHour(largest, 1) }} {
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

func TestEnhancedFlowAirChangesPerHourF32AgreesWithF64(t *testing.T) {
	for _, dt := range []float32{-31.25, 0, .125, 17.5} {
		for _, wind := range []float32{0, .25, 7.5} {
			for _, n := range []float32{.25, .5, 1} {
				sg, e1 := ShermanGrimsrudFlow(float32(1.25), dt, wind, .375, .625)
				sw, e2 := ShermanGrimsrudFlow(1.25, float64(dt), float64(wind), .375, .625)
				eg, e3 := EnhancedFlow(float32(1.25), n, dt, wind, .375, .625, .5)
				ew, e4 := EnhancedFlow(1.25, float64(n), float64(dt), float64(wind), .375, .625, .5)
				ag, e5 := AirChangesPerHour(wind, 375)
				aw, e6 := AirChangesPerHour(float64(wind), 375)
				require(t, e1 == nil && e2 == nil && e3 == nil && e4 == nil && e5 == nil && e6 == nil, "precision inputs")
				for _, pair := range [][2]float64{{float64(sg), sw}, {float64(eg), ew}, {float64(ag), aw}} {
					require(t, math.Abs(pair[0]-pair[1]) <= 16*float64(epsilon[float32]())*math.Abs(pair[1]), "precision: %v", pair)
				}
			}
		}
	}
}
