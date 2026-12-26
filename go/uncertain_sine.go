package energybasic

import "math"

// Sine kinds: 0 heating, 1 cooling, 2 cooling with a horizontal cutoff, 3 cooling with a vertical cutoff.

func sinePlain[T Float](kind int, double bool, v []T) (T, error) {
	switch {
	case kind == 0 && !double:
		return HddSingleSine(v[0], v[1], v[2])
	case kind == 1 && !double:
		return CddSingleSine(v[0], v[1], v[2])
	case kind == 0:
		return HddDoubleSine(v[0], v[1], v[2], v[3])
	case kind == 1:
		return CddDoubleSine(v[0], v[1], v[2], v[3])
	case kind == 2 && !double:
		return CddSingleSineHorizontal(v[0], v[1], v[2], v[3])
	case kind == 3 && !double:
		return CddSingleSineVertical(v[0], v[1], v[2], v[3])
	case kind == 2:
		return CddDoubleSineHorizontal(v[0], v[1], v[2], v[3], v[4])
	}
	return CddDoubleSineVertical(v[0], v[1], v[2], v[3], v[4])
}

// sineDay is the gradient (min, max, x) of the heating or cooling value of one day.
func sineDay(heat bool, lo, hi, x float64) [3]float64 {
	halfPi := 0.5 * math.Pi
	var dMean, dAmp, dX float64
	switch {
	case heat && x >= hi:
		dMean, dX = -1, 1
	case heat && x <= lo:
	case heat:
		s := (x - 0.5*lo - 0.5*hi) / (0.5*hi - 0.5*lo)
		th, cs := math.Asin(s), math.Sqrt((1-s)*(1+s))
		dMean, dAmp, dX = -(halfPi+th)/math.Pi, cs/math.Pi, (halfPi+th)/math.Pi
	case x <= lo:
		dMean, dX = 1, -1
	case x >= hi:
	default:
		s := (x - 0.5*lo - 0.5*hi) / (0.5*hi - 0.5*lo)
		th, cs := math.Asin(s), math.Sqrt((1-s)*(1+s))
		dMean, dAmp, dX = (halfPi-th)/math.Pi, cs/math.Pi, -(halfPi-th)/math.Pi
	}
	return [3]float64{0.5*dMean - 0.5*dAmp, 0.5*dMean + 0.5*dAmp, dX}
}

// sineCutoffGrad is the gradient (min, max, base, upper) of the cutoff degree days of one day.
// region of upper: 0 below the minimum, 1 inside, 2 at or above the maximum.
func sineCutoffGrad(vertical bool, region int, lo, hi, base, upper float64) [4]float64 {
	b := sineDay(false, lo, hi, base)
	t := sineDay(false, lo, hi, upper)
	h := [4]float64{b[0] - t[0], b[1] - t[1], b[2], -t[2]}
	if !vertical || region == 2 {
		return h
	}
	gap := upper - base
	var v [4]float64
	if region == 0 {
		v = [4]float64{0, 0, -1, 1}
	} else {
		w, amp := hi-lo, 0.5*hi-0.5*lo
		uc := math.Min(math.Max(upper, lo), hi)
		s := math.Min(math.Max((uc-0.5*lo-0.5*hi)/amp, -1), 1)
		frac := (0.5*math.Pi - math.Asin(s)) / math.Pi
		cs := math.Sqrt((1 - s) * (1 + s))
		dFrac := func(ds float64) float64 {
			if ds == 0 {
				return 0
			}
			return -ds / (math.Pi * cs)
		}
		dsLo, dsHi, dsUp := -2*(hi-uc)/(w*w), -2*(uc-lo)/(w*w), 1/amp
		v = [4]float64{gap * dFrac(dsLo), gap * dFrac(dsHi), -frac, frac + gap*dFrac(dsUp)}
	}
	return [4]float64{h[0] - v[0], h[1] - v[1], h[2] - v[2], h[3] - v[3]}
}

// sineCtx holds the point, the deviations and the correlation factor of one call.
type sineCtx struct {
	kind   int
	double bool
	full   bool
	x, u   []float64
	l      [][]float64
}

// sinePlaces gives the positions of (min, max, base, upper) among the inputs, -1 for none.
type sinePlaces [4]int

func (c *sineCtx) embed(g [4]float64, at sinePlaces, weight float64) []float64 {
	out := make([]float64, len(c.x))
	for k, v := range g {
		if i := at[k]; i >= 0 && i < len(out) {
			out[i] += weight * v
		}
	}
	return out
}

func (c *sineCtx) at(at sinePlaces, k int) float64 {
	if at[k] < 0 || at[k] >= len(c.x) {
		return math.NaN()
	}
	return c.x[at[k]]
}

func (c *sineCtx) dev(g [4]float64, at sinePlaces) float64 {
	return deviation(c.embed(g, at, 1), c.u, c.l)
}

func (c *sineCtx) cut() bool { return c.kind >= 2 }

func (c *sineCtx) joins(half int, at sinePlaces, warning **Warning) ([2]bool, error) {
	lo, hi, base, upper := c.at(at, 0), c.at(at, 1), c.at(at, 2), c.at(at, 3)
	width, mean := hi-lo, 0.5*lo+0.5*hi
	widthU := c.dev([4]float64{-1, 1, 0, 0}, at)
	warn := func(name string) {
		if *warning == nil {
			*warning = nearLimit(name)
		}
	}
	if widthU > 0 && width <= 2*widthU {
		if half == 0 {
			warn("t_max")
		} else {
			warn("t_min_next")
		}
	}
	var reach [2]bool
	type point struct {
		p          float64
		slot       int
		name       string
		toLo, toHi [4]float64
	}
	points := []point{
		{base, 2, "base", [4]float64{-1, 0, 1, 0}, [4]float64{0, -1, 1, 0}},
		{upper, 3, "upper", [4]float64{-1, 0, 0, 1}, [4]float64{0, -1, 0, 1}},
	}
	for _, pt := range points {
		if pt.slot == 3 && !c.cut() {
			continue
		}
		for k, s := range []struct {
			seam    float64
			decider [4]float64
		}{{lo, pt.toLo}, {hi, pt.toHi}} {
			du := c.dev(s.decider, at)
			if du > 0 && math.Abs(pt.p-s.seam) <= 2*du {
				warn(pt.name)
				if pt.slot == 3 {
					reach[k] = true
				}
			}
		}
		toMean := [4]float64{-0.5, -0.5, 0, 0}
		toMean[pt.slot] = 1
		meanU := c.dev(toMean, at)
		if width <= 2*widthU && math.Abs(pt.p-mean) <= 2*meanU && (c.full || widthU > 0 || meanU > 0) {
			return reach, &UnavailableError{Reason: "t_min, t_max and the base or upper limit have direction-dependent slopes at a collapsed day"}
		}
	}
	gapU := c.dev([4]float64{0, 0, -1, 1}, at)
	if c.cut() && gapU > 0 && upper-base <= 2*gapU {
		warn("upper")
	}
	return reach, nil
}

// half returns the gradients to compare for one day: one, or one for each side of a reached join.
func (c *sineCtx) half(half int, warning **Warning) ([][]float64, error) {
	loAt, baseAt := 0, 2
	if half != 0 {
		loAt = 2
	}
	if c.double {
		baseAt = 3
	}
	upperAt := -1
	if c.cut() {
		upperAt = baseAt + 1
	}
	at := sinePlaces{loAt, 1, baseAt, upperAt}
	reach, err := c.joins(half, at, warning)
	if err != nil {
		return nil, err
	}
	lo, hi, base, upper := c.at(at, 0), c.at(at, 1), c.at(at, 2), c.at(at, 3)
	weight := 1.0
	if c.double {
		weight = 0.5
	}
	if c.kind == 3 {
		return c.cutoffRegions(reach, at, weight, lo, hi, base, upper), nil
	}
	var g [4]float64
	if c.cut() {
		g = sineCutoffGrad(false, 2, lo, hi, base, upper)
	} else {
		d := sineDay(c.kind == 0, lo, hi, base)
		g = [4]float64{d[0], d[1], d[2], 0}
	}
	return [][]float64{c.embed(g, at, weight)}, nil
}

// cutoffRegions returns the gradient of each region that the nominal point or a reached join selects.
func (c *sineCtx) cutoffRegions(reach [2]bool, at sinePlaces, weight, lo, hi, base, upper float64) [][]float64 {
	nominal := 0
	switch {
	case upper >= hi:
		nominal = 2
	case upper >= lo:
		nominal = 1
	}
	low := reach[0] && nominal <= 1
	high := reach[1] && nominal >= 1
	atJoin := upper
	if reach[0] {
		atJoin = lo
	} else if reach[1] {
		atJoin = hi
	}
	var out [][]float64
	for region := 0; region < 3; region++ {
		wanted := region == nominal
		switch region {
		case 0:
			wanted = wanted || low
		case 1:
			wanted = wanted || low || high
		default:
			wanted = wanted || high
		}
		if wanted {
			out = append(out, c.embed(sineCutoffGrad(true, region, lo, hi, base, atJoin), at, weight))
		}
	}
	return out
}

func sineRun[T Float](kind int, double bool, values, std []T, corr [][]T, full bool) (Result[T], error) {
	names := sineNames(kind, double)
	n := len(names)
	if len(values) != n || len(std) != n {
		return Result[T]{}, &InvalidInputError{Name: "values", Reason: "need one value and one std_dev for each input"}
	}
	value, err := sinePlain(kind, double, values)
	if err != nil {
		return Result[T]{}, err
	}
	c := &sineCtx{kind: kind, double: double, full: full, x: make([]float64, n), u: make([]float64, n)}
	for i := range names {
		if verr := (Measured[T]{Value: values[i], StdDev: std[i]}).Validate(names[i]); verr != nil {
			return Result[T]{}, verr
		}
		c.x[i], c.u[i] = float64(values[i]), float64(std[i])
	}
	if c.l, err = factor(corr, n); err != nil {
		return Result[T]{}, err
	}
	var warning *Warning
	first, err := c.half(0, &warning)
	if err != nil {
		return Result[T]{}, err
	}
	second := [][]float64{make([]float64, n)}
	if double {
		if second, err = c.half(1, &warning); err != nil {
			return Result[T]{}, err
		}
	}
	best, err := c.best(first, second, names)
	if err != nil {
		return Result[T]{}, err
	}
	sd := deviation(best, c.u, c.l)
	if math.IsNaN(sd) || math.IsInf(sd, 0) {
		return Result[T]{}, &UnavailableError{Reason: "output standard deviation is not finite"}
	}
	grad := make([]T, n)
	for i := range grad {
		grad[i] = T(best[i])
	}
	return Result[T]{Value: value, StdDev: T(sd), Gradient: grad, Warning: warning}, nil
}

// finiteGradientFull refuses a non-finite slope of an input with a deviation, or of any input when full.
func finiteGradientFull(g, u []float64, names []string, full bool) error {
	for i, x := range g {
		if (math.IsNaN(x) || math.IsInf(x, 0)) && (full || u[i] > 0) {
			return &UnavailableError{Reason: "input " + names[i] + " has no finite single derivative"}
		}
	}
	return nil
}

// CddSingleSineU propagates uncertainty through CddSingleSine (inputs t_min, t_max, base).
func CddSingleSineU[T Float](tMin, tMax, base Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{tMin, tMax, base})
	return sineRun(1, false, v, d, nil, false)
}

// CddSingleSinePropagate is the slice form of CddSingleSineU with an optional correlation matrix.
func CddSingleSinePropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return sineRun(1, false, values, stdDev, correlation, true)
}

// HddDoubleSineU propagates uncertainty through HddDoubleSine (inputs t_min, t_max, t_min_next, base).
func HddDoubleSineU[T Float](tMin, tMax, tMinNext, base Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{tMin, tMax, tMinNext, base})
	return sineRun(0, true, v, d, nil, false)
}

// HddDoubleSinePropagate is the slice form of HddDoubleSineU with an optional correlation matrix.
func HddDoubleSinePropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return sineRun(0, true, values, stdDev, correlation, true)
}

// CddDoubleSineU propagates uncertainty through CddDoubleSine (inputs t_min, t_max, t_min_next, base).
func CddDoubleSineU[T Float](tMin, tMax, tMinNext, base Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{tMin, tMax, tMinNext, base})
	return sineRun(1, true, v, d, nil, false)
}

// CddDoubleSinePropagate is the slice form of CddDoubleSineU with an optional correlation matrix.
func CddDoubleSinePropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return sineRun(1, true, values, stdDev, correlation, true)
}

// CddSingleSineHorizontalU propagates uncertainty through CddSingleSineHorizontal (inputs t_min, t_max, base, upper).
func CddSingleSineHorizontalU[T Float](tMin, tMax, base, upper Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{tMin, tMax, base, upper})
	return sineRun(2, false, v, d, nil, false)
}

// CddSingleSineHorizontalPropagate is the slice form of CddSingleSineHorizontalU with an optional correlation matrix.
func CddSingleSineHorizontalPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return sineRun(2, false, values, stdDev, correlation, true)
}

// CddSingleSineVerticalU propagates uncertainty through CddSingleSineVertical (inputs t_min, t_max, base, upper).
func CddSingleSineVerticalU[T Float](tMin, tMax, base, upper Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{tMin, tMax, base, upper})
	return sineRun(3, false, v, d, nil, false)
}

// CddSingleSineVerticalPropagate is the slice form of CddSingleSineVerticalU with an optional correlation matrix.
func CddSingleSineVerticalPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return sineRun(3, false, values, stdDev, correlation, true)
}

// CddDoubleSineHorizontalU propagates uncertainty through CddDoubleSineHorizontal (inputs t_min, t_max, t_min_next, base, upper).
func CddDoubleSineHorizontalU[T Float](tMin, tMax, tMinNext, base, upper Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{tMin, tMax, tMinNext, base, upper})
	return sineRun(2, true, v, d, nil, false)
}

// CddDoubleSineHorizontalPropagate is the slice form of CddDoubleSineHorizontalU with an optional correlation matrix.
func CddDoubleSineHorizontalPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return sineRun(2, true, values, stdDev, correlation, true)
}

// CddDoubleSineVerticalU propagates uncertainty through CddDoubleSineVertical (inputs t_min, t_max, t_min_next, base, upper).
func CddDoubleSineVerticalU[T Float](tMin, tMax, tMinNext, base, upper Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{tMin, tMax, tMinNext, base, upper})
	return sineRun(3, true, v, d, nil, false)
}

// CddDoubleSineVerticalPropagate is the slice form of CddDoubleSineVerticalU with an optional correlation matrix.
func CddDoubleSineVerticalPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return sineRun(3, true, values, stdDev, correlation, true)
}

// best picks the combined gradient with the largest deviation.
func (c *sineCtx) best(first, second [][]float64, names []string) ([]float64, error) {
	n := len(names)
	best := make([]float64, n)
	largest := -1.0
	for _, one := range first {
		for _, other := range second {
			g := make([]float64, n)
			for i := range g {
				g[i] = one[i] + other[i]
			}
			if err := finiteGradientFull(g, c.u, names, c.full); err != nil {
				return nil, err
			}
			if size := deviation(g, c.u, c.l); size > largest {
				largest, best = size, g
			}
		}
	}
	return best, nil
}

// sineNames lists the input names of a sine kind.
func sineNames(kind int, double bool) []string {
	var names []string
	switch {
	case double && kind >= 2:
		names = []string{"t_min", "t_max", "t_min_next", "base", "upper"}
	case double:
		names = []string{"t_min", "t_max", "t_min_next", "base"}
	case kind >= 2:
		names = []string{"t_min", "t_max", "base", "upper"}
	default:
		names = []string{"t_min", "t_max", "base"}
	}
	return names
}
