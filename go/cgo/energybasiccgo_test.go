//go:build cgo

package energybasiccgo

import (
	"errors"
	"fmt"
	"math"
	"os"
	"reflect"
	"strings"
	"sync"
	"testing"

	energybasic "github.com/ricemath/ricemath-energy-basic-rust/go"
	"github.com/ricemath/ricemath-energy-basic-rust/go/internal/fixture"
)

type agreement struct {
	name               string
	c64, c32, g64, g32 any
}

func functions() []agreement {
	return []agreement{
		{"two_node_steady", TwoNodeSteady, TwoNodeSteadyF32, energybasic.TwoNodeSteady[float64], energybasic.TwoNodeSteady[float32]},
		{"two_node_time_constants", TwoNodeTimeConstants, TwoNodeTimeConstantsF32, energybasic.TwoNodeTimeConstants[float64], energybasic.TwoNodeTimeConstants[float32]},
		{"two_node_step", TwoNodeStep, TwoNodeStepF32, energybasic.TwoNodeStep[float64], energybasic.TwoNodeStep[float32]},
		{"power_law_fit", NewPowerLawFit, NewPowerLawFitF32, energybasic.NewPowerLawFit[float64], energybasic.NewPowerLawFit[float32]},
		{"hdd_hourly", HddHourly, HddHourlyF32, energybasic.HddHourly[float64], energybasic.HddHourly[float32]},
		{"cdd_hourly", CddHourly, CddHourlyF32, energybasic.CddHourly[float64], energybasic.CddHourly[float32]},
		{"degree_day_sum", DegreeDaySum, DegreeDaySumF32, energybasic.DegreeDaySum[float64], energybasic.DegreeDaySum[float32]},
		{"hdd_mean", HddMean, HddMeanF32, energybasic.HddMean[float64], energybasic.HddMean[float32]},
		{"cdd_mean", CddMean, CddMeanF32, energybasic.CddMean[float64], energybasic.CddMean[float32]},
		{"hdd_met_office", HddMetOffice, HddMetOfficeF32, energybasic.HddMetOffice[float64], energybasic.HddMetOffice[float32]},
		{"cdd_met_office", CddMetOffice, CddMetOfficeF32, energybasic.CddMetOffice[float64], energybasic.CddMetOffice[float32]},
		{"hdd_single_sine", HddSingleSine, HddSingleSineF32, energybasic.HddSingleSine[float64], energybasic.HddSingleSine[float32]},
		{"cdd_single_sine", CddSingleSine, CddSingleSineF32, energybasic.CddSingleSine[float64], energybasic.CddSingleSine[float32]},
		{"hdd_double_sine", HddDoubleSine, HddDoubleSineF32, energybasic.HddDoubleSine[float64], energybasic.HddDoubleSine[float32]},
		{"cdd_double_sine", CddDoubleSine, CddDoubleSineF32, energybasic.CddDoubleSine[float64], energybasic.CddDoubleSine[float32]},
		{"cdd_single_sine_horizontal", CddSingleSineHorizontal, CddSingleSineHorizontalF32, energybasic.CddSingleSineHorizontal[float64], energybasic.CddSingleSineHorizontal[float32]},
		{"cdd_single_sine_vertical", CddSingleSineVertical, CddSingleSineVerticalF32, energybasic.CddSingleSineVertical[float64], energybasic.CddSingleSineVertical[float32]},
		{"cdd_double_sine_horizontal", CddDoubleSineHorizontal, CddDoubleSineHorizontalF32, energybasic.CddDoubleSineHorizontal[float64], energybasic.CddDoubleSineHorizontal[float32]},
		{"cdd_double_sine_vertical", CddDoubleSineVertical, CddDoubleSineVerticalF32, energybasic.CddDoubleSineVertical[float64], energybasic.CddDoubleSineVertical[float32]},
		{"hdd_monthly_erbs", HddMonthlyErbs, HddMonthlyErbsF32, energybasic.HddMonthlyErbs[float64], energybasic.HddMonthlyErbs[float32]},
		{"cdd_monthly_erbs", CddMonthlyErbs, CddMonthlyErbsF32, energybasic.CddMonthlyErbs[float64], energybasic.CddMonthlyErbs[float32]},
		{"balance_point", BalancePoint, BalancePointF32, energybasic.BalancePoint[float64], energybasic.BalancePoint[float32]},
		{"degree_day_energy", DegreeDayEnergy, DegreeDayEnergyF32, energybasic.DegreeDayEnergy[float64], energybasic.DegreeDayEnergy[float32]},
		{"ua_from_energy", UaFromEnergy, UaFromEnergyF32, energybasic.UaFromEnergy[float64], energybasic.UaFromEnergy[float32]},
		{"rc1_time_constant", Rc1TimeConstant, Rc1TimeConstantF32, energybasic.Rc1TimeConstant[float64], energybasic.Rc1TimeConstant[float32]},
		{"rc1_steady", Rc1Steady, Rc1SteadyF32, energybasic.Rc1Steady[float64], energybasic.Rc1Steady[float32]},
		{"rc1_step", Rc1Step, Rc1StepF32, energybasic.Rc1Step[float64], energybasic.Rc1Step[float32]},
		{"rc1_heat_for_setpoint", Rc1HeatForSetpoint, Rc1HeatForSetpointF32, energybasic.Rc1HeatForSetpoint[float64], energybasic.Rc1HeatForSetpoint[float32]},
		{"sherman_grimsrud_flow", ShermanGrimsrudFlow, ShermanGrimsrudFlowF32, energybasic.ShermanGrimsrudFlow[float64], energybasic.ShermanGrimsrudFlow[float32]},
		{"enhanced_flow", EnhancedFlow, EnhancedFlowF32, energybasic.EnhancedFlow[float64], energybasic.EnhancedFlow[float32]},
		{"air_changes_per_hour", AirChangesPerHour, AirChangesPerHourF32, energybasic.AirChangesPerHour[float64], energybasic.AirChangesPerHour[float32]},
		{"stack_pressure", StackPressure, StackPressureF32, energybasic.StackPressure[float64], energybasic.StackPressure[float32]},
		{"wind_pressure", WindPressure, WindPressureF32, energybasic.WindPressure[float64], energybasic.WindPressure[float32]},
		{"power_law_flow", PowerLawFlow, PowerLawFlowF32, energybasic.PowerLawFlow[float64], energybasic.PowerLawFlow[float32]},
		{"leakage_area", LeakageArea, LeakageAreaF32, energybasic.LeakageArea[float64], energybasic.LeakageArea[float32]},
		{"superpose_flows", SuperposeFlows, SuperposeFlowsF32, energybasic.SuperposeFlows[float64], energybasic.SuperposeFlows[float32]},
	}
}

type row struct{ name, variant, args, list, status, oracle, scale, k string }

func number(s string) float64 {
	v, ok, err := fixture.Float(s)
	if err != nil || !ok {
		panic(fmt.Sprintf("bad number %q: %v", s, err))
	}
	return v
}

func numbers(s string) []float64 {
	if s == "()" || s == "-" {
		return nil
	}
	v, err := fixture.Floats(s, ";")
	if err != nil {
		panic(err)
	}
	return v
}

func rows(t testing.TB, f32 bool) []row {
	t.Helper()
	suffix := ""
	if f32 {
		suffix = "_f32"
	}
	table, err := fixture.Read("../../tests/fixtures/values" + suffix + ".tsv")
	if err != nil {
		t.Fatal(err)
	}
	out := make([]row, 0, len(table.Rows)+240)
	for _, r := range table.Rows {
		col := func(s string) string { return r[table.Col(s)] }
		out = append(out, row{col("function"), col("variant"), col("args"), col("list"), col("error"), col("o"), col("scale"), col("k")})
	}
	data, err := os.ReadFile("../../tests/data/sine_cutoff" + suffix + ".tsv")
	if err != nil {
		t.Fatal(err)
	}
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		c := strings.Split(line, "\t")
		status := c[2]
		if status == "ok" {
			status = "-"
		} else if status != "NoValue" {
			status = "InvalidInput:" + status
		}
		out = append(out, row{c[0], "-", strings.ReplaceAll(c[1], ",", ";"), "-", status, c[3], c[5], c[4]})
	}
	return out
}

func sliceValue(typ reflect.Type, ns []float64) reflect.Value {
	width := 1
	if typ.Elem().Kind() == reflect.Array {
		width = 2
	}
	v := reflect.MakeSlice(typ, len(ns)/width, len(ns)/width)
	for j, n := range ns {
		el := v.Index(j / width)
		if width == 2 {
			el = el.Index(j % width)
		}
		el.SetFloat(n)
	}
	return v
}

// invoke adapts the public signatures, including structured inputs and selected outputs.
func invoke(fn any, r *row) (float64, error) {
	f := reflect.ValueOf(fn)
	a := numbers(r.args)
	lists := strings.Split(r.list, "|")
	scalar, list := 0, 0
	in := make([]reflect.Value, f.Type().NumIn())
	for i := range in {
		typ := f.Type().In(i)
		v := reflect.New(typ).Elem()
		switch {
		case typ.Kind() == reflect.Pointer:
			v.Set(reflect.New(typ.Elem()))
			for j := range 5 {
				v.Elem().Field(j).SetFloat(a[scalar])
				scalar++
			}
		case typ.Kind() == reflect.Slice:
			ns := numbers(lists[list])
			list++
			v = sliceValue(typ, ns)
		case typ.Kind() == reflect.Array:
			for j := range v.Len() {
				v.Index(j).SetFloat(a[scalar])
				scalar++
			}
		case typ.Kind() == reflect.Int:
			parts := strings.Split(r.variant, "/")
			if typ == reflect.TypeFor[energybasic.DegreeDayKind]() {
				v.SetInt(int64(map[string]energybasic.DegreeDayKind{"cooling": energybasic.DegreeDayKindCooling}[parts[0]]))
			} else {
				v.SetInt(int64(map[string]energybasic.DailyMethod{"met_office": energybasic.DailyMethodMetOffice, "single_sine": energybasic.DailyMethodSingleSine}[parts[1]]))
			}
		default:
			v.SetFloat(a[scalar])
			scalar++
		}
		in[i] = v
	}
	out := f.Call(in)
	if !out[1].IsNil() {
		return 0, invocationError(out[1])
	}
	v := out[0]
	if v.Kind() == reflect.Array {
		v = v.Index(map[string]int{"mass": 1, "short": 1}[r.variant])
	}
	if v.Kind() == reflect.Struct {
		v = v.Field(map[string]int{"n": 1, "r2": 2}[r.variant])
	}
	return v.Float(), nil
}

func invocationError(value reflect.Value) error {
	err, ok := value.Interface().(error)
	if !ok {
		return fmt.Errorf("unexpected error result type %s", value.Type())
	}
	return err
}

func errorName(err error) string {
	if err == nil {
		return "-"
	}
	var invalid *energybasic.InvalidInputError
	var noValue *energybasic.NoValueError
	switch {
	case errors.As(err, &invalid):
		return "InvalidInput:" + invalid.Name
	case errors.As(err, &noValue):
		return "NoValue"
	default:
		return err.Error()
	}
}

func checkRow(t *testing.T, r *row, cf, gf any, eps float64) (value, same bool) {
	t.Helper()
	c, ce := invoke(cf, r)
	g, ge := invoke(gf, r)
	if errorName(ce) != r.status || errorName(ge) != r.status {
		t.Errorf("%s/%s args=%s: want %s, cgo=%v Go=%v", r.name, r.variant, r.args, r.status, ce, ge)
	}
	if r.status != "-" {
		return false, false
	}
	o, bound := number(r.oracle), number(r.k)*eps*number(r.scale)
	if !(math.Abs(c-o) <= bound && math.Abs(g-o) <= bound && math.Abs(c-g) <= 2*bound) {
		t.Errorf("%s/%s args=%s: cgo=%g Go=%g oracle=%g bound=%g", r.name, r.variant, r.args, c, g, o, bound)
	}
	return true, math.Float64bits(c) == math.Float64bits(g)
}

func TestFixtureAgreement(t *testing.T) {
	for _, f32 := range []bool{false, true} {
		table := rows(t, f32)
		equal, values, total := 0, 0, 0
		for _, f := range functions() {
			cf, gf, eps := f.c64, f.g64, 0x1p-52
			if f32 {
				cf, gf, eps = f.c32, f.g32, 0x1p-23
			}
			count := 0
			for _, r := range table {
				if r.name != f.name {
					continue
				}
				count++
				value, same := checkRow(t, &r, cf, gf, eps)
				if value {
					values++
				}
				if same {
					equal++
				}
			}
			if count == 0 {
				t.Errorf("no rows for %s", f.name)
			}
			total += count
		}
		t.Logf("f32=%v: rows=%d values=%d equal bits=%d", f32, total, values, equal)
	}
}

func TestConcurrentCallsOwnTheirErrors(t *testing.T) {
	var wg sync.WaitGroup
	start := make(chan struct{})
	for id := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			<-start
			for range 100 {
				args, status := fmt.Sprintf("%d;0;2", id+10), "-"
				if id%4 != 0 {
					args = []string{"", "nan;0;2", "18;nan;2", "18;0;0"}[id%4]
					status = "InvalidInput:" + []string{"", "t_set", "gains", "ua"}[id%4]
				}
				r := row{name: "balance_point", args: args, status: status, oracle: fmt.Sprint(id + 10), scale: "1", k: "16"}
				checkRow(t, &r, BalancePoint, energybasic.BalancePoint[float64], 0x1p-52)
				checkRow(t, &r, BalancePointF32, energybasic.BalancePoint[float32], 0x1p-23)
			}
		}()
	}
	close(start)
	wg.Wait()
}

func benchmark(b *testing.B, name string, f func(float64, float64, float64) (float64, error)) {
	b.Helper()
	var a []float64
	table := rows(b, false)
	for i := range table {
		r := &table[i]
		if r.name == name && r.status == "-" {
			a = numbers(r.args)
			break
		}
	}
	if len(a) != 3 {
		b.Fatal("missing benchmark row")
	}
	b.ResetTimer()
	for b.Loop() {
		if _, err := f(a[0], a[1], a[2]); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkHddSingleSineGo(b *testing.B) {
	benchmark(b, "hdd_single_sine", energybasic.HddSingleSine[float64])
}
func BenchmarkHddSingleSineCgo(b *testing.B) { benchmark(b, "hdd_single_sine", HddSingleSine) }
func BenchmarkBalancePointGo(b *testing.B) {
	benchmark(b, "balance_point", energybasic.BalancePoint[float64])
}
func BenchmarkBalancePointCgo(b *testing.B) { benchmark(b, "balance_point", BalancePoint) }
