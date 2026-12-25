package energybasic

// HddSingleTriangleU propagates uncertainty through HddSingleTriangle (inputs t_min, t_max, base).
func HddSingleTriangleU[T Float](tMin, tMax, base Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{tMin, tMax, base})
	return dailyRun(0, v, d, nil, false)
}

// HddSingleTrianglePropagate is the slice form of HddSingleTriangleU with an optional correlation matrix.
func HddSingleTrianglePropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return dailyRun(0, values, stdDev, correlation, true)
}

// HddMetOfficeU propagates uncertainty through HddMetOffice (inputs t_min, t_max, base).
func HddMetOfficeU[T Float](tMin, tMax, base Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{tMin, tMax, base})
	return dailyRun(6, v, d, nil, false)
}

// HddMetOfficePropagate is the slice form of HddMetOfficeU with an optional correlation matrix.
func HddMetOfficePropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return dailyRun(6, values, stdDev, correlation, true)
}

// HddSingleSineU propagates uncertainty through HddSingleSine (inputs t_min, t_max, base).
func HddSingleSineU[T Float](tMin, tMax, base Measured[T]) (Result[T], error) {
	v, d := split([]Measured[T]{tMin, tMax, base})
	return sineRun(0, false, v, d, nil, false)
}

// HddSingleSinePropagate is the slice form of HddSingleSineU with an optional correlation matrix.
func HddSingleSinePropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return sineRun(0, false, values, stdDev, correlation, true)
}
