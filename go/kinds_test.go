package energybasic

import "testing"

func TestDegreeDayKindAndDailyMethod(t *testing.T) {
	if DegreeDayKindHeating.String() != "heating" || DegreeDayKindCooling.String() != "cooling" || DegreeDayKind(-1).String() != "unknown" {
		t.Fatal("degree-day names")
	}
	if DailyMethodMean.String() != "mean" || DailyMethodMetOffice.String() != "met_office" || DailyMethodSingleSine.String() != "single_sine" || DailyMethod(-1).String() != "unknown" {
		t.Fatal("daily method names")
	}
}
func TestTwoNodeAndPowerLawFit(t *testing.T) {
	n := TwoNode[float32]{CAir: 1, CMass: 2, GAirOut: 3, GAirMass: 4, GMassOut: 0}
	f := PowerLawFit[float64]{C: 2, N: .65, RSquared: 1}
	if n.CAir != 1 || n.CMass != 2 || n.GAirOut != 3 || n.GAirMass != 4 || n.GMassOut != 0 || f.C != 2 || f.N != .65 || f.RSquared != 1 {
		t.Fatal("shared fields")
	}
}
