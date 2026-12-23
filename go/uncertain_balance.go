package energybasic

func balanceSpec[T Float](kind int) spec[T] {
	switch kind {
	case 0:
		return spec[T]{
			[]string{"t_set", "gains", "ua"},
			[]int{0, 0, 1},
			nil,
			func(v []T) (T, error) { return BalancePoint(v[0], v[1], v[2]) },
			func(x []float64) []float64 { return []float64{1, -1 / x[2], (x[1] / x[2]) / x[2]} },
		}
	case 1:
		return spec[T]{
			[]string{"ua", "degree_days", "efficiency"},
			[]int{1, 1, 1},
			nil,
			func(v []T) (T, error) { return DegreeDayEnergy(v[0], v[1], v[2]) },
			func(x []float64) []float64 {
				return []float64{24 * x[1] / x[2], 24 * x[0] / x[2], -(24 * x[0] * x[1] / x[2]) / x[2]}
			},
		}
	}
	return spec[T]{
		[]string{"energy", "degree_days", "efficiency"},
		[]int{1, 1, 1},
		nil,
		func(v []T) (T, error) { return UaFromEnergy(v[0], v[1], v[2]) },
		func(x []float64) []float64 {
			return []float64{x[2] / (24 * x[1]), -(x[0] * x[2] / (24 * x[1])) / x[1], x[0] / (24 * x[1])}
		},
	}
}

// BalancePointU propagates the standard deviations of tSet, gains and ua through BalancePoint.
func BalancePointU[T Float](tSet, gains, ua Measured[T]) (Result[T], error) {
	return balanceSpec[T](0).U(tSet, gains, ua)
}

// BalancePointPropagate propagates values, std_dev and an optional correlation matrix (t_set, gains, ua).
func BalancePointPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return balanceSpec[T](0).Propagate(values, stdDev, correlation)
}

// DegreeDayEnergyU propagates the standard deviations of ua, degreeDays and efficiency through DegreeDayEnergy.
func DegreeDayEnergyU[T Float](ua, degreeDays, efficiency Measured[T]) (Result[T], error) {
	return balanceSpec[T](1).U(ua, degreeDays, efficiency)
}

// DegreeDayEnergyPropagate propagates values, std_dev and an optional correlation matrix (ua, degree_days, efficiency).
func DegreeDayEnergyPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return balanceSpec[T](1).Propagate(values, stdDev, correlation)
}

// UaFromEnergyU propagates the standard deviations of energy, degreeDays and efficiency through UaFromEnergy.
func UaFromEnergyU[T Float](energy, degreeDays, efficiency Measured[T]) (Result[T], error) {
	return balanceSpec[T](2).U(energy, degreeDays, efficiency)
}

// UaFromEnergyPropagate propagates values, std_dev and an optional correlation matrix (energy, degree_days, efficiency).
func UaFromEnergyPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return balanceSpec[T](2).Propagate(values, stdDev, correlation)
}
