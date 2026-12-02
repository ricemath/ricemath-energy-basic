package energybasic

func binSlice[T Float](name string, values []T, r rule) error {
	if len(values) == 0 {
		return &InvalidInputError{Name: name, Reason: "must not be empty"}
	}
	for _, v := range values {
		if err := check(name, v, r); err != nil {
			return err
		}
	}
	return nil
}

func binInputs[T Float](temps, hours []T) error {
	if err := binSlice("bin_temps", temps, finiteRule); err != nil {
		return err
	}
	if err := binSlice("hours", hours, nonNegativeRule); err != nil {
		return err
	}
	if len(temps) != len(hours) {
		return &InvalidInputError{Name: "hours", Reason: "must match bin_temps length"}
	}
	return nil
}

func hourly[T Float](temps []T, base T, heating bool) (T, error) {
	if err := binSlice("temps", temps, finiteRule); err != nil {
		return 0, err
	}
	if err := check("base", base, finiteRule); err != nil {
		return 0, err
	}
	acc := T(0)
	for _, v := range temps {
		d := v - base
		if heating {
			d = base - v
		}
		if d > 0 {
			acc += d
		}
	}
	return finite(acc/24, "overflow")
}

// HddHourly returns sum(max(base-t,0))/24 in temperature-days for hourly samples.
// InvalidInputError names empty/nonfinite temps or nonfinite base; NoValueError means overflow.
func HddHourly[T Float](temps []T, base T) (T, error) { return hourly(temps, base, true) }

// CddHourly returns sum(max(t-base,0))/24 in temperature-days for hourly samples.
// InvalidInputError names empty/nonfinite temps or nonfinite base; NoValueError means overflow.
func CddHourly[T Float](temps []T, base T) (T, error) { return hourly(temps, base, false) }

func seriesDaily[T Float](kind DegreeDayKind, method DailyMethod) (func(T, T, T) (T, error), error) {
	if kind != DegreeDayKindHeating && kind != DegreeDayKindCooling {
		return nil, &InvalidInputError{Name: "kind", Reason: "must be heating or cooling"}
	}
	heating := kind == DegreeDayKindHeating
	switch method {
	case DailyMethodMean:
		if heating {
			return HddMean[T], nil
		}
		return CddMean[T], nil
	case DailyMethodMetOffice:
		if heating {
			return HddMetOffice[T], nil
		}
		return CddMetOffice[T], nil
	case DailyMethodSingleSine:
		if heating {
			return HddSingleSine[T], nil
		}
		return CddSingleSine[T], nil
	default:
		return nil, &InvalidInputError{Name: "method", Reason: "must be mean, met_office or single_sine"}
	}
}

// DegreeDaySum sums daily extrema estimates in temperature-days, left to right.
// InvalidInputError names empty days, invalid selectors or the first invalid daily input; NoValueError means overflow.
func DegreeDaySum[T Float](days [][2]T, base T, kind DegreeDayKind, method DailyMethod) (T, error) {
	if len(days) == 0 {
		return 0, &InvalidInputError{Name: "days", Reason: "must not be empty"}
	}
	f, err := seriesDaily[T](kind, method)
	if err != nil {
		return 0, err
	}
	acc := T(0)
	for _, d := range days {
		v, err := f(d[0], d[1], base)
		if err != nil {
			return 0, err
		}
		acc += v
	}
	return finite(acc, "overflow")
}

// TemperatureBins adds hourly counts for [lowest+j*width,lowest+(j+1)*width), clamping outliers to endpoint bins.
// InvalidInputError names invalid temps/lowest/width/hours; NoValueError means an interior edge overflows. Errors retain hours.
func TemperatureBins[T Float](temps []T, lowest, width T, hours []T) error {
	if err := binSlice("temps", temps, finiteRule); err != nil {
		return err
	}
	if err := check("lowest", lowest, finiteRule); err != nil {
		return err
	}
	if err := check("width", width, positiveRule); err != nil {
		return err
	}
	if err := binSlice("hours", hours, nonNegativeRule); err != nil {
		return err
	}
	j := T(1)
	for range hours[1:] {
		if _, err := finite(lowest+T(j*width), "overflow"); err != nil {
			return err
		}
		j++
	}
	j = 0
	for i := range hours {
		lower := lowest + T(j*width)
		j++
		upper := lowest + T(j*width)
		for _, v := range temps {
			if (i == 0 || v >= lower) && (i == len(hours)-1 || v < upper) {
				hours[i]++
			}
		}
	}
	return nil
}

// DegreeDaysFromBins returns sum(hours*max(base-t,0))/24 in temperature-days; cooling reverses the difference.
// InvalidInputError names invalid bin_temps/hours/base/kind; NoValueError means overflow.
func DegreeDaysFromBins[T Float](binTemps, hours []T, base T, kind DegreeDayKind) (T, error) {
	if err := binInputs(binTemps, hours); err != nil {
		return 0, err
	}
	if err := check("base", base, finiteRule); err != nil {
		return 0, err
	}
	if kind != DegreeDayKindHeating && kind != DegreeDayKindCooling {
		return 0, &InvalidInputError{Name: "kind", Reason: "must be heating or cooling"}
	}
	sum := T(0)
	for i, v := range binTemps {
		d := base - v
		if kind == DegreeDayKindCooling {
			d = v - base
		}
		if d > 0 {
			sum += T(hours[i] * d)
		}
	}
	return finite(sum/24, "overflow")
}

// BinEnergy returns sum(hours*ua*max(balance-t,0)/efficiency) in energy units consistent with hours and ua.
// InvalidInputError names invalid bin_temps/hours/ua/balance/efficiency; NoValueError means overflow.
func BinEnergy[T Float](binTemps, hours []T, ua, balance, efficiency T) (T, error) {
	if err := binInputs(binTemps, hours); err != nil {
		return 0, err
	}
	if err := check("ua", ua, nonNegativeRule); err != nil {
		return 0, err
	}
	if err := check("balance", balance, finiteRule); err != nil {
		return 0, err
	}
	if err := check("efficiency", efficiency, positiveRule); err != nil {
		return 0, err
	}
	sum := T(0)
	for i, v := range binTemps {
		if balance > v {
			sum += T(T(T(hours[i]*ua)*(balance-v)) / efficiency)
		}
	}
	return finite(sum, "overflow")
}
