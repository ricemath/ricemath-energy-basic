I will port daily degree days and the power-law fit into the existing generic Ada library.
I will first inspect the Rust definitions, Ada error types, and fixture replay harness.
Tests will cover both real types, fixture errors, and the Rust property cases.
I will keep edits in ada/ apart from this required work record and run the declared gate.
The current Rust modules also contain triangle methods and variable-base regression; these public functions are included in the port. Existing Ada replay support can validate the main fixtures; supplementary data needs column adaptation in the new test unit.
Added the AUnit replay test before implementation, including the supplementary triangle and variable-base fixture files. The first build checks that the new test requires the missing packages; next I will implement both generic units.
