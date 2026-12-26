package energybasic

import "math"

// enhancedGradient is the gradient of EnhancedFlow in plain input order (c, n, dt, wind, c_stack, c_wind, shelter).
func enhancedGradient(p []float64) []float64 {
	a, b, c, d, e, f, h := p[0], p[1], p[2], p[3], p[4], p[5], p[6]
	pw := math.Pow(math.Abs(c), b)
	q := math.Pow(h*d, 2*b)
	stack, wind := e*pw, f*q
	norm := math.Hypot(stack, wind)
	if a == 0 {
		return []float64{norm, 0, 0, 0, 0, 0, 0}
	}
	if norm == 0 {
		nan := math.NaN()
		return []float64{0, nan, nan, nan, nan, nan, nan}
	}
	s, w := stack/norm, wind/norm
	exponent := 0.0
	if c != 0 {
		exponent += s * stack * math.Log(math.Abs(c))
	}
	if h*d != 0 {
		exponent += 2 * w * wind * math.Log(h*d)
	}
	dt := 0.0
	if e != 0 {
		sign := 1.0
		if c < 0 {
			sign = -1
		} else if c == 0 {
			sign = 0
		}
		dt = e * e * b * math.Pow(math.Abs(c), 2*b-1) * sign / norm
	}
	windSlope := 0.0
	if f != 0 {
		windSlope = f * f * 2 * b * math.Pow(h*d, 4*b-1) / norm
	}
	return []float64{norm, a * exponent, a * dt, a * windSlope * h, a * s * pw, a * w * q, a * windSlope * d}
}

func enhancedRun[T Float](values, std []T, corr [][]T, full bool) (Result[T], error) {
	names := []string{"c", "n", "dt", "wind", "c_stack", "c_wind", "shelter"}
	if len(values) != 7 || len(std) != 7 {
		return Result[T]{}, &InvalidInputError{Name: "values", Reason: "need one value and one std_dev for each input"}
	}
	value, err := EnhancedFlow(values[0], values[1], values[2], values[3], values[4], values[5], values[6])
	if err != nil {
		return Result[T]{}, err
	}
	u := make([]float64, 7)
	p := make([]float64, 7)
	for i := range u {
		if verr := (Measured[T]{Value: values[i], StdDev: std[i]}).Validate(names[i]); verr != nil {
			return Result[T]{}, verr
		}
		u[i], p[i] = float64(std[i]), float64(values[i])
	}
	l, err := factor(corr, 7)
	if err != nil {
		return Result[T]{}, err
	}
	bounded := []bool{true, true, false, true, true, true, true}
	var warning *Warning
	for i := range p {
		if bounded[i] && u[i] > 0 && p[i] <= 2*u[i] {
			warning = nearLimit(names[i])
			break
		}
	}
	g := enhancedGradient(p)
	if math.Abs(p[2]) <= 2*u[2] {
		other := append([]float64(nil), g...)
		other[2] = -other[2]
		if deviation(other, u, l) > deviation(g, u, l) {
			g = other
		}
	}
	warning, err = enhancedLimits(p, u, l, warning)
	if err != nil {
		return Result[T]{}, err
	}
	if err := finiteGradientFull(g, u, names, full); err != nil {
		return Result[T]{}, err
	}
	sd := deviation(g, u, l)
	if math.IsNaN(sd) || math.IsInf(sd, 0) {
		return Result[T]{}, &UnavailableError{Reason: "output standard deviation is not finite"}
	}
	gt := make([]T, 7)
	for i := range gt {
		gt[i] = T(g[i])
	}
	return Result[T]{Value: value, StdDev: T(sd), Gradient: gt, Warning: warning}, nil
}

// enhancedLimits checks the near-zero cases of the enhanced flow and returns the updated warning.
func enhancedLimits(p, u []float64, l [][]float64, warning *Warning) (*Warning, error) {
	a, b, c, d, e, f, h := p[0], p[1], p[2], p[3], p[4], p[5], p[6]
	if u[2] > 0 && math.Abs(c) <= 2*u[2] {
		if e > 0 && (b < 0.5 || (f*h*d == 0 && b < 1)) {
			return warning, &UnavailableError{Reason: "dt has no finite single derivative near zero"}
		}
		warning = nearLimit("dt")
	}
	if u[1] > 0 && b+2*u[1] >= 1 {
		warning = nearLimit("n")
	}
	qs, qw := make([]float64, 7), make([]float64, 7)
	qs[4] = a * math.Pow(math.Abs(c), b)
	qw[5] = a * math.Pow(h*d, 2*b)
	us, uw := deviation(qs, u, l), deviation(qw, u, l)
	stack, wind := a*e*math.Pow(math.Abs(c), b), a*f*math.Pow(h*d, 2*b)
	if us > 0 && uw > 0 && stack <= 2*us && wind <= 2*uw {
		return warning, &UnavailableError{Reason: "c_stack and c_wind have direction-dependent slopes near zero flow"}
	}
	return warning, nil
}

// EnhancedFlowU propagates uncertainty through EnhancedFlow (inputs c, n, dt, wind, c_stack, c_wind, shelter).
func EnhancedFlowU[T Float](c, n, dt, wind, cStack, cWind, shelter Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{c, n, dt, wind, cStack, cWind, shelter})
	return enhancedRun(v, d, nil, false)
}

// EnhancedFlowPropagate is the slice form of EnhancedFlowU with an optional correlation matrix.
func EnhancedFlowPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return enhancedRun(values, stdDev, correlation, true)
}

// shermanGradient is the gradient of ShermanGrimsrudFlow in plain input order (ela, dt, wind, c_stack, c_wind).
func shermanGradient(p []float64) []float64 {
	a, dt, wind, cs, cw := p[0], p[1], p[2], p[3], p[4]
	nan := math.NaN()
	root := math.Sqrt(cs*math.Abs(dt) + cw*wind*wind)
	switch {
	case a == 0:
		return []float64{root, 0, 0, 0, 0}
	case root == 0:
		g := []float64{0, 0, a * math.Sqrt(cw), 0, 0}
		if cs > 0 {
			g[1] = nan
		}
		if math.Abs(dt) > 0 {
			g[3] = nan
		}
		if wind > 0 {
			g[4] = nan
		}
		return g
	}
	sign := 1.0
	if math.Signbit(dt) {
		sign = -1
	}
	return []float64{root, a * cs * sign / (2 * root), a * cw * wind / root, a * math.Abs(dt) / (2 * root), a * wind * wind / (2 * root)}
}

func shermanGrimsrudRun[T Float](values, std []T, corr [][]T, full bool) (Result[T], error) {
	names := []string{"ela", "dt", "wind", "c_stack", "c_wind"}
	if len(values) != 5 || len(std) != 5 {
		return Result[T]{}, &InvalidInputError{Name: "values", Reason: "need one value and one std_dev for each input"}
	}
	value, err := ShermanGrimsrudFlow(values[0], values[1], values[2], values[3], values[4])
	if err != nil {
		return Result[T]{}, err
	}
	u := make([]float64, 5)
	p := make([]float64, 5)
	for i := range u {
		if verr := (Measured[T]{Value: values[i], StdDev: std[i]}).Validate(names[i]); verr != nil {
			return Result[T]{}, verr
		}
		u[i], p[i] = float64(std[i]), float64(values[i])
	}
	l, err := factor(corr, 5)
	if err != nil {
		return Result[T]{}, err
	}
	bounded := []bool{true, false, true, true, true}
	var warning *Warning
	for i := range p {
		if bounded[i] && u[i] > 0 && p[i] <= 2*u[i] {
			warning = nearLimit(names[i])
			break
		}
	}
	g := shermanGradient(p)
	dt := p[1]
	if math.Abs(dt) <= 2*u[1] {
		other := append([]float64(nil), g...)
		other[1] = -other[1]
		if deviation(other, u, l) > deviation(g, u, l) {
			g = other
		}
	}
	if u[1] > 0 && math.Abs(dt) <= 2*u[1] {
		warning = nearLimit("dt")
	}
	if err := finiteGradientFull(g, u, names, full); err != nil {
		return Result[T]{}, err
	}
	sd := deviation(g, u, l)
	if math.IsNaN(sd) || math.IsInf(sd, 0) {
		return Result[T]{}, &UnavailableError{Reason: "output standard deviation is not finite"}
	}
	gt := make([]T, 5)
	for i := range gt {
		gt[i] = T(g[i])
	}
	return Result[T]{Value: value, StdDev: T(sd), Gradient: gt, Warning: warning}, nil
}

// ShermanGrimsrudFlowU propagates uncertainty through ShermanGrimsrudFlow (inputs ela, dt, wind, c_stack, c_wind).
func ShermanGrimsrudFlowU[T Float](ela, dt, wind, cStack, cWind Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{ela, dt, wind, cStack, cWind})
	return shermanGrimsrudRun(v, d, nil, false)
}

// ShermanGrimsrudFlowPropagate is the slice form of ShermanGrimsrudFlowU with an optional correlation matrix.
func ShermanGrimsrudFlowPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return shermanGrimsrudRun(values, stdDev, correlation, true)
}
