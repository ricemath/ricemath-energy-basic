package energybasic

func checkOrderedInputs[T Float](names []string, values []T, rules []rule) error {
	for i, v := range values {
		if err := check(names[i], v, rules[i]); err != nil {
			return err
		}
	}
	return nil
}

// ShermanGrimsrudFlow returns ela*sqrt(cStack*abs(dt)+cWind*wind²), in the flow units of the caller's coefficients. InvalidInputError names the first invalid input: ela, wind and coefficients must be nonnegative, dt finite. NoValueError means a nonfinite result.
func ShermanGrimsrudFlow[T Float](ela, dt, wind, cStack, cWind T) (T, error) {
	if err := checkOrderedInputs([]string{"ela", "dt", "wind", "c_stack", "c_wind"}, []T{ela, dt, wind, cStack, cWind}, []rule{nonNegativeRule, finiteRule, nonNegativeRule, nonNegativeRule, nonNegativeRule}); err != nil {
		return 0, err
	}
	return finite(ela*sqrt(T(cStack*abs(dt))+T(cWind*T(wind*wind))), "Sherman-Grimsrud flow is not finite")
}

// EnhancedFlow returns sqrt(qs²+qw²), qs=c*cStack*abs(dt)^n and qw=c*cWind*(shelter*wind)^(2*n), in the coefficients' flow units. InvalidInputError names the first invalid argument: c and wind/coefficients/ shelter nonnegative, 0<n<=1, dt finite. NoValueError means a nonfinite result.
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
	if err := checkOrderedInputs([]string{"dt", "wind", "c_stack", "c_wind", "shelter"}, []T{dt, wind, cStack, cWind, shelter}, []rule{finiteRule, nonNegativeRule, nonNegativeRule, nonNegativeRule, nonNegativeRule}); err != nil {
		return 0, err
	}
	qs := T(c*cStack) * powf(abs(dt), n)
	qw := T(c*cWind) * powf(shelter*wind, 2*n)
	return finite(sqrt(T(qs*qs)+T(qw*qw)), "enhanced flow is not finite")
}

// AirChangesPerHour returns 3600*flow/volume per hour, with flow in volume/second. InvalidInputError names flow (finite, nonnegative) or volume (finite, positive) in that order. NoValueError means a nonfinite result.
func AirChangesPerHour[T Float](flow, volume T) (T, error) {
	if err := check("flow", flow, nonNegativeRule); err != nil {
		return 0, err
	}
	if err := check("volume", volume, positiveRule); err != nil {
		return 0, err
	}
	return finite(T(3600*flow)/volume, "air changes per hour is not finite")
}

// AchFromDecay returns log1p((c0-c1)/(c1-cOut))/dt per unit of dt. InvalidInputError checks finite c0, c1, c_out, positive dt, then readings greater than c_out. NoValueError means a nonfinite result.
func AchFromDecay[T Float](c0, c1, cOut, dt T) (T, error) {
	if err := checkOrderedInputs([]string{"c0", "c1", "c_out", "dt"}, []T{c0, c1, cOut, dt}, []rule{finiteRule, finiteRule, finiteRule, positiveRule}); err != nil {
		return 0, err
	}
	if c0 <= cOut {
		return 0, &InvalidInputError{Name: "c0", Reason: "must be greater than c_out"}
	}
	if c1 <= cOut {
		return 0, &InvalidInputError{Name: "c1", Reason: "must be greater than c_out"}
	}
	return finite(ln1p((c0-c1)/(c1-cOut))/dt, "air change rate is not finite")
}

// AchFromDecaySeries returns minus the centered least-squares slope of ln(conc-cOut) against times, per time unit. InvalidInputError checks times length >=2, matching conc length, finite times/conc/c_out, conc>c_out, then time spread. NoValueError means a nonfinite result.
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
	v := centered(len(times), func(i int) (T, T) { return times[i], ln(conc[i] - cOut) })
	if v[2] == -1 {
		return 0, &InvalidInputError{Name: "times", Reason: "must not all be equal"}
	}
	return finite(-v[1], "air change rate is not finite")
}

// AchFromConstantInjection returns rate/((conc-cOut)*volume), per time unit of rate, with matching concentration and volume units. InvalidInputError checks positive rate, finite conc/c_out, positive volume, then conc>c_out. NoValueError means a nonfinite result.
func AchFromConstantInjection[T Float](rate, conc, cOut, volume T) (T, error) {
	if err := checkOrderedInputs([]string{"rate", "conc", "c_out", "volume"}, []T{rate, conc, cOut, volume}, []rule{positiveRule, finiteRule, finiteRule, positiveRule}); err != nil {
		return 0, err
	}
	if conc <= cOut {
		return 0, &InvalidInputError{Name: "conc", Reason: "must be greater than c_out"}
	}
	return finite(rate/((conc-cOut)*volume), "air change rate is not finite")
}
