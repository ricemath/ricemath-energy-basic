// Package energybasic calculates basic building energy quantities for float32
// and float64. It is a port of the Rust crate ricemath-energy-basic.
//
// The package is pure Go. It uses the standard library only. It needs no cgo
// and no other module.
//
// # What it calculates
//
// The package holds balance point and degree-day energy, daily, monthly, sine
// and hourly degree days, regression fits, infiltration and air change rates,
// stack and wind pressure, leakage flows, one-node and two-node RC models, and
// temperature bins.
//
// Inputs use one consistent set of units. Temperatures share a unit, and degree
// days follow it. RC models share energy, temperature and time units.
// Infiltration uses the units of the coefficients of the caller. The package
// checks no unit and makes no unit conversion.
//
// # Types
//
// [Float] is the type set of every calculation: float32 or float64, including
// named types. The selector types are [DegreeDayKind] and [DailyMethod]. The
// result types are [TwoNode] and [PowerLawFit].
//
// # Errors
//
// A calculation returns a value and an error. The first input that fails, in
// argument order, is the one reported. [ErrInvalidInput] marks an invalid,
// nonfinite or out-of-domain input. [ErrNoValue] marks valid inputs for which
// no finite result exists. Use errors.Is to classify an error. Use errors.As
// with [InvalidInputError] or [NoValueError] to read its fields.
//
// # Examples
//
// See the examples in example_test.go and the document docs/go.md in the
// repository https://github.com/ricemath/ricemath-energy-basic.
package energybasic
