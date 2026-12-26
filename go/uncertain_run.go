package energybasic

import "math"

// spec describes one scalar function for the U and Propagate forms. The plain call runs first, so its
// errors and nominal bits are kept. The gradient is computed in float64 in plain input order.
type spec[T Float] struct {
	names []string
	// lower marks inputs with a lower limit of zero (nonzero) or no limit (0).
	lower []int
	// limits gives the explicit allowed interval of an input, nil for none; it replaces lower.
	limits []*Range
	plain  func(v []T) (T, error)
	grad   func(x []float64) []float64
}

// warnSpec is a spec whose warning may be replaced by warn, which gets the values, the deviations and
// the Cholesky factor of the correlation matrix.
type warnSpec[T Float] struct {
	spec[T]
	warn func(x, u []float64, l [][]float64) *Warning
}

// U runs the function with one Measured per input in plain argument order.
func (s warnSpec[T]) U(ms ...Measured[T]) (Result[T], error) {
	v, d := split(ms)
	return s.run(v, d, nil, s.warn)
}

// Propagate runs the function with slices and an optional correlation matrix.
func (s warnSpec[T]) Propagate(values, std []T, corr [][]T) (Result[T], error) {
	return s.run(values, std, corr, s.warn)
}

func split[T Float](ms []Measured[T]) (v, d []T) {
	v = make([]T, len(ms))
	d = make([]T, len(ms))
	for i, m := range ms {
		v[i], d[i] = m.Value, m.StdDev
	}
	return v, d
}

// run is the shared U and Propagate path.
func (s spec[T]) run(values, std []T, corr [][]T, warn func(x, u []float64, l [][]float64) *Warning) (Result[T], error) {
	n := len(s.names)
	if len(values) != n || len(std) != n {
		return Result[T]{}, &InvalidInputError{Name: "values", Reason: "need one value and one std_dev for each input"}
	}
	value, err := s.plain(values)
	if err != nil {
		return Result[T]{}, err
	}
	in := make([]Input[T], n)
	x := make([]float64, n)
	for i := range in {
		in[i] = Input[T]{Name: s.names[i], Measured: Measured[T]{Value: values[i], StdDev: std[i]}}
		x[i] = float64(values[i])
		// Two deviations reaching zero warn, also at equality, so a positive value uses an open end.
		if len(s.lower) > 0 && s.lower[i] != 0 {
			in[i].Range = &Range{Lo: 0, Hi: math.Inf(1), LoOpen: x[i] > 0}
		}
		if len(s.limits) > 0 && s.limits[i] != nil {
			in[i].Range = s.limits[i]
		}
	}
	g := s.grad(x)
	gt := make([]T, n)
	for i := range gt {
		gt[i] = T(g[i])
	}
	res, err := Propagate(in, corr, []Output[T]{{Value: value, Gradient: gt}})
	if err != nil {
		return Result[T]{}, err
	}
	if warn != nil {
		u := make([]float64, n)
		for i := range u {
			u[i] = float64(std[i])
		}
		l, err := factor(corr, n)
		if err != nil {
			return Result[T]{}, err
		}
		if w := warn(x, u, l); w != nil {
			res[0].Warning = w
		}
	}
	return res[0], nil
}

// U runs the function with one Measured per input in plain argument order.
func (s spec[T]) U(ms ...Measured[T]) (Result[T], error) {
	v := make([]T, len(ms))
	d := make([]T, len(ms))
	for i, m := range ms {
		v[i], d[i] = m.Value, m.StdDev
	}
	return s.run(v, d, nil, nil)
}

// Propagate runs the function with slices of values and standard deviations and an optional correlation matrix.
func (s spec[T]) Propagate(values, std []T, corr [][]T) (Result[T], error) {
	return s.run(values, std, corr, nil)
}
