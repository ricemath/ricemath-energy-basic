package energybasic

// BalancePoint returns tSet - gains/ua in the temperature unit of tSet.
// gains uses power, ua power/temperature. InvalidInputError names the first of
// t_set, gains (finite), ua (finite and positive); NoValueError means overflow.
func BalancePoint[T Float](tSet T, gains T, ua T) (T, error) {
	if err := check("t_set", tSet, finiteRule); err != nil {
		return 0, err
	}
	if err := check("gains", gains, finiteRule); err != nil {
		return 0, err
	}
	if err := check("ua", ua, positiveRule); err != nil {
		return 0, err
	}
	return finite(tSet-gains/ua, "balance-point temperature is not finite")
}

// DegreeDayEnergy returns 24*ua*degreeDays/efficiency, in power-hours (Wh for
// ua in W/K and kelvin days). InvalidInputError names the first of ua,
// degree_days (finite, nonnegative), efficiency (finite, positive).
// NoValueError means a nonfinite result; efficiency may exceed 1.
func DegreeDayEnergy[T Float](ua T, degreeDays T, efficiency T) (T, error) {
	if err := check("ua", ua, nonNegativeRule); err != nil {
		return 0, err
	}
	if err := check("degree_days", degreeDays, nonNegativeRule); err != nil {
		return 0, err
	}
	if err := check("efficiency", efficiency, positiveRule); err != nil {
		return 0, err
	}
	return finite(fromF64[T](24)*ua*degreeDays/efficiency, "degree-day energy is not finite")
}

// UaFromEnergy returns energy*efficiency/(24*degreeDays), in power/temperature
// for energy in power-hours. InvalidInputError names the first of energy (finite,
// nonnegative), degree_days, efficiency (finite, positive). NoValueError means a
// nonfinite result; efficiency is dimensionless and may exceed 1.
func UaFromEnergy[T Float](energy T, degreeDays T, efficiency T) (T, error) {
	if err := check("energy", energy, nonNegativeRule); err != nil {
		return 0, err
	}
	if err := check("degree_days", degreeDays, positiveRule); err != nil {
		return 0, err
	}
	if err := check("efficiency", efficiency, positiveRule); err != nil {
		return 0, err
	}
	return finite(energy*efficiency/(fromF64[T](24)*degreeDays), "heat loss coefficient is not finite")
}
