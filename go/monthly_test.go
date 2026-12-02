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
