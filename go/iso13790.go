package energybasic

// FiveRoneC holds the fixed properties of a building in the ISO 13790 5R1C model (W/K, J/K):
// HVe >= 0, HIs > 0, HW >= 0, HMs > 0, HEm >= 0, CM > 0.
type FiveRoneC[T Float] struct {
	HVe, HIs, HW, HMs, HEm, CM T
}

// FiveRoneCInput holds the temperatures and heat flows (W) of one step, constant over the step.
type FiveRoneCInput[T Float] struct {
	TSup, TExt, PhiAir, PhiSurface, PhiMass T
}

// FiveRoneCState holds the temperatures that one step gives.
type FiveRoneCState[T Float] struct {
	MassEnd, MassMean, Surface, Air T
}

type fiveReduced[T Float] struct {
	airShare, airSum, surfaceSum, drive, g, net T
}

func fiveReduce[T Float](b *FiveRoneC[T], dt, mass T, in *FiveRoneCInput[T]) (fiveReduced[T], error) {
	if b == nil || in == nil {
		return fiveReduced[T]{}, &InvalidInputError{Name: "building", Reason: "must not be nil"}
	}
	if err := rcFirstError(check("h_ve", b.HVe, nonNegativeRule), check("h_is", b.HIs, positiveRule),
		check("h_w", b.HW, nonNegativeRule), check("h_ms", b.HMs, positiveRule), check("h_em", b.HEm, nonNegativeRule),
		check("c_m", b.CM, positiveRule), check("dt", dt, nonNegativeRule), check("mass", mass, finiteRule),
		check("t_sup", in.TSup, finiteRule), check("t_ext", in.TExt, finiteRule), check("phi_air", in.PhiAir, finiteRule),
		check("phi_surface", in.PhiSurface, finiteRule), check("phi_mass", in.PhiMass, finiteRule)); err != nil {
		return fiveReduced[T]{}, err
	}
	airSum := b.HIs + b.HVe
	airShare := b.HIs / airSum
	hTr1 := airShare * b.HVe
	surfaceSum := hTr1 + b.HW + b.HMs
	drive := in.PhiSurface + b.HW*in.TExt + hTr1*in.TSup + airShare*in.PhiAir
	through := b.HMs / surfaceSum
	g := through*(hTr1+b.HW) + b.HEm
	phi := in.PhiMass + b.HEm*in.TExt + through*drive
	return fiveReduced[T]{airShare, airSum, surfaceSum, drive, g, phi - g*mass}, nil
}

func fiveState[T Float](b *FiveRoneC[T], in *FiveRoneCInput[T], r fiveReduced[T], massEnd, massMean T) (FiveRoneCState[T], error) {
	surface := (b.HMs*massMean + r.drive) / r.surfaceSum
	air := r.airShare*surface + (b.HVe*in.TSup+in.PhiAir)/r.airSum
	if _, err := rcFiniteAll([]T{massEnd, massMean, surface, air}); err != nil {
		return FiveRoneCState[T]{}, err
	}
	return FiveRoneCState[T]{massEnd, massMean, surface, air}, nil
}

// Iso13790FiveRoneCStepCn does one step of the 5R1C model by the Crank-Nicolson scheme of
// ISO 13790. mass is the mass temperature at the start; dt >= 0 in s. InvalidInputError names
// the first bad field or argument; NoValueError means a result is not finite.
func Iso13790FiveRoneCStepCn[T Float](building *FiveRoneC[T], dt, mass T, input *FiveRoneCInput[T]) (FiveRoneCState[T], error) {
	r, err := fiveReduce(building, dt, mass, input)
	if err != nil {
		return FiveRoneCState[T]{}, err
	}
	change := r.net * (dt / (building.CM + T(.5)*r.g*dt))
	return fiveState(building, input, r, mass+change, mass+T(.5)*change)
}

// fivePhi returns (1-exp(-x))/x and (x-1+exp(-x))/x^2 for x >= 0.
func fivePhi[T Float](x T) (T, T) {
	if x < 1 {
		sum := T(1)
		for n := 20; n >= 3; n-- {
			sum = 1 - x*sum/T(n)
		}
		return 1 - x*T(.5)*sum, T(.5) * sum
	}
	first := -expM1(-x) / x
	return first, (1 - first) / x
}

// Iso13790FiveRoneCStepExact does one step by the exact solution of the mass node equation.
// Inputs and errors are those of Iso13790FiveRoneCStepCn.
func Iso13790FiveRoneCStepExact[T Float](building *FiveRoneC[T], dt, mass T, input *FiveRoneCInput[T]) (FiveRoneCState[T], error) {
	r, err := fiveReduce(building, dt, mass, input)
	if err != nil {
		return FiveRoneCState[T]{}, err
	}
	ratio := dt / building.CM
	first, second := fivePhi(r.g * ratio)
	return fiveState(building, input, r, mass+r.net*ratio*first, mass+r.net*ratio*second)
}

// Iso13790FiveRoneCDemandCn returns the extra heat flow (W) to the air node that gives the air
// temperature setAir in a Crank-Nicolson step; positive is heating. setAir must be finite.
func Iso13790FiveRoneCDemandCn[T Float](building *FiveRoneC[T], dt, mass T, input *FiveRoneCInput[T], setAir T) (T, error) {
	free, err := Iso13790FiveRoneCStepCn(building, dt, mass, input)
	if err == nil {
		err = check("set_air", setAir, finiteRule)
	}
	if err != nil {
		return 0, err
	}
	r, _ := fiveReduce(building, dt, mass, input)
	massSlope := building.HMs / r.surfaceSum * r.airShare * T(.5) * dt / (building.CM + T(.5)*r.g*dt)
	slope := 1/r.airSum + r.airShare*(building.HMs*massSlope+r.airShare)/r.surfaceSum
	return finite((setAir-free.Air)/slope, "overflow")
}

// Iso13790GainSplit splits internal and solar gains (W) into [air, surface, mass] by the rule
// of ISO 13790. airFraction is 0 to 1, 0 < aM <= aT (m2), hW >= 0 (W/K), hSurface > 0 (W/(m2 K)).
func Iso13790GainSplit[T Float](phiInt, phiSol, airFraction, aM, aT, hW, hSurface T) ([3]T, error) {
	err := rcFirstError(check("phi_int", phiInt, finiteRule), check("phi_sol", phiSol, finiteRule),
		check("air_fraction", airFraction, nonNegativeRule), check("a_m", aM, positiveRule), check("a_t", aT, positiveRule),
		check("h_w", hW, nonNegativeRule), check("h_surface", hSurface, positiveRule))
	if err == nil && airFraction > 1 {
		err = &InvalidInputError{Name: "air_fraction", Reason: "must be at most 1"}
	}
	if err == nil && aM > aT {
		err = &InvalidInputError{Name: "a_m", Reason: "must be at most a_t"}
	}
	if err != nil {
		return [3]T{}, err
	}
	rest := (1-airFraction)*phiInt + phiSol
	massPart := aM / aT
	out, err := rcFiniteAll([]T{airFraction * phiInt, (1 - massPart - hW/(hSurface*aT)) * rest, massPart * rest})
	if err != nil {
		return [3]T{}, err
	}
	return [3]T(out), nil
}
