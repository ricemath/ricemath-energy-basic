package energybasic

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-energy-basic-rust/go/internal/fixture"
)

func TestRc1StepReplay(t *testing.T) { rc1Replay[float64](t); rc1Replay[float32](t) }
func rc1Replay[T Float](t *testing.T) {
	t.Helper()
	fs := []struct {
		name           string
		rows, errs, xs int
		f              func(string, []T, [][]T) (T, error)
	}{
		{"rc1_time_constant", 18, 8, 10, func(_ string, a []T, _ [][]T) (T, error) { return Rc1TimeConstant(a[0], a[1]) }},
		{"rc1_steady", 28, 10, 18, func(_ string, a []T, _ [][]T) (T, error) { return Rc1Steady(a[0], a[1], a[2]) }},
		{"rc1_step", 116, 20, 96, func(_ string, a []T, _ [][]T) (T, error) { return Rc1Step(a[0], a[1], a[2], a[3], a[4], a[5]) }},
		{"rc1_heat_for_setpoint", 54, 21, 0, func(_ string, a []T, _ [][]T) (T, error) {
			return Rc1HeatForSetpoint(a[0], a[1], a[2], a[3], a[4], a[5])
		}},
	}
	for i, f := range fs {
		r := replay(t, f.name, f.f)
		if is32[T]() {
			if i == 0 {
				f.errs++
				f.xs--
			}
			if i == 3 {
				f.errs++
			}
		}
		require(t, r.Rows == f.rows && r.ErrorRows == f.errs && r.XRows == f.xs, "%s: %+v", f.name, r)
		t.Logf("%s f32=%v: %+v", f.name, is32[T](), r)
	}
}

func TestRc1SimulateReplay(t *testing.T) { rc1SeriesReplay[float64](t); rc1SeriesReplay[float32](t) }

func rc1SeriesReplay[T Float](t *testing.T) {
	t.Helper()
	path := "rc1_series.tsv"
	if is32[T]() {
		path = "rc1_series_f32.tsv"
	}
	table, err := fixture.Read("../tests/data/" + path)
	require(t, err == nil, "%v", err)
	report := replayReport{}
	for _, row := range table.Rows {
		col := func(c string) string { return row[table.Col(c)] }
		a, l := args[T](col("args")), lists[T](col("lists"))
		out := make([]T, len(l[0]))
		if col("function") == "rc1_simulate" {
			err = Rc1Simulate(a[0], a[1], a[2], a[3], l[0], l[1], out)
		} else {
			err = Rc1HeatForSetpoints(a[0], a[1], a[2], a[3], l[0], l[1], out)
		}
		report.Rows++
		adjusted := func(c string) string {
			if c == "error" {
				return "-"
			}
			return col(c)
		}
		failures := checkReplayRow(path, adjusted, out[len(out)-1], err, &report)
		require(t, len(failures) == 0, "%v", failures)
	}
	require(t, report.Rows == 32, "rows: %d", report.Rows)
	t.Logf("%s: %+v", path, report)
}

func rcInvalid(t *testing.T, err error, name string) {
	t.Helper()
	var e *InvalidInputError
	require(t, errors.As(err, &e) && e.Name == name, "want %s: %v", name, err)
}

func TestRc1TimeConstantErrors(t *testing.T) {
	for _, a := range [][2]float64{{0, 1}, {-1, math.NaN()}, {math.NaN(), 0}, {math.Inf(1), 1}, {1, 0}, {1, math.NaN()}} {
		_, err := Rc1TimeConstant(a[0], a[1])
		name := "r"
		if a[0] == 1 {
			name = "c"
		}
		rcInvalid(t, err, name)
	}
	_, err := Rc1TimeConstant(float32(1e30), float32(1e30))
	require(t, errors.Is(err, ErrNoValue), "%v", err)
	_, err = Rc1Step(-1., math.NaN(), -1, math.NaN(), 0, 0)
	rcInvalid(t, err, "r")
	_, err = Rc1Step(float32(1), 1, 1, float32(math.NaN()), float32(math.NaN()), 0)
	rcInvalid(t, err, "t0")
	_, err = Rc1Step(1., 1, -1, 0, 0, 0)
	rcInvalid(t, err, "dt")
	_, err = Rc1HeatForSetpoint(1., 1, 0, 0, 0, 1)
	rcInvalid(t, err, "dt")
	_, err = Rc1HeatForSetpoint(1., 1, 1, 0, 0, math.Inf(1))
	rcInvalid(t, err, "t_set")
	_, err = Rc1Steady(float32(1e30), 0, 1e30)
	require(t, errors.Is(err, ErrNoValue), "%v", err)
}

func TestRc1StepProperties(t *testing.T) {
	for _, p := range [][3]float64{{.01, 1e6, 600}, {.005, 1e7, 3600}, {1, 1, .001}} {
		r, c, dt := p[0], p[1], p[2]
		for _, a := range [][3]float64{{20, -5, 0}, {15, 10, 1500}} {
			mid, e := Rc1Step(r, c, dt, a[0], a[1], a[2])
			require(t, e == nil, "%v", e)
			two, e := Rc1Step(r, c, dt, mid, a[1], a[2])
			require(t, e == nil, "%v", e)
			one, e := Rc1Step(r, c, 2*dt, a[0], a[1], a[2])
			require(t, e == nil, "%v", e)
			require(t, math.Abs(two-one) <= 16*epsilon[float64]()*(math.Abs(a[0])+math.Abs(a[1])+math.Abs(r*a[2])), "semigroup")
		}
		q, e := Rc1HeatForSetpoint(r, c, dt, 16, -3, 21)
		require(t, e == nil, "%v", e)
		got, e := Rc1Step(r, c, dt, 16, -3, q)
		require(t, e == nil && math.Abs(got-21) <= 1e-10, "inverse: %v %v", got, e)
		ss, e := Rc1Steady(r, -3, 800)
		require(t, e == nil, "%v", e)
		got, e = Rc1Step(r, c, dt, ss, -3, 800)
		require(t, e == nil && got == ss, "steady")
	}
	for _, dt := range []float64{0, 1e9} {
		got, e := Rc1Step(.01, 1e5, dt, 12.5, 0, 100)
		want := 12.5
		if dt > 0 {
			want = 1
		}
		require(t, e == nil && got == want, "limits")
	}
	small, e := Rc1Step(float32(1), 1, 1e-6, 0, 1, 0)
	require(t, e == nil && math.Abs(float64(small)-9.999995e-7) <= 1e-12, "small step")
	for _, p := range [][3]float32{{.01, 1e6, 600}, {.005, 1e7, 3600}} {
		a, e := Rc1Step(p[0], p[1], p[2], 20, -5, 1000)
		require(t, e == nil, "%v", e)
		b, e := Rc1Step(float64(p[0]), float64(p[1]), float64(p[2]), 20, -5, 1000)
		require(t, e == nil && math.Abs(float64(a)-b) <= 16*float64(epsilon[float32]())*30, "precision")
		a, e = Rc1TimeConstant(p[0], p[1])
		require(t, e == nil, "%v", e)
		b, e = Rc1TimeConstant(float64(p[0]), float64(p[1]))
		require(t, e == nil && math.Abs(float64(a)-b) <= 2*float64(epsilon[float32]())*b, "tau precision")
	}
}

func TestRc1HeatForSetpointsAndSimulate(t *testing.T) {
	outside, heat, set := []float64{0, 2, -1}, []float64{100, 80, 20}, []float64{20, 18, 19}
	out := []float64{0, 0, 0, 99}
	err := Rc1Simulate(.01, 1e6, 600, 15, outside, heat, out)
	require(t, err == nil && out[3] == 99, "%v", err)
	start := 15.
	for i := range outside {
		v, e := Rc1Step(.01, 1e6, 600, start, outside[i], heat[i])
		require(t, e == nil && v == out[i], "steps")
		start = v
	}
	err = Rc1HeatForSetpoints(.01, 1e6, 600, 15, outside, set, heat)
	require(t, err == nil, "%v", err)
	err = Rc1Simulate(.01, 1e6, 600, 15, outside, heat, out)
	require(t, err == nil, "%v", err)
	for i := range set {
		require(t, math.Abs(out[i]-set[i]) < 1e-12, "inverse")
	}
	err = Rc1Simulate(1., 10, 1000, 0, []float64{5, 5}, []float64{0, 0}, out)
	require(t, err == nil && out[1] == 5, "convergence")
	for _, f := range []struct {
		name string
		run  func([]float64, []float64, []float64) error
	}{
		{"q", func(a, b, o []float64) error { return Rc1Simulate(1., 1, 1, 0, a, b, o) }},
		{"t_set", func(a, b, o []float64) error { return Rc1HeatForSetpoints(1., 1, 1, 0, a, b, o) }},
	} {
		for _, tc := range []struct {
			a, b, o []float64
			name    string
		}{{nil, nil, out, "t_out"}, {[]float64{1}, nil, out, f.name}, {[]float64{math.NaN()}, []float64{math.NaN()}, nil, "out"}, {[]float64{math.NaN()}, []float64{math.NaN()}, out, "t_out"}, {[]float64{1}, []float64{math.NaN()}, out, f.name}} {
			before := append([]float64(nil), tc.o...)
			rcInvalid(t, f.run(tc.a, tc.b, tc.o), tc.name)
			for i := range before {
				require(t, tc.o[i] == before[i], "validation wrote output")
			}
		}
	}
}

func TestRc1HeatForSetpointsOverflow(t *testing.T) {
	out := []float64{7, 8}
	err := Rc1HeatForSetpoints(0.1, 10, 1e9, 0, []float64{0, 0}, []float64{1, math.MaxFloat64}, out)
	require(t, errors.Is(err, ErrNoValue) && out[0] == 10 && out[1] == 8, "partial overflow: %v %v", out, err)
	err = Rc1Simulate(1e308, 10, 1, 0, []float64{0}, []float64{0}, out)
	require(t, errors.Is(err, ErrNoValue), "tau overflow: %v", err)
}
