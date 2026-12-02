package energybasic

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-energy-basic-rust/go/internal/fixture"
)

// num accepts nan, inf, -inf and round-trip decimal text; opt treats '-' as absent.
func num(field string) float64 {
	v, ok, err := fixture.Float(field)
	if err != nil || !ok {
		panic("bad number: " + field)
	}
	return v
}
func opt(field string) (float64, bool) {
	if field == "-" {
		return 0, false
	}
	return num(field), true
}

// args rounds scalar arguments to T; '-' means none.
func args[T Float](field string) []T {
	if field == "-" {
		return nil
	}
	fields := strings.Split(field, ";")
	a := make([]T, len(fields))
	for i, v := range fields {
		a[i] = fromF64[T](num(v))
	}
	return a
}

// lists uses '|' between slices, '()' for empty, and '-' for none.
func lists[T Float](field string) [][]T {
	if field == "-" {
		return nil
	}
	fields := strings.Split(field, "|")
	a := make([][]T, len(fields))
	for i, v := range fields {
		if v != "()" {
			a[i] = args[T](v)
		}
	}
	return a
}

type replayReport struct {
	Rows, ErrorRows, XRows int
	Worst                  float64
}
type replayTester interface {
	Helper()
	Fatalf(string, ...any)
	Errorf(string, ...any)
}

// replay preserves the Rust bounds: O <= k*eps*scale; X <= k*eps*scale+abs(x-o).
// Error rows match kind and argument name. All failures are reported together.
func replay[T Float](t replayTester, function string, f func(string, []T, [][]T) (T, error)) replayReport {
	t.Helper()
	name := "values.tsv"
	if is32[T]() {
		name = "values_f32.tsv"
	}
	table, err := fixture.Read("../tests/fixtures/" + name)
	if err != nil {
		t.Fatalf("%v", err)
		return replayReport{}
	}
	for _, c := range []string{"function", "variant", "args", "list", "error", "o", "scale", "k", "x"} {
		if table.Col(c) < 0 {
			t.Fatalf("missing column %s", c)
			return replayReport{}
		}
	}
	r := replayReport{}
	failures := make([]string, 0)
	for _, row := range table.Rows {
		col := func(c string) string { return row[table.Col(c)] }
		if col("function") != function {
			continue
		}
		r.Rows++
		a, l := args[T](col("args")), lists[T](col("list"))
		lengths := make([]int, len(l))
		for i, v := range l {
			lengths[i] = len(v)
		}
		at := fmt.Sprintf("%s %s variant=%s args=%s list-lengths=%v", name, function, col("variant"), col("args"), lengths)
		got, err := f(col("variant"), a, l)
		failures = append(failures, checkReplayRow(at, col, got, err, &r)...)
	}
	if r.Rows == 0 {
		failures = append(failures, name+": no rows of "+function)
	}
	if r.ErrorRows > r.Rows || r.XRows > r.Rows || !isFinite(r.Worst) {
		failures = append(failures, "inconsistent report")
	}
	if len(failures) > 0 {
		t.Errorf("failed rows: %d\n%s", len(failures), strings.Join(failures, "\n"))
	}
	return r
}
func checkReplayRow[T Float](at string, col func(string) string, got T, err error, r *replayReport) []string {
	failures := make([]string, 0, 2)
	if want := col("error"); want != "-" {
		r.ErrorRows++
		ok := errors.Is(err, ErrNoValue)
		if name, invalid := strings.CutPrefix(want, "InvalidInput:"); invalid {
			var e *InvalidInputError
			ok = errors.As(err, &e) && e.Name == name
		}
		if !ok {
			failures = append(failures, fmt.Sprintf("%s: expected %s, got %v, %v", at, want, got, err))
		}
		return failures
	}
	if err != nil {
		return append(failures, fmt.Sprintf("%s: expected value, got %v", at, err))
	}
	y, o := float64(got), num(col("o"))
	unit := float64(epsilon[T]()) * num(col("scale"))
	bound := num(col("k")) * unit
	if unit > 0 {
		if units := math.Abs(y-o) / unit; isFinite(units) {
			r.Worst = math.Max(r.Worst, units)
		}
	}
	if math.Abs(y-o) > bound || math.IsNaN(y) {
		failures = append(failures, fmt.Sprintf("%s: route O: got %e oracle %e error %e bound %e", at, y, o, math.Abs(y-o), bound))
	}
	if x, ok := opt(col("x")); ok {
		r.XRows++
		if math.Abs(y-x) > bound+math.Abs(x-o) || math.IsNaN(y) {
			failures = append(failures, fmt.Sprintf("%s: route X: got %e x %e", at, y, x))
		}
	}
	return failures
}
func replay3[T Float](t replayTester, name string, f func(T, T, T) (T, error)) replayReport {
	return replay(t, name, func(_ string, a []T, _ [][]T) (T, error) { return f(a[0], a[1], a[2]) })
}

// A recorder proves rejection without deliberately failing the parent test.
type replayRecorder struct{ messages []string }

func (*replayRecorder) Helper()                        {}
func (*replayRecorder) Fatalf(format string, a ...any) { panic(fmt.Sprintf(format, a...)) }
func (r *replayRecorder) Errorf(format string, a ...any) {
	r.messages = append(r.messages, fmt.Sprintf(format, a...))
}
func TestReplayRejectsWrongValuesAndMissingRows(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		r := &replayRecorder{}
		replay3(r, "balance_point", func(a, b, c float64) (float64, error) { v, err := BalancePoint(a, b, c); return v * factor, err })
		if len(r.messages) != 1 || !strings.HasPrefix(r.messages[0], "failed rows") {
			t.Fatalf("perturbation accepted: %v", r.messages)
		}
	}
	r := &replayRecorder{}
	replay3(r, "absent", BalancePoint[float64])
	if len(r.messages) != 1 {
		t.Fatal("missing rows accepted")
	}
}
