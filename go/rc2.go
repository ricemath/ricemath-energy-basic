package energybasic

func rcCheckNet[T Float](n *TwoNode[T]) error {
	if n == nil {
		return &InvalidInputError{Name: "net", Reason: "must not be nil"}
	}
	for _, v := range []struct {
		name  string
		value T
		rule  rule
	}{{"c_air", n.CAir, positiveRule}, {"c_mass", n.CMass, positiveRule}, {"g_air_out", n.GAirOut, nonNegativeRule}, {"g_air_mass", n.GAirMass, nonNegativeRule}, {"g_mass_out", n.GMassOut, nonNegativeRule}} {
		if err := check(v.name, v.value, v.rule); err != nil {
			return err
		}
	}
	return nil
}

func rcDet[T Float](n *TwoNode[T]) (T, error) {
	det := T(T(n.GAirOut*n.GAirMass)+T(n.GAirOut*n.GMassOut)) + T(n.GAirMass*n.GMassOut)
	if det > 0 {
		return det, nil
	}
	return 0, &NoValueError{Reason: "a node has no path to the outside"}
}

func rcSteady[T Float](n *TwoNode[T], det, tOut, qAir, qMass T) [2]T {
	return [2]T{tOut + T(T(T(n.GAirMass+n.GMassOut)*qAir)+T(n.GAirMass*qMass))/det, tOut + T(T(n.GAirMass*qAir)+T(T(n.GAirOut+n.GAirMass)*qMass))/det}
}

func rcPair[T Float](p [2]T) ([2]T, error) {
	for _, v := range p {
		if _, err := finite(v, "overflow"); err != nil {
			return [2]T{}, err
		}
	}
	return p, nil
}

func rcRates[T Float](n *TwoNode[T]) (a, b, c, d, gap, fast T) {
	a = -(n.GAirOut + n.GAirMass) / n.CAir
	b = n.GAirMass / n.CAir
	c = n.GAirMass / n.CMass
	d = -(n.GAirMass + n.GMassOut) / n.CMass
	differ := a - d
	gap = sqrt(T(differ*differ) + T(T(4)*T(b*c)))
	fast = T(a+d-gap) * T(.5)
	return
}

func rcDiffExp[T Float](slow, fast, delta T) T {
	if delta < 1 {
		if delta > 0 {
			return exp(fast) * T(expM1(delta)/delta)
		}
		return exp(fast)
	}
	return (exp(slow) - exp(fast)) / delta
}

// TwoNodeSteady solves the conductance system for [air,mass] temperatures.
// Capacities use J/K, conductances W/K, heat inputs W, temperatures K or Celsius,
// or any consistent units. InvalidInputError names the first invalid input;
// NoValueError means no outside path or nonfinite output.
func TwoNodeSteady[T Float](net *TwoNode[T], tOut, qAir, qMass T) ([2]T, error) {
	if err := rcCheckNet(net); err != nil {
		return [2]T{}, err
	}
	for _, v := range []struct {
		name  string
		value T
	}{{"t_out", tOut}, {"q_air", qAir}, {"q_mass", qMass}} {
		if err := check(v.name, v.value, finiteRule); err != nil {
			return [2]T{}, err
		}
	}
	det, err := rcDet(net)
	if err != nil {
		return [2]T{}, err
	}
	return rcPair(rcSteady(net, det, tOut, qAir, qMass))
}

// TwoNodeTimeConstants returns [-lambdaFast*cAir*cMass/det,-1/lambdaFast],
// ordered [long,short], in seconds for capacities J/K and conductances W/K.
// InvalidInputError names invalid fields; NoValueError means no outside path
// or a nonfinite time constant.
func TwoNodeTimeConstants[T Float](net *TwoNode[T]) ([2]T, error) {
	if err := rcCheckNet(net); err != nil {
		return [2]T{}, err
	}
	det, err := rcDet(net)
	if err != nil {
		return [2]T{}, err
	}
	_, _, _, _, _, fast := rcRates(net)
	return rcPair([2]T{-fast * T(T(net.CAir*net.CMass)/det), -(T(1) / fast)})
}

func rcState[T Float](dt T, state [2]T) error {
	if err := check("dt", dt, nonNegativeRule); err != nil {
		return err
	}
	return rcValues("state", state[:])
}

func rcAdvance[T Float](net *TwoNode[T], det, dt T) func([2]T, T, T, T) ([2]T, error) {
	a, b, c, d, gap, fast := rcRates(net)
	slow := T(det/T(net.CAir*net.CMass)) / fast
	muSlow, muFast, delta := slow*dt, fast*dt, gap*dt
	e1, dd := expM1(muSlow), rcDiffExp(muSlow, muFast, delta)
	return func(state [2]T, tOut, qAir, qMass T) ([2]T, error) {
		ss := rcSteady(net, det, tOut, qAir, qMass)
		y0, y1 := state[0]-ss[0], state[1]-ss[1]
		z0, z1 := dt*T(T(a*y0)+T(b*y1)), dt*T(T(c*y0)+T(d*y1))
		return rcPair([2]T{state[0] + T(T(e1*y0)+T(dd*T(z0-T(muSlow*y0)))), state[1] + T(T(e1*y1)+T(dd*T(z1-T(muSlow*y1))))})
	}
}

// TwoNodeStep applies exp(A*dt) to the departure from steady [air,mass].
// Units match TwoNodeSteady, with dt in seconds for J/K and W/K.
// InvalidInputError names invalid fields, negative dt or nonfinite inputs;
// NoValueError means no outside path (even for dt=0) or nonfinite output.
func TwoNodeStep[T Float](net *TwoNode[T], dt T, state [2]T, tOut, qAir, qMass T) ([2]T, error) {
	if err := rcCheckNet(net); err != nil {
		return [2]T{}, err
	}
	if err := rcState(dt, state); err != nil {
		return [2]T{}, err
	}
	for _, v := range []struct {
		name  string
		value T
	}{{"t_out", tOut}, {"q_air", qAir}, {"q_mass", qMass}} {
		if err := check(v.name, v.value, finiteRule); err != nil {
			return [2]T{}, err
		}
	}
	det, err := rcDet(net)
	if err != nil {
		return [2]T{}, err
	}
	return rcAdvance(net, det, dt)(state, tOut, qAir, qMass)
}

func rc2Slices[T Float](outside, qa, qm []T, out [][2]T) error {
	if len(outside) == 0 {
		return &InvalidInputError{Name: "t_out", Reason: "must not be empty"}
	}
	for _, v := range []struct {
		name   string
		length int
	}{{"q_air", len(qa)}, {"q_mass", len(qm)}, {"out", len(out)}} {
		if v.length != len(outside) {
			return &InvalidInputError{Name: v.name, Reason: "must have same length as t_out"}
		}
	}
	for _, v := range []struct {
		name   string
		values []T
	}{{"t_out", outside}, {"q_air", qa}, {"q_mass", qm}} {
		if err := rcValues(v.name, v.values); err != nil {
			return err
		}
	}
	return nil
}

// TwoNodeSimulate repeats the exact TwoNodeStep transition using fixed coefficients.
// Units match TwoNodeStep; all slices must have equal nonzero lengths.
// InvalidInputError names the first invalid input; NoValueError means no outside
// path or overflow. Every output is checked before any output is written.
func TwoNodeSimulate[T Float](net *TwoNode[T], dt T, state [2]T, tOut, qAir, qMass []T, out [][2]T) error {
	if err := rcCheckNet(net); err != nil {
		return err
	}
	if err := rcState(dt, state); err != nil {
		return err
	}
	if err := rc2Slices(tOut, qAir, qMass, out); err != nil {
		return err
	}
	det, err := rcDet(net)
	if err != nil {
		return err
	}
	advance := rcAdvance(net, det, dt)
	for pass := 0; pass < 2; pass++ {
		current := state
		for i, outside := range tOut {
			current, err = advance(current, outside, qAir[i], qMass[i])
			if err != nil {
				return err
			}
			if pass == 1 {
				out[i] = current
			}
		}
	}
	return nil
}
