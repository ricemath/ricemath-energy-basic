package energybasic

import "sort"

// RcNetwork is a thermal network of len(Capacitance) nodes. Capacitance is in J/K (> 0),
// GOut the conductance of each node to the outside in W/K (>= 0), and G the symmetric
// matrix of conductances between nodes in W/K (>= 0, zero diagonal).
type RcNetwork[T Float] struct {
	Capacitance []T
	GOut        []T
	G           [][]T
}

type rcMatrix[T Float] [][]T

func rcNewMatrix[T Float](n int) rcMatrix[T] {
	m := make(rcMatrix[T], n)
	for i := range m {
		m[i] = make([]T, n)
	}
	return m
}

func rcNetCheck[T Float](net *RcNetwork[T]) error {
	if net == nil {
		return &InvalidInputError{Name: "net", Reason: "must not be nil"}
	}
	n := len(net.Capacitance)
	if n == 0 {
		return &InvalidInputError{Name: "net", Reason: "must have at least one node"}
	}
	if len(net.GOut) != n || len(net.G) != n {
		return &InvalidInputError{Name: "net", Reason: "field lengths must match the node count"}
	}
	for _, row := range net.G {
		if len(row) != n {
			return &InvalidInputError{Name: "net", Reason: "g must be square"}
		}
	}
	for _, c := range net.Capacitance {
		if err := check("capacitance", c, positiveRule); err != nil {
			return err
		}
	}
	for _, g := range net.GOut {
		if err := check("g_out", g, nonNegativeRule); err != nil {
			return err
		}
	}
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			v := net.G[i][j]
			if err := check("g", v, nonNegativeRule); err != nil {
				return err
			}
			if v != net.G[j][i] || i == j && v > 0 {
				return &InvalidInputError{Name: "g", Reason: "must be symmetric with a zero diagonal"}
			}
		}
	}
	return nil
}

func rcCheckAll[T Float](name string, v []T, n int) error {
	if len(v) != n {
		return &InvalidInputError{Name: name, Reason: "length must match the node count"}
	}
	for _, x := range v {
		if err := check(name, x, finiteRule); err != nil {
			return err
		}
	}
	return nil
}

func rcPaths[T Float](net *RcNetwork[T]) error {
	n := len(net.Capacitance)
	reached := make([]bool, n)
	for i, g := range net.GOut {
		reached[i] = g > 0
	}
	for k := 0; k < n; k++ {
		before := append([]bool(nil), reached...)
		for i := range reached {
			for j, g := range net.G[i] {
				if before[j] && g > 0 {
					reached[i] = true
				}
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
func rcConductance[T Float](net *RcNetwork[T]) rcMatrix[T] {
	n := len(net.Capacitance)
	k := rcNewMatrix[T](n)
	for i := 0; i < n; i++ {
		diagonal := net.GOut[i]
		for j := 0; j < n; j++ {
			diagonal += net.G[i][j]
			k[i][j] = -net.G[i][j]
		}
		k[i][i] = diagonal
	}
	return k
}

// rcSolve solves a x = b for a symmetric positive definite a without pivoting; it changes a and b.
func rcSolve[T Float](a rcMatrix[T], b []T) []T {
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

func rcRotate[T Float](m rcMatrix[T], p, q int, c, s T) {
	for _, row := range m {
		a, b := row[p], row[q]
		row[p] = c*a - s*b
		row[q] = s*a + c*b
	}
}

// rcEigen returns the eigenvalues and eigenvectors (columns) of a symmetric matrix by Jacobi rotations.
func rcEigen[T Float](a rcMatrix[T]) ([]T, rcMatrix[T]) {
	n := len(a)
	v := rcNewMatrix[T](n)
	for i := 0; i < n; i++ {
		v[i][i] = 1
	}
	minPositive := T(0x1p-126)
	if !is32[T]() {
		minPositive = T(0x1p-1022)
	}
	for sweep := 0; sweep < 60; sweep++ {
		rotated := false
		for p := 0; p < n; p++ {
			for q := p + 1; q < n; q++ {
				off := a[p][q]
				size := sqrt(abs(a[p][p])) * sqrt(abs(a[q][q]))
				if abs(off) <= epsilon[T]()*size || abs(off) < minPositive {
					continue
				}
				rotated = true
				theta := (a[q][q] - a[p][p]) / (2 * off)
				root := abs(theta) + sqrt(theta*theta+1)
				sign := T(1)
				if theta < 0 {
					sign = -1
				}
				t := sign / root
				c := 1 / sqrt(t*t+1)
				s := t * c
				app := a[p][p] - t*off
				aqq := a[q][q] + t*off
				rcRotate(a, p, q, c, s)
				for j := 0; j < n; j++ {
					a[p][j] = a[j][p]
					a[q][j] = a[j][q]
				}
				a[p][p] = app
				a[q][q] = aqq
				a[p][q] = 0
				a[q][p] = 0
				rcRotate(v, p, q, c, s)
			}
		}
		if !rotated {
			break
		}
	}
	values := make([]T, n)
	for i := range values {
		values[i] = a[i][i]
	}
	return values, v
}

// rcScaled returns C^-1/2 K C^-1/2.
func rcScaled[T Float](net *RcNetwork[T]) rcMatrix[T] {
	k := rcConductance(net)
	n := len(k)
	s := rcNewMatrix[T](n)
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			s[i][j] = k[i][j] / sqrt(net.Capacitance[i]) / sqrt(net.Capacitance[j])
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
	return rcFirstError(check("dt", dt, nonNegativeRule), rcCheckAll("state", state, n), check("t_out", tOut, finiteRule), rcCheckAll("heat", heat, n))
}

// RcNetworkSteady returns the steady temperatures of the nodes for the outside temperature tOut
// and the heat flow into each node (W). Every node needs a path of positive conductances to the
// outside. InvalidInputError names the first bad field or argument; NoValueError means a node
// has no path to the outside or a result is not finite.
func RcNetworkSteady[T Float](net *RcNetwork[T], tOut T, heat []T) ([]T, error) {
	if err := rcNetCheck(net); err != nil {
		return nil, err
	}
	if err := rcFirstError(check("t_out", tOut, finiteRule), rcCheckAll("heat", heat, len(net.Capacitance))); err != nil {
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
	values, _ := rcEigen(rcScaled(net))
	tau := make([]T, len(values))
	for i, x := range values {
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
// path to the outside is allowed. InvalidInputError names the first bad field or argument;
// NoValueError means a result is not finite.
func RcNetworkStepExact[T Float](net *RcNetwork[T], dt T, state []T, tOut T, heat []T) ([]T, error) {
	if err := rcStepCheck(net, dt, state, tOut, heat); err != nil {
		return nil, err
	}
	n := len(state)
	values, v := rcEigen(rcScaled(net))
	y := make([]T, n)
	for mode, lambda := range values {
		var start, source T
		for i := 0; i < n; i++ {
			e := v[i][mode]
			start += e * sqrt(net.Capacitance[i]) * (state[i] - tOut)
			source += e * heat[i] / sqrt(net.Capacitance[i])
		}
		var x T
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
	n := len(state)
	k := rcConductance(net)
	left := rcNewMatrix[T](n)
	right := make([]T, n)
	for i := 0; i < n; i++ {
		flow := heat[i]
		for j := 0; j < n; j++ {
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
