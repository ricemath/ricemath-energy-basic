package energybasic

import "math"

// sineAngle evaluates asin through atan2 with a factored cosine to retain endpoint accuracy.
func sineAngle[T Float](s T) T {
	x := float64(s)
	return T(math.Atan2(x, math.Sqrt((1-x)*(1+x))))
}

func sineArea[T Float](lo, hi, base T, heating bool) T {
	mean, amp := T(.5*lo)+T(.5*hi), T(.5*hi)-T(.5*lo)
	if heating {
		if base >= hi {
			return base - mean
		}
		if base <= lo {
			return 0
		}
	} else {
		if base <= lo {
			return mean - base
		}
		if base >= hi {
			return 0
		}
	}
	s := (base - mean) / amp
	th := sineAngle(s)
	cs := sqrt(T(1-s) * T(1+s))
	pi := T(math.Pi)
	halfPi := pi * .5
	if heating {
		return (T((base-mean)*(halfPi+th)) + T(amp*cs)) / pi
	}
	return (T((mean-base)*(halfPi-th)) + T(amp*cs)) / pi
}

func checkSine[T Float](lo, hi, next, base T, double bool) error {
	if err := checkDay(lo, hi); err != nil {
		return err
	}
	if double {
		if err := check("t_min_next", next, finiteRule); err != nil {
			return err
		}
		if next > hi {
			return &InvalidInputError{Name: "t_min_next", Reason: "must be at most t_max"}
		}
	}
	return check("base", base, finiteRule)
}

func singleSine[T Float](lo, hi, base T, heating bool) (T, error) {
	if err := checkSine(lo, hi, lo, base, false); err != nil {
		return 0, err
	}
	return finite(sineArea(lo, hi, base, heating), "overflow")
}

func doubleSine[T Float](lo, hi, next, base T, heating bool) (T, error) {
	if err := checkSine(lo, hi, next, base, true); err != nil {
		return 0, err
	}
	return finite(T(.5*sineArea(lo, hi, base, heating))+T(.5*sineArea(next, hi, base, heating)), "overflow")
}

// HddSingleSine integrates max(base-mean-amp*sin(theta),0) over one period, in temperature-days.
// InvalidInputError names invalid t_min/t_max/base; NoValueError means overflow.
func HddSingleSine[T Float](tMin, tMax, base T) (T, error) { return singleSine(tMin, tMax, base, true) }

// CddSingleSine integrates max(mean+amp*sin(theta)-base,0) over one period, in temperature-days.
// InvalidInputError names invalid t_min/t_max/base; NoValueError means overflow.
func CddSingleSine[T Float](tMin, tMax, base T) (T, error) {
	return singleSine(tMin, tMax, base, false)
}

// HddDoubleSine averages heating sine areas for the two minima, in temperature-days.
// InvalidInputError names invalid t_min/t_max/t_min_next/base; NoValueError means overflow.
func HddDoubleSine[T Float](tMin, tMax, tMinNext, base T) (T, error) {
	return doubleSine(tMin, tMax, tMinNext, base, true)
}

// CddDoubleSine averages cooling sine areas for the two minima, in temperature-days.
// InvalidInputError names invalid t_min/t_max/t_min_next/base; NoValueError means overflow.
func CddDoubleSine[T Float](tMin, tMax, tMinNext, base T) (T, error) {
	return doubleSine(tMin, tMax, tMinNext, base, false)
}

func sineCutoff[T Float](lo, hi, base, upper T, vertical bool) T {
	horizontal := sineArea(lo, hi, base, false) - sineArea(lo, hi, upper, false)
	if !vertical || upper >= hi {
		return horizontal
	}
	fraction := T(1)
	if upper >= lo {
		mean, amp := T(.5*lo)+T(.5*hi), T(.5*hi)-T(.5*lo)
		pi := T(math.Pi)
		fraction = (T(pi*.5) - sineAngle((upper-mean)/amp)) / pi
	}
	return horizontal - T((upper-base)*fraction)
}

func cutoffSine[T Float](lo, hi, next, base, upper T, double, vertical bool) (T, error) {
	if err := checkSine(lo, hi, next, base, double); err != nil {
		return 0, err
	}
	if err := check("upper", upper, finiteRule); err != nil {
		return 0, err
	}
	if upper <= base {
		return 0, &InvalidInputError{Name: "upper", Reason: "must be greater than base"}
	}
	if double {
		return finite(T(.5*sineCutoff(lo, hi, base, upper, vertical))+T(.5*sineCutoff(next, hi, base, upper, vertical)), "overflow")
	}
	return finite(sineCutoff(lo, hi, base, upper, vertical), "overflow")
}

// CddSingleSineHorizontal returns cdd(base)-cdd(upper), in temperature-days.
// InvalidInputError names invalid t_min/t_max/base/upper (upper must exceed base); NoValueError means overflow.
func CddSingleSineHorizontal[T Float](tMin, tMax, base, upper T) (T, error) {
	return cutoffSine(tMin, tMax, tMin, base, upper, false, false)
}

// CddSingleSineVertical subtracts (upper-base) times the fraction above upper from horizontal cooling, in temperature-days.
// InvalidInputError names invalid t_min/t_max/base/upper; NoValueError means overflow.
func CddSingleSineVertical[T Float](tMin, tMax, base, upper T) (T, error) {
	return cutoffSine(tMin, tMax, tMin, base, upper, false, true)
}

// CddDoubleSineHorizontal averages two horizontal cutoff sine areas, in temperature-days.
// InvalidInputError names invalid t_min/t_max/t_min_next/base/upper; NoValueError means overflow.
func CddDoubleSineHorizontal[T Float](tMin, tMax, tMinNext, base, upper T) (T, error) {
	return cutoffSine(tMin, tMax, tMinNext, base, upper, true, false)
}

// CddDoubleSineVertical averages two vertical cutoff sine areas, in temperature-days.
// InvalidInputError names invalid t_min/t_max/t_min_next/base/upper; NoValueError means overflow.
func CddDoubleSineVertical[T Float](tMin, tMax, tMinNext, base, upper T) (T, error) {
	return cutoffSine(tMin, tMax, tMinNext, base, upper, true, true)
}
