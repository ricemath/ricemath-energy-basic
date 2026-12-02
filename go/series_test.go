package energybasic

import (
	"io/fs"
	"math"
	"os"
	"reflect"
	"regexp"
	"strings"
	"testing"
)

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"balance_point": BalancePoint[float64], "degree_day_energy": DegreeDayEnergy[float64],
		"ua_from_energy": UaFromEnergy[float64], "hdd_single_triangle": HddSingleTriangle[float64],
		"cdd_single_triangle": CddSingleTriangle[float64], "hdd_double_triangle": HddDoubleTriangle[float64],
		"cdd_double_triangle": CddDoubleTriangle[float64], "hdd_mean": HddMean[float64],
		"cdd_mean": CddMean[float64], "hdd_met_office": HddMetOffice[float64],
		"cdd_met_office": CddMetOffice[float64], "power_law_fit": NewPowerLawFit[float64],
		"degree_day_regression": DegreeDayRegression[float64], "variable_base_fit": VariableBaseFit[float64],
		"sherman_grimsrud_flow": ShermanGrimsrudFlow[float64], "enhanced_flow": EnhancedFlow[float64],
		"air_changes_per_hour": AirChangesPerHour[float64], "ach_from_decay": AchFromDecay[float64],
		"ach_from_decay_series": AchFromDecaySeries[float64], "ach_from_constant_injection": AchFromConstantInjection[float64],
		"hdd_monthly_erbs": HddMonthlyErbs[float64], "cdd_monthly_erbs": CddMonthlyErbs[float64],
		"hdd_monthly_hitchin": HddMonthlyHitchin[float64], "cdd_monthly_hitchin": CddMonthlyHitchin[float64],
		"degree_days_hitchin_months": DegreeDaysHitchinMonths[float64], "stack_pressure": StackPressure[float64],
		"wind_pressure": WindPressure[float64], "wind_speed_power_law": WindSpeedPowerLaw[float64],
		"wind_speed_log_law": WindSpeedLogLaw[float64], "wind_speed_site": WindSpeedSite[float64],
		"wind_pressure_at_height": WindPressureAtHeight[float64], "power_law_flow": PowerLawFlow[float64],
		"leakage_area": LeakageArea[float64], "superpose_flows": SuperposeFlows[float64],
		"neutral_level": NeutralLevel[float64], "stack_flows": StackFlows[float64],
		"rc1_time_constant": Rc1TimeConstant[float64], "rc1_steady": Rc1Steady[float64],
		"rc1_step": Rc1Step[float64], "rc1_heat_for_setpoint": Rc1HeatForSetpoint[float64],
		"rc1_simulate": Rc1Simulate[float64], "rc1_heat_for_setpoints": Rc1HeatForSetpoints[float64],
		"two_node_steady": TwoNodeSteady[float64], "two_node_time_constants": TwoNodeTimeConstants[float64],
		"two_node_step": TwoNodeStep[float64], "two_node_simulate": TwoNodeSimulate[float64],
		"hdd_single_sine": HddSingleSine[float64], "cdd_single_sine": CddSingleSine[float64],
		"hdd_double_sine": HddDoubleSine[float64], "cdd_double_sine": CddDoubleSine[float64],
		"cdd_single_sine_horizontal": CddSingleSineHorizontal[float64], "cdd_single_sine_vertical": CddSingleSineVertical[float64],
		"cdd_double_sine_horizontal": CddDoubleSineHorizontal[float64], "cdd_double_sine_vertical": CddDoubleSineVertical[float64],
		"hdd_hourly": HddHourly[float64], "cdd_hourly": CddHourly[float64],
		"degree_day_sum": DegreeDaySum[float64], "temperature_bins": TemperatureBins[float64],
		"degree_days_from_bins": DegreeDaysFromBins[float64], "bin_energy": BinEnergy[float64],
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

func sineSeriesReplay[T Float](t *testing.T) {
	for name, f := range sineCalls[T]() {
		if strings.Contains(name, "horizontal") || strings.Contains(name, "vertical") {
			continue
		}
		want := 78
		if strings.Contains(name, "double") {
			want = 42
		}
		rcReplay(t, name, want, func(_ string, a []T, _ [][]T) (T, error) { return f(a) })
	}
	for name, f := range map[string]func([]T, T) (T, error){"hdd_hourly": HddHourly[T], "cdd_hourly": CddHourly[T]} {
		rcReplay(t, name, 29, func(_ string, a []T, l [][]T) (T, error) { return f(l[0], a[0]) })
	}
	rcReplay(t, "degree_day_sum", 61, func(v string, a []T, l [][]T) (T, error) {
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
	for _, name := range []string{"sine_cutoff", "bins"} {
		sineSeriesData[T](t, name)
	}
}

func sineSeriesData[T Float](t *testing.T, name string) {
	data, err := os.ReadFile("../tests/data/" + name + map[bool]string{true: "_f32"}[is32[T]()] + ".tsv")
	require(t, err == nil, "%v", err)
	r := replayReport{}
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		var y []T
		var callErr error
		status, o, k, scale, x := f[2], f[3], f[4], f[5], f[6]
		if name == "sine_cutoff" {
			y, callErr = scalarResult(sineCalls[T]()[f[0]](comma[T](f[1])))
		} else {
			a, temps, h := comma[T](f[2]), parseFields(f[3], ",", func(v string) T { return T(num(v)) }), parseFields(f[4], ",", func(v string) T { return T(num(v)) })
			before := append([]T(nil), h...)
			kind := DegreeDayKindHeating
			if f[1] == "cooling" {
				kind = DegreeDayKindCooling
			}
			switch f[0] {
			case "temperature_bins":
				callErr = TemperatureBins(temps, a[0], a[1], h)
				y = h
			case "degree_days_from_bins":
				y, callErr = scalarResult(DegreeDaysFromBins(temps, h, a[0], kind))
			case "bin_energy":
				y, callErr = scalarResult(BinEnergy(temps, h, a[0], a[1], a[2]))
			default:
				t.Fatalf("unknown function %s", f[0])
			}
			if callErr != nil {
				require(t, reflect.DeepEqual(h, before), "mutated hours: %s", line)
			}
			status, o, k, scale, x = f[5], f[6], f[8], f[7], f[9]
		}
		if status == "ok" {
			status = "-"
		}
		if status != "-" && status != "NoValue" {
			status = "InvalidInput:" + strings.TrimPrefix(status, "InvalidInput:")
		}
		r.Rows++
		oracle, external := comma[float64](o), comma[float64](x)
		require(t, status != "-" || len(y) == len(oracle) && len(y) == len(external), "shape %s", line)
		for i, v := range y {
			cols := map[string]string{"error": status, "o": o, "k": k, "scale": scale, "x": "-"}
			if status == "-" {
				cols["o"] = strings.Split(o, ",")[i]
				tol := 1e-6
				if name == "sine_cutoff" {
					tol = 8e-5
				}
				require(t, math.Abs(float64(v)-external[i]) <= num(k)*float64(epsilon[T]())*num(scale)+tol*num(scale), "X %s", line)
			}
			failures := checkReplayRow(line, func(c string) string { return cols[c] }, v, callErr, &r)
			require(t, len(failures) == 0, "%v", failures)
		}
		if len(y) == 0 {
			invalidName(t, callErr, strings.TrimPrefix(status, "InvalidInput:"))
		}
	}
	require(t, r.Rows == map[string]int{"sine_cutoff": 240, "bins": 149}[name], "%+v", r)
	t.Logf("%s f32=%v: %+v", name, is32[T](), r)
}
