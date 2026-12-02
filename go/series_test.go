package energybasic

import (
	"errors"
	"io/fs"
	"math"
	"os"
	"reflect"
	"regexp"
	"strings"
	"testing"
)

func seriesReplay[T Float](t *testing.T) {
	for name, f := range map[string]func([]T, T) (T, error){"hdd_hourly": HddHourly[T], "cdd_hourly": CddHourly[T]} {
		r := replay(t, name, func(_ string, a []T, l [][]T) (T, error) { return f(l[0], a[0]) })
		t.Logf("%s: %+v", name, r)
		require(t, r.Rows == 29 && r.ErrorRows == 9 && r.XRows == 0, "%+v", r)
	}
	r := replay(t, "degree_day_sum", func(v string, a []T, l [][]T) (T, error) {
		p := strings.Split(v, "/")
		kind := DegreeDayKindHeating
		if p[0] == "cooling" {
			kind = DegreeDayKindCooling
		}
		method := map[string]DailyMethod{"mean": DailyMethodMean, "met_office": DailyMethodMetOffice, "single_sine": DailyMethodSingleSine}[p[1]]
		days := make([][2]T, len(l[0])/2)
		for i := range days {
			days[i] = [2]T{l[0][2*i], l[0][2*i+1]}
		}
		return DegreeDaySum(days, a[0], kind, method)
	})
	t.Logf("degree_day_sum: %+v", r)
	require(t, r.Rows == 61 && r.ErrorRows == 7 && r.XRows == 0, "%+v", r)
	replayBins[T](t)
}

func replayBins[T Float](t *testing.T) {
	suffix := ""
	if is32[T]() {
		suffix = "_f32"
	}
	data, err := os.ReadFile("../tests/data/bins" + suffix + ".tsv")
	require(t, err == nil, "%v", err)
	r := replayReport{}
	counts := map[string]int{}
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		require(t, len(f) == 10, "columns: %s", line)
		a, temps, h := binNumbers[T](f[2]), binNumbers[T](f[3]), binNumbers[T](f[4])
		before := append([]T(nil), h...)
		kind := DegreeDayKindHeating
		if f[1] == "cooling" {
			kind = DegreeDayKindCooling
		}
		y, err := binCall(f[0], temps, h, a, kind)
		r.Rows++
		counts[f[0]]++
		if f[5] != "-" {
			r.ErrorRows++
			var e *InvalidInputError
			require(t, f[5] == "NoValue" && errors.Is(err, ErrNoValue) || errors.As(err, &e) && f[5] == "InvalidInput:"+e.Name, "%s: %v", line, err)
			for i := range h {
				require(t, math.Float64bits(float64(h[i])) == math.Float64bits(float64(before[i])), "mutated on error: %s", line)
			}
			continue
		}
		require(t, err == nil, "%s: %v", line, err)
		o, x := comma[float64](f[6]), comma[float64](f[9])
		scale := num(f[7])
		bound := num(f[8]) * float64(epsilon[T]()) * scale
		require(t, len(y) == len(o) && len(y) == len(x), "shape %s", line)
		for i, v := range y {
			require(t, math.Abs(float64(v)-o[i]) <= bound && math.Abs(float64(v)-x[i]) <= bound+1e-6*scale, "O/X %s: %v", line, y)
		}
		r.XRows++
	}
	require(t, r.Rows == 149 && len(counts) == 3, "%+v", r)
	for name, n := range counts {
		require(t, n >= 40, "%s rows %d", name, n)
	}
	t.Logf("bins: %+v", r)
}

func TestCddHourlyBinEnergyReplay64(t *testing.T) { seriesReplay[float64](t) }
func TestCddHourlyBinEnergyReplay32(t *testing.T) { seriesReplay[float32](t) }

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"balance_point":               BalancePoint[float64],
		"degree_day_energy":           DegreeDayEnergy[float64],
		"ua_from_energy":              UaFromEnergy[float64],
		"hdd_single_triangle":         HddSingleTriangle[float64],
		"cdd_single_triangle":         CddSingleTriangle[float64],
		"hdd_double_triangle":         HddDoubleTriangle[float64],
		"cdd_double_triangle":         CddDoubleTriangle[float64],
		"hdd_mean":                    HddMean[float64],
		"cdd_mean":                    CddMean[float64],
		"hdd_met_office":              HddMetOffice[float64],
		"cdd_met_office":              CddMetOffice[float64],
		"power_law_fit":               NewPowerLawFit[float64],
		"degree_day_regression":       DegreeDayRegression[float64],
		"variable_base_fit":           VariableBaseFit[float64],
		"sherman_grimsrud_flow":       ShermanGrimsrudFlow[float64],
		"enhanced_flow":               EnhancedFlow[float64],
		"air_changes_per_hour":        AirChangesPerHour[float64],
		"ach_from_decay":              AchFromDecay[float64],
		"ach_from_decay_series":       AchFromDecaySeries[float64],
		"ach_from_constant_injection": AchFromConstantInjection[float64],
		"hdd_monthly_erbs":            HddMonthlyErbs[float64],
		"cdd_monthly_erbs":            CddMonthlyErbs[float64],
		"hdd_monthly_hitchin":         HddMonthlyHitchin[float64],
		"cdd_monthly_hitchin":         CddMonthlyHitchin[float64],
		"degree_days_hitchin_months":  DegreeDaysHitchinMonths[float64],
		"stack_pressure":              StackPressure[float64],
		"wind_pressure":               WindPressure[float64],
		"wind_speed_power_law":        WindSpeedPowerLaw[float64],
		"wind_speed_log_law":          WindSpeedLogLaw[float64],
		"wind_speed_site":             WindSpeedSite[float64],
		"wind_pressure_at_height":     WindPressureAtHeight[float64],
		"power_law_flow":              PowerLawFlow[float64],
		"leakage_area":                LeakageArea[float64],
		"superpose_flows":             SuperposeFlows[float64],
		"neutral_level":               NeutralLevel[float64],
		"stack_flows":                 StackFlows[float64],
		"rc1_time_constant":           Rc1TimeConstant[float64],
		"rc1_steady":                  Rc1Steady[float64],
		"rc1_step":                    Rc1Step[float64],
		"rc1_heat_for_setpoint":       Rc1HeatForSetpoint[float64],
		"rc1_simulate":                Rc1Simulate[float64],
		"rc1_heat_for_setpoints":      Rc1HeatForSetpoints[float64],
		"two_node_steady":             TwoNodeSteady[float64],
		"two_node_time_constants":     TwoNodeTimeConstants[float64],
		"two_node_step":               TwoNodeStep[float64],
		"two_node_simulate":           TwoNodeSimulate[float64],
		"hdd_single_sine":             HddSingleSine[float64],
		"cdd_single_sine":             CddSingleSine[float64],
		"hdd_double_sine":             HddDoubleSine[float64],
		"cdd_double_sine":             CddDoubleSine[float64],
		"cdd_single_sine_horizontal":  CddSingleSineHorizontal[float64],
		"cdd_single_sine_vertical":    CddSingleSineVertical[float64],
		"cdd_double_sine_horizontal":  CddDoubleSineHorizontal[float64],
		"cdd_double_sine_vertical":    CddDoubleSineVertical[float64],
		"hdd_hourly":                  HddHourly[float64],
		"cdd_hourly":                  CddHourly[float64],
		"degree_day_sum":              DegreeDaySum[float64],
		"temperature_bins":            TemperatureBins[float64],
		"degree_days_from_bins":       DegreeDaysFromBins[float64],
		"bin_energy":                  BinEnergy[float64],
	}
	seen := map[string]bool{}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)`)
	for _, module := range []string{"balance", "daily", "fit", "infiltration", "monthly", "power_law", "rc1", "rc2", "sine", "series"} {
		data, err := fs.ReadFile(os.DirFS("../src"), module+".rs")
		require(t, err == nil, "%v", err)
		for _, match := range pattern.FindAllStringSubmatch(strings.SplitN(string(data), "#[cfg(test)]", 2)[0], -1) {
			name := match[1]
			seen[name] = true
			v, ok := ports[name]
			require(t, ok && reflect.ValueOf(v).Kind() == reflect.Func, "missing Go port: %s", name)
		}
	}
	require(t, len(ports) == 60 && len(seen) == len(ports), "Rust=%d Go=%d", len(seen), len(ports))
	for name := range ports {
		require(t, seen[name], "extra Go mapping: %s", name)
	}
}

func binNumbers[T Float](s string) []T {
	if s == "" {
		return nil
	}
	return comma[T](s)
}

func TestCddHourlySeriesProperties(t *testing.T) {
	for _, k := range []DegreeDayKind{DegreeDayKindHeating, DegreeDayKindCooling} {
		for _, m := range []DailyMethod{DailyMethodMean, DailyMethodMetOffice, DailyMethodSingleSine} {
			f := must(seriesDaily[float64](k, m))
			for _, d := range [][2]float64{{-12, -2}, {4, 16}, {20, 30}, {8, 8}} {
				for _, b := range []float64{-5, 8, 10, 15.5, 25} {
					require(t, must(DegreeDaySum([][2]float64{d}, b, k, m)) == must(f(d[0], d[1], b)), "one day")
				}
			}
			for _, days := range [][][2]float64{nil, {{2, 1}}} {
				_, err := DegreeDaySum(days, math.NaN(), k, m)
				name := "days"
				if len(days) > 0 {
					name = "t_max"
				}
				var e *InvalidInputError
				require(t, errors.As(err, &e) && e.Name == name, "invalid days: %v", err)
			}
			narrow, wide := make([][2]float32, 31), make([][2]float64, 31)
			for i := range narrow {
				lo := float32(i%7) - 2.25
				narrow[i] = [2]float32{lo, lo + 4 + float32(i%5)}
				wide[i] = [2]float64{float64(narrow[i][0]), float64(narrow[i][1])}
			}
			n, w := must(DegreeDaySum(narrow, float32(5.5), k, m)), must(DegreeDaySum(wide, 5.5, k, m))
			require(t, w > 0 && math.Abs(float64(n)-w) <= 1e-4*math.Abs(w), "31-day precision")
		}
	}
	temps := make([]float64, 48)
	mean := 0.
	for i := range temps {
		temps[i] = 12 + 11*math.Sin(.37*float64(i))
		mean += temps[i] / 48
	}
	for _, b := range []float64{-5, 10, 15.5, 30} {
		require(t, math.Abs(.5*(must(HddHourly(temps, b))-must(CddHourly(temps, b)))-(b-mean)) <= 1e-12, "hourly identity")
	}
	for _, f := range []func([]float64, float64) (float64, error){HddHourly[float64], CddHourly[float64]} {
		_, err := f(nil, math.NaN())
		var e *InvalidInputError
		require(t, errors.As(err, &e) && e.Name == "temps", "empty hours")
	}
	for _, v := range []float64{-17.3, .1, 9.75, 31.9} {
		for _, b := range []float64{-5, 15.5, 18.3} {
			hours := make([]float64, 24)
			for i := range hours {
				hours[i] = v
			}
			for i, got := range []float64{must(HddHourly(hours, b)), must(CddHourly(hours, b))} {
				want := []float64{max(b-v, 0), max(v-b, 0)}[i]
				bits, wbits := math.Float64bits(got), math.Float64bits(want)
				require(t, max(bits, wbits)-min(bits, wbits) <= 2, "equal hours")
			}
		}
	}
}

func binsProperties[T Float](t *testing.T) {
	temps, hours := make([]T, 48), make([]T, 48)
	for i := range temps {
		temps[i] = T(float64(i-24) * .5)
		hours[i] = 1
	}
	dd := must(DegreeDaysFromBins(temps, hours, T(8), DegreeDayKindHeating))
	require(t, dd == must(HddHourly(temps, T(8))), "bins/hourly identity")
	energy := must(BinEnergy(temps, hours, T(2), T(8), T(.5)))
	require(t, abs(energy-96*dd) <= epsilon[T]()*energy, "bin energy identity")
	bins := make([]T, 8)
	require(t, TemperatureBins(temps, 0, 2, bins) == nil, "bin counts")
	sum := T(0)
	for _, v := range bins {
		sum += v
	}
	require(t, sum == 48, "count conservation")
}

func TestBinEnergyProperties(t *testing.T) { binsProperties[float64](t); binsProperties[float32](t) }

func TestCddHourlyPrecisionFor31Days(t *testing.T) {
	n, w := make([]float32, 62), make([]float64, 62)
	for i := 0; i < 31; i++ {
		lo := float32(i%7) - 2.25
		n[2*i], n[2*i+1] = lo, lo+4+float32(i%5)
	}
	for i, v := range n {
		w[i] = float64(v)
	}
	for i, f := range []func([]float32, float32) (float32, error){HddHourly[float32], CddHourly[float32]} {
		wide := []func([]float64, float64) (float64, error){HddHourly[float64], CddHourly[float64]}[i]
		a, b := must(f(n, 5.5)), must(wide(w, 5.5))
		require(t, b > 0 && math.Abs(float64(a)-b) <= 1e-4*math.Abs(b), "hourly precision")
	}
}

func binCall[T Float](name string, temps, h, a []T, kind DegreeDayKind) ([]T, error) {
	var y []T
	var err error
	switch name {
	case "temperature_bins":
		err = TemperatureBins(temps, a[0], a[1], h)
		y = h
	case "degree_days_from_bins":
		y, err = scalarResult(DegreeDaysFromBins(temps, h, a[0], kind))
	case "bin_energy":
		y, err = scalarResult(BinEnergy(temps, h, a[0], a[1], a[2]))
	default:
		panic("unknown fixture function: " + name)
	}
	return y, err
}
