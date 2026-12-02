package energybasic

import (
	"errors"
	"io/fs"
	"math"
	"os"
	"strings"
	"testing"
)

func dailyFunctions[T Float]() []func(T, T, T) (T, error) {
	return []func(T, T, T) (T, error){HddMean[T], CddMean[T], HddMetOffice[T], CddMetOffice[T], HddSingleTriangle[T], CddSingleTriangle[T]}
}

func dailyReplay[T Float](t *testing.T) {
	for i, name := range []string{"hdd_mean", "cdd_mean", "hdd_met_office", "cdd_met_office"} {
		r := replay3(t, name, dailyFunctions[T]()[i])
		t.Logf("%s: %+v", name, r)
		counts := [4][3]int{{78, 10, 68}, {78, 10, 68}, {78, 10, 0}, {78, 10, 0}}
		if is32[T]() {
			counts[0], counts[2] = [3]int{78, 11, 67}, [3]int{78, 11, 0}
		}
		require(t, [3]int{r.Rows, r.ErrorRows, r.XRows} == counts[i], "report: %+v", r)
	}
	replayData[T](t, "triangle", 232)
}

func TestHddMeanCddMeanHddMetOfficeCddMetOfficeReplay(t *testing.T) {
	dailyReplay[float64](t)
	dailyReplay[float32](t)
}

func dataRows[T Float](t *testing.T, name string) [][]string {
	t.Helper()
	if is32[T]() {
		name += "_f32"
	}
	data, err := fs.ReadFile(os.DirFS("../tests/data"), name+".tsv")
	require(t, err == nil, "%v", err)
	var rows [][]string
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		if !strings.HasPrefix(line, "#") {
			rows = append(rows, strings.Split(line, "\t"))
		}
	}
	return rows
}

func comma[T Float](s string) []T { return parseFields(s, ",", func(v string) T { return T(num(v)) }) }

func scalarResult[T Float](v T, err error) ([]T, error)  { return []T{v}, err }
func lineResult[T Float](v [3]T, err error) ([]T, error) { return v[:], err }
func baseResult[T Float](v [4]T, err error) ([]T, error) { return v[:], err }
func replayData[T Float](t *testing.T, name string, want int) {
	rows, r := dataRows[T](t, name), replayReport{}
	for _, f := range rows {
		p, temps, energy, kind, offset := []T(nil), []T(nil), []T(nil), DegreeDayKindHeating, 0
		if name == "triangle" {
			p = comma[T](f[1])
		}
		if name != "triangle" {
			p, temps, energy, offset = comma[T](f[2]), comma[T](f[3]), comma[T](f[4]), 3
			if f[1] == "cooling" {
				kind = DegreeDayKindCooling
			}
		}
		calls := map[string]func() ([]T, error){
			"hdd_single_triangle":   func() ([]T, error) { return scalarResult(HddSingleTriangle(p[0], p[1], p[2])) },
			"cdd_single_triangle":   func() ([]T, error) { return scalarResult(CddSingleTriangle(p[0], p[1], p[2])) },
			"hdd_double_triangle":   func() ([]T, error) { return scalarResult(HddDoubleTriangle(p[0], p[1], p[2], p[3])) },
			"cdd_double_triangle":   func() ([]T, error) { return scalarResult(CddDoubleTriangle(p[0], p[1], p[2], p[3])) },
			"degree_day_regression": func() ([]T, error) { return lineResult(DegreeDayRegression(temps, energy, p[0], kind)) },
			"variable_base_fit":     func() ([]T, error) { return baseResult(VariableBaseFit(temps, energy, kind, p[0], p[1], int(p[2]))) },
		}
		y, err := calls[f[0]]()
		r.Rows++
		status := f[2+offset]
		if status != "ok" {
			r.ErrorRows++
			var invalid *InvalidInputError
			require(t, status == "NoValue" && errors.Is(err, ErrNoValue) || errors.As(err, &invalid) && invalid.Name == status, "%s: %v", f, err)
			continue
		}
		require(t, err == nil, "%s: %v", f, err)
		o, k, x := comma[float64](f[3+offset]), num(f[4+offset]), comma[float64](f[6+offset])
		r.XRows++
		require(t, len(y) == len(o) && len(o) == len(x) && k >= 16 && math.Mod(math.Log2(k), 1) == 0, "shape/bound %s", f)
		for i, v := range y {
			bound, xb := 0., 0.
			if name == "triangle" {
				for _, a := range append([]float64{o[i]}, comma[float64](f[1])...) {
					bound += k * float64(epsilon[T]()) * math.Abs(a)
					xb += (1e-7 + k*float64(epsilon[T]())) * math.Abs(a)
				}
			} else {
				s := comma[float64](f[5+offset])[i]
				bound = k * float64(epsilon[T]()) * s
				xb = bound + 1e-6*s
			}
			r.Worst = math.Max(r.Worst, math.Abs(float64(v)-o[i])/(bound/k))
			require(t, isFinite(v) && math.Abs(float64(v)-o[i]) <= bound && math.Abs(float64(v)-x[i]) <= xb, "%s: got %v want %v bound %v", f, v, o[i], bound)
		}
	}
	t.Logf("%s: %+v", name, r)
	require(t, r.Rows == want && r.ErrorRows > 0 && r.XRows > 0, "report %+v", r)
}

func must[T any](v T, err error) T {
	if err != nil {
		panic(err)
	}
	return v
}

func dailyValues[T Float](lo, hi, next, b T) [8]T {
	return [8]T{must(HddMean(lo, hi, b)), must(CddMean(lo, hi, b)), must(HddMetOffice(lo, hi, b)), must(CddMetOffice(lo, hi, b)), must(HddSingleTriangle(lo, hi, b)), must(CddSingleTriangle(lo, hi, b)), must(HddDoubleTriangle(lo, hi, next, b)), must(CddDoubleTriangle(lo, hi, next, b))}
}

func dailyProperties[T Float](t *testing.T) {
	for _, a := range [][3]T{{-12, -1, -5}, {2, 21, 9}, {12, 19, 14}, {15, 29, 17}, {17, 40, 20}, {-5, 3, 0}, {10, 22, 10}, {14, 30, 14}, {19, 25, 19}, {10, 10, 10}, {1, 1.001, .999}} {
		lo, hi, next := a[0], a[1], a[2]
		for _, b := range []T{-20, 0, 1, 10, 15.5, 18, 23, 40} {
			tol, m := 16*epsilon[T]()*(1+abs(lo)+abs(hi)+abs(next)+abs(b)), T(.5*lo)+T(.5*hi)
			v := dailyValues(lo, hi, next, b)
			for _, i := range [4]int{0, 2, 4, 6} {
				mean := m
				if i == 6 {
					mean = T(.5*m) + T(.5*(T(.5*next)+T(.5*hi)))
				}
				require(t, v[i] >= 0 && v[i+1] >= 0 && abs(v[i]-v[i+1]-(b-mean)) <= tol, "identity %v %v %v", a, b, i)
			}
			require(t, v[2] >= v[0] && v[3] >= v[1] && (b > lo && b < hi || v[2] == v[0] && v[3] == v[1]), "Met Office against mean")
			require(t, lo != hi || v[4] == v[0] && v[5] == v[1], "flat triangle")
		}
		for _, edge := range []T{lo, hi, next, T(.5*lo) + T(.5*hi)} {
			step := 4 * epsilon[T]() * (1 + abs(edge))
			l, r := dailyValues(lo, hi, next, edge-step), dailyValues(lo, hi, next, edge+step)
			for i := range l {
				require(t, abs(l[i]-r[i]) <= 2*step+16*epsilon[T]()*(1+abs(lo)+abs(hi)+abs(next)), "join")
			}
		}
	}
}

func dailyErrors[T Float](t *testing.T) {
	nan := T(math.NaN())
	for _, f := range dailyFunctions[T]() {
		for i, a := range [][3]T{{nan, nan, nan}, {1, nan, nan}, {3, 2, nan}, {1, 2, nan}} {
			_, err := f(a[0], a[1], a[2])
			var e *InvalidInputError
			require(t, errors.As(err, &e) && e.Name == []string{"t_min", "t_max", "t_max", "base"}[i], "validation %v", err)
		}
	}
	for _, f := range []func(T, T, T, T) (T, error){HddDoubleTriangle[T], CddDoubleTriangle[T]} {
		for _, next := range []T{nan, 3} {
			_, err := f(0, 2, next, nan)
			var e *InvalidInputError
			require(t, errors.As(err, &e) && e.Name == "t_min_next", "next %v", err)
		}
	}
}

func TestHddSingleTriangleCddSingleTriangleHddDoubleTriangleCddDoubleTriangleProperties(t *testing.T) {
	dailyProperties[float64](t)
	dailyProperties[float32](t)
	dailyErrors[float64](t)
	dailyErrors[float32](t)
}

func TestHddMetOfficeCasesAndMeanAndPrecision(t *testing.T) {
	for _, a := range [][4]float64{{0, 10, 15.5, 10.5}, {10, 18, 15.5, 2.125}, {14, 30, 15.5, .375}, {16, 20, 15.5, 0}} {
		got, err := HddMetOffice(a[0], a[1], a[2])
		require(t, err == nil && got == a[3], "case %v", a)
	}
	for _, a := range [][3]float32{{-3.5, 9.25, 15.5}, {10, 18, 15.5}, {14, 30, 18}} {
		for i, f := range dailyFunctions[float32]() {
			v, e := f(a[0], a[1], a[2])
			w, err := dailyFunctions[float64]()[i](float64(a[0]), float64(a[1]), float64(a[2]))
			require(t, e == nil && err == nil && math.Abs(float64(v)-w) <= 8*float64(epsilon[float32]())*(math.Abs(float64(a[0]))+math.Abs(float64(a[1]))+math.Abs(float64(a[2]))), "precision")
		}
	}
	_, err := HddMetOffice[float32](-3e38, -3e38, 3e38)
	require(t, errors.Is(err, ErrNoValue), "overflow %v", err)
}
