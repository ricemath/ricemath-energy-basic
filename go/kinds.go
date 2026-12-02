package energybasic

// TwoNode describes C*dT/dt = heat flow for coupled air and mass nodes.
// Capacities use energy/temperature, conductances power/temperature. RC functions
// reject nonfinite or nonpositive capacities and negative conductances in field order.
type TwoNode[T Float] struct {
	// Air capacity, finite and positive.
	CAir T
	// Mass capacity, finite and positive.
	CMass T
	// Air-to-outside conductance, finite and nonnegative.
	GAirOut T
	// Air-to-mass conductance, finite and nonnegative.
	GAirMass T
	// Mass-to-outside conductance, finite and nonnegative; zero gives 2R2C.
	GMassOut T
}

// PowerLawFit holds q = C*dp^N; C uses flow/pressure^N, N is dimensionless,
// and RSquared is the dimensionless log-space determination in [0,1].
// Fit functions report invalid inputs or NoValue for a degenerate fit.
type PowerLawFit[T Float] struct{ C, N, RSquared T }

// DegreeDayKind selects the side of base counted in temperature-days. It performs no checks.
type DegreeDayKind int

const (
	// DegreeDayKindHeating counts temperatures below base.
	DegreeDayKindHeating DegreeDayKind = iota
	// DegreeDayKindCooling counts temperatures above base.
	DegreeDayKindCooling
)

// String returns the fixture selector, or "unknown" for an unknown kind; no errors.
func (k DegreeDayKind) String() string {
	switch k {
	case DegreeDayKindHeating:
		return "heating"
	case DegreeDayKindCooling:
		return "cooling"
	}
	return "unknown"
}

// DailyMethod selects the daily temperature integral, in temperature-days; no checks.
type DailyMethod int

const (
	// DailyMethodMean compares (min+max)/2 with base.
	DailyMethodMean DailyMethod = iota
	// DailyMethodMetOffice uses the four-case Met Office formula.
	DailyMethodMetOffice
	// DailyMethodSingleSine integrates a sine through min and max.
	DailyMethodSingleSine
)

// String returns the fixture selector, or "unknown" for an unknown method; no errors.
func (m DailyMethod) String() string {
	switch m {
	case DailyMethodMean:
		return "mean"
	case DailyMethodMetOffice:
		return "met_office"
	case DailyMethodSingleSine:
		return "single_sine"
	}
	return "unknown"
}
