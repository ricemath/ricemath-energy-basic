package energybasic

import (
	"errors"
	"fmt"
	"math"
)

// Measured is a nominal value and a finite, nonnegative standard deviation in the unit of the value.
// For temperatures the standard deviation is a difference.
type Measured[T Float] struct{ Value, StdDev T }

// NewMeasured builds a measurement. It returns *BadStdDevError for a negative, infinite or NaN StdDev.
func NewMeasured[T Float](value, stdDev T) (Measured[T], error) {
	m := Measured[T]{Value: value, StdDev: stdDev}
	if err := m.Validate(""); err != nil {
		return Measured[T]{}, err
	}
	return m, nil
}

// Exact builds an input with no uncertainty.
func Exact[T Float](value T) Measured[T] { return Measured[T]{Value: value} }

// Validate checks StdDev. The name is the input named in the error, or empty.
func (m Measured[T]) Validate(name string) error {
	if !isFinite(m.StdDev) || m.StdDev < 0 {
		return &BadStdDevError{Input: name}
	}
	return nil
}

// ErrBadStdDev identifies a negative, infinite or NaN standard deviation.
var ErrBadStdDev = errors.New("bad std_dev")

// ErrBadCorrelation identifies an invalid correlation matrix.
var ErrBadCorrelation = errors.New("bad correlation")

// ErrUnavailable identifies an output with no finite linear uncertainty.
var ErrUnavailable = errors.New("unavailable")

// BadStdDevError names the input whose std_dev is negative, infinite or NaN; Input is empty at construction.
type BadStdDevError struct{ Input string }

func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input `" + e.Input + "` is negative, infinite or NaN"
}

// Is reports whether target is ErrBadStdDev or ErrInvalidInput.
func (e *BadStdDevError) Is(target error) bool {
	return target == ErrBadStdDev || target == ErrInvalidInput
}

// BadCorrelationError explains why a correlation matrix is invalid.
type BadCorrelationError struct{ Reason string }

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// Is reports whether target is ErrBadCorrelation or ErrInvalidInput.
func (e *BadCorrelationError) Is(target error) bool {
	return target == ErrBadCorrelation || target == ErrInvalidInput
}

// UnavailableError explains why an output has no finite linear uncertainty.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// Is reports whether target is ErrUnavailable.
func (e *UnavailableError) Is(target error) bool { return target == ErrUnavailable }

// Warning names an input that two standard deviations bring to a limit or a formula seam.
type Warning struct{ Kind, Input string }

// String formats the warning as "near_limit: input".
func (w Warning) String() string { return w.Kind + ": " + w.Input }

func nearLimit(input string) *Warning {
	if input == "" {
		return nil
	}
	return &Warning{Kind: "near_limit", Input: input}
}

// Result is one output: nominal value, standard deviation, complete gradient in input order, a warning, and Err.
// When Err is set, StdDev and Gradient are NaN and Err is an *UnavailableError.
type Result[T Float] struct {
	Value, StdDev T
	Gradient      []T
	Warning       *Warning
	Err           error
}

// String formats the result as "value +/- std_dev (warning: near_limit: input)".
func (r Result[T]) String() string {
	if r.Err != nil {
		return fmt.Sprint(r.Value, " ", r.Err)
	}
	s := fmt.Sprint(r.Value, " +/- ", r.StdDev)
	if r.Warning != nil {
		s += " (warning: " + r.Warning.String() + ")"
	}
	return s
}

// Range is the allowed interval of an input. Lo and Hi may be infinite; Open excludes the end.
type Range struct {
	Lo, Hi         float64
	LoOpen, HiOpen bool
}

func (r Range) contains(v float64) bool {
	return !(v < r.Lo || r.LoOpen && v <= r.Lo || v > r.Hi || r.HiOpen && v >= r.Hi)
}

// leaves reports whether the two-standard-deviation interval reaches or leaves the range.
func (r Range) leaves(v, u float64) bool {
	lo, hi := v-2*u, v+2*u
	return (r.LoOpen && lo <= r.Lo || !r.LoOpen && lo < r.Lo) || (r.HiOpen && hi >= r.Hi || !r.HiOpen && hi > r.Hi)
}

// Input is a named measurement with an optional range.
type Input[T Float] struct {
	Name     string
	Measured Measured[T]
	Range    *Range
}

// Seam is a place where the formula changes. Decider is the gradient of the quantity that decides the
// branch, Value its nominal value (negative selects side 1, otherwise side 0), Step the value above
// minus the value below, and Cusp marks two unbounded slopes.
type Seam[T Float] struct {
	Decider     []T
	Value, Step T
	Cusp        bool
}

// Output is one output of a calculation. Without Seams the Gradient is used. With Seams, Branch
// returns the complete gradient for a side (0 or 1) at every seam, in Seams order.
type Output[T Float] struct {
	Value    T
	Gradient []T
	Seams    []Seam[T]
	Branch   func(sides []int) []T
}

// Propagate combines input uncertainties through the outputs' gradients. A nil correlation is the
// identity. It returns an error for an invalid standard deviation, correlation or range, and when
// no output is available. Unavailable outputs carry Err and NaN; the others stay usable.
func Propagate[T Float](in []Input[T], correlation [][]T, outs []Output[T]) ([]Result[T], error) {
	n := len(in)
	u := make([]float64, n)
	for i, x := range in {
		if err := x.Measured.Validate(x.Name); err != nil {
			return nil, err
		}
		u[i] = float64(x.Measured.StdDev)
	}
	l, err := factor(correlation, n)
	if err != nil {
		return nil, err
	}
	warning, err := checkRanges(in, u)
	if err != nil {
		return nil, err
	}
	names := make([]string, n)
	for i, x := range in {
		names[i] = x.Name
	}
	res := make([]Result[T], len(outs))
	available := 0
	for k, o := range outs {
		g, w, err := outputGradient(o, u, l, names)
		if err == nil {
			err = finiteGradient(g, u, names)
		}
		if err == nil && (o.Gradient != nil || len(o.Seams) > 0) {
			w2 := warning
			if w2 == nil {
				w2 = w
			}
			r, e := usable(o, g, u, l, w2)
			if e == nil {
				res[k] = r
				available++
				continue
			}
			err = e
		}
		if err == nil {
			err = &UnavailableError{Reason: "output has no gradient"}
		}
		res[k] = unavailable(o, n, err)
	}
	if available == 0 && len(outs) > 0 {
		var ue *UnavailableError
		if errors.As(res[0].Err, &ue) {
			return res, ue
		}
		return res, res[0].Err
	}
	return res, nil
}

func unavailable[T Float](o Output[T], n int, err error) Result[T] {
	nan := make([]T, n)
	for i := range nan {
		nan[i] = T(math.NaN())
	}
	return Result[T]{Value: o.Value, StdDev: T(math.NaN()), Gradient: nan, Err: err}
}

func checkRanges[T Float](in []Input[T], u []float64) (*Warning, error) {
	var warning *Warning
	for i, x := range in {
		if x.Range == nil {
			continue
		}
		v := float64(x.Measured.Value)
		if !x.Range.contains(v) {
			return nil, &InvalidInputError{Name: x.Name, Reason: "must be within its allowed range"}
		}
		if u[i] > 0 && warning == nil && x.Range.leaves(v, u[i]) {
			warning = nearLimit(x.Name)
		}
	}
	return warning, nil
}

func usable[T Float](o Output[T], g, u []float64, l [][]float64, w *Warning) (Result[T], error) {
	sd := deviation(g, u, l)
	if math.IsNaN(sd) || math.IsInf(sd, 0) {
		return Result[T]{}, &UnavailableError{Reason: "output standard deviation is not finite"}
	}
	out := make([]T, len(g))
	for i := range g {
		out[i] = T(g[i])
	}
	return Result[T]{Value: o.Value, StdDev: T(sd), Gradient: out, Warning: w}, nil
}

func finiteGradient(g, u []float64, names []string) error {
	for i, x := range g {
		if (math.IsNaN(x) || math.IsInf(x, 0)) && u[i] > 0 {
			return &UnavailableError{Reason: "input " + names[i] + " has no finite single derivative"}
		}
	}
	return nil
}

func toF64[T Float](v []T, n int) []float64 {
	g := make([]float64, n)
	for i := range g {
		if i < len(v) {
			g[i] = float64(v[i])
		} else {
			g[i] = math.NaN()
		}
	}
	return g
}

// outputGradient picks the gradient of one output. At seams within two standard deviations it compares
// the complete gradients of all side combinations and keeps the widest, scaled by (u+s)/u.
func outputGradient[T Float](o Output[T], u []float64, l [][]float64, names []string) ([]float64, *Warning, error) {
	n := len(u)
	if len(o.Seams) == 0 || o.Branch == nil {
		return toF64(o.Gradient, n), nil, nil
	}
	sides := make([]int, len(o.Seams))
	var near []int
	var warning *Warning
	step := 0.0
	for k, s := range o.Seams {
		d := toF64(s.Decider, n)
		spread := deviation(d, u, l)
		v := float64(s.Value)
		if !(spread > 0 && math.Abs(v) <= 2*spread) {
			if v < 0 {
				sides[k] = 1
			}
			continue
		}
		if s.Cusp {
			return nil, nil, &UnavailableError{Reason: "input " + names[widest(d, u)] + " has no finite single derivative"}
		}
		near = append(near, k)
		step += math.Abs(float64(s.Step))
		if warning == nil {
			warning = nearLimit(names[widest(d, u)])
		}
	}
	if len(near) == 0 {
		return toF64(o.Branch(sides), n), nil, nil
	}
	best, width, err := widestSide(o, sides, near, u, l, names)
	if err != nil {
		return nil, nil, err
	}
	if step > 0.01*width {
		return nil, nil, &UnavailableError{Reason: "output jumps across a formula seam"}
	}
	scale := 1.0
	if width > 0 {
		scale = (width + step) / width
	}
	for i := range best {
		best[i] *= scale
	}
	return best, warning, nil
}

func widestSide[T Float](o Output[T], sides, near []int, u []float64, l [][]float64, names []string) (widest []float64, span float64, failure error) {
	var best []float64
	width := -1.0
	for mask := 0; mask < 1<<len(near); mask++ {
		for j, k := range near {
			sides[k] = mask >> j & 1
		}
		g := toF64(o.Branch(sides), len(u))
		if err := finiteGradient(g, u, names); err != nil {
			return nil, 0, err
		}
		if w := deviation(g, u, l); w > width {
			width, best = w, g
		}
	}
	return best, width, nil
}

func widest(d, u []float64) int {
	pick, top := 0, -1.0
	for i := range d {
		if a := math.Abs(d[i] * u[i]); a > top {
			pick, top = i, a
		}
	}
	return pick
}

// factor validates the correlation matrix and returns its lower Cholesky factor; nil gives identity.
func factor[T Float](r [][]T, n int) ([][]float64, error) {
	a, err := corrMatrix(r, n)
	if err != nil {
		return nil, err
	}
	return cholesky(a)
}

func corrMatrix[T Float](r [][]T, n int) ([][]float64, error) {
	bad := func(reason string) error { return &BadCorrelationError{Reason: reason} }
	a := make([][]float64, n)
	for i := range a {
		a[i] = make([]float64, n)
		for j := range a[i] {
			switch {
			case r == nil:
				if i == j {
					a[i][j] = 1
				}
			case len(r) != n || len(r[i]) != n:
				return nil, bad("must be square with one row and column for each input")
			default:
				a[i][j] = float64(r[i][j])
			}
		}
	}
	for i := range a {
		for j, v := range a[i] {
			if math.IsNaN(v) || math.IsInf(v, 0) || math.Abs(v) > 1 || v != a[j][i] || i == j && v != 1 {
				return nil, bad("must be finite, symmetric and have unit diagonal")
			}
		}
	}
	return a, nil
}

func cholesky(a [][]float64) ([][]float64, error) {
	bad := func(reason string) error { return &BadCorrelationError{Reason: reason} }
	n := len(a)
	const tol = 64 * 0x1p-52
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for i := 0; i < n; i++ {
		for j := 0; j <= i; j++ {
			v := a[i][j]
			for k := 0; k < j; k++ {
				v -= l[i][k] * l[j][k]
			}
			switch {
			case i == j:
				if v < -tol {
					return nil, bad("must be positive semidefinite")
				}
				l[i][j] = math.Sqrt(math.Max(v, 0))
			case l[j][j] > 0:
				l[i][j] = v / l[j][j]
			case math.Abs(v) > tol:
				return nil, bad("must be positive semidefinite")
			}
		}
	}
	return l, nil
}

// deviation is sqrt(g' D R D g) from the Cholesky factor, never negative.
func deviation(g, u []float64, l [][]float64) float64 {
	result := 0.0
	for j := range g {
		term := 0.0
		for i := j; i < len(g); i++ {
			if u[i] != 0 {
				term += g[i] * u[i] * l[i][j]
			}
		}
		result = math.Hypot(result, term)
	}
	return result
}
