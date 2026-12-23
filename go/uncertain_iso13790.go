package energybasic

import "math"

func iso13790GainSplitRun[T Float](values, std []T, corr [][]T) ([3]Result[T], error) {
	names := []string{"phi_int", "phi_sol", "air_fraction", "a_m", "a_t", "h_w", "h_surface"}
	if len(values) != 7 || len(std) != 7 {
		return [3]Result[T]{}, &InvalidInputError{Name: "values", Reason: "need one value and one std_dev for each input"}
	}
	split, err := Iso13790GainSplit(values[0], values[1], values[2], values[3], values[4], values[5], values[6])
	if err != nil {
		return [3]Result[T]{}, err
	}
	x := make([]float64, 7)
	for i, v := range values {
		x[i] = float64(v)
	}
	pi, ps, af, am, at, hw, hs := x[0], x[1], x[2], x[3], x[4], x[5], x[6]
	rest := (1-af)*pi + ps
	dRest := []float64{1 - af, 1, -pi, 0, 0, 0, 0}
	mp := am / at
	dMp := []float64{0, 0, 0, 1 / at, -am / (at * at), 0, 0}
	sp := 1 - mp - hw/(hs*at)
	dSp := []float64{0, 0, 0, -1 / at, am/(at*at) + hw/(hs*at*at), -1 / (hs * at), hw / (hs * hs * at)}
	air := []float64{0, 0, pi, 0, 0, 0, 0}
	air[0], air[2] = af, pi
	surface := make([]float64, 7)
	mass := make([]float64, 7)
	for i := range surface {
		surface[i] = dSp[i]*rest + sp*dRest[i]
		mass[i] = dMp[i]*rest + mp*dRest[i]
	}
	inf := math.Inf(1)
	limits := []*Range{nil, nil, {Lo: 0, Hi: 1}, {Lo: 0, Hi: at, LoOpen: true}, {Lo: am, Hi: inf}, {Lo: 0, Hi: inf}, {Lo: 0, Hi: inf, LoOpen: true}}
	in := make([]Input[T], 7)
	for i := range in {
		in[i] = Input[T]{Name: names[i], Measured: Measured[T]{Value: values[i], StdDev: std[i]}, Range: limits[i]}
	}
	conv := func(g []float64) []T {
		o := make([]T, len(g))
		for i := range g {
			o[i] = T(g[i])
		}
		return o
	}
	res, err := Propagate(in, corr, []Output[T]{
		{Value: split[0], Gradient: conv(air)},
		{Value: split[1], Gradient: conv(surface)},
		{Value: split[2], Gradient: conv(mass)},
	})
	if err != nil {
		return [3]Result[T]{}, err
	}
	return [3]Result[T](res), nil
}

// Iso13790GainSplitU propagates the standard deviations of the inputs through Iso13790GainSplit and
// returns the air, surface and mass results. The standard deviation of each input has its unit.
func Iso13790GainSplitU[T Float](phiInt, phiSol, airFraction, aM, aT, hW, hSurface Measured[T]) ([3]Result[T], error) {
	v, d := split([]Measured[T]{phiInt, phiSol, airFraction, aM, aT, hW, hSurface})
	return iso13790GainSplitRun(v, d, nil)
}

// Iso13790GainSplitPropagate propagates values, std_dev and an optional correlation matrix
// (phi_int, phi_sol, air_fraction, a_m, a_t, h_w, h_surface) and returns the air, surface and mass results.
func Iso13790GainSplitPropagate[T Float](values, stdDev []T, correlation [][]T) ([3]Result[T], error) {
	return iso13790GainSplitRun(values, stdDev, correlation)
}
