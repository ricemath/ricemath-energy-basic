package energybasic

import "sort"

// RcNetwork holds Capacitance (J/K), GOut to the outside and symmetric G between nodes (W/K, zero diagonal).
type RcNetwork[T Float] struct {
	Capacitance, GOut []T
	G                 [][]T
}

func rcMat[T Float](n int) [][]T {
	m := make([][]T, n)
	for i := range m {
		m[i] = make([]T, n)
	}
	return m
}

func rcVec[T Float](name string, v []T, n int, r rule) error {
	if len(v) != n {
		return &InvalidInputError{Name: name, Reason: "length must match the node count"}
	}
	for _, x := range v {
		if err := check(name, x, r); err != nil {
			return err
		}
	}
	return nil
}

func rcNetCheck[T Float](net *RcNetwork[T]) error {
	if net == nil || len(net.Capacitance) == 0 || len(net.G) != len(net.Capacitance) {
		return &InvalidInputError{Name: "net", Reason: "must have one row of g per node"}
	}
	n := len(net.G)
	if err := rcFirstError(rcVec("capacitance", net.Capacitance, n, positiveRule), rcVec("g_out", net.GOut, n, nonNegativeRule)); err != nil {
		return err
	}
	for _, row := range net.G {
		if err := rcVec("g", row, n, nonNegativeRule); err != nil {
			return err
		}
	}
	for i, row := range net.G {
		for j, v := range row {
			if v != net.G[j][i] || i == j && v > 0 {
				return &InvalidInputError{Name: "g", Reason: "must be symmetric with a zero diagonal"}
			}
		}
	}
	return nil
}

// rcPaths fails when a node has no path of positive conductances to the outside.
func rcPaths[T Float](net *RcNetwork[T]) error {
	reached := make([]bool, len(net.GOut))
	for i, g := range net.GOut {
		reached[i] = g > 0
	}
	for range reached {
		for i, row := range net.G {
			for j, g := range row {
				reached[i] = reached[i] || reached[j] && g > 0
			}
		}
	}
	for _, r := range reached {
		if !r {
			return &NoValueError{Reason: "a node has no path to the outside"}
		}
	}
	return nil
}

// rcScaled returns C^-1/2 K C^-1/2 for C du/dt = q - K u with u = T - tOut.
func rcScaled[T Float](net *RcNetwork[T]) [][]T {
	k := rcMat[T](len(net.GOut))
	for i, row := range net.G {
		sum := net.GOut[i]
		for j, g := range row {
			sum += g
			k[i][j] = -g / sqrt(net.Capacitance[i]) / sqrt(net.Capacitance[j])
		}
		k[i][i] = sum / sqrt(net.Capacitance[i]) / sqrt(net.Capacitance[i])
	}
	return k
}

func rcRotate[T Float](m [][]T, p, q int, c, s T) {
	for _, row := range m {
		row[p], row[q] = c*row[p]-s*row[q], s*row[p]+c*row[q]
	}
}

// rcEigen returns the eigenvalues and eigenvectors (columns) of a symmetric matrix by Jacobi rotations.
func rcEigen[T Float](a [][]T) ([]T, [][]T) {
	n := len(a)
	v := rcMat[T](n)
	minPositive := T(0x1p-126)
	if !is32[T]() {
		minPositive = T(0x1p-1022)
	}
	for i := range v {
		v[i][i] = 1
	}
	for sweep, rotated := 0, true; sweep < 60 && rotated; sweep++ {
		rotated = false
		for p := 0; p < n; p++ {
			for q := p + 1; q < n; q++ {
				off := a[p][q]
				if abs(off) <= epsilon[T]()*sqrt(abs(a[p][p]))*sqrt(abs(a[q][q])) || abs(off) < minPositive {
					continue
				}
				rotated = true
				theta := (a[q][q] - a[p][p]) / (2 * off)
				t := 1 / (abs(theta) + sqrt(theta*theta+1))
				if theta < 0 {
					t = -t
				}
				c := 1 / sqrt(t*t+1)
				app, aqq := a[p][p]-t*off, a[q][q]+t*off
				rcRotate(a, p, q, c, t*c)
				for j := 0; j < n; j++ {
					a[p][j], a[q][j] = a[j][p], a[j][q]
				}
				a[p][p], a[q][q], a[p][q], a[q][p] = app, aqq, 0, 0
				rcRotate(v, p, q, c, t*c)
			}
		}
	}
	values := make([]T, n)
	for i := range values {
		values[i] = a[i][i]
	}
	return values, v
}

func rcFiniteAll[T Float](v []T) ([]T, error) {
	for _, x := range v {
		if !isFinite(x) {
			return nil, &NoValueError{Reason: "overflow"}
		}
	}
	return v, nil
}

func rcStepCheck[T Float](net *RcNetwork[T], dt T, state []T, tOut T, heat []T) error {
	if err := rcNetCheck(net); err != nil {
		return err
	}
	n := len(net.Capacitance)
	return rcFirstError(check("dt", dt, nonNegativeRule), rcVec("state", state, n, finiteRule), check("t_out", tOut, finiteRule), rcVec("heat", heat, n, finiteRule))
}

// rcModes advances each decoupled mode with f(lambda, start, source) and returns the temperatures.
func rcModes[T Float](net *RcNetwork[T], state []T, tOut T, heat []T, f func(lambda, start, source T) T) ([]T, error) {
	values, v := rcEigen(rcScaled(net))
	y := make([]T, len(state))
	for mode, lambda := range values {
		var start, source T
		for i := range y {
			start += v[i][mode] * sqrt(net.Capacitance[i]) * (state[i] - tOut)
			source += v[i][mode] * heat[i] / sqrt(net.Capacitance[i])
		}
		z := f(max(lambda, 0), start, source)
		for i := range y {
			y[i] += v[i][mode] * z
		}
	}
	for i := range y {
		y[i] = tOut + y[i]/sqrt(net.Capacitance[i])
	}
	return rcFiniteAll(y)
}

// RcNetworkSteady returns the steady node temperatures; NoValueError means a node has no path to the outside.
func RcNetworkSteady[T Float](net *RcNetwork[T], tOut T, heat []T) ([]T, error) {
	if err := rcNetCheck(net); err != nil {
		return nil, err
	}
	if err := rcFirstError(check("t_out", tOut, finiteRule), rcVec("heat", heat, len(net.Capacitance), finiteRule), rcPaths(net)); err != nil {
		return nil, err
	}
	return rcModes(net, make([]T, len(heat)), tOut, heat, func(lambda, _, source T) T { return source / lambda })
}

// RcNetworkTimeConstants returns the time constants in s, the longest first.
func RcNetworkTimeConstants[T Float](net *RcNetwork[T]) ([]T, error) {
	if err := rcNetCheck(net); err != nil {
		return nil, err
	}
	if err := rcPaths(net); err != nil {
		return nil, err
	}
	tau, _ := rcEigen(rcScaled(net))
	for i, x := range tau {
		tau[i] = 1 / x
	}
	sort.Slice(tau, func(i, j int) bool { return tau[i] > tau[j] })
	for _, x := range tau {
		if x <= 0 {
			return nil, &NoValueError{Reason: "the network is numerically singular"}
		}
	}
	return rcFiniteAll(tau)
}

// RcNetworkStepExact returns the node temperatures after dt >= 0 s by the exact solution (tOut, heat in W constant).
func RcNetworkStepExact[T Float](net *RcNetwork[T], dt T, state []T, tOut T, heat []T) ([]T, error) {
	if err := rcStepCheck(net, dt, state, tOut, heat); err != nil {
		return nil, err
	}
	return rcModes(net, state, tOut, heat, func(lambda, start, source T) T {
		gain := T(1)
		if x := lambda * dt; x > 0 {
			gain = -expM1(-x) / x
		}
		return exp(-lambda*dt)*start + gain*dt*source
	})
}

// RcNetworkStepCn returns the node temperatures after dt by the Crank-Nicolson scheme.
func RcNetworkStepCn[T Float](net *RcNetwork[T], dt T, state []T, tOut T, heat []T) ([]T, error) {
	if err := rcStepCheck(net, dt, state, tOut, heat); err != nil {
		return nil, err
	}
	return rcModes(net, state, tOut, heat, func(lambda, start, source T) T {
		return ((1-T(.5)*dt*lambda)*start + dt*source) / (1 + T(.5)*dt*lambda)
	})
}
