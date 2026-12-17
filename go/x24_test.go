package energybasic

import (
	"errors"
	"math"
	"strings"
	"testing"
)

// x24Replay replays the rows of a tests/data file of the Rust crate with run, which gives the result.
func x24Replay[T Float](t *testing.T, name string, count int, tol float64, run func(f []string) ([]T, []T, error)) {
	lines := strings.Split(strings.TrimRight(string(repoFile(t, "tests/data/"+name)), "\n"), "\n")[1:]
	require(t, len(lines) == count, "rows %d", len(lines))
	for _, line := range lines {
		got, want, err := run(strings.Split(line, "\t"))
		require(t, err == nil && len(got) == len(want), "%v: %s", err, line)
		for i := range got {
			require(t, math.Abs(float64(got[i]-want[i])) <= tol*math.Max(math.Abs(float64(want[i])), 1), "%v != %v: %s", got[i], want[i], line)
		}
	}
}

func x24Iso[T Float](f []string) ([]T, []T, error) {
	a, b, want := args[T](f[2]), args[T](f[1]), args[T](f[3])
	if f[0] == "split" {
		s, err := Iso13790GainSplit(a[0], a[1], a[2], a[3], a[4], a[5], a[6])
		return s[:], want, err
	}
	building := &FiveRoneC[T]{b[0], b[1], b[2], b[3], b[4], b[5]}
	input := &FiveRoneCInput[T]{TSup: a[2], TExt: a[3], PhiAir: a[4], PhiSurface: a[5], PhiMass: a[6]}
	step, scale := Iso13790FiveRoneCStepExact[T], T(1)
	switch f[0] {
	case "demand":
		d, err := Iso13790FiveRoneCDemandCn(building, a[0], a[1], input, a[7])
		scale = (b[0] + b[1]) * 20
		return []T{d / scale}, []T{want[0] / scale}, err
	case "cn":
		step = Iso13790FiveRoneCStepCn[T]
	}
	s, err := step(building, a[0], a[1], input)
	return []T{s.MassEnd, s.MassMean, s.Surface, s.Air}, want, err
}

func x24Net[T Float](f []string) ([]T, []T, error) {
	p := strings.Split(f[2], "|")
	c, flat, heat, tOut, state, dt := args[T](p[0]), args[T](p[2]), args[T](p[3]), args[T](p[4])[0], args[T](p[5]), args[T](p[6])[0]
	net := &RcNetwork[T]{Capacitance: c, GOut: args[T](p[1]), G: make([][]T, len(c))}
	for i := range net.G {
		net.G[i] = flat[i*len(c) : (i+1)*len(c)]
	}
	var got []T
	var err error
	switch f[0] {
	case "exact":
		got, err = RcNetworkStepExact(net, dt, state, tOut, heat)
	case "cn":
		got, err = RcNetworkStepCn(net, dt, state, tOut, heat)
	case "steady":
		got, err = RcNetworkSteady(net, tOut, heat)
	default:
		got, err = RcNetworkTimeConstants(net)
	}
	return got, args[T](f[3]), err
}

func TestIso13790AndRcNetworkReplayRustFixtures(t *testing.T) {
	x24Replay(t, "iso13790.tsv", 62, 1e-12, x24Iso[float64])
	x24Replay(t, "iso13790.tsv", 62, 1e-4, x24Iso[float32])
	x24Replay(t, "rc_network.tsv", 14, 1e-12, x24Net[float64])
	x24Replay(t, "rc_network.tsv", 14, 1e-4, x24Net[float32])
}

func TestIso13790AndRcNetworkNameBadInputs(t *testing.T) {
	var e *InvalidInputError
	b := &FiveRoneC[float64]{60, 1500, 25, 1100, 90, 16.5e6}
	_, err := Iso13790FiveRoneCStepCn(b, -1, 18, &FiveRoneCInput[float64]{})
	require(t, errors.As(err, &e) && e.Name == "dt", "dt: %v", err)
	_, err = Iso13790GainSplit(1., 0, 1.5, 1, 4, 0, 8)
	require(t, errors.As(err, &e) && e.Name == "air_fraction", "air_fraction: %v", err)
	net := &RcNetwork[float64]{Capacitance: []float64{1, 1}, GOut: []float64{0, 0}, G: [][]float64{{0, 0}, {0, 0}}}
	_, err = RcNetworkSteady(net, 0, []float64{0, 0})
	require(t, errors.Is(err, ErrNoValue), "no path: %v", err)
	net.G[0][1] = 1
	_, err = RcNetworkStepCn(net, 1, []float64{0, 0}, 0, []float64{0, 0})
	require(t, errors.As(err, &e) && e.Name == "g", "asymmetric: %v", err)
}
