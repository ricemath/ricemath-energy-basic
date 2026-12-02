package energybasic

func erbs[T Float](tMean, sigma, base, days T, heating bool) (T, error) {
	for i, v := range []T{tMean, sigma, base, days} {
		r := finiteRule
		if i == 1 || i == 3 {
			r = positiveRule
		}
		if err := check([]string{"t_mean", "sigma", "base", "days"}[i], v, r); err != nil {
			return 0, err
		}
	}
	rn := sqrt(days)
	gap := tMean - base
	if heating {
		gap = base - tMean
	}
	h := gap / (sigma * rn)
	x := ln1p(exp(T(-(T(2)*T(1.698)))*abs(h))) / T(3.396)
	br := x
	if h > 0 {
		br = h + x
	}
	return finite(T(T(sigma*days)*rn)*br, "overflow")
}

// HddMonthlyErbs returns sigma*days*sqrt(days)*(max(h,0)+log1p(exp(-3.396*abs(h)))/3.396),
// h=(base-tMean)/(sigma*sqrt(days)), in temperature-days. InvalidInputError
// checks finite t_mean, positive sigma, finite base, positive days in order;
// NoValueError means overflow.
func HddMonthlyErbs[T Float](tMean, sigma, base, days T) (T, error) {
	return erbs(tMean, sigma, base, days, true)
}

// CddMonthlyErbs returns the Erbs temperature-days with h=(tMean-base)/(sigma*sqrt(days)).
// Its formula is sigma*days*sqrt(days)*(max(h,0)+log1p(exp(-3.396*abs(h)))/3.396).
// InvalidInputError checks t_mean, sigma, base, days as in HddMonthlyErbs;
// NoValueError means overflow.
func CddMonthlyErbs[T Float](tMean, sigma, base, days T) (T, error) {
	return erbs(tMean, sigma, base, days, false)
}

func hitchin[T Float](tMean, base, k, days T, heating bool) (T, error) {
	for i, v := range []T{tMean, base, k, days} {
		r := finiteRule
		if i >= 2 {
			r = positiveRule
		}
		if err := check([]string{"t_mean", "base", "k", "days"}[i], v, r); err != nil {
			return 0, err
		}
	}
	x := tMean - base
	if heating {
		x = base - tMean
	}
	dd := days / k
	if x > 0 {
		dd = T(days*x) / (-expM1(-k * x))
	} else if x < 0 {
		dd = T(T(days*abs(x))*exp(k*x)) / (-expM1(k * x))
	}
	return finite(dd, "overflow")
}

// HddMonthlyHitchin returns days*x/(1-exp(-k*x)), x=base-tMean, with
// zero limit days/k, in temperature-days; k is inverse temperature.
// InvalidInputError checks finite t_mean/base then positive k/days in order;
// NoValueError means overflow.
func HddMonthlyHitchin[T Float](tMean, base, k, days T) (T, error) {
	return hitchin(tMean, base, k, days, true)
}

// CddMonthlyHitchin returns days*x/(1-exp(-k*x)), x=tMean-base, with
// zero limit days/k, in temperature-days; k is inverse temperature.
// InvalidInputError checks finite t_mean/base then positive k/days in order;
// NoValueError means overflow.
func CddMonthlyHitchin[T Float](tMean, base, k, days T) (T, error) {
	return hitchin(tMean, base, k, days, false)
}

// DegreeDaysHitchinMonths sums Hitchin temperature-days left to right over
// [mean temperature, days] pairs. InvalidInputError checks nonempty months,
// then each month's t_mean/base/k/days as in HddMonthlyHitchin, in slice order.
// NoValueError means a monthly value or the sum overflows.
func DegreeDaysHitchinMonths[T Float](months [][2]T, base, k T, kind DegreeDayKind) (T, error) {
	if len(months) == 0 {
		return 0, &InvalidInputError{Name: "months", Reason: "must not be empty"}
	}
	var total T
	for _, month := range months {
		v, err := hitchin(month[0], base, k, month[1], kind == DegreeDayKindHeating)
		if err != nil {
			return 0, err
		}
		total, err = finite(total+v, "overflow")
		if err != nil {
			return 0, err
		}
	}
	return total, nil
}
