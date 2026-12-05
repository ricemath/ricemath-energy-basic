package energybasic

import "testing"

func rcNode[T Float](a []T) *TwoNode[T] { return &TwoNode[T]{a[0], a[1], a[2], a[3], a[4]} }
func rcComponent(s string) int {
	if s == "mass" || s == "short" {
		return 1
	}
	return 0
}
func TestTwoNodeSteadyReplay(t *testing.T) { rc2Replay[float64](t); rc2Replay[float32](t) }
func rc2Replay[T Float](t *testing.T) {
	rcReplay(t, "two_node_steady", 124, func(v string, a []T, _ [][]T) (T, error) {
		p, e := TwoNodeSteady(rcNode(a), a[5], a[6], a[7])
		return p[rcComponent(v)], e
	})
	rcReplay(t, "two_node_time_constants", 31, func(v string, a []T, _ [][]T) (T, error) {
		p, e := TwoNodeTimeConstants(rcNode(a))
		return p[rcComponent(v)], e
	})
	rcReplay(t, "two_node_step", 277, func(v string, a []T, _ [][]T) (T, error) {
		p, e := TwoNodeStep(rcNode(a), a[5], [2]T{a[6], a[7]}, a[8], a[9], a[10])
		return p[rcComponent(v)], e
	})
	rcSeriesReplay[T](t, "rc2", 3513, func(col func(string) string, a []T, l [][]T) (T, error) {
		out := make([][2]T, len(l[0]))
		err := TwoNodeSimulate(rcNode(a), a[5], [2]T{a[6], a[7]}, l[0], l[1], l[2], out)
		return out[len(out)-1][rcComponent(col("variant"))], err
	})
}
