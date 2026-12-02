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
	v, ok := opt(field)
	if !ok {
		panic("absent number")
	}
	return v
}

func opt(field string) (float64, bool) {
	v, ok, err := fixture.Float(field)
	if err != nil {
		panic(err)
	}
	return v, ok
}

func parseFields[T any](field, sep string, parse func(string) T) []T {
	if field == "-" {
		return nil
	}
	fields := strings.Split(field, sep)
	out := make([]T, len(fields))
	for i, v := range fields {
		out[i] = parse(v)
	}
	return out
}

// args rounds scalars to T; '-' is none. lists uses '|', '()' empty, '-' none.
func args[T Float](field string) []T {
	return parseFields(field, ";", func(v string) T { return fromF64[T](num(v)) })
}

func lists[T Float](field string) [][]T {
	return parseFields(field, "|", func(v string) []T { return args[T](strings.ReplaceAll(v, "()", "-")) })
}

type replayReport struct {
	Rows, ErrorRows, XRows int
	Worst                  float64
}
type replayTester interface {
	Errorf(string, ...any)
}

// replay preserves the Rust bounds: O <= k*eps*scale; X <= k*eps*scale+abs(x-o).
// Error rows match kind and argument name. All failures are reported together.
func replay[T Float](t replayTester, function string, f func(string, []T, [][]T) (T, error)) replayReport {
	name := "values.tsv"
	if is32[T]() {
		name = "values_f32.tsv"
	}
	table, err := fixture.Read("../tests/fixtures/" + name)
	if err != nil {
		panic(err)
	}
	r := replayReport{}
	failures := make(replayFailures, 0)
	for _, row := range table.Rows {
		col := func(c string) string { return row[table.Col(c)] }
		if col("function") != function {
			continue
		}
		r.Rows++
		a, l := args[T](col("args")), lists[T](col("list"))
		at := fmt.Sprintf("%s %s variant=%s args=%s list=%v", name, function, col("variant"), col("args"), l)
		got, err := f(col("variant"), a, l)
		failures = append(failures, checkReplayRow(at, col, got, err, &r)...)
	}
	failures.check(r.Rows > 0, "%s: no rows of %s", name, function)
	failures.check(r.ErrorRows <= r.Rows && r.XRows <= r.Rows && isFinite(r.Worst), "inconsistent report")
	if len(failures) > 0 {
		t.Errorf("failed rows: %d\n%s", len(failures), strings.Join(failures, "\n"))
	}
	return r
}

func checkReplayRow[T Float](at string, col func(string) string, got T, err error, r *replayReport) []string {
	failures := make(replayFailures, 0, 2)
	if want := col("error"); want != "-" {
		r.ErrorRows++
		var e *InvalidInputError
		ok := want == "NoValue" && errors.Is(err, ErrNoValue) || errors.As(err, &e) && want == "InvalidInput:"+e.Name
		failures.check(ok, "%s: expected %s, got %v, %v", at, want, got, err)
		return failures
	}
	if err != nil {
		return append(failures, fmt.Sprintf("%s: expected value, got %v", at, err))
	}
	y, o := float64(got), num(col("o"))
	unit := float64(epsilon[T]()) * num(col("scale"))
	bound := num(col("k")) * unit
	if units := math.Abs(y-o) / unit; unit > 0 && isFinite(units) {
		r.Worst = math.Max(r.Worst, units)
	}
	failures.check(math.Abs(y-o) <= bound && !math.IsNaN(y), "%s: route O: got %e oracle %e error %e bound %e", at, y, o, math.Abs(y-o), bound)
	if x, ok := opt(col("x")); ok {
		r.XRows++
		failures.check(math.Abs(y-x) <= bound+math.Abs(x-o) && !math.IsNaN(y), "%s: route X: got %e x %e", at, y, x)
	}
	return failures
}

func replay3[T Float](t replayTester, name string, f func(T, T, T) (T, error)) replayReport {
	return replay(t, name, func(_ string, a []T, _ [][]T) (T, error) { return f(a[0], a[1], a[2]) })
}

func TestReplayRejectsWrongValuesAndMissingRows(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		r := &replayFailures{}
		replay3(r, "balance_point", func(a, b, c float64) (float64, error) { v, err := BalancePoint(a, b, c); return v * factor, err })
		require(t, len(*r) == 1 && strings.HasPrefix((*r)[0], "failed rows"), "perturbation accepted: %v", *r)
	}
	r := &replayFailures{}
	replay3(r, "absent", BalancePoint[float64])
	require(t, len(*r) == 1, "missing rows accepted")
}

type replayFailures []string

func (f *replayFailures) check(ok bool, format string, a ...any) {
	if !ok {
		*f = append(*f, fmt.Sprintf(format, a...))
	}
}

func (f *replayFailures) Errorf(format string, a ...any) { *f = append(*f, fmt.Sprintf(format, a...)) }
