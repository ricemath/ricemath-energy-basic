package energybasic

func meanOf[T Float](lo, hi, base T) (T, error) {
	if err := checkDay(lo, hi); err != nil {
		return 0, err
	}
	if err := check("base", base, finiteRule); err != nil {
		return 0, err
	}
	return T(.5*lo) + T(.5*hi), nil
}

func positivePart[T Float](v T) T {
	if v > 0 {
		return v
	}
	return 0
}
func triangle[T Float](lo, hi, b T) T {
	if b <= lo {
		return T(.5*lo) + T(.5*hi) - b
	}
	if b >= hi {
		return 0
	}
	h := hi - b
	return T(h*h) / (2 * (hi - lo))
}

func doubleTriangle[T Float](lo, hi, next, b T, heating bool) (T, error) {
	if err := checkDay(lo, hi); err != nil {
		return 0, err
	}
	if err := check("t_min_next", next, finiteRule); err != nil {
		return 0, err
	}
	if next > hi {
		return 0, &InvalidInputError{Name: "t_min_next", Reason: "must be at most t_max"}
	}
	if err := check("base", b, finiteRule); err != nil {
		return 0, err
	}
	if heating {
		return finite(T(.5*triangle(-hi, -lo, -b))+T(.5*triangle(-hi, -next, -b)), "overflow")
	}
	return finite(T(.5*triangle(lo, hi, b))+T(.5*triangle(next, hi, b)), "overflow")
}

// HddDoubleTriangle averages two heating triangles in temperature-days in one consistent unit.
// InvalidInputError names the first invalid minimum, maximum, next minimum or base; NoValueError means overflow.
func HddDoubleTriangle[T Float](tMin T, tMax T, tMinNext T, base T) (T, error) {
	return doubleTriangle(tMin, tMax, tMinNext, base, true)
}

// CddDoubleTriangle averages two cooling triangles in temperature-days in one consistent unit.
// InvalidInputError names the first invalid minimum, maximum, next minimum or base; NoValueError means overflow.
func CddDoubleTriangle[T Float](tMin T, tMax T, tMinNext T, base T) (T, error) {
	return doubleTriangle(tMin, tMax, tMinNext, base, false)
}

// HddSingleTriangle returns (base-tMin)^2/(2*(tMax-tMin)) inside the day, otherwise the heating mean, in temperature-days.
// InvalidInputError names the first nonfinite t_min, t_max, base or inverted t_max; NoValueError means overflow.
func HddSingleTriangle[T Float](tMin T, tMax T, base T) (T, error) {
	if _, err := meanOf(tMin, tMax, base); err != nil {
		return 0, err
	}
	return finite(triangle(-tMax, -tMin, -base), "overflow")
}

// CddSingleTriangle returns (tMax-base)^2/(2*(tMax-tMin)) inside the day, otherwise the cooling mean, in temperature-days.
// InvalidInputError names the first nonfinite t_min, t_max, base or inverted t_max; NoValueError means overflow.
func CddSingleTriangle[T Float](tMin T, tMax T, base T) (T, error) {
	if _, err := meanOf(tMin, tMax, base); err != nil {
		return 0, err
	}
	return finite(triangle(tMin, tMax, base), "overflow")
}

// HddMean returns max(base-mean,0) in temperature-days, using one temperature unit.
// InvalidInputError names the first nonfinite t_min, t_max, base or inverted t_max; NoValueError means overflow.
func HddMean[T Float](tMin T, tMax T, base T) (T, error) {
	m, err := meanOf(tMin, tMax, base)
	if err != nil {
		return 0, err
	}
	return finite(max(base-m, 0), "overflow")
}

// CddMean returns max(mean-base,0) in temperature-days, using one temperature unit.
// InvalidInputError names the first nonfinite t_min, t_max, base or inverted t_max; NoValueError means overflow.
func CddMean[T Float](tMin T, tMax T, base T) (T, error) {
	m, err := meanOf(tMin, tMax, base)
	if err != nil {
		return 0, err
	}
	return finite(max(m-base, 0), "overflow")
}

// HddMetOffice returns base-mean, (base-tMin)/2-(tMax-base)/4, (base-tMin)/4 or zero, in temperature-days.
// InvalidInputError names the first nonfinite t_min, t_max, base or inverted t_max; NoValueError means overflow.
func HddMetOffice[T Float](tMin T, tMax T, base T) (T, error) {
	m, err := meanOf(tMin, tMax, base)
	if err != nil {
		return 0, err
	}
	var v T
	switch {
	case tMax <= base:
		v = base - m
	case m <= base:
		v = T(.5*(base-tMin)) - T(.25*(tMax-base))
	case tMin < base:
		v = .25 * (base - tMin)
	}
	return finite(v, "overflow")
}

// CddMetOffice returns mean-base, (tMax-base)/2-(base-tMin)/4, (tMax-base)/4 or zero, in temperature-days.
// InvalidInputError names the first nonfinite t_min, t_max, base or inverted t_max; NoValueError means overflow.
func CddMetOffice[T Float](tMin T, tMax T, base T) (T, error) {
	m, err := meanOf(tMin, tMax, base)
	if err != nil {
		return 0, err
	}
	var v T
	switch {
	case tMin >= base:
		v = m - base
	case m >= base:
		v = T(.5*(tMax-base)) - T(.25*(base-tMin))
	case tMax > base:
		v = .25 * (tMax - base)
	}
	return finite(v, "overflow")
}
