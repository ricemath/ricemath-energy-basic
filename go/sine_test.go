package energybasic

import "testing"

func sineCalls[T Float]() map[string]func([]T) (T, error) {
	return map[string]func([]T) (T, error){
		"hdd_single_sine":            func(a []T) (T, error) { return HddSingleSine(a[0], a[1], a[2]) },
		"cdd_single_sine":            func(a []T) (T, error) { return CddSingleSine(a[0], a[1], a[2]) },
		"hdd_double_sine":            func(a []T) (T, error) { return HddDoubleSine(a[0], a[1], a[2], a[3]) },
		"cdd_double_sine":            func(a []T) (T, error) { return CddDoubleSine(a[0], a[1], a[2], a[3]) },
		"cdd_single_sine_horizontal": func(a []T) (T, error) { return CddSingleSineHorizontal(a[0], a[1], a[2], a[3]) },
		"cdd_single_sine_vertical":   func(a []T) (T, error) { return CddSingleSineVertical(a[0], a[1], a[2], a[3]) },
		"cdd_double_sine_horizontal": func(a []T) (T, error) { return CddDoubleSineHorizontal(a[0], a[1], a[2], a[3], a[4]) },
		"cdd_double_sine_vertical":   func(a []T) (T, error) { return CddDoubleSineVertical(a[0], a[1], a[2], a[3], a[4]) },
	}
}

func TestCddDoubleSineReplay(t *testing.T) {
	sineSeriesReplay[float64](t)
	sineSeriesReplay[float32](t)
}
