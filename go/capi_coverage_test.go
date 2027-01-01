package energybasic

import (
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"regexp"
	"strings"
	"testing"
)

// capiGoNames maps each C function of capi/include/ricemath_energybasic.h (without the prefix) to its Go name.
// The Go names differ from the C names where Go writes them in its own style (for example
// iso13790_5r1c_step_cn is Iso13790FiveRoneCStepCn); the three ISO 13790 5R1C functions are present under these names.
var capiGoNames = map[string]string{
	"degree_day_regression": "DegreeDayRegression", "variable_base_fit": "VariableBaseFit",
	"ach_from_decay_series": "AchFromDecaySeries", "degree_days_hitchin_months": "DegreeDaysHitchinMonths",
	"two_node_steady": "TwoNodeSteady", "two_node_time_constants": "TwoNodeTimeConstants",
	"two_node_step": "TwoNodeStep", "power_law_fit": "NewPowerLawFit",
	"hdd_hourly": "HddHourly", "cdd_hourly": "CddHourly", "degree_day_sum": "DegreeDaySum",
	"hdd_mean": "HddMean", "cdd_mean": "CddMean", "hdd_met_office": "HddMetOffice", "cdd_met_office": "CddMetOffice",
	"hdd_single_sine": "HddSingleSine", "cdd_single_sine": "CddSingleSine",
	"hdd_double_sine": "HddDoubleSine", "cdd_double_sine": "CddDoubleSine",
	"cdd_single_sine_horizontal": "CddSingleSineHorizontal", "cdd_single_sine_vertical": "CddSingleSineVertical",
	"cdd_double_sine_horizontal": "CddDoubleSineHorizontal", "cdd_double_sine_vertical": "CddDoubleSineVertical",
	"hdd_monthly_erbs": "HddMonthlyErbs", "cdd_monthly_erbs": "CddMonthlyErbs",
	"balance_point": "BalancePoint", "degree_day_energy": "DegreeDayEnergy", "ua_from_energy": "UaFromEnergy",
	"rc1_time_constant": "Rc1TimeConstant", "rc1_steady": "Rc1Steady", "rc1_step": "Rc1Step",
	"rc1_heat_for_setpoint": "Rc1HeatForSetpoint", "rc1_simulate": "Rc1Simulate", "rc1_heat_for_setpoints": "Rc1HeatForSetpoints",
	"sherman_grimsrud_flow": "ShermanGrimsrudFlow", "enhanced_flow": "EnhancedFlow",
	"air_changes_per_hour": "AirChangesPerHour", "stack_pressure": "StackPressure", "wind_pressure": "WindPressure",
	"power_law_flow": "PowerLawFlow", "leakage_area": "LeakageArea", "superpose_flows": "SuperposeFlows",
	"hdd_single_triangle": "HddSingleTriangle", "hdd_double_triangle": "HddDoubleTriangle",
	"cdd_single_triangle": "CddSingleTriangle", "cdd_double_triangle": "CddDoubleTriangle",
	"ach_from_decay": "AchFromDecay", "ach_from_constant_injection": "AchFromConstantInjection",
	"hdd_monthly_hitchin": "HddMonthlyHitchin", "cdd_monthly_hitchin": "CddMonthlyHitchin",
	"iso13790_5r1c_step_cn": "Iso13790FiveRoneCStepCn", "iso13790_5r1c_step_exact": "Iso13790FiveRoneCStepExact",
	"iso13790_5r1c_demand_cn": "Iso13790FiveRoneCDemandCn", "iso13790_gain_split": "Iso13790GainSplit",
	"rc_network_steady": "RcNetworkSteady", "rc_network_time_constants": "RcNetworkTimeConstants",
	"rc_network_step_exact": "RcNetworkStepExact", "rc_network_step_cn": "RcNetworkStepCn",
	"wind_speed_power_law": "WindSpeedPowerLaw", "wind_speed_log_law": "WindSpeedLogLaw",
	"wind_speed_site": "WindSpeedSite", "wind_pressure_at_height": "WindPressureAtHeight",
	"neutral_level": "NeutralLevel", "degree_days_from_bins": "DegreeDaysFromBins", "bin_energy": "BinEnergy",
	"temperature_bins": "TemperatureBins", "stack_flows": "StackFlows", "two_node_simulate": "TwoNodeSimulate",
}

// capiExceptions lists the C functions that Go does not offer, each with its reason.
var capiExceptions = map[string]string{
	"heating_energy_year":                 "It gives a record of several results; the single functions that it joins are in this language.",
	"heating_energy_year_f32":             "It gives a record of several results; the single functions that it joins are in this language.",
	"heating_energy_from_degree_days":     "It gives a record of several results; the single functions that it joins are in this language.",
	"heating_energy_from_degree_days_f32": "It gives a record of several results; the single functions that it joins are in this language.",
	"error_kind":                          "Go reports errors as typed values (errors.go), so no integer error code needs a lookup function",
}

var capiFunctionPattern = regexp.MustCompile(`int32_t rm_energybasic_([a-z0-9_]+)\(`)

// goTopLevelFuncs returns the names of the top-level functions of the non-test Go files of fsys.
func goTopLevelFuncs(fsys fs.FS) (map[string]bool, error) {
	files, err := fs.Glob(fsys, "*.go")
	if err != nil {
		return nil, err
	}
	names := map[string]bool{}
	for _, name := range files {
		if strings.HasSuffix(name, "_test.go") {
			continue
		}
		data, err := fs.ReadFile(fsys, name)
		if err != nil {
			return nil, err
		}
		file, err := parser.ParseFile(token.NewFileSet(), name, data, parser.SkipObjectResolution)
		if err != nil {
			return nil, err
		}
		for _, decl := range file.Decls {
			if fn, ok := decl.(*ast.FuncDecl); ok && fn.Recv == nil {
				names[fn.Name.Name] = true
			}
		}
	}
	return names, nil
}

// capiMissing returns the C functions of header that have no Go function in have, with their Go names.
func capiMissing(header string, have map[string]bool) (missing []string, count int) {
	declarations := capiFunctionPattern.FindAllStringSubmatch(header, -1)
	declared := make(map[string]bool, len(declarations))
	for _, m := range declarations {
		declared[m[1]] = true
	}
	for _, m := range declarations {
		name := m[1]
		deferred := false
		// The number forms of this language come with their own task.
		for _, suffix := range []string{"_f32", "_ratio", "_i64"} {
			if base, ok := strings.CutSuffix(name, suffix); ok && declared[base] && have[capiGoNames[base]] {
				deferred = true
				break
			}
		}
		if deferred {
			continue
		}
		count++
		if _, ok := capiExceptions[name]; ok {
			continue
		}
		goName, ok := capiGoNames[name]
		if !ok {
			missing = append(missing, fmt.Sprintf("%s (no Go name in the coverage table)", name))
		} else if !have[goName] {
			missing = append(missing, fmt.Sprintf("%s (Go %s is not in go/)", name, goName))
		}
	}
	return missing, count
}

func TestCapiHeaderFunctionsAreInGo(t *testing.T) {
	header := string(repoFile(t, "capi/include/ricemath_energybasic.h"))
	have, err := goTopLevelFuncs(os.DirFS("."))
	require(t, err == nil, "%v", err)
	missing, count := capiMissing(header, have)
	require(t, count > 60, "found only %d C functions in the header", count)
	require(t, len(missing) == 0, "C functions missing from go/: %s", strings.Join(missing, ", "))
	for name := range capiGoNames {
		require(t, strings.Contains(header, "rm_energybasic_"+name+"("), "table entry %s is not a C function", name)
	}
}

func TestCapiCoverageNamesAMissingFunction(t *testing.T) {
	header := string(repoFile(t, "capi/include/ricemath_energybasic.h"))
	have, err := goTopLevelFuncs(os.DirFS("."))
	require(t, err == nil, "%v", err)
	delete(have, "Iso13790FiveRoneCDemandCn")
	missing, _ := capiMissing(header, have)
	require(t, len(missing) == 2 && strings.HasPrefix(missing[0], "iso13790_5r1c_demand_cn ") && strings.HasPrefix(missing[1], "iso13790_5r1c_demand_cn_f32 "), "missing: %v", missing)
}

func TestCapiCoverageNumberForms(t *testing.T) {
	for _, suffix := range []string{"_f32", "_ratio", "_i64"} {
		t.Run(suffix, func(t *testing.T) {
			plain := "int32_t rm_energybasic_hdd_mean();\n"
			form := "int32_t rm_energybasic_hdd_mean" + suffix + "();\n"
			have := map[string]bool{"HddMean": true}
			missing, count := capiMissing(form+plain, have)
			require(t, len(missing) == 0 && count == 1, "deferred form: missing %v, count %d", missing, count)

			missing, _ = capiMissing(form, have)
			require(t, len(missing) == 1 && strings.HasPrefix(missing[0], "hdd_mean"+suffix+" "), "orphan form: %v", missing)

			missing, _ = capiMissing(plain+form, map[string]bool{})
			require(t, len(missing) == 2, "missing plain Go binding must not exempt a form: %v", missing)
		})
	}

	header := "int32_t rm_energybasic_hdd_mean();\nint32_t rm_energybasic_hdd_mean_other();\n"
	missing, _ := capiMissing(header, map[string]bool{"HddMean": true})
	require(t, len(missing) == 1 && strings.HasPrefix(missing[0], "hdd_mean_other "), "unknown suffix: %v", missing)
}
