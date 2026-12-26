package energybasic

import "math"

// Daily kinds: 0 hdd triangle, 1 cdd triangle, 2 hdd double triangle, 3 cdd double triangle,
// 4 hdd mean, 5 cdd mean, 6 hdd Met Office, 7 cdd Met Office.

func dailyPlain[T Float](kind int, v []T) (T, error) {
	switch kind {
	case 0:
		return HddSingleTriangle(v[0], v[1], v[2])
	case 1:
		return CddSingleTriangle(v[0], v[1], v[2])
	case 2:
		return HddDoubleTriangle(v[0], v[1], v[2], v[3])
	case 3:
		return CddDoubleTriangle(v[0], v[1], v[2], v[3])
	case 4:
		return HddMean(v[0], v[1], v[2])
	case 5:
		return CddMean(v[0], v[1], v[2])
	case 6:
		return HddMetOffice(v[0], v[1], v[2])
	}
	return CddMetOffice(v[0], v[1], v[2])
}

// dailyRun is the shared U and Propagate path of the daily functions. full also requires finite
// derivatives for exact inputs.
func dailyRun[T Float](kind int, values, std []T, corr [][]T, full bool) (Result[T], error) {
	double := kind == 2 || kind == 3
	n := 3
	names := []string{"t_min", "t_max", "base"}
	if double {
		n = 4
		names = []string{"t_min", "t_max", "t_min_next", "base"}
	}
	if len(values) != n || len(std) != n {
		return Result[T]{}, &InvalidInputError{Name: "values", Reason: "need one value and one std_dev for each input"}
	}
	value, err := dailyPlain(kind, values)
	if err != nil {
		return Result[T]{}, err
	}
	u, err := dailyDeviations(values, std, names)
	if err != nil {
		return Result[T]{}, err
	}
	l, err := factor(corr, n)
	if err != nil {
		return Result[T]{}, err
	}
	x := toFloat64(values[:n])
	base := x[n-1]
	first, warning, err := dailyHalf(kind, []float64{x[0], x[1], base}, 0, double, u, l, full)
	if err != nil {
		return Result[T]{}, err
	}
	second := [][]float64{make([]float64, n)}
	var other *Warning
	if double {
		second, other, err = dailyHalf(kind, []float64{x[2], x[1], base}, 2, true, u, l, full)
		if err != nil {
			return Result[T]{}, err
		}
	}
	best := dailyBest(first, second, double, u, l)
	if warning == nil {
		warning = other
	}
	if err := dailyFinite(best, u, full); err != nil {
		return Result[T]{}, err
	}
	sd := deviation(best, u, l)
	if math.IsNaN(sd) || math.IsInf(sd, 0) {
		return Result[T]{}, &UnavailableError{Reason: "output standard deviation is not finite"}
	}
	grad := make([]T, n)
	for i := range grad {
		grad[i] = T(best[i])
	}
	return Result[T]{Value: value, StdDev: T(sd), Gradient: grad, Warning: warning}, nil
}

func dailyHalf(kind int, point []float64, loIndex int, double bool, u []float64, l [][]float64, full bool) ([][]float64, *Warning, error) {
	lo, hi, base := point[0], point[1], point[2]
	width := hi - lo
	mean := 0.5*lo + 0.5*hi
	baseIndex := 2
	if double {
		baseIndex = 3
	}
	decision := func(low, high float64) []float64 {
		g := make([]float64, len(u))
		g[loIndex] = low
		g[1] = high
		g[baseIndex] = -low - high
		return g
	}
	isMean := kind == 4 || kind == 5
	widthU := deviation(decision(-1, 1), u, l)
	meanU := deviation(decision(-0.5, -0.5), u, l)
	var warning *Warning
	if widthU > 0 && width <= 2*widthU {
		if loIndex == 0 {
			warning = nearLimit("t_max")
		} else {
			warning = nearLimit("t_min_next")
		}
	}
	if !isMean && width <= 2*widthU && math.Abs(base-mean) <= 2*meanU && (full || widthU > 0 || meanU > 0) {
		return nil, nil, &UnavailableError{Reason: "t_min, t_max and base have direction-dependent slopes at a collapsed day"}
	}
	reach, hit := dailyReach(kind, [3]float64{lo, mean, hi}, base, decision, u, l)
	if hit {
		warning = nearLimit("base")
	}
	nominal := dailyNominal(kind, lo, mean, hi, base)
	var out [][]float64
	for region := 0; region < 4; region++ {
		if !dailyAllowed(kind, region, nominal, reach) {
			continue
		}
		low, high := dailySlopes(kind, region, width, hi-base)
		if kind%2 == 0 {
			low -= 0.5
			high -= 0.5
		}
		out = append(out, decision(low, high))
	}
	return out, warning, nil
}

func dailyReach(kind int, pts [3]float64, base float64, decision func(low, high float64) []float64, u []float64, l [][]float64) ([3]bool, bool) {
	lo, mean, hi := pts[0], pts[1], pts[2]
	isMean := kind == 4 || kind == 5
	var seams [3]float64
	switch {
	case isMean:
		seams = [3]float64{mean, mean, mean}
	case kind >= 6:
		seams = [3]float64{lo, mean, hi}
	default:
		seams = [3]float64{lo, hi, hi}
	}
	var reach [3]bool
	hit := false
	for j, seam := range seams {
		var s0, s1 float64
		switch {
		case isMean || (kind >= 6 && j == 1):
			s0, s1 = -0.5, -0.5
		case j == 0:
			s0, s1 = -1, 0
		default:
			s0, s1 = 0, -1
		}
		du := deviation(decision(s0, s1), u, l)
		reach[j] = du > 0 && math.Abs(base-seam) <= 2*du
		if reach[j] {
			hit = true
		}
	}
	return reach, hit
}

func dailyNominal(kind int, lo, mean, hi, base float64) int {
	switch {
	case kind == 4 || kind == 5:
		if base >= mean {
			return 1
		}
		return 0
	case base <= lo:
		return 0
	case base >= hi:
		return 3
	case kind >= 6 && base >= mean:
		return 2
	}
	return 1
}

func dailyAllowed(kind, region, nominal int, reach [3]bool) bool {
	if kind == 4 || kind == 5 {
		return region < 2 && (region == nominal || reach[0])
	}
	if kind < 4 {
		return region != 2 && (region == nominal || reach[0] && region <= 1 || reach[2] && (region == 1 || region == 3))
	}
	if region == nominal {
		return true
	}
	switch region {
	case 0:
		return reach[0]
	case 1:
		return reach[0] || reach[1]
	case 2:
		return reach[1] || reach[2]
	}
	return reach[2]
}

func dailySlopes(kind, region int, width, height float64) (first, second float64) {
	if kind == 4 || kind == 5 {
		if region == 0 {
			return 0.5, 0.5
		}
		return 0, 0
	}
	if kind >= 6 {
		switch region {
		case 0:
			return 0.5, 0.5
		case 1:
			return 0.25, 0.5
		case 2:
			return 0, 0.25
		}
		return 0, 0
	}
	switch region {
	case 0:
		return 0.5, 0.5
	case 3:
		return 0, 0
	}
	f := 0.0
	if width > 0 {
		f = math.Min(math.Max(height/width, 0), 1)
	}
	return 0.5 * f * f, f - 0.5*f*f
}

// CddSingleTriangleU propagates uncertainty through CddSingleTriangle (inputs t_min, t_max, base).
func CddSingleTriangleU[T Float](tMin, tMax, base Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{tMin, tMax, base})
	return dailyRun(1, v, d, nil, false)
}

// CddSingleTrianglePropagate is the slice form of CddSingleTriangleU with an optional correlation matrix.
func CddSingleTrianglePropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return dailyRun(1, values, stdDev, correlation, true)
}

// HddDoubleTriangleU propagates uncertainty through HddDoubleTriangle (inputs t_min, t_max, t_min_next, base).
func HddDoubleTriangleU[T Float](tMin, tMax, tMinNext, base Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{tMin, tMax, tMinNext, base})
	return dailyRun(2, v, d, nil, false)
}

// HddDoubleTrianglePropagate is the slice form of HddDoubleTriangleU with an optional correlation matrix.
func HddDoubleTrianglePropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return dailyRun(2, values, stdDev, correlation, true)
}

// CddDoubleTriangleU propagates uncertainty through CddDoubleTriangle (inputs t_min, t_max, t_min_next, base).
func CddDoubleTriangleU[T Float](tMin, tMax, tMinNext, base Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{tMin, tMax, tMinNext, base})
	return dailyRun(3, v, d, nil, false)
}

// CddDoubleTrianglePropagate is the slice form of CddDoubleTriangleU with an optional correlation matrix.
func CddDoubleTrianglePropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return dailyRun(3, values, stdDev, correlation, true)
}

// HddMeanU propagates uncertainty through HddMean (inputs t_min, t_max, base).
func HddMeanU[T Float](tMin, tMax, base Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{tMin, tMax, base})
	return dailyRun(4, v, d, nil, false)
}

// HddMeanPropagate is the slice form of HddMeanU with an optional correlation matrix.
func HddMeanPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return dailyRun(4, values, stdDev, correlation, true)
}

// CddMeanU propagates uncertainty through CddMean (inputs t_min, t_max, base).
func CddMeanU[T Float](tMin, tMax, base Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{tMin, tMax, base})
	return dailyRun(5, v, d, nil, false)
}

// CddMeanPropagate is the slice form of CddMeanU with an optional correlation matrix.
func CddMeanPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return dailyRun(5, values, stdDev, correlation, true)
}

// CddMetOfficeU propagates uncertainty through CddMetOffice (inputs t_min, t_max, base).
func CddMetOfficeU[T Float](tMin, tMax, base Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{tMin, tMax, base})
	return dailyRun(7, v, d, nil, false)
}

// CddMetOfficePropagate is the slice form of CddMetOfficeU with an optional correlation matrix.
func CddMetOfficePropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return dailyRun(7, values, stdDev, correlation, true)
}

// dailyBest picks the combined gradient with the largest deviation.
func dailyBest(first, second [][]float64, double bool, u []float64, l [][]float64) []float64 {
	best := make([]float64, len(u))
	largest := -1.0
	for _, f := range first {
		for _, s := range second {
			g := append([]float64(nil), f...)
			if double {
				for i := range g {
					g[i] = 0.5*g[i] + 0.5*s[i]
				}
			}
			if size := deviation(g, u, l); size > largest {
				largest, best = size, g
			}
		}
	}
	return best
}

// dailyFinite refuses a non-finite slope of an input with a deviation, or of any input when full.
func dailyFinite(best, u []float64, full bool) error {
	for i, g := range best {
		if (math.IsNaN(g) || math.IsInf(g, 0)) && (full || u[i] > 0) {
			return &UnavailableError{Reason: "input has no finite single derivative"}
		}
	}
	return nil
}

// toFloat64 converts each value to float64.
func toFloat64[T Float](v []T) []float64 {
	x := make([]float64, len(v))
	for i := range x {
		x[i] = float64(v[i])
	}
	return x
}

// dailyDeviations validates each input and returns the standard deviations as float64.
func dailyDeviations[T Float](values, std []T, names []string) ([]float64, error) {
	u := make([]float64, len(names))
	for i := range u {
		if err := (Measured[T]{Value: values[i], StdDev: std[i]}).Validate(names[i]); err != nil {
			return nil, err
		}
		u[i] = float64(std[i])
	}
	return u, nil
}
