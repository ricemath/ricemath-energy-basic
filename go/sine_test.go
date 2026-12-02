package energybasic

import (
	"errors"
	"math"
	"os"
	"strings"
	"testing"
)

func sineCalls[T Float]() map[string]func([]T) (T, error) {
	return map[string]func([]T) (T, error){
		"hdd_single_sine":            func(a []T) (T, error) { return HddSingleSine(a[0], a[1], a[2]) },
		"cdd_single_sine":            func(a []T) (T, error) { return CddSingleSine(a[0], a[1], a[2]) },
		"hdd_double_sine":            func(a []T) (T, error) { return HddDoubleSine(a[0], a[1], a[2], a[3]) },
		"cdd_double_sine":            func(a []T) (T, error) { return CddDoubleSine(a[0], a[1], a[2], a[3]) },
		"cdd_single_sine_horizontal": func(a []T) (T, error) { return CddSingleSineHorizontal(a[0], a[1], a[2], a[3]) },
		"cdd_single_sine_vertical":   func(a []T) (T, error) { return CddSingleSineVertical(a[0], a[1], a[2], a[3]) },
		"cdd_double_sine_horizontal": func(a []T) (T, error) { return CddDoubleSineHorizontal(a[0], a[1], a[2], a[3], a[4]) },
		"cdd_double_sine_vertical":   func(a []T) (T, error) { return CddDoubleSineVertical(a[0], a[1], a[2], a[3], a[4]) },
	}
}

func sineReplay[T Float](t *testing.T) {
	for name, f := range sineCalls[T]() {
		if strings.Contains(name, "horizontal") || strings.Contains(name, "vertical") {
			continue
		}
		r := replay(t, name, func(_ string, a []T, _ [][]T) (T, error) { return f(a) })
		want := 78
		if strings.Contains(name, "double") {
			want = 42
		}
		require(t, r.Rows == want, "%s: %+v", name, r)
		t.Logf("%s: %+v", name, r)
	}
	replaySineCutoff[T](t)
}

func replaySineCutoff[T Float](t *testing.T) {
	suffix := ""
	if is32[T]() {
		suffix = "_f32"
	}
	data, err := os.ReadFile("../tests/data/sine_cutoff" + suffix + ".tsv")
	require(t, err == nil, "%v", err)
	r := replayReport{}
	counts := map[string]int{}
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		require(t, len(f) == 7, "columns: %s", line)
		call, ok := sineCalls[T]()[f[0]]
		require(t, ok, "unknown function %s", f[0])
		counts[f[0]]++
		y, err := call(comma[T](f[1]))
		r.Rows++
		if f[2] != "ok" {
			r.ErrorRows++
			var e *InvalidInputError
			require(t, f[2] == "NoValue" && errors.Is(err, ErrNoValue) || errors.As(err, &e) && e.Name == f[2], "%s: %v", line, err)
			continue
		}
		require(t, err == nil, "%s: %v", line, err)
		scale := num(f[5])
		bound := num(f[4]) * float64(epsilon[T]()) * scale
		require(t, math.Abs(float64(y)-num(f[3])) <= bound && math.Abs(float64(y)-num(f[6])) <= 8e-5*scale, "O/X %s: %v", line, y)
		r.XRows++
	}
	for name, n := range counts {
		want := 58
		if strings.Contains(name, "double") {
			want = 62
		}
		require(t, n == want, "%s rows %d", name, n)
	}
	wantErrors := 68
	if is32[T]() {
		wantErrors = 72
	}
	require(t, r.Rows == 240 && r.ErrorRows == wantErrors && len(counts) == 4, "%+v", r)
	t.Logf("sine cutoff: %+v", r)
}

func TestCddDoubleSineReplay64(t *testing.T) { sineReplay[float64](t) }
func TestCddDoubleSineReplay32(t *testing.T) { sineReplay[float32](t) }

func TestHddSingleSineInvalidInputs(t *testing.T) {
	nan := math.NaN()
	for _, f := range []func(float64, float64, float64) (float64, error){HddSingleSine[float64], CddSingleSine[float64]} {
		for _, a := range []struct {
			lo, hi, b float64
			name      string
		}{{nan, nan, nan, "t_min"}, {2, 1, nan, "t_max"}, {1, 2, nan, "base"}} {
			_, err := f(a.lo, a.hi, a.b)
			var e *InvalidInputError
			require(t, errors.As(err, &e) && e.Name == a.name, "%+v: %v", a, err)
		}
	}
	for _, f := range []func(float64, float64, float64, float64) (float64, error){HddDoubleSine[float64], CddDoubleSine[float64]} {
		for _, a := range []struct {
			lo, hi, next, b float64
			name            string
		}{{nan, nan, nan, nan, "t_min"}, {2, 1, nan, nan, "t_max"}, {1, 2, 3, nan, "t_min_next"}, {1, 2, nan, nan, "t_min_next"}, {1, 2, 1, nan, "base"}} {
			_, err := f(a.lo, a.hi, a.next, a.b)
			var e *InvalidInputError
			require(t, errors.As(err, &e) && e.Name == a.name, "%+v: %v", a, err)
		}
	}
}
