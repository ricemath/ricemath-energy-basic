package energybasic

func checkPowerExponent[T Float](n T) error {
	if err := check("n", n, positiveRule); err != nil {
		return err
	}
	if n > 1 {
		return &InvalidInputError{Name: "n", Reason: "must be greater than 0 and at most 1"}
	}
	return nil
}

// StackPressure returns rhoOut*g*height*((tIn-tOut)/tIn), in Pa for SI inputs.
// Temperatures are absolute. InvalidInputError names the first invalid input:
// positive rho_out/g/t_in/t_out or finite height. NoValueError means overflow.
func StackPressure[T Float](rhoOut, g, height, tIn, tOut T) (T, error) {
	if err := checkOrderedInputs([]string{"rho_out", "g", "height", "t_in", "t_out"}, []T{rhoOut, g, height, tIn, tOut}, []rule{positiveRule, positiveRule, finiteRule, positiveRule, positiveRule}); err != nil {
		return 0, err
	}
	return finite(T(T(rhoOut*g)*height)*((tIn-tOut)/tIn), "overflow")
}

// WindPressure returns rho*cp*speed²/2, in Pa for kg/m³ and m/s.
// InvalidInputError checks positive rho, finite cp, then nonnegative speed.
// NoValueError means overflow; cp may have either sign.
func WindPressure[T Float](rho, cp, speed T) (T, error) {
	if err := checkOrderedInputs([]string{"rho", "cp", "speed"}, []T{rho, cp, speed}, []rule{positiveRule, finiteRule, nonNegativeRule}); err != nil {
		return 0, err
	}
	return finite(T(T(.5*rho)*cp)*T(speed*speed), "overflow")
}

// WindSpeedPowerLaw returns speedRef*(z/zRef)^alpha, in speedRef units.
// InvalidInputError checks nonnegative speed_ref, positive z_ref/z, then
// nonnegative alpha. NoValueError means overflow. Heights use the same unit.
func WindSpeedPowerLaw[T Float](speedRef, zRef, z, alpha T) (T, error) {
	if err := checkOrderedInputs([]string{"speed_ref", "z_ref", "z", "alpha"}, []T{speedRef, zRef, z, alpha}, []rule{nonNegativeRule, positiveRule, positiveRule, nonNegativeRule}); err != nil {
		return 0, err
	}
	return finite(speedRef*powf(z/zRef, alpha), "overflow")
}

// WindSpeedLogLaw returns speedRef*ln(z/z0)/ln(zRef/z0), in speedRef units.
// InvalidInputError checks nonnegative speed_ref, positive z_ref/z/z0, then
// z0 below both heights. NoValueError means overflow. Heights share one unit.
func WindSpeedLogLaw[T Float](speedRef, zRef, z, z0 T) (T, error) {
	if err := checkOrderedInputs([]string{"speed_ref", "z_ref", "z", "z0"}, []T{speedRef, zRef, z, z0}, []rule{nonNegativeRule, positiveRule, positiveRule, positiveRule}); err != nil {
		return 0, err
	}
	if z0 >= z || z0 >= zRef {
		return 0, &InvalidInputError{Name: "z0", Reason: "must be below z and z_ref"}
	}
	return finite(T(speedRef*ln(z/z0))/ln(zRef/z0), "overflow")
}

// WindSpeedSite returns speedMet*(deltaMet/zMet)^alphaMet*(z/delta)^alpha,
// in speedMet units with heights in one unit. InvalidInputError checks arguments
// in order: speeds/exponents nonnegative, heights positive. NoValueError means overflow.
func WindSpeedSite[T Float](speedMet, zMet, alphaMet, deltaMet, z, alpha, delta T) (T, error) {
	if err := checkOrderedInputs([]string{"speed_met", "z_met", "alpha_met", "delta_met", "z", "alpha", "delta"}, []T{speedMet, zMet, alphaMet, deltaMet, z, alpha, delta}, []rule{nonNegativeRule, positiveRule, nonNegativeRule, positiveRule, positiveRule, nonNegativeRule, positiveRule}); err != nil {
		return 0, err
	}
	return finite(T(speedMet*powf(deltaMet/zMet, alphaMet))*powf(z/delta, alpha), "overflow")
}

// WindPressureAtHeight returns rho*cp*(speedRef*(z/zRef)^alpha)²/2, in Pa for SI.
// InvalidInputError checks positive rho, finite cp, nonnegative speed_ref,
// positive z_ref/z, then nonnegative alpha. NoValueError means profile or pressure overflow.
func WindPressureAtHeight[T Float](rho, cp, speedRef, zRef, z, alpha T) (T, error) {
	if err := checkOrderedInputs([]string{"rho", "cp", "speed_ref", "z_ref", "z", "alpha"}, []T{rho, cp, speedRef, zRef, z, alpha}, []rule{positiveRule, finiteRule, nonNegativeRule, positiveRule, positiveRule, nonNegativeRule}); err != nil {
		return 0, err
	}
	speed, err := WindSpeedPowerLaw(speedRef, zRef, z, alpha)
	if err != nil {
		return 0, err
	}
	return finite(T(T(.5*rho)*cp)*T(speed*speed), "overflow")
}

// PowerLawFlow returns sign(dp)*c*abs(dp)^n, in c times pressure^n units.
// InvalidInputError checks nonnegative c, 0<n<=1, then finite dp, in that order.
// Zero pressure gives zero flow. NoValueError means overflow.
func PowerLawFlow[T Float](c, n, dp T) (T, error) {
	if err := check("c", c, nonNegativeRule); err != nil {
		return 0, err
	}
	if err := checkPowerExponent(n); err != nil {
		return 0, err
	}
	if err := check("dp", dp, finiteRule); err != nil {
		return 0, err
	}
	if mag := abs(dp); mag > 0 {
		v := c * powf(mag, n)
		if dp < 0 {
			v = -v
		}
		return finite(v, "overflow")
	}
	return 0, nil
}

// LeakageArea returns c*dpRef^n*sqrt(rho/(2*dpRef))/cd, in m² for SI inputs.
// InvalidInputError checks nonnegative c, 0<n<=1, then positive dp_ref/rho/cd.
// NoValueError means overflow. cd is the dimensionless discharge coefficient.
func LeakageArea[T Float](c, n, dpRef, rho, cd T) (T, error) {
	if err := check("c", c, nonNegativeRule); err != nil {
		return 0, err
	}
	if err := checkPowerExponent(n); err != nil {
		return 0, err
	}
	if err := checkOrderedInputs([]string{"dp_ref", "rho", "cd"}, []T{dpRef, rho, cd}, []rule{positiveRule, positiveRule, positiveRule}); err != nil {
		return 0, err
	}
	return finite(T(T(c*powf(dpRef, n))*sqrt(rho/(2*dpRef)))/cd, "overflow")
}

// SuperposeFlows returns (qStack^(1/n)+qWind^(1/n)+b*(qStack*qWind)^(1/(2*n)))^n,
// in the input flow units. InvalidInputError checks nonnegative q_stack/q_wind,
// 0<n<=1, then finite b. NoValueError means a negative inner sum or overflow.
func SuperposeFlows[T Float](qStack, qWind, n, b T) (T, error) {
	if err := checkOrderedInputs([]string{"q_stack", "q_wind"}, []T{qStack, qWind}, []rule{nonNegativeRule, nonNegativeRule}); err != nil {
		return 0, err
	}
	if err := checkPowerExponent(n); err != nil {
		return 0, err
	}
	if err := check("b", b, finiteRule); err != nil {
		return 0, err
	}
	inv := 1 / n
	inner := T(powf(qStack, inv)+powf(qWind, inv)) + T(b*powf(qStack*qWind, inv*.5))
	if inner < 0 {
		return 0, &NoValueError{Reason: "negative sum"}
	}
	return finite(powf(inner, n), "overflow")
}

func neutralInputs[T Float](leaks [][3]T, p [4]T) (T, T, error) {
	if len(leaks) == 0 {
		return 0, 0, &InvalidInputError{Name: "leaks", Reason: "must not be empty"}
	}
	lo, hi := leaks[0][0], leaks[0][0]
	for _, v := range leaks {
		if err := check("z", v[0], finiteRule); err != nil {
			return 0, 0, err
		}
		if err := check("c", v[1], nonNegativeRule); err != nil {
			return 0, 0, err
		}
		if err := checkPowerExponent(v[2]); err != nil {
			return 0, 0, err
		}
		if v[0] < lo {
			lo = v[0]
		}
		if v[0] > hi {
			hi = v[0]
		}
	}
	if err := checkOrderedInputs([]string{"rho_out", "g", "t_in", "t_out"}, p[:], []rule{positiveRule, positiveRule, positiveRule, positiveRule}); err != nil {
		return 0, 0, err
	}
	return lo, hi, nil
}

func openingFlow[T Float](v [3]T, h T, p [4]T) (T, error) {
	height, err := finite(v[0]-h, "overflow")
	if err != nil {
		return 0, err
	}
	dp, err := StackPressure(p[0], p[1], height, p[2], p[3])
	if err != nil {
		return 0, err
	}
	return PowerLawFlow(v[1], v[2], dp)
}

// NeutralLevel solves sum(sign(dp)*c*abs(dp)^n)=0 for openings [height,c,n],
// using one-density volume balance and at most 200 bisections. The result uses height units.
// InvalidInputError checks nonempty leaks, each finite z/nonnegative c/0<n<=1,
// then positive rho_out/g/t_in/t_out. NoValueError means no unique level or overflow.
func NeutralLevel[T Float](leaks [][3]T, rhoOut, g, tIn, tOut T) (T, error) {
	p := [4]T{rhoOut, g, tIn, tOut}
	lo, hi, err := neutralInputs(leaks, p)
	if err != nil {
		return 0, err
	}
	active := false
	for _, v := range leaks {
		if v[1] > 0 {
			active = true
			break
		}
	}
	if tIn == tOut || lo == hi || !active {
		return 0, &NoValueError{Reason: "no unique neutral level"}
	}
	factor := 4 * epsilon[T]()
	tolerance := T(factor*abs(lo)) + T(factor*abs(hi))
	for i := 0; i < 200; i++ {
		if hi-lo <= tolerance {
			break
		}
		mid := T(.5*lo) + T(.5*hi)
		sum := T(0)
		for _, v := range leaks {
			q, e := openingFlow(v, mid, p)
			if e != nil {
				return 0, e
			}
			sum, e = finite(sum+q, "overflow")
			if e != nil {
				return 0, e
			}
		}
		if (sum > 0) == (tIn > tOut) {
			lo = mid
		} else {
			hi = mid
		}
	}
	return finite(T(.5*lo)+T(.5*hi), "overflow")
}

// StackFlows writes sign(dp)*c*abs(dp)^n per opening, outward positive, and
// returns total inflow magnitude, in the coefficients flow units (m³/s for SI).
// InvalidInputError follows NeutralLevel input order, then checks out capacity.
// NoValueError means no unique level or overflow; arithmetic failure may leave partial output.
// Entries beyond len(leaks) are unchanged. Temperatures must be absolute.
func StackFlows[T Float](leaks [][3]T, rhoOut, g, tIn, tOut T, out []T) (T, error) {
	p := [4]T{rhoOut, g, tIn, tOut}
	if _, _, err := neutralInputs(leaks, p); err != nil {
		return 0, err
	}
	if len(out) < len(leaks) {
		return 0, &InvalidInputError{Name: "out", Reason: "must hold every opening"}
	}
	h, err := NeutralLevel(leaks, rhoOut, g, tIn, tOut)
	if err != nil {
		return 0, err
	}
	inflow := T(0)
	for i, v := range leaks {
		q, e := openingFlow(v, h, p)
		if e != nil {
			return 0, e
		}
		out[i] = q
		if q < 0 {
			inflow, e = finite(inflow-q, "overflow")
			if e != nil {
				return 0, e
			}
		}
	}
	return inflow, nil
}
