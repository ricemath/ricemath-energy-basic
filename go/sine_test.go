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

func TestCddSingleSineProperties(t *testing.T) {
	for _, day := range [][2]float64{{-12, -2}, {4, 16}, {20, 30}, {8, 8}} {
		lo, hi := day[0], day[1]
		for _, b := range []float64{-5, 10, 25, lo - 10, lo, hi, hi + 10, (lo + hi) / 2} {
			h, c := must(HddSingleSine(lo, hi, b)), must(CddSingleSine(lo, hi, b))
			require(t, math.Abs(h-c-(b-(lo+hi)/2)) <= 8*epsilon[float64]()*(math.Abs(lo)+math.Abs(hi)+math.Abs(b)), "identity %v %v", day, b)
			if b <= lo || b >= hi {
				require(t, h == must(HddMean(lo, hi, b)) && c == must(CddMean(lo, hi, b)), "endpoints")
			}
			for i, s := range []float64{h, c} {
				d := []float64{must(HddDoubleSine(lo, hi, lo, b)), must(CddDoubleSine(lo, hi, lo, b))}[i]
				require(t, s >= 0 && d >= 0 && max(math.Float64bits(s), math.Float64bits(d))-min(math.Float64bits(s), math.Float64bits(d)) <= 2, "repeated minimum")
			}
			for name, call := range sineCalls[float32]() {
				if strings.Contains(name, "horizontal") || strings.Contains(name, "vertical") {
					continue
				}
				a := []float32{float32(lo), float32(hi), float32(b)}
				if strings.Contains(name, "double") {
					a = []float32{float32(lo), float32(hi), float32(lo + 1), float32(b)}
					if lo == hi {
						a[2] = float32(lo)
					}
				}
				wide := make([]float64, len(a))
				for i, v := range a {
					wide[i] = float64(v)
				}
				n, w := must(call(a)), must(sineCalls[float64]()[name](wide))
				require(t, math.Abs(float64(n)-w) <= 16*float64(epsilon[float32]())*(math.Abs(lo)+math.Abs(hi)+math.Abs(b)), "precision %s", name)
			}
		}
	}
}

func TestCddDoubleSineHorizontalVerticalProperties(t *testing.T) {
	for _, a := range [][4]float64{{-10, 20, -5, -15}, {5, 25, 12, 0}} {
		lo, hi, next, b := a[0], a[1], a[2], a[3]
		for _, u := range []float64{lo - 1, lo, next, (lo + hi) / 2, hi, hi + 1} {
			h, v := must(CddDoubleSineHorizontal(lo, hi, next, b, u)), must(CddDoubleSineVertical(lo, hi, next, b, u))
			require(t, v <= h+1e-12 && v >= -1e-12, "ordering")
			for _, vertical := range []bool{false, true} {
				single, double := CddSingleSineHorizontal[float64], CddDoubleSineHorizontal[float64]
				if vertical {
					single, double = CddSingleSineVertical[float64], CddDoubleSineVertical[float64]
				}
				s, d := must(single(lo, hi, b, u)), must(double(lo, hi, next, b, u))
				require(t, math.Abs(d-(.5*s+.5*must(single(next, hi, b, u)))) <= 1e-12, "average")
				if u >= hi {
					require(t, s == must(CddSingleSine(lo, hi, b)), "outside")
				}
				if u < min(lo, next) {
					want := u - b
					if vertical {
						want = 0
					}
					require(t, math.Abs(d-want) < 1e-12, "below range")
				}
				for _, boundary := range []float64{lo, next, hi} {
					for _, offset := range []float64{-1e-9, 1e-9} {
						require(t, math.Abs(must(double(lo, hi, next, b, boundary+offset))-must(double(lo, hi, next, b, boundary))) < 1e-3, "continuity")
					}
				}
			}
		}
	}
}
