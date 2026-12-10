package energybasic

// Version is the library version, matching the Rust crate.
const Version = "0.1.1"

// Float permits either floating-point precision, including named types.
type Float interface {
	~float32 | ~float64
}
