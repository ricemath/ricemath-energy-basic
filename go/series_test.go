package energybasic

import (
	"errors"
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
		var y []T
		switch f[0] {
		case "temperature_bins":
			err = TemperatureBins(temps, a[0], a[1], h)
			y = h
		case "degree_days_from_bins":
			y, err = scalarResult(DegreeDaysFromBins(temps, h, a[0], kind))
		case "bin_energy":
			y, err = scalarResult(BinEnergy(temps, h, a[0], a[1], a[2]))
		default:
			t.Fatalf("unknown function %s", f[0])
		}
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
		data, err := os.ReadFile("../src/" + module + ".rs")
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
