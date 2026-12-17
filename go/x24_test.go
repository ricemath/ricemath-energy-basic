package energybasic

import (
	"errors"
	"math"
	"strings"
	"testing"
)

// x24Rows returns the data rows of a tests/data file of the Rust crate (first line is a comment).
func x24Rows(t *testing.T, name string) [][]string {
	var rows [][]string
	for _, line := range strings.Split(strings.TrimRight(string(repoFile(t, "tests/data/"+name)), "\n"), "\n")[1:] {
		rows = append(rows, strings.Split(line, "\t"))
	}
	return rows
}

func x24Close[T Float](t *testing.T, got, want []T, tol float64, line string) {
	require(t, len(got) == len(want), "length: %s", line)
	for i := range got {
		require(t, math.Abs(float64(got[i])-float64(want[i])) <= tol*math.Max(math.Abs(float64(want[i])), 1), "%v != %v: %s", got[i], want[i], line)
	}
}

func x24Replay[T Float](t *testing.T, tol float64) {
	rows := x24Rows(t, "iso13790.tsv")
	require(t, len(rows) == 62, "rows %d", len(rows))
	for _, f := range rows {
		line, want := strings.Join(f, " "), args[T](f[3])
		var got []T
		var err error
		if a := args[T](f[2]); f[0] == "split" {
			var s [3]T
			s, err = Iso13790GainSplit(a[0], a[1], a[2], a[3], a[4], a[5], a[6])
			got = s[:]
		} else {
			b := args[T](f[1])
			building := &FiveRoneC[T]{b[0], b[1], b[2], b[3], b[4], b[5]}
			input := &FiveRoneCInput[T]{TSup: a[2], TExt: a[3], PhiAir: a[4], PhiSurface: a[5], PhiMass: a[6]}
			var s FiveRoneCState[T]
			switch f[0] {
			case "demand":
				var d T
				d, err = Iso13790FiveRoneCDemandCn(building, a[0], a[1], input, a[7])
				got, want = []T{d / T((b[0]+b[1])*20)}, []T{want[0] / T((b[0]+b[1])*20)}
			case "cn":
				s, err = Iso13790FiveRoneCStepCn(building, a[0], a[1], input)
				got = []T{s.MassEnd, s.MassMean, s.Surface, s.Air}
			default:
				s, err = Iso13790FiveRoneCStepExact(building, a[0], a[1], input)
				got = []T{s.MassEnd, s.MassMean, s.Surface, s.Air}
			}
		}
		require(t, err == nil, "%v", err)
		x24Close(t, got, want, tol, line)
	}
	rows = x24Rows(t, "rc_network.tsv")
	require(t, len(rows) == 14, "rows %d", len(rows))
	for _, f := range rows {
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
		require(t, err == nil, "%v", err)
		x24Close(t, got, args[T](f[3]), tol, f[0]+" "+f[2])
	}
}

func TestIso13790AndRcNetworkReplayRustFixtures(t *testing.T) {
	x24Replay[float64](t, 1e-12)
	x24Replay[float32](t, 1e-4)
}

func TestIso13790AndRcNetworkNameBadInputs(t *testing.T) {
	b, in := &FiveRoneC[float64]{60, 1500, 25, 1100, 90, 16.5e6}, &FiveRoneCInput[float64]{}
	var e *InvalidInputError
	_, err := Iso13790FiveRoneCStepCn(b, -1, 18, in)
	require(t, errors.As(err, &e) && e.Name == "dt", "dt: %v", err)
	same, err := Iso13790FiveRoneCStepExact(b, 0, 18, in)
	require(t, err == nil && same.MassEnd == 18 && same.MassMean == 18, "zero step %v %v", same, err)
	_, err = Iso13790GainSplit(1., 0, 1.5, 1, 4, 0, 8)
	require(t, errors.As(err, &e) && e.Name == "air_fraction", "air_fraction: %v", err)
	split, err := Iso13790GainSplit(100., 0, .5, 1, 4, 0, 8)
	require(t, err == nil && split == [3]float64{50, 37.5, 12.5}, "split %v %v", split, err)
	net := &RcNetwork[float64]{Capacitance: []float64{1, 1}, GOut: []float64{0, 0}, G: [][]float64{{0, 0}, {0, 0}}}
	_, err = RcNetworkSteady(net, 0, []float64{0, 0})
	require(t, errors.Is(err, ErrNoValue), "no path: %v", err)
	net.G[0][1] = 1
	_, err = RcNetworkStepCn(net, 1, []float64{0, 0}, 0, []float64{0, 0})
	require(t, errors.As(err, &e) && e.Name == "g", "asymmetric: %v", err)
}
