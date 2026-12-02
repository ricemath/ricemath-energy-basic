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

