package energybasic

import "math"

// Abs and the finite/NaN checks are exact; sqrt is correctly rounded, including
// float32 inputs. The other math wrappers use algorithms other than Rust libm,
// evaluating float32 inputs in float64 before rounding back to T. Agreement is
// judged by the fixture tolerances, not assumed bit identity for transcendental math.
func is32[T Float]() bool { return T(1)+T(0x1p-24) == T(1) }

func epsilon[T Float]() T {
	if is32[T]() {
		return T(0x1p-23)
	}
	return T(0x1p-52)
}
func fromF64[T Float](v float64) T { return T(v) }
func isFinite[T Float](v T) bool   { return !math.IsNaN(float64(v)) && !math.IsInf(float64(v), 0) }
func isNaN[T Float](v T) bool      { return math.IsNaN(float64(v)) }
func abs[T Float](v T) T           { return T(math.Abs(float64(v))) }
func sqrt[T Float](v T) T          { return T(math.Sqrt(float64(v))) }
func cbrt[T Float](v T) T          { return T(math.Cbrt(float64(v))) }
func powf[T Float](v, p T) T       { return T(math.Pow(float64(v), float64(p))) }
func exp[T Float](v T) T           { return T(math.Exp(float64(v))) }
func exp_m1[T Float](v T) T        { return T(math.Expm1(float64(v))) }
func ln[T Float](v T) T            { return T(math.Log(float64(v))) }
func ln_1p[T Float](v T) T         { return T(math.Log1p(float64(v))) }
func sin[T Float](v T) T           { return T(math.Sin(float64(v))) }
func cos[T Float](v T) T           { return T(math.Cos(float64(v))) }
func asin[T Float](v T) T          { return T(math.Asin(float64(v))) }

type rule int

const (
	finiteRule rule = iota
	positiveRule
	nonNegativeRule
)

func check[T Float](name string, v T, r rule) error {
	ok, reason := isFinite(v), "must be finite"
	switch r {
	case finiteRule:
	case positiveRule:
		ok = ok && v > 0
		reason = "must be finite and greater than 0"
	case nonNegativeRule:
		ok = ok && v >= 0
		reason = "must be finite and at least 0"
	}
	if !ok {
		return &InvalidInputError{Name: name, Reason: reason}
	}
	return nil
}

func checkDay[T Float](tMin, tMax T) error {
	if err := check("t_min", tMin, finiteRule); err != nil {
		return err
	}
	if err := check("t_max", tMax, finiteRule); err != nil {
		return err
	}
	if tMax < tMin {
		return &InvalidInputError{Name: "t_max", Reason: "must be at least t_min"}
	}
	return nil
}

func finite[T Float](v T, reason string) (T, error) {
	if !isFinite(v) {
		return 0, &NoValueError{Reason: reason}
	}
	return v, nil
}
