package main

import (
	"fmt"

	energybasic "ricemath.com/energy-basic"
)

func example0() {
value, err := energybasic.HddMean(2.0, 12.0, 15.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func example1() {
value, err := energybasic.CddMean(18.0, 30.0, 22.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func example2() {
value, err := energybasic.HddMetOffice(8.0, 16.0, 15.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func example3() {
value, err := energybasic.CddMetOffice(18.0, 30.0, 22.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func example4() {
value, err := energybasic.HddSingleSine(8.0, 16.0, 15.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func example5() {
value, err := energybasic.CddSingleSine(18.0, 30.0, 22.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func example6() {
value, err := energybasic.HddDoubleSine(8.0, 16.0, 9.0, 15.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func example7() {
value, err := energybasic.CddDoubleSine(18.0, 30.0, 19.0, 22.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func example8() {
value, err := energybasic.HddHourly([]float64{10, 12, 14, 13, 11, 9}, 15.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func example9() {
value, err := energybasic.CddHourly([]float64{24, 26, 28, 27}, 22.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func example10() {
value, err := energybasic.DegreeDaySum([][2]float64{{2, 12}, {4, 10}, {6, 14}}, 15.5, energybasic.DegreeDayKindHeating, energybasic.DailyMethodMean)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func example11() {
value, err := energybasic.HddMonthlyErbs(5.0, 3.0, 15.5, 31.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func example12() {
value, err := energybasic.CddMonthlyErbs(24.0, 3.0, 22.0, 31.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func example13() {
value, err := energybasic.BalancePoint(20.0, 500.0, 250.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func example14() {
value, err := energybasic.DegreeDayEnergy(250.0, 3000.0, 0.9)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func example15() {
value, err := energybasic.UaFromEnergy(600000.0, 3000.0, 0.8)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func example16() {
value, err := energybasic.StackPressure(1.29, 9.81, 5.0, 293.15, 273.15)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func example17() {
value, err := energybasic.WindPressure(1.2, 0.6, 5.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func example18() {
value, err := energybasic.PowerLawFlow(0.05, 0.65, 10.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func example19() {
value, err := energybasic.LeakageArea(0.05, 0.65, 4.0, 1.2, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func example20() {
value, err := energybasic.SuperposeFlows(0.02, 0.015, 0.65, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func example21() {
value, err := energybasic.ShermanGrimsrudFlow(0.05, 20.0, 5.0, 0.07, 0.04)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func example22() {
value, err := energybasic.EnhancedFlow(0.05, 0.65, 20.0, 5.0, 0.07, 0.04, 0.25)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func example23() {
value, err := energybasic.AirChangesPerHour(0.05, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func example24() {
value, err := energybasic.NewPowerLawFit([]float64{10, 20, 30, 40, 50}, []float64{0.08, 0.12, 0.16, 0.19, 0.22})
if err != nil {
	panic(err)
}
fmt.Printf("c=%.6g n=%.6g r_squared=%.6g\n", value.C, value.N, value.RSquared)
}

func example25() {
value, err := energybasic.Rc1TimeConstant(0.01, 5e6)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func example26() {
value, err := energybasic.Rc1Steady(0.01, 0.0, 2000.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func example27() {
value, err := energybasic.Rc1Step(0.01, 5e6, 3600.0, 15.0, 0.0, 2000.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func example28() {
value, err := energybasic.Rc1HeatForSetpoint(0.01, 5e6, 3600.0, 15.0, 0.0, 20.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func example29() {
net := &energybasic.TwoNode[float64]{CAir: 2e5, CMass: 5e6, GAirOut: 50, GAirMass: 200, GMassOut: 20}
value, err := energybasic.TwoNodeSteady(net, 0.0, 1000.0, 0.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", value[0], value[1])
}

func example30() {
net := &energybasic.TwoNode[float64]{CAir: 2e5, CMass: 5e6, GAirOut: 50, GAirMass: 200, GMassOut: 20}
value, err := energybasic.TwoNodeTimeConstants(net)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", value[0], value[1])
}

func example31() {
net := &energybasic.TwoNode[float64]{CAir: 2e5, CMass: 5e6, GAirOut: 50, GAirMass: 200, GMassOut: 20}
value, err := energybasic.TwoNodeStep(net, 3600.0, [2]float64{15, 15}, 0.0, 1000.0, 0.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", value[0], value[1])
}

func main() {
	fmt.Println("@@0")
	example0()
	fmt.Println("@@1")
	example1()
	fmt.Println("@@2")
	example2()
	fmt.Println("@@3")
	example3()
	fmt.Println("@@4")
	example4()
	fmt.Println("@@5")
	example5()
	fmt.Println("@@6")
	example6()
	fmt.Println("@@7")
	example7()
	fmt.Println("@@8")
	example8()
	fmt.Println("@@9")
	example9()
	fmt.Println("@@10")
	example10()
	fmt.Println("@@11")
	example11()
	fmt.Println("@@12")
	example12()
	fmt.Println("@@13")
	example13()
	fmt.Println("@@14")
	example14()
	fmt.Println("@@15")
	example15()
	fmt.Println("@@16")
	example16()
	fmt.Println("@@17")
	example17()
	fmt.Println("@@18")
	example18()
	fmt.Println("@@19")
	example19()
	fmt.Println("@@20")
	example20()
	fmt.Println("@@21")
	example21()
	fmt.Println("@@22")
	example22()
	fmt.Println("@@23")
	example23()
	fmt.Println("@@24")
	example24()
	fmt.Println("@@25")
	example25()
	fmt.Println("@@26")
	example26()
	fmt.Println("@@27")
	example27()
	fmt.Println("@@28")
	example28()
	fmt.Println("@@29")
	example29()
	fmt.Println("@@30")
	example30()
	fmt.Println("@@31")
	example31()
}
