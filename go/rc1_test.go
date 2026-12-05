package energybasic

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-energy-basic-rust/go/internal/fixture"
)

func TestRc1StepReplay(t *testing.T) { rc1Replay[float64](t); rc1Replay[float32](t) }
func rc1Replay[T Float](t *testing.T) {
	rcReplay(t, "rc1_time_constant", 18, func(_ string, a []T, _ [][]T) (T, error) { return Rc1TimeConstant(a[0], a[1]) })
	rcReplay(t, "rc1_steady", 28, func(_ string, a []T, _ [][]T) (T, error) { return Rc1Steady(a[0], a[1], a[2]) })
	rcReplay(t, "rc1_step", 116, func(_ string, a []T, _ [][]T) (T, error) { return Rc1Step(a[0], a[1], a[2], a[3], a[4], a[5]) })
	rcReplay(t, "rc1_heat_for_setpoint", 54, func(_ string, a []T, _ [][]T) (T, error) {
		return Rc1HeatForSetpoint(a[0], a[1], a[2], a[3], a[4], a[5])
	})
	rcSeriesReplay[T](t, "rc1", 32, func(col func(string) string, a []T, l [][]T) (T, error) {
		out := make([]T, len(l[0]))
		f := Rc1Simulate[T]
		if col("function") == "rc1_heat_for_setpoints" {
			f = Rc1HeatForSetpoints[T]
		}
		err := f(a[0], a[1], a[2], a[3], l[0], l[1], out)
		return out[len(out)-1], err
	})
}

func rcReplay[T Float](t *testing.T, name string, rows int, f func(string, []T, [][]T) (T, error)) {
	t.Helper()
	r := replay(t, name, f)
	require(t, r.Rows == rows, "%s: %+v", name, r)
	t.Logf("%s f32=%v: %+v", name, is32[T](), r)
}

func rcSeriesReplay[T Float](t *testing.T, model string, rows int, f func(func(string) string, []T, [][]T) (T, error)) {
	t.Helper()
	path := model + "_series"
	if is32[T]() {
		path += "_f32"
	}
	table, err := fixture.Read("../tests/data/" + path + ".tsv")
	require(t, err == nil, "%v", err)
	report := replayReport{}
	for _, row := range table.Rows {
		col := func(c string) string {
			if model == "rc1" && c == "error" {
				return "-"
			}
			if model == "rc1" && c == "list" {
				c = "lists"
			}
			return row[table.Col(c)]
		}
		got, e := f(col, args[T](col("args")), lists[T](col("list")))
		report.Rows++
		require(t, len(checkReplayRow(path, col, got, e, &report)) == 0, "%s: %v %v", path, row, e)
		if model == "rc2" && e == nil {
			tol := 2e-8
			if is32[T]() {
				tol = 2e-5
			}
			x := num(col("x"))
			require(t, math.Abs(float64(got)-x) <= tol*math.Max(1, math.Abs(x)), "route X")
		}
	}
	require(t, report.Rows == rows, "%s: %+v", path, report)
	t.Logf("%s: %+v", path, report)
}

func TestRc1TimeConstantErrors(t *testing.T) {
	for _, a := range []struct {
		r, c float64
		name string
	}{
		{0, 1, "r"}, {-1, math.NaN(), "r"}, {math.NaN(), 0, "r"}, {math.Inf(1), 1, "r"}, {1, 0, "c"}, {1, math.NaN(), "c"},
	} {
		_, err := Rc1TimeConstant(a.r, a.c)
		var e *InvalidInputError
		require(t, errors.As(err, &e) && e.Name == a.name, "want %s: %v", a.name, err)
	}
	_, err := Rc1TimeConstant(float32(1e30), float32(1e30))
	require(t, errors.Is(err, ErrNoValue), "%v", err)
}
