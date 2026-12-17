package energybasic

import (
	"errors"
	"math"
	"strings"
	"testing"
)

// x24Lines returns the data rows of a tests/data file of the Rust crate (first line is a comment).
func x24Lines(t *testing.T, name string) [][]string {
	t.Helper()
	data := repoFile(t, "tests/data/"+name)
	var rows [][]string
	for i, line := range strings.Split(strings.TrimRight(string(data), "\n"), "\n") {
		if i > 0 {
			rows = append(rows, strings.Split(line, "\t"))
		}
	}
	return rows
}

func x24Close[T Float](t *testing.T, got T, want T, tol float64, line string) {
	t.Helper()
	g, w := float64(got), float64(want)
	require(t, math.Abs(g-w) <= tol*math.Max(math.Abs(w), 1), "%v != %v: %s", g, w, line)
}

func x24Iso[T Float](t *testing.T, tol float64) {
	rows := x24Lines(t, "iso13790.tsv")
	require(t, len(rows) == 62, "rows %d", len(rows))
	for _, f := range rows {
		line := strings.Join(f, "\t")
		want := args[T](f[3])
		if f[0] == "split" {
			a := args[T](f[2])
			got, err := Iso13790GainSplit(a[0], a[1], a[2], a[3], a[4], a[5], a[6])
			require(t, err == nil, "%v", err)
			for i := range got {
				x24Close(t, got[i], want[i], tol, line)
			}
			continue
		}
		b, s := args[T](f[1]), args[T](f[2])
		building := &FiveRoneC[T]{b[0], b[1], b[2], b[3], b[4], b[5]}
		input := &FiveRoneCInput[T]{TSup: s[2], TExt: s[3], PhiAir: s[4], PhiSurface: s[5], PhiMass: s[6]}
		if f[0] == "demand" {
			got, err := Iso13790FiveRoneCDemandCn(building, s[0], s[1], input, s[7])
			require(t, err == nil, "%v", err)
			scale := (float64(b[0]) + float64(b[1])) * 20
			require(t, math.Abs(float64(got)-float64(want[0])) <= tol*scale, "demand: %s", line)
			continue
		}
		step := Iso13790FiveRoneCStepExact[T]
		if f[0] == "cn" {
			step = Iso13790FiveRoneCStepCn[T]
		}
		got, err := step(building, s[0], s[1], input)
		require(t, err == nil, "%v", err)
		for i, v := range []T{got.MassEnd, got.MassMean, got.Surface, got.Air} {
			x24Close(t, v, want[i], tol, line)
		}
	}
}

func x24Net[T Float](key string) (*RcNetwork[T], []T, T, []T, T) {
	f := strings.Split(key, "|")
	c, gOut, flat := args[T](f[0]), args[T](f[1]), args[T](f[2])
	n := len(c)
	net := &RcNetwork[T]{Capacitance: c, GOut: gOut, G: make([][]T, n)}
	for i := range net.G {
		net.G[i] = flat[i*n : (i+1)*n]
	}
	return net, args[T](f[3]), args[T](f[4])[0], args[T](f[5]), args[T](f[6])[0]
}

func x24Network[T Float](t *testing.T, tol float64) {
	rows := x24Lines(t, "rc_network.tsv")
	require(t, len(rows) == 14, "rows %d", len(rows))
	for _, f := range rows {
		net, heat, tOut, state, dt := x24Net[T](f[2])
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
		want := args[T](f[3])
		require(t, len(got) == len(want), "length")
		for i := range got {
			x24Close(t, got[i], want[i], tol, f[0]+" "+f[2])
		}
	}
}

func TestIso13790ReplaysRustFixtures(t *testing.T) {
	x24Iso[float64](t, 1e-12)
	x24Iso[float32](t, 1e-4)
}

func TestRcNetworkReplaysRustFixtures(t *testing.T) {
	x24Network[float64](t, 1e-12)
	x24Network[float32](t, 1e-4)
}

func TestIso13790AndRcNetworkNameBadInputs(t *testing.T) {
	b := &FiveRoneC[float64]{60, 1500, 25, 1100, 90, 16.5e6}
	in := &FiveRoneCInput[float64]{}
	_, err := Iso13790FiveRoneCStepCn(b, -1, 18, in)
	var e *InvalidInputError
	require(t, errors.As(err, &e) && e.Name == "dt", "dt: %v", err)
	_, err = Iso13790FiveRoneCStepExact(b, 1, math.NaN(), in)
	require(t, errors.As(err, &e) && e.Name == "mass", "mass: %v", err)
	same, err := Iso13790FiveRoneCStepExact(b, 0, 18, in)
	require(t, err == nil && same.MassEnd == 18 && same.MassMean == 18, "zero step %v %v", same, err)
	_, err = Iso13790GainSplit(1., 0, 1.5, 1, 4, 0, 8)
	require(t, errors.As(err, &e) && e.Name == "air_fraction", "air_fraction: %v", err)
	split, err := Iso13790GainSplit(100., 0, .5, 1, 4, 0, 8)
	require(t, err == nil && split == [3]float64{50, 37.5, 12.5}, "split %v %v", split, err)
	net := &RcNetwork[float64]{Capacitance: []float64{1, 1}, GOut: []float64{0, 0}, G: [][]float64{{0, 0}, {0, 0}}}
	_, err = RcNetworkSteady(net, 0, []float64{0, 0})
	require(t, errors.Is(err, ErrNoValue), "no path: %v", err)
	_, err = RcNetworkSteady(&RcNetwork[float64]{}, 0, nil)
	require(t, errors.As(err, &e) && e.Name == "net", "empty: %v", err)
	net.G[0][1] = 1
	_, err = RcNetworkStepCn(net, 1, []float64{0, 0}, 0, []float64{0, 0})
	require(t, errors.As(err, &e) && e.Name == "g", "asymmetric: %v", err)
}
