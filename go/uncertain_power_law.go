package energybasic

import "math"

var (
	limFree   *Range
	limNonneg = &Range{Lo: 0, Hi: math.Inf(1)}
	limN      = &Range{Lo: 0, Hi: 1, LoOpen: true}
)

// rangeRun is the shared path of the power-law forms. The plain call runs first. A limit only gives
// the near_limit warning here, as in the Rust core; full also requires finite slopes for exact inputs.
func rangeRun[T Float](names []string, limits []*Range, plain func(v []T) (T, error), out func(x []float64) Output[T],
	values, std []T, corr [][]T, full bool) (Result[T], error) {
	n := len(names)
	if len(values) != n || len(std) != n {
		return Result[T]{}, &InvalidInputError{Name: "values", Reason: "need one value and one std_dev for each input"}
	}
	value, err := plain(values)
	if err != nil {
		return Result[T]{}, err
	}
	in := make([]Input[T], n)
	x := make([]float64, n)
	var warning *Warning
	for i := range in {
		in[i] = Input[T]{Name: names[i], Measured: Measured[T]{Value: values[i], StdDev: std[i]}}
		x[i] = float64(values[i])
	}
	// Validate the standard deviations and the correlation matrix before any warning, as the core does.
	if _, err := Propagate(in, corr, []Output[T]{{Value: value, Gradient: make([]T, n)}}); err != nil {
		return Result[T]{}, err
	}
	for i, lim := range limits {
		if lim != nil && warning == nil && std[i] > 0 && lim.leaves(x[i], float64(std[i])) {
			warning = nearLimit(names[i])
		}
	}
	o := out(x)
	o.Value = value
	res, err := Propagate(in, corr, []Output[T]{o})
	if err != nil {
		return Result[T]{}, err
	}
	r := res[0]
	if full && o.Gradient != nil {
		for i, g := range r.Gradient {
			if !isFinite(g) {
				return Result[T]{}, &UnavailableError{Reason: "input " + names[i] + " has no finite single derivative"}
			}
		}
	}
	if warning != nil {
		r.Warning = warning
	}
	return r, nil
}

func grad[T Float](g ...float64) Output[T] {
	o := make([]T, len(g))
	for i := range g {
		o[i] = T(g[i])
	}
	return Output[T]{Gradient: o}
}

func stackPressureRun[T Float](v, d []T, c [][]T, full bool) (Result[T], error) {
	return rangeRun([]string{"rho_out", "g", "height", "t_in", "t_out"},
		[]*Range{limPos, limPos, limFree, limPos, limPos},
		func(v []T) (T, error) { return StackPressure(v[0], v[1], v[2], v[3], v[4]) },
		func(x []float64) Output[T] {
			rho, g, h, ti, to := x[0], x[1], x[2], x[3], x[4]
			f := (ti - to) / ti
			return grad[T](g*h*f, rho*h*f, rho*g*f, rho*g*h*to/(ti*ti), -rho*g*h/ti)
		}, v, d, c, full)
}

func windPressureRun[T Float](v, d []T, c [][]T, full bool) (Result[T], error) {
	return rangeRun([]string{"rho", "cp", "speed"}, []*Range{limPos, limFree, limNonneg},
		func(v []T) (T, error) { return WindPressure(v[0], v[1], v[2]) },
		func(x []float64) Output[T] {
			return grad[T](0.5*x[1]*x[2]*x[2], 0.5*x[0]*x[2]*x[2], x[0]*x[1]*x[2])
		}, v, d, c, full)
}

func windSpeedPowerLawRun[T Float](v, d []T, c [][]T, full bool) (Result[T], error) {
	return rangeRun([]string{"speed_ref", "z_ref", "z", "alpha"}, []*Range{limNonneg, limPos, limPos, limNonneg},
		func(v []T) (T, error) { return WindSpeedPowerLaw(v[0], v[1], v[2], v[3]) },
		func(x []float64) Output[T] {
			sr, zr, z, a := x[0], x[1], x[2], x[3]
			p := math.Pow(z/zr, a)
			w := sr * p
			return grad[T](p, -w*a/zr, w*a/z, w*math.Log(z/zr))
		}, v, d, c, full)
}

func windSpeedLogLawRun[T Float](v, d []T, c [][]T, full bool) (Result[T], error) {
	names := []string{"speed_ref", "z_ref", "z", "z0"}
	lims := []*Range{limNonneg, nil, nil, nil}
	if len(v) == 4 {
		z0 := float64(v[3])
		lims[1] = &Range{Lo: z0, Hi: math.Inf(1), LoOpen: true}
		lims[2] = lims[1]
		lims[3] = &Range{Lo: 0, Hi: math.Min(float64(v[2]), float64(v[1])), LoOpen: true, HiOpen: true}
	}
	return rangeRun(names, lims,
		func(v []T) (T, error) { return WindSpeedLogLaw(v[0], v[1], v[2], v[3]) },
		func(x []float64) Output[T] {
			sr, zr, z, z0 := x[0], x[1], x[2], x[3]
			a := math.Log(z / z0)
			b := math.Log(zr / z0)
			w := sr * a / b
			return grad[T](a/b, -w/(b*zr), sr/(b*z), sr*(a-b)/(z0*b*b))
		}, v, d, c, full)
}

func windSpeedSiteRun[T Float](v, d []T, c [][]T, full bool) (Result[T], error) {
	return rangeRun([]string{"speed_met", "z_met", "alpha_met", "delta_met", "z", "alpha", "delta"},
		[]*Range{limNonneg, limPos, limNonneg, limPos, limPos, limNonneg, limPos},
		func(v []T) (T, error) { return WindSpeedSite(v[0], v[1], v[2], v[3], v[4], v[5], v[6]) },
		func(x []float64) Output[T] {
			sm, zm, am, dm, z, a, dl := x[0], x[1], x[2], x[3], x[4], x[5], x[6]
			p1 := math.Pow(dm/zm, am)
			p2 := math.Pow(z/dl, a)
			w := sm * p1 * p2
			return grad[T](p1*p2, -w*am/zm, w*math.Log(dm/zm), w*am/dm, w*a/z, w*math.Log(z/dl), -w*a/dl)
		}, v, d, c, full)
}

func windPressureAtHeightRun[T Float](v, d []T, c [][]T, full bool) (Result[T], error) {
	return rangeRun([]string{"rho", "cp", "speed_ref", "z_ref", "z", "alpha"},
		[]*Range{limPos, limFree, limNonneg, limPos, limPos, limNonneg},
		func(v []T) (T, error) { return WindPressureAtHeight(v[0], v[1], v[2], v[3], v[4], v[5]) },
		func(x []float64) Output[T] {
			rho, cp, sr, zr, z, a := x[0], x[1], x[2], x[3], x[4], x[5]
			p := math.Pow(z/zr, a)
			w := sr * p
			k := rho * cp * w
			return grad[T](0.5*cp*w*w, 0.5*rho*w*w, k*p, -k*w*a/zr, k*w*a/z, k*w*math.Log(z/zr))
		}, v, d, c, full)
}

func leakageAreaRun[T Float](v, d []T, c [][]T, full bool) (Result[T], error) {
	return rangeRun([]string{"c", "n", "dp_ref", "rho", "cd"},
		[]*Range{limNonneg, limN, limPos, limPos, limPos},
		func(v []T) (T, error) { return LeakageArea(v[0], v[1], v[2], v[3], v[4]) },
		func(x []float64) Output[T] {
			cc, n, dp, rho, cd := x[0], x[1], x[2], x[3], x[4]
			r := math.Sqrt(rho / (2 * dp))
			base := math.Pow(dp, n) * r / cd
			l := cc * base
			return grad[T](base, l*math.Log(dp), l*(n-0.5)/dp, l/(2*rho), -l/cd)
		}, v, d, c, full)
}

func powerLawFlowRun[T Float](v, d []T, c [][]T, full bool) (Result[T], error) {
	return rangeRun([]string{"c", "n", "dp"}, []*Range{limNonneg, limN, limFree},
		func(v []T) (T, error) { return PowerLawFlow(v[0], v[1], v[2]) },
		func(x []float64) Output[T] {
			cc, n, dp := x[0], x[1], x[2]
			mag := math.Abs(dp)
			sign := -1.0
			if dp > 0 {
				sign = 1
			}
			var g [3]float64
			switch {
			case mag > 0:
				p := math.Pow(mag, n)
				slope := 0.0
				if cc != 0 {
					slope = cc * n * math.Pow(mag, n-1)
				}
				g = [3]float64{sign * p, cc * sign * p * math.Log(mag), slope}
			case n < 1:
				if cc != 0 {
					g[2] = math.Inf(1)
				}
			default:
				g[2] = cc
			}
			// Both sides of dp = 0 have the same slope: a cusp or a line.
			gt := grad[T](g[:]...).Gradient
			return Output[T]{Seams: []Seam[T]{{Decider: []T{0, 0, 1}, Value: T(dp), Cusp: n < 1 && cc != 0}},
				Branch: func([]int) []T { return gt }}
		}, v, d, c, full)
}

func dpow(x, e float64) float64 {
	switch {
	case x > 0:
		return e * math.Pow(x, e-1)
	case e > 1:
		return 0
	case e >= 1:
		return 1
	}
	return math.Inf(1)
}

func times(a, b float64) float64 {
	if a == 0 || b == 0 {
		return 0
	}
	return a * b
}

// superposeParts returns the full gradient and the sum under the power with its gradient.
func superposeParts(x []float64) (g []float64, inner float64, innerGrad []float64) {
	qs, qw, n, b := x[0], x[1], x[2], x[3]
	inv := 1 / n
	h := 0.5 * inv
	a, w, c := math.Pow(qs, inv), math.Pow(qw, inv), math.Pow(qs*qw, h)
	inner = a + w + b*c
	mixStack, mixWind := 0.0, 0.0
	if qw != 0 {
		mixStack = times(dpow(qs*qw, h), qw)
	}
	if qs != 0 {
		mixWind = times(dpow(qs*qw, h), qs)
	}
	gStack := dpow(qs, inv) + times(b, mixStack)
	gWind := dpow(qw, inv) + times(b, mixWind)
	lnq := func(v float64) float64 {
		if v > 0 {
			return math.Log(v)
		}
		return 0
	}
	gInv := a*lnq(qs) + w*lnq(qw) + times(b, c)*0.5*(lnq(qs)+lnq(qw))
	gN := -gInv / (n * n)
	factor := math.Inf(1)
	out, explicit := 0.0, 0.0
	if inner > 0 {
		factor = n * math.Pow(inner, n-1)
		out = math.Pow(inner, n)
		explicit = out * math.Log(inner)
	} else if n >= 1 {
		factor = 1
	}
	g = []float64{times(factor, gStack), times(factor, gWind), explicit + times(factor, gN), times(factor, c)}
	return g, inner, []float64{gStack, gWind, gN, c}
}

func superposeFlowsRun[T Float](values, std []T, corr [][]T, full bool) (Result[T], error) {
	names := []string{"q_stack", "q_wind", "n", "b"}
	var inner float64
	var innerGrad []float64
	r, err := rangeRun(names, []*Range{limNonneg, limNonneg, limN, limFree},
		func(v []T) (T, error) { return SuperposeFlows(v[0], v[1], v[2], v[3]) },
		func(x []float64) Output[T] {
			var g []float64
			g, inner, innerGrad = superposeParts(x)
			return grad[T](g...)
		}, values, std, corr, full)
	if err != nil || r.Warning != nil {
		return r, err
	}
	u := make([]float64, 4)
	for i := range u {
		u[i] = float64(std[i])
	}
	l, err := factor(corr, 4)
	if err != nil {
		return Result[T]{}, err
	}
	// The sum under the power reaches zero (a negative sum is an error of the plain call).
	if spread := deviation(innerGrad, u, l); spread > 0 && inner <= 2*spread {
		r.Warning = nearLimit(names[widest(innerGrad, u)])
	}
	return r, nil
}

// StackPressureU propagates uncertainty through StackPressure (inputs rho_out, g, height, t_in, t_out).
func StackPressureU[T Float](rhoOut, g, height, tIn, tOut Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{rhoOut, g, height, tIn, tOut})
	return stackPressureRun(v, d, nil, false)
}

// StackPressurePropagate is the slice form of StackPressureU with an optional correlation matrix.
func StackPressurePropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return stackPressureRun(values, stdDev, correlation, true)
}

// WindPressureU propagates uncertainty through WindPressure (inputs rho, cp, speed).
func WindPressureU[T Float](rho, cp, speed Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{rho, cp, speed})
	return windPressureRun(v, d, nil, false)
}

// WindPressurePropagate is the slice form of WindPressureU with an optional correlation matrix.
func WindPressurePropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return windPressureRun(values, stdDev, correlation, true)
}

// WindSpeedPowerLawU propagates uncertainty through WindSpeedPowerLaw (inputs speed_ref, z_ref, z, alpha).
func WindSpeedPowerLawU[T Float](speedRef, zRef, z, alpha Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{speedRef, zRef, z, alpha})
	return windSpeedPowerLawRun(v, d, nil, false)
}

// WindSpeedPowerLawPropagate is the slice form of WindSpeedPowerLawU with an optional correlation matrix.
func WindSpeedPowerLawPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return windSpeedPowerLawRun(values, stdDev, correlation, true)
}

// WindSpeedLogLawU propagates uncertainty through WindSpeedLogLaw (inputs speed_ref, z_ref, z, z0).
func WindSpeedLogLawU[T Float](speedRef, zRef, z, z0 Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{speedRef, zRef, z, z0})
	return windSpeedLogLawRun(v, d, nil, false)
}

// WindSpeedLogLawPropagate is the slice form of WindSpeedLogLawU with an optional correlation matrix.
func WindSpeedLogLawPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return windSpeedLogLawRun(values, stdDev, correlation, true)
}

// WindSpeedSiteU propagates uncertainty through WindSpeedSite
// (inputs speed_met, z_met, alpha_met, delta_met, z, alpha, delta).
func WindSpeedSiteU[T Float](speedMet, zMet, alphaMet, deltaMet, z, alpha, delta Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{speedMet, zMet, alphaMet, deltaMet, z, alpha, delta})
	return windSpeedSiteRun(v, d, nil, false)
}

// WindSpeedSitePropagate is the slice form of WindSpeedSiteU with an optional correlation matrix.
func WindSpeedSitePropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return windSpeedSiteRun(values, stdDev, correlation, true)
}

// WindPressureAtHeightU propagates uncertainty through WindPressureAtHeight
// (inputs rho, cp, speed_ref, z_ref, z, alpha).
func WindPressureAtHeightU[T Float](rho, cp, speedRef, zRef, z, alpha Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{rho, cp, speedRef, zRef, z, alpha})
	return windPressureAtHeightRun(v, d, nil, false)
}

// WindPressureAtHeightPropagate is the slice form of WindPressureAtHeightU with an optional correlation matrix.
func WindPressureAtHeightPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return windPressureAtHeightRun(values, stdDev, correlation, true)
}

// PowerLawFlowU propagates uncertainty through PowerLawFlow (inputs c, n, dp).
func PowerLawFlowU[T Float](c, n, dp Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{c, n, dp})
	return powerLawFlowRun(v, d, nil, false)
}

// PowerLawFlowPropagate is the slice form of PowerLawFlowU with an optional correlation matrix.
func PowerLawFlowPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return powerLawFlowRun(values, stdDev, correlation, true)
}

// LeakageAreaU propagates uncertainty through LeakageArea (inputs c, n, dp_ref, rho, cd).
func LeakageAreaU[T Float](c, n, dpRef, rho, cd Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{c, n, dpRef, rho, cd})
	return leakageAreaRun(v, d, nil, false)
}

// LeakageAreaPropagate is the slice form of LeakageAreaU with an optional correlation matrix.
func LeakageAreaPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return leakageAreaRun(values, stdDev, correlation, true)
}

// SuperposeFlowsU propagates uncertainty through SuperposeFlows (inputs q_stack, q_wind, n, b).
func SuperposeFlowsU[T Float](qStack, qWind, n, b Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{qStack, qWind, n, b})
	return superposeFlowsRun(v, d, nil, false)
}

// SuperposeFlowsPropagate is the slice form of SuperposeFlowsU with an optional correlation matrix.
func SuperposeFlowsPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return superposeFlowsRun(values, stdDev, correlation, true)
}
