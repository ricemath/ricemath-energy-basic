package energybasic

// ShermanGrimsrudFlow returns ela*sqrt(cStack*abs(dt)+cWind*wind²), in the
// flow units of the caller's coefficients. InvalidInputError names the first
// invalid input: ela, wind and coefficients must be nonnegative, dt finite.
// NoValueError means a nonfinite result.
func ShermanGrimsrudFlow[T Float](ela, dt, wind, cStack, cWind T) (T, error) {
	for i, v := range []T{ela, dt, wind, cStack, cWind} {
		r := nonNegativeRule
		if i == 1 {
			r = finiteRule
		}
		if err := check([]string{"ela", "dt", "wind", "c_stack", "c_wind"}[i], v, r); err != nil {
			return 0, err
		}
	}
	return finite(ela*sqrt(T(cStack*abs(dt))+T(cWind*T(wind*wind))), "Sherman-Grimsrud flow is not finite")
}

// EnhancedFlow returns sqrt(qs²+qw²), qs=c*cStack*abs(dt)^n and
// qw=c*cWind*(shelter*wind)^(2*n), in the coefficients' flow units.
// InvalidInputError names the first invalid argument: c and wind/coefficients/
// shelter nonnegative, 0<n<=1, dt finite. NoValueError means a nonfinite result.
func EnhancedFlow[T Float](c, n, dt, wind, cStack, cWind, shelter T) (T, error) {
	if err := check("c", c, nonNegativeRule); err != nil {
		return 0, err
	}
	if err := check("n", n, positiveRule); err != nil {
		return 0, err
	}
	if n > 1 {
		return 0, &InvalidInputError{Name: "n", Reason: "must be greater than 0 and at most 1"}
	}
	for i, v := range []T{dt, wind, cStack, cWind, shelter} {
		r := nonNegativeRule
		if i == 0 {
			r = finiteRule
		}
		if err := check([]string{"dt", "wind", "c_stack", "c_wind", "shelter"}[i], v, r); err != nil {
			return 0, err
		}
	}
	qs := T(c*cStack) * powf(abs(dt), n)
	qw := T(c*cWind) * powf(shelter*wind, 2*n)
	return finite(sqrt(T(qs*qs)+T(qw*qw)), "enhanced flow is not finite")
}

// AirChangesPerHour returns 3600*flow/volume per hour, with flow in volume/second.
// InvalidInputError names flow (finite, nonnegative) or volume (finite, positive)
// in that order. NoValueError means a nonfinite result.
func AirChangesPerHour[T Float](flow, volume T) (T, error) {
	if err := check("flow", flow, nonNegativeRule); err != nil {
		return 0, err
	}
	if err := check("volume", volume, positiveRule); err != nil {
		return 0, err
	}
	return finite(T(3600*flow)/volume, "air changes per hour is not finite")
}

// AchFromDecay returns log1p((c0-c1)/(c1-cOut))/dt per unit of dt.
// InvalidInputError checks finite c0, c1, c_out, positive dt, then readings
// greater than c_out. NoValueError means a nonfinite result.
func AchFromDecay[T Float](c0, c1, cOut, dt T) (T, error) {
	for i, v := range []T{c0, c1, cOut, dt} {
		r := finiteRule
		if i == 3 {
			r = positiveRule
		}
		if err := check([]string{"c0", "c1", "c_out", "dt"}[i], v, r); err != nil {
			return 0, err
		}
	}
	if c0 <= cOut {
		return 0, &InvalidInputError{Name: "c0", Reason: "must be greater than c_out"}
	}
	if c1 <= cOut {
		return 0, &InvalidInputError{Name: "c1", Reason: "must be greater than c_out"}
	}
	return finite(ln1p((c0-c1)/(c1-cOut))/dt, "air change rate is not finite")
}

// AchFromDecaySeries returns minus the centered least-squares slope of
// ln(conc-cOut) against times, per time unit. InvalidInputError checks times
// length >=2, matching conc length, finite times/conc/c_out, conc>c_out,
// then time spread. NoValueError means a nonfinite result.
func AchFromDecaySeries[T Float](times, conc []T, cOut T) (T, error) {
	if err := checkPair(times, conc, 2, "times", "conc", "needs at least 2 points", finiteRule); err != nil {
		return 0, err
	}
	if err := check("c_out", cOut, finiteRule); err != nil {
		return 0, err
	}
	for _, c := range conc {
		if c <= cOut {
			return 0, &InvalidInputError{Name: "conc", Reason: "must be greater than c_out"}
		}
	}
	var count, sumTime, sumLn T
	for i, t := range times {
		count++
		sumTime += t
		sumLn += ln(conc[i] - cOut)
	}
	meanTime, meanLn := sumTime/count, sumLn/count
	var sumSq, sumProd T
	for i, t := range times {
		dev := t - meanTime
		sumSq += T(dev * dev)
		sumProd += T(dev * (ln(conc[i]-cOut) - meanLn))
	}
	if sumSq <= 0 {
		return 0, &InvalidInputError{Name: "times", Reason: "must not all be equal"}
	}
	return finite(-(sumProd / sumSq), "air change rate is not finite")
}

// AchFromConstantInjection returns rate/((conc-cOut)*volume), per time unit
// of rate, with matching concentration and volume units. InvalidInputError
// checks positive rate, finite conc/c_out, positive volume, then conc>c_out.
// NoValueError means a nonfinite result.
func AchFromConstantInjection[T Float](rate, conc, cOut, volume T) (T, error) {
	for i, v := range []T{rate, conc, cOut, volume} {
		r := finiteRule
		if i == 0 || i == 3 {
			r = positiveRule
		}
		if err := check([]string{"rate", "conc", "c_out", "volume"}[i], v, r); err != nil {
			return 0, err
		}
	}
	if conc <= cOut {
		return 0, &InvalidInputError{Name: "conc", Reason: "must be greater than c_out"}
	}
	return finite(rate/((conc-cOut)*volume), "air change rate is not finite")
}
