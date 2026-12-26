package energybasic

import "math"

var (
	limPos    = &Range{Lo: 0, Hi: math.Inf(1), LoOpen: true}
	limNonNeg = &Range{Lo: 0, Hi: math.Inf(1)}
)

// rc1Response returns e = 1-exp(-dt/(r*c)) and its derivatives with respect to r, c and dt.
func rc1Response(r, c, dt float64) (response float64, gradient [3]float64) {
	tau := r * c
	x := dt / tau
	decay := math.Exp(-x)
	e := -math.Expm1(-x)
	dTau := -decay * x / tau
	return e, [3]float64{dTau * c, dTau * r, decay / tau}
}

func rc1Spec[T Float](kind int) spec[T] {
	switch kind {
	case 0:
		return spec[T]{
			[]string{"r", "c"},
			nil,
			[]*Range{limPos, limPos},
			func(v []T) (T, error) { return Rc1TimeConstant(v[0], v[1]) },
			func(x []float64) []float64 { return []float64{x[1], x[0]} },
		}
	case 1:
		return spec[T]{
			[]string{"r", "t_out", "q"},
			nil,
			[]*Range{limPos, nil, nil},
			func(v []T) (T, error) { return Rc1Steady(v[0], v[1], v[2]) },
			func(x []float64) []float64 { return []float64{x[2], 1, x[0]} },
		}
	case 2:
		return spec[T]{
			[]string{"r", "c", "dt", "t0", "t_out", "q"},
			nil,
			[]*Range{limPos, limPos, limNonNeg, nil, nil, nil},
			func(v []T) (T, error) { return Rc1Step(v[0], v[1], v[2], v[3], v[4], v[5]) },
			func(x []float64) []float64 {
				e, d := rc1Response(x[0], x[1], x[2])
				swing := x[4] + x[0]*x[5] - x[3]
				return []float64{swing*d[0] + e*x[5], swing * d[1], swing * d[2], 1 - e, e, x[0] * e}
			},
		}
	}
	return spec[T]{
		[]string{"r", "c", "dt", "t0", "t_out", "t_set"},
		nil,
		[]*Range{limPos, limPos, limPos, nil, nil, nil},
		func(v []T) (T, error) { return Rc1HeatForSetpoint(v[0], v[1], v[2], v[3], v[4], v[5]) },
		func(x []float64) []float64 {
			e, d := rc1Response(x[0], x[1], x[2])
			out := ((x[3] + (x[5]-x[3])/e) - x[4]) / x[0]
			de := -(x[5] - x[3]) / (e * e * x[0])
			return []float64{-out/x[0] + de*d[0], de * d[1], de * d[2], (1 - 1/e) / x[0], -1 / x[0], 1 / (e * x[0])}
		},
	}
}

// Rc1TimeConstantU propagates the standard deviations of r and c through Rc1TimeConstant.
func Rc1TimeConstantU[T Float](r, c Measured[T]) (Result[T], error) {
	return rc1Spec[T](0).U(r, c)
}

// Rc1TimeConstantPropagate propagates values, std_dev and an optional correlation matrix (r, c).
func Rc1TimeConstantPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return rc1Spec[T](0).Propagate(values, stdDev, correlation)
}

// Rc1SteadyU propagates the standard deviations of r, tOut and q through Rc1Steady.
func Rc1SteadyU[T Float](r, tOut, q Measured[T]) (Result[T], error) {
	return rc1Spec[T](1).U(r, tOut, q)
}

// Rc1SteadyPropagate propagates values, std_dev and an optional correlation matrix (r, t_out, q).
// The standard deviation of t_out is a temperature difference.
func Rc1SteadyPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return rc1Spec[T](1).Propagate(values, stdDev, correlation)
}

// Rc1StepU propagates the standard deviations of the inputs through Rc1Step. The standard deviations
// of t0 and tOut are temperature differences.
func Rc1StepU[T Float](r, c, dt, t0, tOut, q Measured[T]) (Result[T], error) {
	return rc1Spec[T](2).U(r, c, dt, t0, tOut, q)
}

// Rc1StepPropagate propagates values, std_dev and an optional correlation matrix (r, c, dt, t0, t_out, q).
func Rc1StepPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return rc1Spec[T](2).Propagate(values, stdDev, correlation)
}

// Rc1HeatForSetpointU propagates the standard deviations of the inputs through Rc1HeatForSetpoint.
// The standard deviations of t0, tOut and tSet are temperature differences.
func Rc1HeatForSetpointU[T Float](r, c, dt, t0, tOut, tSet Measured[T]) (Result[T], error) {
	return rc1Spec[T](3).U(r, c, dt, t0, tOut, tSet)
}

// Rc1HeatForSetpointPropagate propagates values, std_dev and an optional correlation matrix (r, c, dt, t0, t_out, t_set).
func Rc1HeatForSetpointPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return rc1Spec[T](3).Propagate(values, stdDev, correlation)
}
