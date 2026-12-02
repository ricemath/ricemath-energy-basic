package energybasic

import (
 "io/fs"
 "os"
 "reflect"
 "regexp"
 "strings"
 "testing"
)

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"balance_point":               BalancePoint[float64], "degree_day_energy":           DegreeDayEnergy[float64],
		"ua_from_energy":              UaFromEnergy[float64], "hdd_single_triangle":         HddSingleTriangle[float64],
		"cdd_single_triangle":         CddSingleTriangle[float64], "hdd_double_triangle":         HddDoubleTriangle[float64],
		"cdd_double_triangle":         CddDoubleTriangle[float64], "hdd_mean":                    HddMean[float64],
		"cdd_mean":                    CddMean[float64], "hdd_met_office":              HddMetOffice[float64],
		"cdd_met_office":              CddMetOffice[float64], "power_law_fit":               NewPowerLawFit[float64],
		"degree_day_regression":       DegreeDayRegression[float64], "variable_base_fit":           VariableBaseFit[float64],
		"sherman_grimsrud_flow":       ShermanGrimsrudFlow[float64], "enhanced_flow":               EnhancedFlow[float64],
		"air_changes_per_hour":        AirChangesPerHour[float64], "ach_from_decay":              AchFromDecay[float64],
		"ach_from_decay_series":       AchFromDecaySeries[float64], "ach_from_constant_injection": AchFromConstantInjection[float64],
		"hdd_monthly_erbs":            HddMonthlyErbs[float64], "cdd_monthly_erbs":            CddMonthlyErbs[float64],
		"hdd_monthly_hitchin":         HddMonthlyHitchin[float64], "cdd_monthly_hitchin":         CddMonthlyHitchin[float64],
		"degree_days_hitchin_months":  DegreeDaysHitchinMonths[float64], "stack_pressure":              StackPressure[float64],
		"wind_pressure":               WindPressure[float64], "wind_speed_power_law":        WindSpeedPowerLaw[float64],
		"wind_speed_log_law":          WindSpeedLogLaw[float64], "wind_speed_site":             WindSpeedSite[float64],
		"wind_pressure_at_height":     WindPressureAtHeight[float64], "power_law_flow":              PowerLawFlow[float64],
		"leakage_area":                LeakageArea[float64], "superpose_flows":             SuperposeFlows[float64],
		"neutral_level":               NeutralLevel[float64], "stack_flows":                 StackFlows[float64],
		"rc1_time_constant":           Rc1TimeConstant[float64], "rc1_steady":                  Rc1Steady[float64],
		"rc1_step":                    Rc1Step[float64], "rc1_heat_for_setpoint":       Rc1HeatForSetpoint[float64],
		"rc1_simulate":                Rc1Simulate[float64], "rc1_heat_for_setpoints":      Rc1HeatForSetpoints[float64],
		"two_node_steady":             TwoNodeSteady[float64], "two_node_time_constants":     TwoNodeTimeConstants[float64],
		"two_node_step":               TwoNodeStep[float64], "two_node_simulate":           TwoNodeSimulate[float64],
		"hdd_single_sine":             HddSingleSine[float64], "cdd_single_sine":             CddSingleSine[float64],
		"hdd_double_sine":             HddDoubleSine[float64], "cdd_double_sine":             CddDoubleSine[float64],
		"cdd_single_sine_horizontal":  CddSingleSineHorizontal[float64], "cdd_single_sine_vertical":    CddSingleSineVertical[float64],
		"cdd_double_sine_horizontal":  CddDoubleSineHorizontal[float64], "cdd_double_sine_vertical":    CddDoubleSineVertical[float64],
		"hdd_hourly":                  HddHourly[float64], "cdd_hourly":                  CddHourly[float64],
		"degree_day_sum":              DegreeDaySum[float64], "temperature_bins":            TemperatureBins[float64],
		"degree_days_from_bins":       DegreeDaysFromBins[float64], "bin_energy":                  BinEnergy[float64],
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
