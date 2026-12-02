package energybasic

// TwoNode describes C*dT/dt = heat flow for coupled air and mass nodes.
// Capacities use energy/temperature, conductances power/temperature. RC functions
// reject nonfinite or nonpositive capacities and negative conductances in field order.
type TwoNode[T Float] struct {
	CAir     T // Air capacity, finite and positive.
	CMass    T // Mass capacity, finite and positive.
	GAirOut  T // Air-to-outside conductance, finite and nonnegative.
	GAirMass T // Air-to-mass conductance, finite and nonnegative.
	GMassOut T // Mass-to-outside conductance, finite and nonnegative; zero gives 2R2C.
}

// PowerLawFit holds q = C*dp^N; C uses flow/pressure^N, N is dimensionless,
// and RSquared is the dimensionless log-space determination in [0,1].
// Fit functions report invalid inputs or NoValue for a degenerate fit.
type PowerLawFit[T Float] struct{ C, N, RSquared T }

// DegreeDayKind selects the side of base counted in temperature-days. It performs no checks.
type DegreeDayKind int

// DegreeDayKind values select heating or cooling.
const (
	DegreeDayKindHeating DegreeDayKind = iota // DegreeDayKindHeating counts temperatures below base.
	DegreeDayKindCooling                      // DegreeDayKindCooling counts temperatures above base.
)

// String returns the fixture selector, or "unknown" for an unknown kind; no errors.
func (k DegreeDayKind) String() string {
	if k < 0 || k > DegreeDayKindCooling {
		return "unknown"
	}
	return [...]string{"heating", "cooling"}[k]
}

// DailyMethod selects the daily temperature integral, in temperature-days; no checks.
type DailyMethod int

// DailyMethod values select the daily integration formula.
const (
	DailyMethodMean       DailyMethod = iota // DailyMethodMean compares (min+max)/2 with base.
	DailyMethodMetOffice                     // DailyMethodMetOffice uses the four-case Met Office formula.
	DailyMethodSingleSine                    // DailyMethodSingleSine integrates a sine through min and max.
)

// String returns the fixture selector, or "unknown" for an unknown method; no errors.
func (m DailyMethod) String() string {
	if m < 0 || m > DailyMethodSingleSine {
		return "unknown"
	}
	return [...]string{"mean", "met_office", "single_sine"}[m]
}
