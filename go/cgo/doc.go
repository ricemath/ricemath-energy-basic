// Package energybasiccgo provides Rust results through the C library; pure Go energybasic is the default.
// It requires cgo, a C compiler, and target/release/libricemath_energy_basic_capi.a, built with
// cargo build --release -p ricemath-energy-basic-capi. All 36 calculations support float64 and F32-suffixed float32.
// Selectors, TwoNode, PowerLawFit and errors use energybasic types. Each call owns its error detail.
// Functions without C entry points remain pure Go only: AchFromConstantInjection, AchFromDecay, AchFromDecaySeries,
// BinEnergy, CddDoubleTriangle, CddMonthlyHitchin, CddSingleTriangle, DegreeDayRegression, DegreeDaysFromBins,
// DegreeDaysHitchinMonths, HddDoubleTriangle, HddMonthlyHitchin, HddSingleTriangle, NeutralLevel, Rc1HeatForSetpoints,
// Rc1Simulate, StackFlows, TemperatureBins, TwoNodeSimulate, VariableBaseFit, WindPressureAtHeight,
// WindSpeedLogLaw, WindSpeedPowerLaw, WindSpeedSite.
package energybasiccgo
