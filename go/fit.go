package energybasic

func checkPair[T Float](x, y []T, n int, xName, yName, reason string, r rule) error {
	if len(x) < n {
		return &InvalidInputError{Name: xName, Reason: reason}
	}
	if len(y) != len(x) {
		return &InvalidInputError{Name: yName, Reason: "must have the length of " + xName}
	}
	for i, v := range [][]T{x, y} {
		name := [2]string{xName, yName}[i]
		for _, a := range v {
			if err := check(name, a, r); err != nil {
				return err
			}
		}
	}
	return nil
}

// centred uses two passes and left-to-right sums in T; products are rounded before addition.
func centred[T Float](n int, point func(int) (T, T)) (mx, my, xx, xy, yy T) {
	var count, sx, sy T
	for i := 0; i < n; i++ {
		x, y := point(i)
		count, sx, sy = count+1, sx+x, sy+y
	}
	mx, my = sx/count, sy/count
	for i := 0; i < n; i++ {
		x, y := point(i)
		dx, dy := x-mx, y-my
		xx, xy, yy = xx+T(dx*dx), xy+T(dx*dy), yy+T(dy*dy)
	}
	return
}

func rSquared[T Float](xx, xy, yy T) T {
	if yy == 0 {
		return 1
	}
	return min(T(xy*xy)/T(xx*yy), 1)
}

func finiteFit[T Float](v [3]T) ([3]T, error) {
	for _, x := range v {
		if _, err := finite(x, "overflow"); err != nil {
			return [3]T{}, err
		}
	}
	return v, nil
}

// NewPowerLawFit fits q=C*dp^N by centred log-log least squares; C has flow/pressure^N units, N and RSquared are dimensionless.
// InvalidInputError names dp or q for short/mismatched slices or nonpositive/nonfinite values; NoValueError means equal pressures or overflow.
func NewPowerLawFit[T Float](dp []T, q []T) (PowerLawFit[T], error) {
	if err := checkPair(dp, q, 2, "dp", "q", "needs at least 2 points", positiveRule); err != nil {
		return PowerLawFit[T]{}, err
	}
	mx, my, xx, xy, yy := centred(len(dp), func(i int) (T, T) { return ln(dp[i]), ln(q[i]) })
	if xx == 0 {
		return PowerLawFit[T]{}, &NoValueError{Reason: "all dp are equal"}
	}
	n := xy / xx
	v, err := finiteFit([3]T{exp(my - T(n*mx)), n, rSquared(xx, xy, yy)})
	return PowerLawFit[T]{C: v[0], N: v[1], RSquared: v[2]}, err
}

func regress[T Float](temps, energy []T, base T, kind DegreeDayKind) ([3]T, bool) {
	mx, my, xx, xy, yy := centred(len(temps), func(i int) (T, T) {
		gap := base - temps[i]
		if kind == DegreeDayKindCooling {
			gap = temps[i] - base
		}
		return positivePart(gap), energy[i]
	})
	if xx == 0 {
		return [3]T{}, false
	}
	slope := xy / xx
	return [3]T{my - T(slope*mx), slope, rSquared(xx, xy, yy)}, true
}

// DegreeDayRegression fits energy=intercept+slope*max(base-temperature,0), reversed for cooling.
// Results are [energy, energy/temperature-day, dimensionless R²]. InvalidInputError names t_mean, energy or base; NoValueError means no degree spread or overflow.
func DegreeDayRegression[T Float](tMean []T, energy []T, base T, kind DegreeDayKind) ([3]T, error) {
	if err := checkPair(tMean, energy, 3, "t_mean", "energy", "needs at least 3 points", finiteRule); err != nil {
		return [3]T{}, err
	}
	if err := check("base", base, finiteRule); err != nil {
		return [3]T{}, err
	}
	v, ok := regress(tMean, energy, base, kind)
	if !ok {
		return [3]T{}, &NoValueError{Reason: "degrees have no spread"}
	}
	return finiteFit(v)
}

func score[T Float](temps, energy []T, base T, kind DegreeDayKind) T {
	v, ok := regress(temps, energy, base, kind)
	if !ok {
		return -1
	}
	return v[2]
}

func gridBase[T Float](temps, energy []T, kind DegreeDayKind, lo, hi T, steps int) (T, T, error) {
	var count, index, best, top T
	found := false
	for j := 0; j < steps; j++ {
		count += 1
	}
	width := (hi - lo) / count
	for j := 0; j <= steps; j++ {
		base := lo + T(index*width)
		if j == steps {
			base = hi
		}
		index += 1
		if v, ok := regress(temps, energy, base, kind); ok && (!found || v[2] > top) {
			best, top, found = base, v[2], true
		}
	}
	if !found {
		return 0, 0, &NoValueError{Reason: "no base has spread"}
	}
	return max(best-width, lo), min(best+width, hi), nil
}

// VariableBaseFit maximizes regression R² over steps+1 grid bases, then 60 golden-section iterations.
// Returns [temperature base, energy intercept, energy/temperature-day slope, dimensionless R²].
// InvalidInputError checks t_mean, energy, finite base_lo, base_hi>base_lo and steps>=2 in order; NoValueError means no spread or overflow.
func VariableBaseFit[T Float](tMean []T, energy []T, kind DegreeDayKind, baseLo T, baseHi T, steps int) ([4]T, error) {
	if err := checkPair(tMean, energy, 3, "t_mean", "energy", "needs at least 3 points", finiteRule); err != nil {
		return [4]T{}, err
	}
	for i, v := range []T{baseLo, baseHi} {
		if err := check([]string{"base_lo", "base_hi"}[i], v, finiteRule); err != nil {
			return [4]T{}, err
		}
	}
	if baseHi <= baseLo {
		return [4]T{}, &InvalidInputError{Name: "base_hi", Reason: "must be greater than base_lo"}
	}
	if steps < 2 {
		return [4]T{}, &InvalidInputError{Name: "steps", Reason: "needs at least 2"}
	}
	a, b, err := gridBase(tMean, energy, kind, baseLo, baseHi, steps)
	if err != nil {
		return [4]T{}, err
	}
	ratio := T((sqrt(T(5)) - 1) * .5)
	for j := 0; j < 60; j++ {
		c, d := b-T((b-a)*ratio), a+T((b-a)*ratio)
		if score(tMean, energy, c, kind) > score(tMean, energy, d, kind) {
			b = d
		} else {
			a = c
		}
	}
	base := (a + b) * .5
	if _, err := finite(base, "overflow"); err != nil {
		return [4]T{}, err
	}
	v, ok := regress(tMean, energy, base, kind)
	if !ok {
		return [4]T{}, &NoValueError{Reason: "degrees have no spread"}
	}
	v, err = finiteFit(v)
	return [4]T{base, v[0], v[1], v[2]}, err
}
