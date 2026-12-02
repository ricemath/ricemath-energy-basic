package energybasic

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

// daily validates in argument order, then evaluates mean, Met Office or triangle.
func daily[T Float](lo, hi, b T, method int, heating bool) (T, error) {
	if err := checkDay(lo, hi); err != nil {
		return 0, err
	}
	if err := check("base", b, finiteRule); err != nil {
		return 0, err
	}
	if heating {
		lo, hi, b = -hi, -lo, -b
	}
	m, v := T(.5*lo)+T(.5*hi), T(0)
	switch method {
	case 0:
		v = positivePart(m - b)
	case 1:
		switch {
		case lo >= b:
			v = m - b
		case m >= b:
			v = T(.5*(hi-b)) - T(.25*(b-lo))
		case hi > b:
			v = .25 * (hi - b)
		}
	case 2:
		v = triangle(lo, hi, b)
	}
	return finite(v, "overflow")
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

// HddDoubleTriangle averages two heating triangle areas in temperature-days; InvalidInputError names invalid t_min/t_max/t_min_next/base, NoValueError means overflow.
func HddDoubleTriangle[T Float](tMin, tMax, tMinNext, base T) (T, error) {
	return doubleTriangle(tMin, tMax, tMinNext, base, true)
}

// CddDoubleTriangle averages two cooling triangle areas in temperature-days; InvalidInputError names invalid t_min/t_max/t_min_next/base, NoValueError means overflow.
func CddDoubleTriangle[T Float](tMin, tMax, tMinNext, base T) (T, error) {
	return doubleTriangle(tMin, tMax, tMinNext, base, false)
}

// HddSingleTriangle returns (base-tMin)^2/(2*(tMax-tMin)) inside the day, otherwise the heating mean, in temperature-days; InvalidInputError names invalid t_min/t_max/base, NoValueError means overflow.
func HddSingleTriangle[T Float](tMin, tMax, base T) (T, error) {
	return daily(tMin, tMax, base, 2, true)
}

// CddSingleTriangle returns (tMax-base)^2/(2*(tMax-tMin)) inside the day, otherwise the cooling mean, in temperature-days; InvalidInputError names invalid t_min/t_max/base, NoValueError means overflow.
func CddSingleTriangle[T Float](tMin, tMax, base T) (T, error) {
	return daily(tMin, tMax, base, 2, false)
}

// HddMean returns max(base-mean,0) in temperature-days; InvalidInputError names invalid t_min/t_max/base, NoValueError means overflow.
func HddMean[T Float](tMin, tMax, base T) (T, error) { return daily(tMin, tMax, base, 0, true) }

// CddMean returns max(mean-base,0) in temperature-days; InvalidInputError names invalid t_min/t_max/base, NoValueError means overflow.
func CddMean[T Float](tMin, tMax, base T) (T, error) { return daily(tMin, tMax, base, 0, false) }

// HddMetOffice returns base-mean, (base-tMin)/2-(tMax-base)/4, (base-tMin)/4 or zero in temperature-days; InvalidInputError names invalid t_min/t_max/base, NoValueError means overflow.
func HddMetOffice[T Float](tMin, tMax, base T) (T, error) { return daily(tMin, tMax, base, 1, true) }

// CddMetOffice returns mean-base, (tMax-base)/2-(base-tMin)/4, (tMax-base)/4 or zero in temperature-days; InvalidInputError names invalid t_min/t_max/base, NoValueError means overflow.
func CddMetOffice[T Float](tMin, tMax, base T) (T, error) { return daily(tMin, tMax, base, 1, false) }
