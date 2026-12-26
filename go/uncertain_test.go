package energybasic

import (
	"errors"
	"math"
	"strings"
	"testing"
	"time"
)

func near64(a, b float64) bool { return math.Abs(a-b) <= 1e-12+1e-9*math.Abs(b) }

func inputs[T Float](m ...Measured[T]) []Input[T] {
	names := []string{"x", "y", "z", "w"}
	in := make([]Input[T], len(m))
	for i, v := range m {
		in[i] = Input[T]{Name: names[i], Measured: v}
	}
	return in
}

// Scenario: Correlated and exact inputs.
func TestPropagateCorrelatedAndExactInputs(t *testing.T) {
	m := []Measured[float64]{{2, 0.1}, {3, 0.2}, {5, 0.3}}
	g := []float64{3, 2, 1} // f = x*y + z
	r := [][]float64{{1, .5, 0}, {.5, 1, .3}, {0, .3, 1}}
	id := [][]float64{{1, 0, 0}, {0, 1, 0}, {0, 0, 1}}
	out := []Output[float64]{{Value: 11, Gradient: g}}
	want := func(c [][]float64) float64 {
		v := 0.0
		for i := range g {
			for j := range g {
				v += g[i] * g[j] * m[i].StdDev * m[j].StdDev * c[i][j]
			}
		}
		return math.Sqrt(v)
	}
	for _, c := range []struct {
		corr [][]float64
		ref  [][]float64
	}{{nil, id}, {id, id}, {r, r}} {
		res, err := Propagate(inputs(m...), c.corr, out)
		require(t, err == nil && res[0].Err == nil, "%v", err)
		require(t, near64(res[0].StdDev, want(c.ref)), "got %v want %v", res[0].StdDev, want(c.ref))
		require(t, len(res[0].Gradient) == 3 && res[0].Gradient[1] == 2, "gradient %v", res[0].Gradient)
	}
	ex := []Measured[float64]{Exact(2.0), Exact(3.0), Exact(5.0)}
	res, err := Propagate(inputs(ex...), r, out)
	require(t, err == nil && res[0].StdDev == 0 && res[0].Warning == nil, "%v %v", res, err)
	for _, bad := range [][][]float64{{{1, 2, 0}, {2, 1, 0}, {0, 0, 1}}, {{1, .5, 0}, {.4, 1, 0}, {0, 0, 1}}, {{1, 1, 0}, {1, 1, 0}, {0, 0, 2}}, {{1, .9, -.9}, {.9, 1, .9}, {-.9, .9, 1}}, {{1}}} {
		_, badErr := Propagate(inputs(m...), bad, out)
		var ce *BadCorrelationError
		require(t, errors.As(badErr, &ce) && errors.Is(badErr, ErrBadCorrelation), "matrix %v: %v", bad, badErr)
	}
	// Float32 inputs give a float32 result.
	r32, err := Propagate(inputs(Measured[float32]{2, .5}), nil, []Output[float32]{{Value: 4, Gradient: []float32{2}}})
	require(t, err == nil && r32[0].StdDev == 1, "%v %v", r32, err)
}

// Scenario: Invalid standard deviation.
func TestPropagateInvalidStdDev(t *testing.T) {
	for _, s := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := NewMeasured(1.0, s)
		var be *BadStdDevError
		require(t, errors.As(err, &be) && strings.Contains(err.Error(), "std_dev") && errors.Is(err, ErrBadStdDev), "%v: %v", s, err)
		_, err = Propagate(inputs(Exact(1.0), Measured[float64]{1, s}), nil, []Output[float64]{{Gradient: []float64{1, 1}}})
		require(t, errors.As(err, &be) && be.Input == "y" && strings.Contains(err.Error(), "`y`"), "%v: %v", s, err)
	}
	m, err := NewMeasured(1.0, 0.5)
	require(t, err == nil && m.StdDev == 0.5, "%v %v", m, err)
}

// Scenario: Range errors and warnings.
func TestPropagateRangeErrorsAndWarnings(t *testing.T) {
	rng := &Range{Lo: 0, LoOpen: true, Hi: 1, HiOpen: false}
	out := []Output[float64]{{Value: 1, Gradient: []float64{1, 1}}}
	for _, v := range []float64{0, -1, 1.5} {
		in := []Input[float64]{{Name: "n", Measured: Measured[float64]{v, .1}, Range: rng}, {Name: "y", Measured: Exact(1.0)}}
		_, err := Propagate(in, nil, out)
		var ie *InvalidInputError
		require(t, errors.As(err, &ie) && ie.Name == "n" && errors.Is(err, ErrInvalidInput), "%v: %v", v, err)
	}
	in := []Input[float64]{{Name: "n", Measured: Measured[float64]{.9, .1}, Range: rng}, {Name: "y", Measured: Exact(1.0)}}
	res, err := Propagate(in, nil, out)
	require(t, err == nil && res[0].Err == nil && res[0].Warning != nil, "%v %v", res, err)
	require(t, res[0].Warning.Kind == "near_limit" && res[0].Warning.Input == "n", "%v", res[0].Warning)
	require(t, strings.Contains(res[0].Warning.String(), "near_limit: n") && strings.Contains(res[0].String(), "near_limit: n"), "%v", res[0])
	require(t, near64(res[0].StdDev, .1), "%v", res[0].StdDev)
	in[0].Measured.StdDev = .01
	res, err = Propagate(in, nil, out)
	require(t, err == nil && res[0].Warning == nil && !strings.Contains(res[0].String(), "warning"), "%v %v", res, err)
}

func abs1(side []int) []float64 {
	if side[0] == 0 {
		return []float64{1}
	}
	return []float64{-1}
}

// Scenario: Corner gradients and exact seams.
func TestPropagateCornerGradientsAndExactSeams(t *testing.T) {
	seam := func(v, step float64) Output[float64] {
		return Output[float64]{Value: math.Abs(v), Seams: []Seam[float64]{{Decider: []float64{1}, Value: v, Step: step}}, Branch: abs1}
	}
	in := inputs(Measured[float64]{.5, 1})
	res, err := Propagate(in, nil, []Output[float64]{seam(.5, 0)})
	require(t, err == nil && near64(res[0].StdDev, 1) && res[0].Warning != nil && res[0].Warning.Input == "x", "%v %v", res, err)
	res, err = Propagate(in, nil, []Output[float64]{seam(.5, .005)})
	require(t, err == nil && near64(res[0].StdDev, 1.005) && near64(res[0].Gradient[0], 1.005), "%v %v", res, err)
	// Far from the seam: nominal side, no warning.
	res, err = Propagate(in, nil, []Output[float64]{seam(-5, 0)})
	require(t, err == nil && res[0].Warning == nil && res[0].Gradient[0] == -1, "%v %v", res, err)
	// Exact seam input, zero u and zero s: no division by zero.
	res, err = Propagate(inputs(Exact(0.0)), nil, []Output[float64]{seam(0, 0)})
	require(t, err == nil && res[0].StdDev == 0 && res[0].Warning == nil && !math.IsNaN(res[0].Gradient[0]), "%v %v", res, err)
	// Two seams: all four side combinations are compared; the widest gradient wins.
	two := Output[float64]{Value: 0, Seams: []Seam[float64]{
		{Decider: []float64{1, 0}, Value: .1}, {Decider: []float64{0, 1}, Value: .1},
	}, Branch: func(s []int) []float64 { return []float64{[]float64{1, 3}[s[0]], []float64{2, 4}[s[1]]} }}
	res, err = Propagate(inputs(Measured[float64]{0, 1}, Measured[float64]{0, 1}), nil, []Output[float64]{two})
	require(t, err == nil && near64(res[0].StdDev, 5) && res[0].Gradient[0] == 3 && res[0].Gradient[1] == 4, "%v %v", res, err)
	// A cusp within two deviations has no linear spread.
	cusp := seam(.5, 0)
	cusp.Seams[0].Cusp = true
	_, err = Propagate(in, nil, []Output[float64]{cusp})
	var ue *UnavailableError
	require(t, errors.As(err, &ue) && errors.Is(err, ErrUnavailable), "%v", err)
}

// Scenario: Jump availability.
func TestPropagateJumpAvailability(t *testing.T) {
	jump := Output[float64]{Value: 1, Seams: []Seam[float64]{{Decider: []float64{1}, Value: .5, Step: .5}}, Branch: abs1}
	smooth := Output[float64]{Value: 2, Gradient: []float64{3}}
	in := inputs(Measured[float64]{.5, 1})
	res, err := Propagate(in, nil, []Output[float64]{jump, smooth})
	var ue *UnavailableError
	require(t, err == nil && errors.As(res[0].Err, &ue) && ue.Reason != "", "%v %v", res, err)
	require(t, math.IsNaN(res[0].StdDev) && math.IsNaN(res[0].Gradient[0]), "%v", res[0])
	require(t, res[1].Err == nil && near64(res[1].StdDev, 3), "%v", res[1])
	require(t, strings.Contains(res[0].String(), "unavailable"), "%v", res[0])
	res, err = Propagate(in, nil, []Output[float64]{jump})
	require(t, errors.As(err, &ue) && errors.Is(err, ErrUnavailable) && res[0].Err != nil, "%v %v", res, err)
	// A step exactly at 1 % of the width is a corner.
	edge := jump
	edge.Seams = []Seam[float64]{{Decider: []float64{1}, Value: .5, Step: .01}}
	res, err = Propagate(in, nil, []Output[float64]{edge})
	require(t, err == nil && near64(res[0].StdDev, 1.01), "%v %v", res, err)
	// A non-finite slope of an uncertain input is unavailable; the same slope of an exact input is not.
	inf := Output[float64]{Gradient: []float64{math.Inf(1)}}
	_, err = Propagate(in, nil, []Output[float64]{inf})
	require(t, errors.As(err, &ue), "%v", err)
	res, err = Propagate(inputs(Exact(1.0)), nil, []Output[float64]{inf})
	require(t, err == nil && res[0].StdDev == 0, "%v %v", res, err)
}

// Scenario: Propagation guardrails.
func TestPropagateGuardrails(t *testing.T) {
	start := time.Now()
	for i := 0; i < 1000; i++ {
		_, err := Propagate(inputs(Measured[float64]{1, .1}), nil, []Output[float64]{{Gradient: []float64{1}}})
		require(t, err == nil, "%v", err)
	}
	require(t, time.Since(start) < time.Minute, "too slow")
}
