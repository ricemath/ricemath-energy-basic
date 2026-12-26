package energybasic

import "math"

const erbsA = 3.396

// erbsBr returns the stable Erbs bracket of h and its slope.
func erbsBr(h float64) (bracket, slope float64) {
	e := math.Exp(-erbsA * math.Abs(h))
	x := math.Log1p(e) / erbsA
	if h > 0 {
		return h + x, 1 / (1 + e)
	}
	return x, e / (1 + e)
}

// monthlyResult runs the shared Propagate path with one smooth seam whose two sides agree.
func monthlyResult[T Float](value T, names []string, limits []*Range, values, std []T, corr [][]T, g, decider []float64, seam float64) (Result[T], error) {
	in := make([]Input[T], len(names))
	for i := range in {
		in[i] = Input[T]{Name: names[i], Measured: Measured[T]{Value: values[i], StdDev: std[i]}, Range: limits[i]}
	}
	gt := make([]T, len(g))
	dt := make([]T, len(g))
	for i := range g {
		gt[i], dt[i] = T(g[i]), T(decider[i])
	}
	out := Output[T]{
		Value:  value,
		Seams:  []Seam[T]{{Decider: dt, Value: T(seam)}},
		Branch: func([]int) []T { return gt },
	}
	res, err := Propagate(in, corr, []Output[T]{out})
	if err != nil {
		return Result[T]{}, err
	}
	return res[0], nil
}

func erbsRun[T Float](heating bool, values, std []T, corr [][]T) (Result[T], error) {
	if len(values) != 4 || len(std) != 4 {
		return Result[T]{}, &InvalidInputError{Name: "values", Reason: "need one value and one std_dev for each input"}
	}
	var value T
	var err error
	if heating {
		value, err = HddMonthlyErbs(values[0], values[1], values[2], values[3])
	} else {
		value, err = CddMonthlyErbs(values[0], values[1], values[2], values[3])
	}
	if err != nil {
		return Result[T]{}, err
	}
	tm, sigma, base, days := float64(values[0]), float64(values[1]), float64(values[2]), float64(values[3])
	s := 1.0
	if !heating {
		s = -1
	}
	rn := math.Sqrt(days)
	h := s * (base - tm) / (sigma * rn)
	br, d := erbsBr(h)
	g := []float64{-s * days * d, days * rn * (br - h*d), s * days * d, sigma * rn * (1.5*br - 0.5*h*d)}
	c := s / (sigma * rn)
	decider := []float64{-c, -h / sigma, c, -h / (2 * days)}
	return monthlyResult(value, []string{"t_mean", "sigma", "base", "days"}, []*Range{nil, limPos, nil, limPos}, values, std, corr, g, decider, h)
}

// hitchinH returns t/(exp(k t)-1) and its slope in t and in k, for t >= 0.
func hitchinH(t, k float64) (value, dt, dk float64) {
	z := k * t
	if z < 0.25 {
		z2 := z * z
		s := 1 - z/2 + z2/12 - z2*z2/720 + z2*z2*z2/30240 - z2*z2*z2*z2/1_209_600
		ds := -0.5 + z/6 - z*z2/180 + z*z2*z2/5040 - z*z2*z2*z2/151_200
		dk := 1 - z2/12 + z2*z2/240 - z2*z2*z2/6048 + z2*z2*z2*z2/172_800
		return s / k, ds, -dk / (k * k)
	}
	e := math.Exp(-z)
	w := -math.Expm1(-z)
	return t * e / w, e * (w - z) / (w * w), -t * t * e / (w * w)
}

func hitchinRun[T Float](heating bool, values, std []T, corr [][]T) (Result[T], error) {
	if len(values) != 4 || len(std) != 4 {
		return Result[T]{}, &InvalidInputError{Name: "values", Reason: "need one value and one std_dev for each input"}
	}
	var value T
	var err error
	if heating {
		value, err = HddMonthlyHitchin(values[0], values[1], values[2], values[3])
	} else {
		value, err = CddMonthlyHitchin(values[0], values[1], values[2], values[3])
	}
	if err != nil {
		return Result[T]{}, err
	}
	tm, base, k, days := float64(values[0]), float64(values[1]), float64(values[2]), float64(values[3])
	s := 1.0
	if !heating {
		s = -1
	}
	x := s * (base - tm)
	h, dt, dk := hitchinH(math.Abs(x), k)
	gv, gx := h, -dt
	if x > 0 {
		gv, gx = h+x, 1+dt
	}
	g := []float64{-s * days * gx, s * days * gx, days * dk, gv}
	return monthlyResult(value, []string{"t_mean", "base", "k", "days"}, []*Range{nil, nil, limPos, limPos}, values, std, corr, g, []float64{-s, s, 0, 0}, x)
}

// HddMonthlyErbsU propagates uncertainty through HddMonthlyErbs (inputs t_mean, sigma, base, days).
func HddMonthlyErbsU[T Float](tMean, sigma, base, days Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{tMean, sigma, base, days})
	return erbsRun(true, v, d, nil)
}

// HddMonthlyErbsPropagate is the slice form of HddMonthlyErbsU with an optional correlation matrix.
func HddMonthlyErbsPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return erbsRun(true, values, stdDev, correlation)
}

// CddMonthlyErbsU propagates uncertainty through CddMonthlyErbs (inputs t_mean, sigma, base, days).
func CddMonthlyErbsU[T Float](tMean, sigma, base, days Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{tMean, sigma, base, days})
	return erbsRun(false, v, d, nil)
}

// CddMonthlyErbsPropagate is the slice form of CddMonthlyErbsU with an optional correlation matrix.
func CddMonthlyErbsPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return erbsRun(false, values, stdDev, correlation)
}

// HddMonthlyHitchinU propagates uncertainty through HddMonthlyHitchin (inputs t_mean, base, k, days).
func HddMonthlyHitchinU[T Float](tMean, base, k, days Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{tMean, base, k, days})
	return hitchinRun(true, v, d, nil)
}

// HddMonthlyHitchinPropagate is the slice form of HddMonthlyHitchinU with an optional correlation matrix.
func HddMonthlyHitchinPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return hitchinRun(true, values, stdDev, correlation)
}

// CddMonthlyHitchinU propagates uncertainty through CddMonthlyHitchin (inputs t_mean, base, k, days).
func CddMonthlyHitchinU[T Float](tMean, base, k, days Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{tMean, base, k, days})
	return hitchinRun(false, v, d, nil)
}

// CddMonthlyHitchinPropagate is the slice form of CddMonthlyHitchinU with an optional correlation matrix.
func CddMonthlyHitchinPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return hitchinRun(false, values, stdDev, correlation)
}
