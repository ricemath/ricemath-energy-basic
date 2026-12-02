// Package energybasic provides basic building energy methods for float32 and
// float64. It ports the Rust crate ricemath-energy-basic in this repository.
// Inputs use one consistent set of units: temperatures share a unit, degree days
// follow it, RC models share energy, temperature and time units, and infiltration
// uses the units of the caller's coefficients.
package energybasic

// Version is the library version, matching the Rust crate.
const Version = "0.1.0"

// Float permits either floating-point precision, including named types.
type Float interface {
	~float32 | ~float64
}
