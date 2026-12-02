package energybasic

import (
	"errors"
	"math"
	"testing"
)

func monthlyReplay[T Float](t *testing.T) {
	for i, f := range []func(T, T, T, T) (T, error){HddMonthlyErbs[T], CddMonthlyErbs[T]} {
		name := []string{"hdd_monthly_erbs", "cdd_monthly_erbs"}[i]
		r := replay(t, name, func(_ string, a []T, _ [][]T) (T, error) { return f(a[0], a[1], a[2], a[3]) })
		t.Logf("%s: %+v", name, r)
		require(t, [3]int{r.Rows, r.ErrorRows, r.XRows} == [3]int{102, 14, 87}, "unexpected report: %+v", r)
	}
	dataReplay(t, "hitchin", func(name string, a [][]T) (T, error) {
		switch name {
		case "hdd_monthly_hitchin":
			return HddMonthlyHitchin(a[0][0], a[1][0], a[2][0], a[3][0])
		case "cdd_monthly_hitchin":
			return CddMonthlyHitchin(a[0][0], a[1][0], a[2][0], a[3][0])
		default:
			return DegreeDaysHitchinMonths([][2]T{{a[0][0], a[3][0]}}, a[1][0], a[2][0], DegreeDayKindHeating)
		}
	})
}

func TestHddMonthlyErbsCddMonthlyErbsHddMonthlyHitchinCddMonthlyHitchinDegreeDaysHitchinMonthsReplay(t *testing.T) {
	monthlyReplay[float64](t)
	monthlyReplay[float32](t)
}

func TestHddMonthlyErbsCddMonthlyErbsDifferenceLargeGapAndMonotonicity(t *testing.T) {
	for _, a := range [][4]float64{{-10, 1, 15.5, 28}, {0, 2.5, 18, 31}, {12, 4, 15.5, 30}, {22, 3, 18, 31}, {8, 5, 10, 29}} {
		h, e1 := HddMonthlyErbs(a[0], a[1], a[2], a[3])
		c, e2 := CddMonthlyErbs(a[0], a[1], a[2], a[3])
		want := a[3] * (a[2] - a[0])
		require(t, e1 == nil && e2 == nil && math.Abs(h-c-want) <= 1e-12*math.Abs(want), "difference: %v %v", e1, e2)
	}
	h, e1 := HddMonthlyErbs(-12., 1, 18, 30)
	c, e2 := CddMonthlyErbs(-12., 1, 18, 30)
	require(t, e1 == nil && e2 == nil && math.Abs(h-900) <= 1e-8*900 && c > 0 && c < 1e-6, "large gap")
	prevH, prevC := -1., math.Inf(1)
	for _, b := range []float64{8, 12, 16, 20, 24} {
		h, e1 = HddMonthlyErbs(16., 3, b, 30)
		c, e2 = CddMonthlyErbs(16., 3, b, 30)
		require(t, e1 == nil && e2 == nil && h > prevH && c < prevC, "monotonicity: %g", b)
		prevH, prevC = h, c
	}
}

func TestMonthlyF32AgreesWithF64(t *testing.T) {
	for _, a := range [][4]float32{{-5, 1.5, 15.5, 31}, {12, 4, 18, 28}, {26, 2, 18, 30}} {
		for i, f := range []func(float32, float32, float32, float32) (float32, error){HddMonthlyErbs[float32], CddMonthlyErbs[float32]} {
			got, e1 := f(a[0], a[1], a[2], a[3])
			want, e2 := []func(float64, float64, float64, float64) (float64, error){HddMonthlyErbs[float64], CddMonthlyErbs[float64]}[i](float64(a[0]), float64(a[1]), float64(a[2]), float64(a[3]))
			require(t, e1 == nil && e2 == nil && math.Abs(float64(got)-want) <= 64*float64(epsilon[float32]())*math.Abs(want), "precision: %g %g", got, want)
		}
	}
}

func monthlyErrors[T Float](t *testing.T) {
	nan := T(math.NaN())
	for _, f := range []func(T, T, T, T) (T, error){HddMonthlyErbs[T], CddMonthlyErbs[T]} {
		for _, tc := range []struct {
			a    [4]T
			name string
		}{{[4]T{nan, 0, nan, nan}, "t_mean"}, {[4]T{5, nan, nan, 0}, "sigma"}, {[4]T{-2, 1, T(math.Inf(-1)), -3}, "base"}, {[4]T{1, 1, 15.5, 0}, "days"}, {[4]T{10, 0, 18, 30}, "sigma"}} {
			_, err := f(tc.a[0], tc.a[1], tc.a[2], tc.a[3])
			invalidName(t, err, tc.name)
		}
	}
	for _, f := range []func(T, T, T, T) (T, error){HddMonthlyHitchin[T], CddMonthlyHitchin[T]} {
		for _, tc := range []struct {
			a    [4]T
			name string
		}{{[4]T{nan, nan, 0, 0}, "t_mean"}, {[4]T{0, nan, 0, 0}, "base"}, {[4]T{0, 0, 0, 0}, "k"}, {[4]T{0, 0, 1, 0}, "days"}} {
			_, err := f(tc.a[0], tc.a[1], tc.a[2], tc.a[3])
			invalidName(t, err, tc.name)
		}
	}
}

func TestCddMonthlyErbsHddMonthlyHitchinInputOrderAndSigmaZero(t *testing.T) {
	monthlyErrors[float64](t)
	monthlyErrors[float32](t)
}

func TestHddMonthlyHitchinCddMonthlyHitchinPropertiesAndDegreeDaysHitchinMonths(t *testing.T) {
	for _, temp := range []float64{-60, -1e-9, 0, 1e-9, 60} {
		h, e1 := HddMonthlyHitchin(temp, 0, .71, 30)
		c, e2 := CddMonthlyHitchin(temp, 0, .71, 30)
		higher, e3 := HddMonthlyHitchin(temp, 1, .71, 30)
		require(t, e1 == nil && e2 == nil && e3 == nil && math.Abs(h-c+30*temp) < 1e-12 && higher >= h, "Hitchin properties")
	}
	zero, err := HddMonthlyHitchin(float32(0), 0, .71, 30)
	require(t, err == nil && zero == float32(30)/float32(.71), "zero limit: %v", err)
	large, err := HddMonthlyHitchin(-60., 0, 3, 30)
	require(t, err == nil && math.Abs(large-1800) < 1e-12, "large gap")
	months := [][2]float64{{-4, 31}, {9, 28}, {28, 30}}
	for _, kind := range []DegreeDayKind{DegreeDayKindHeating, DegreeDayKindCooling} {
		f := HddMonthlyHitchin[float64]
		if kind == DegreeDayKindCooling {
			f = CddMonthlyHitchin[float64]
		}
		want := 0.
		for _, a := range months {
			v, e := f(a[0], 18, .71, a[1])
			require(t, e == nil, "%v", e)
			want += v
		}
		got, e := DegreeDaysHitchinMonths(months, 18, .71, kind)
		require(t, e == nil && got == want, "months: %g %g %v", got, want, e)
		_, e = DegreeDaysHitchinMonths[float64](nil, 0, 1, kind)
		invalidName(t, e, "months")
	}
	_, err = DegreeDaysHitchinMonths([][2]float64{{math.NaN(), 0}}, math.NaN(), 0, DegreeDayKindHeating)
	invalidName(t, err, "t_mean")
	for _, months := range [][][2]float64{{{-math.MaxFloat64, 2}}, {{0, math.MaxFloat64}, {0, math.MaxFloat64}}} {
		_, err = DegreeDaysHitchinMonths(months, 1, 1, DegreeDayKindHeating)
		require(t, errors.Is(err, ErrNoValue), "overflow: %v", err)
	}
}
