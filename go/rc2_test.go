package energybasic

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-energy-basic-rust/go/internal/fixture"
)

func rcNode[T Float](a []T) *TwoNode[T] { return &TwoNode[T]{a[0], a[1], a[2], a[3], a[4]} }
func rcComponent(s string) int {
	if s == "mass" || s == "short" {
		return 1
	}
	return 0
}
func TestTwoNodeSteadyReplay(t *testing.T) { rc2Replay[float64](t); rc2Replay[float32](t) }
func rc2Replay[T Float](t *testing.T) {
	t.Helper()
	for _, f := range []struct {
		name           string
		rows, errs, xs int
		f              func(string, []T, [][]T) (T, error)
	}{
		{"two_node_steady", 124, 28, 96, func(v string, a []T, _ [][]T) (T, error) {
			p, e := TwoNodeSteady(rcNode(a), a[5], a[6], a[7])
			return p[rcComponent(v)], e
		}},
		{"two_node_time_constants", 31, 19, 12, func(v string, a []T, _ [][]T) (T, error) {
			p, e := TwoNodeTimeConstants(rcNode(a))
			return p[rcComponent(v)], e
		}},
		{"two_node_step", 277, 37, 240, func(v string, a []T, _ [][]T) (T, error) {
			p, e := TwoNodeStep(rcNode(a), a[5], [2]T{a[6], a[7]}, a[8], a[9], a[10])
			return p[rcComponent(v)], e
		}},
	} {
		r := replay(t, f.name, f.f)
		require(t, r.Rows == f.rows && r.ErrorRows == f.errs && r.XRows == f.xs, "%s: %+v", f.name, r)
		t.Logf("%s f32=%v: %+v", f.name, is32[T](), r)
	}
}

func TestTwoNodeSimulateReplay(t *testing.T) {
	rc2SeriesReplay[float64](t)
	rc2SeriesReplay[float32](t)
}

func rc2SeriesReplay[T Float](t *testing.T) {
	t.Helper()
	path := "rc2_series.tsv"
	if is32[T]() {
		path = "rc2_series_f32.tsv"
	}
	table, err := fixture.Read("../tests/data/" + path)
	require(t, err == nil, "%v", err)
	report := replayReport{}
	for _, row := range table.Rows {
		col := func(c string) string { return row[table.Col(c)] }
		a, l := args[T](col("args")), lists[T](col("list"))
		out := make([][2]T, len(l[0]))
		err = TwoNodeSimulate(rcNode(a), a[5], [2]T{a[6], a[7]}, l[0], l[1], l[2], out)
		report.Rows++
		failures := checkReplayRow(path, col, out[len(out)-1][rcComponent(col("variant"))], err, &report)
		require(t, len(failures) == 0, "%v", failures)
		if err == nil {
			x := num(col("x"))
			tol := 2e-8
			if is32[T]() {
				tol = 2e-5
			}
			require(t, math.Abs(float64(out[len(out)-1][rcComponent(col("variant"))])-x) <= tol*math.Max(1, math.Abs(x)), "route X")
		}
	}
	require(t, report.Rows == 3513, "rows %d", report.Rows)
	t.Logf("%s: %+v", path, report)
}

