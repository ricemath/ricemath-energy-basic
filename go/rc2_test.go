package energybasic

import (
	"errors"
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

func rcWithin(t *testing.T, a, b [2]float64, bound float64) {
	t.Helper()
	require(t, math.Abs(a[0]-b[0]) <= bound && math.Abs(a[1]-b[1]) <= bound, "%v %v bound %v", a, b, bound)
}

func TestTwoNodeStepProperties(t *testing.T) {
	for _, n := range []TwoNode[float64]{{1e6, 1e7, 100, 500, 0}, {1e3, 1e9, 50, 1000, 5}, {1e6, 1e6, 100, 0, 100}, {1e6, 1e6, 100, 1e-6, 100}} {
		state := [2]float64{20, 15}
		zero, e := TwoNodeStep(&n, 0, state, -5, 1000, 300)
		require(t, e == nil && zero == state, "zero: %v", e)
		ss, e := TwoNodeSteady(&n, -5, 1000, 300)
		require(t, e == nil, "%v", e)
		long, e := TwoNodeStep(&n, 1e9, state, -5, 1000, 300)
		require(t, e == nil, "%v", e)
		rcWithin(t, long, ss, 1e-9)
		if n.CAir == 1e3 {
			continue
		}
		mid, e := TwoNodeStep(&n, 600, state, -5, 1000, 300)
		require(t, e == nil, "%v", e)
		two, e := TwoNodeStep(&n, 600, mid, -5, 1000, 300)
		require(t, e == nil, "%v", e)
		one, e := TwoNodeStep(&n, 1200, state, -5, 1000, 300)
		require(t, e == nil, "%v", e)
		rcWithin(t, two, one, 64*epsilon[float64]()*41)
	}
	for _, a := range [][10]float64{{1e6, 1e6, 100, 100, 600, 20, 40, -5, 1000, 200}, {2e5, 3e5, 40, 80, 3600, 18, 12, 3, 500, -100}} {
		n := TwoNode[float64]{a[0], a[1], a[2], 0, a[3]}
		p, e := TwoNodeStep(&n, a[4], [2]float64{a[5], a[6]}, a[7], a[8], a[9])
		require(t, e == nil, "%v", e)
		rc, e := Rc1Step(1/a[2], a[0], a[4], a[5], a[7], a[8])
		require(t, e == nil && math.Abs(p[0]-rc) <= 64*epsilon[float64]()*(math.Abs(a[5])+math.Abs(a[7])+math.Abs(a[8]/a[2])+1), "decoupled")
	}
}

func TestTwoNodeSteadyPrecision(t *testing.T) {
	for _, a := range [][]float32{{4, 9, 1, .5, .25}, {1, 1, 2, 0, 2}} {
		n := rcNode(a)
		b := make([]float64, 5)
		for i, v := range a {
			b[i] = float64(v)
		}
		wide := rcNode(b)
		p, e := TwoNodeSteady(n, -5, 2, .5)
		require(t, e == nil, "%v", e)
		q, e := TwoNodeSteady(wide, -5, 2, .5)
		require(t, e == nil, "%v", e)
		rcWithin(t, q, [2]float64{float64(p[0]), float64(p[1])}, 1e-4)
		p, e = TwoNodeTimeConstants(n)
		require(t, e == nil, "%v", e)
		q, e = TwoNodeTimeConstants(wide)
		require(t, e == nil, "%v", e)
		rcWithin(t, q, [2]float64{float64(p[0]), float64(p[1])}, 1e-4)
		p, e = TwoNodeStep(n, .5, [2]float32{10, -4}, 2, 1, -.5)
		require(t, e == nil, "%v", e)
		q, e = TwoNodeStep(wide, .5, [2]float64{10, -4}, 2, 1, -.5)
		require(t, e == nil, "%v", e)
		rcWithin(t, q, [2]float64{float64(p[0]), float64(p[1])}, 1e-4)
	}
}

func TestTwoNodeSimulatePropertiesAndErrors(t *testing.T) {
	n := TwoNode[float64]{4, 9, 1, .5, .25}
	outside, qa, qm := make([]float64, 128), make([]float64, 128), make([]float64, 128)
	out := make([][2]float64, 128)
	for i := range outside {
		outside[i] = 3
		qa[i] = 1
		qm[i] = .5
	}
	err := TwoNodeSimulate(&n, 100, [2]float64{10, -4}, outside, qa, qm, out)
	require(t, err == nil, "%v", err)
	state := [2]float64{10, -4}
	for i := range out {
		v, e := TwoNodeStep(&n, 100, state, 3, 1, .5)
		require(t, e == nil && v == out[i], "steps")
		state = v
	}
	ss, e := TwoNodeSteady(&n, 3, 1, .5)
	require(t, e == nil, "%v", e)
	rcWithin(t, out[127], ss, 1e-9)
}

func TestTwoNodeSimulateErrors(t *testing.T) {
	n := TwoNode[float64]{4, 9, 1, .5, .25}
	var err error
	for _, tc := range []struct {
		a, b, c []float64
		size    int
		name    string
	}{
		{nil, nil, nil, 2, "t_out"}, {[]float64{1}, []float64{1, 1}, []float64{1}, 2, "q_air"}, {[]float64{1}, []float64{1}, nil, 2, "q_mass"}, {[]float64{1}, []float64{1}, []float64{1}, 2, "out"}, {[]float64{1, math.NaN()}, []float64{1, 1}, []float64{1, 1}, 2, "t_out"}, {[]float64{1}, []float64{math.NaN()}, []float64{1}, 1, "q_air"}, {[]float64{1}, []float64{1}, []float64{math.NaN()}, 1, "q_mass"},
	} {
		o := make([][2]float64, tc.size)
		for i := range o {
			o[i] = [2]float64{7, 8}
		}
		rcInvalid(t, TwoNodeSimulate(&n, .5, [2]float64{}, tc.a, tc.b, tc.c, o), tc.name)
		for _, v := range o {
			require(t, v == [2]float64{7, 8}, "atomic")
		}
	}
	o := [][2]float64{{7, 8}, {7, 8}}
	err = TwoNodeSimulate(&n, 1, [2]float64{}, []float64{1, 1}, []float64{1, math.MaxFloat64}, []float64{1, math.MaxFloat64}, o)
	require(t, errors.Is(err, ErrNoValue) && o[0] == [2]float64{7, 8} && o[1] == o[0], "overflow atomic: %v", err)
	isolated := TwoNode[float64]{1e6, 1e7, 0, 500, 0}
	for _, f := range []func() ([2]float64, error){func() ([2]float64, error) { return TwoNodeSteady(&isolated, 10, 0, 0) }, func() ([2]float64, error) { return TwoNodeTimeConstants(&isolated) }, func() ([2]float64, error) { return TwoNodeStep(&isolated, 60, [2]float64{20, 15}, 0, 0, 0) }} {
		_, e := f()
		require(t, errors.Is(e, ErrNoValue), "isolated: %v", e)
	}
	n.CMass = 0
	_, err = TwoNodeSteady(&n, 10, 0, 0)
	rcInvalid(t, err, "c_mass")
	_, err = TwoNodeTimeConstants(&n)
	rcInvalid(t, err, "c_mass")
	_, err = TwoNodeStep(&n, 60, [2]float64{20, 15}, 0, 0, 0)
	rcInvalid(t, err, "c_mass")
	n.CMass = 9
	for _, s := range [][2]float64{{math.NaN(), 15}, {20, math.NaN()}} {
		_, err = TwoNodeStep(&n, 60, s, 0, 0, 0)
		rcInvalid(t, err, "state")
	}
	_, err = TwoNodeStep(&n, -1, [2]float64{math.NaN(), math.NaN()}, math.NaN(), math.NaN(), math.NaN())
	rcInvalid(t, err, "dt")
}
