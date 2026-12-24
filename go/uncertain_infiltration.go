package energybasic

import "math"

// concentrationWarning reports near_limit when two standard deviations of the concentration difference
// reach zero. inputs lists the concentration indexes and names; cOut is input 2.
func concentrationWarning(inputs []int, names []string) func(x, u []float64, l [][]float64) *Warning {
	return func(x, u []float64, l [][]float64) *Warning {
		var w *Warning
		for k, i := range inputs {
			delta := make([]float64, len(u))
			delta[i], delta[2] = 1, -1
			if d := deviation(delta, u, l); d > 0 && x[i]-x[2] <= 2*d {
				w = nearLimit(names[k])
			}
		}
		return w
	}
}

func airChangesSpec[T Float]() spec[T] {
	return spec[T]{
		[]string{"flow", "volume"},
		[]int{1, 1},
		nil,
		func(v []T) (T, error) { return AirChangesPerHour(v[0], v[1]) },
		func(x []float64) []float64 { return []float64{3600 / x[1], -(3600 * x[0] / x[1]) / x[1]} },
	}
}

func achDecaySpec[T Float]() warnSpec[T] {
	return warnSpec[T]{spec[T]{
		[]string{"c0", "c1", "c_out", "dt"},
		nil,
		[]*Range{nil, nil, nil, limPos},
		func(v []T) (T, error) { return AchFromDecay(v[0], v[1], v[2], v[3]) },
		func(x []float64) []float64 {
			a, b, c, d := x[0], x[1], x[2], x[3]
			value := math.Log1p((a-b)/(b-c)) / d
			return []float64{1 / ((a - c) * d), -1 / ((b - c) * d), (1/(b-c) - 1/(a-c)) / d, -value / d}
		},
	}, concentrationWarning([]int{0, 1}, []string{"c0", "c1"})}
}

func achInjectionSpec[T Float]() warnSpec[T] {
	return warnSpec[T]{spec[T]{
		[]string{"rate", "conc", "c_out", "volume"},
		[]int{1, 0, 0, 1},
		nil,
		func(v []T) (T, error) { return AchFromConstantInjection(v[0], v[1], v[2], v[3]) },
		func(x []float64) []float64 {
			a, b, c, d := x[0], x[1], x[2], x[3]
			value := a / ((b - c) * d)
			return []float64{1 / ((b - c) * d), -value / (b - c), value / (b - c), -value / d}
		},
	}, concentrationWarning([]int{1}, []string{"conc"})}
}

// AirChangesPerHourU propagates the standard deviations of flow and volume through AirChangesPerHour.
func AirChangesPerHourU[T Float](flow, volume Measured[T]) (Result[T], error) {
	return airChangesSpec[T]().U(flow, volume)
}

// AirChangesPerHourPropagate propagates values, std_dev and an optional correlation matrix (flow, volume).
func AirChangesPerHourPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return airChangesSpec[T]().Propagate(values, stdDev, correlation)
}

// AchFromDecayU propagates the standard deviations of c0, c1, cOut and dt through AchFromDecay.
func AchFromDecayU[T Float](c0, c1, cOut, dt Measured[T]) (Result[T], error) {
	return achDecaySpec[T]().U(c0, c1, cOut, dt)
}

// AchFromDecayPropagate propagates values, std_dev and an optional correlation matrix (c0, c1, c_out, dt).
func AchFromDecayPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return achDecaySpec[T]().Propagate(values, stdDev, correlation)
}

// AchFromConstantInjectionU propagates the standard deviations of rate, conc, cOut and volume through
// AchFromConstantInjection.
func AchFromConstantInjectionU[T Float](rate, conc, cOut, volume Measured[T]) (Result[T], error) {
	return achInjectionSpec[T]().U(rate, conc, cOut, volume)
}

// AchFromConstantInjectionPropagate propagates values, std_dev and an optional correlation matrix
// (rate, conc, c_out, volume).
func AchFromConstantInjectionPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return achInjectionSpec[T]().Propagate(values, stdDev, correlation)
}
