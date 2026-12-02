package energybasic

import "testing"

func sineCalls[T Float]() map[string]func([]T) (T, error) {
	return map[string]func([]T) (T, error){
		"hdd_single_sine": func(a []T) (T, error) { return HddSingleSine(a[0], a[1], a[2]) }, "cdd_single_sine": func(a []T) (T, error) { return CddSingleSine(a[0], a[1], a[2]) },
		"hdd_double_sine": func(a []T) (T, error) { return HddDoubleSine(a[0], a[1], a[2], a[3]) }, "cdd_double_sine": func(a []T) (T, error) { return CddDoubleSine(a[0], a[1], a[2], a[3]) },
		"cdd_single_sine_horizontal": func(a []T) (T, error) { return CddSingleSineHorizontal(a[0], a[1], a[2], a[3]) }, "cdd_single_sine_vertical": func(a []T) (T, error) { return CddSingleSineVertical(a[0], a[1], a[2], a[3]) },
		"cdd_double_sine_horizontal": func(a []T) (T, error) { return CddDoubleSineHorizontal(a[0], a[1], a[2], a[3], a[4]) }, "cdd_double_sine_vertical": func(a []T) (T, error) { return CddDoubleSineVertical(a[0], a[1], a[2], a[3], a[4]) },
	}
}

func TestCddDoubleSineReplay(t *testing.T) {
	sineSeriesReplay[float64](t)
	sineSeriesReplay[float32](t)
}

func TestSineHeatingMinusCoolingIsBaseMinusMean(t *testing.T) {
	for _, c := range [][3]float64{{-5, 10, 15}, {0, 20, 12}, {2, 8, 5}, {-3, 3, 0}} {
		h, err1 := HddSingleSine(c[0], c[1], c[2])
		k, err2 := CddSingleSine(c[0], c[1], c[2])
		if err1 != nil || err2 != nil {
			t.Fatalf("%v %v", err1, err2)
		}
		if d := h - k - (c[2] - (c[0]+c[1])/2); d > 1e-9 || d < -1e-9 {
			t.Errorf("case %v: diff %g", c, d)
		}
	}
}

func TestSineOutsideRangeEqualsMeanMethod(t *testing.T) {
	h, err := HddSingleSine(0.0, 10.0, 20.0)
	if err != nil || h != 15 {
		t.Errorf("hdd above range: %g %v", h, err)
	}
	k, err := CddSingleSine(0.0, 10.0, -5.0)
	if err != nil || k != 10 {
		t.Errorf("cdd below range: %g %v", k, err)
	}
}
