// Package energybasiccgo provides Rust calculation results through the C library.
// It requires cgo, a C compiler, and target/release/libricemath_energy_basic_capi.a;
// build the archive with cargo build --release -p ricemath-energy-basic-capi first.
// The pure Go package energybasic is the default for portable use.
//
// All 36 C calculations are exposed for float64 and, with suffix F32, float32.
// Selectors, TwoNode, PowerLawFit and error types come from package energybasic.
// Each call owns its error detail and copies slice inputs; no shared error state
// or unsafe Go pointer conversion is used. Results retain the Rust result bits.
//
// The following calculations have no C entry point and remain pure Go only:
// AchFromConstantInjection, AchFromDecay, AchFromDecaySeries,
// BinEnergy, CddDoubleTriangle, CddMonthlyHitchin,
// CddSingleTriangle, DegreeDayRegression, DegreeDaysFromBins,
// DegreeDaysHitchinMonths, HddDoubleTriangle, HddMonthlyHitchin,
// HddSingleTriangle, NeutralLevel, Rc1HeatForSetpoints,
// Rc1Simulate, StackFlows, TemperatureBins,
// TwoNodeSimulate, VariableBaseFit, WindPressureAtHeight,
// WindSpeedLogLaw, WindSpeedPowerLaw, WindSpeedSite.
package energybasiccgo
