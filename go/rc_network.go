package energybasic

import "sort"

// RcNetwork is a thermal network of len(Capacitance) nodes: capacitance in J/K (> 0), GOut the
// conductance of each node to the outside in W/K (>= 0), G the symmetric conductances between
// nodes in W/K (>= 0, zero diagonal).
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

func rcEach[T Float](name string, v []T, r rule) error {
	for _, x := range v {
		if err := check(name, x, r); err != nil {
			return err
		}
	}
	return nil
}

func rcVec[T Float](name string, v []T, n int) error {
	if len(v) != n {
		return &InvalidInputError{Name: name, Reason: "length must match the node count"}
	}
	return rcEach(name, v, finiteRule)
}

func rcNetCheck[T Float](net *RcNetwork[T]) error {
	if net == nil || len(net.Capacitance) == 0 {
		return &InvalidInputError{Name: "net", Reason: "must have at least one node"}
	}
	n := len(net.Capacitance)
	if len(net.GOut) != n || len(net.G) != n {
		return &InvalidInputError{Name: "net", Reason: "field lengths must match the node count"}
	}
	for _, row := range net.G {
		if len(row) != n {
			return &InvalidInputError{Name: "net", Reason: "g must be square"}
		}
	}
	if err := rcFirstError(rcEach("capacitance", net.Capacitance, positiveRule), rcEach("g_out", net.GOut, nonNegativeRule)); err != nil {
		return err
	}
	for i, row := range net.G {
		if err := rcEach("g", row, nonNegativeRule); err != nil {
			return err
		}
		for j, v := range row {
			if v != net.G[j][i] || i == j && v > 0 {
				return &InvalidInputError{Name: "g", Reason: "must be symmetric with a zero diagonal"}
			}
		}
	}
	return nil
}

func rcPaths[T Float](net *RcNetwork[T]) error {
	reached := make([]bool, len(net.GOut))
	for i, g := range net.GOut {
		reached[i] = g > 0
	}
	for range reached {
		before := append([]bool(nil), reached...)
		for i, row := range net.G {
			for j, g := range row {
				reached[i] = reached[i] || before[j] && g > 0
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

// rcConductance returns K of C du/dt = q - K u with u = T - tOut.
func rcConductance[T Float](net *RcNetwork[T]) [][]T {
	k := rcMat[T](len(net.GOut))
	for i, row := range net.G {
		k[i][i] = net.GOut[i]
		for j, g := range row {
			k[i][i] += g
			k[i][j] -= g
		}
	}
	return k
}

// rcSolve solves a x = b for a symmetric positive definite a without pivoting; it changes a and b.
func rcSolve[T Float](a [][]T, b []T) []T {
	n := len(b)
	for p := 0; p < n; p++ {
		for i := p + 1; i < n; i++ {
			factor := a[i][p] / a[p][p]
			for j := p; j < n; j++ {
				a[i][j] -= factor * a[p][j]
			}
			b[i] -= factor * b[p]
		}
	}
	x := make([]T, n)
	for i := n - 1; i >= 0; i-- {
		sum := b[i]
		for j := i + 1; j < n; j++ {
			sum -= a[i][j] * x[j]
		}
		x[i] = sum / a[i][i]
	}
	return x
}

func rcRotate[T Float](m [][]T, p, q int, c, s T) {
	for _, row := range m {
		a, b := row[p], row[q]
		row[p], row[q] = c*a-s*b, s*a+c*b
	}
}

// rcEigen returns the eigenvalues and eigenvectors (columns) of a symmetric matrix by Jacobi rotations.
func rcEigen[T Float](a [][]T) ([]T, [][]T) {
	n := len(a)
	v := rcMat[T](n)
	for i := range v {
		v[i][i] = 1
	}
	minPositive := T(0x1p-126)
	if !is32[T]() {
		minPositive = T(0x1p-1022)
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

// rcScaled returns C^-1/2 K C^-1/2.
func rcScaled[T Float](net *RcNetwork[T]) [][]T {
	s := rcConductance(net)
	for i := range s {
		for j := range s[i] {
			s[i][j] = s[i][j] / sqrt(net.Capacitance[i]) / sqrt(net.Capacitance[j])
		}
	}
	return s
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
	return rcFirstError(check("dt", dt, nonNegativeRule), rcVec("state", state, n), check("t_out", tOut, finiteRule), rcVec("heat", heat, n))
}

// RcNetworkSteady returns the steady temperatures of the nodes for the outside temperature tOut
// and the heat flow into each node (W). Every node needs a path of positive conductances to the
// outside. InvalidInputError names the first bad field or argument; NoValueError means a node
// has no path to the outside or a result is not finite.
func RcNetworkSteady[T Float](net *RcNetwork[T], tOut T, heat []T) ([]T, error) {
	if err := rcNetCheck(net); err != nil {
		return nil, err
	}
	if err := rcFirstError(check("t_out", tOut, finiteRule), rcVec("heat", heat, len(net.Capacitance))); err != nil {
		return nil, err
	}
	if err := rcPaths(net); err != nil {
		return nil, err
	}
	u := rcSolve(rcConductance(net), append([]T(nil), heat...))
	for i := range u {
		u[i] += tOut
	}
	return rcFiniteAll(u)
}

// RcNetworkTimeConstants returns the time constants of the network in s, the longest first.
// Errors are those of RcNetworkSteady, and NoValueError also means a numerically singular network.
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

// RcNetworkStepExact returns the node temperatures after dt >= 0 s by the exact solution.
// state holds the start temperatures; tOut and heat (W) are constant over dt. A node without a
// path to the outside is allowed. Errors are those of RcNetworkSteady.
func RcNetworkStepExact[T Float](net *RcNetwork[T], dt T, state []T, tOut T, heat []T) ([]T, error) {
	if err := rcStepCheck(net, dt, state, tOut, heat); err != nil {
		return nil, err
	}
	values, v := rcEigen(rcScaled(net))
	y := make([]T, len(state))
	for mode, lambda := range values {
		var start, source, x T
		for i := range y {
			start += v[i][mode] * sqrt(net.Capacitance[i]) * (state[i] - tOut)
			source += v[i][mode] * heat[i] / sqrt(net.Capacitance[i])
		}
		if lambda > 0 {
			x = lambda * dt
		}
		gain := T(1)
		if x > 0 {
			gain = -expM1(-x) / x
		}
		z := exp(-x)*start + gain*dt*source
		for i := range y {
			y[i] += v[i][mode] * z
		}
	}
	for i := range y {
		y[i] = tOut + y[i]/sqrt(net.Capacitance[i])
	}
	return rcFiniteAll(y)
}

// RcNetworkStepCn returns the node temperatures after dt by the Crank-Nicolson scheme.
// Inputs and errors are those of RcNetworkStepExact.
func RcNetworkStepCn[T Float](net *RcNetwork[T], dt T, state []T, tOut T, heat []T) ([]T, error) {
	if err := rcStepCheck(net, dt, state, tOut, heat); err != nil {
		return nil, err
	}
	k := rcConductance(net)
	left, right := rcMat[T](len(state)), make([]T, len(state))
	for i := range state {
		flow := heat[i]
		for j := range state {
			flow -= k[i][j] * (state[j] - tOut)
			left[i][j] = T(.5) * dt * k[i][j]
		}
		left[i][i] += net.Capacitance[i]
		right[i] = dt * flow
	}
	out := rcSolve(left, right)
	for i := range out {
		out[i] += state[i]
	}
	return rcFiniteAll(out)
}
