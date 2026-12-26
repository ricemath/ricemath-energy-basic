//! Given a shared `Measured` value of ricemath-core, it goes into a `_u` function with no
//! conversion, and `from_fraction` gives an input with no uncertainty.
use num_core::Fraction;
use num_core::measured::Measured as SharedMeasured;
use ricemath_energy_basic::uncertain::{Measured, UncertainError};
use ricemath_energy_basic::power_law;

type TestResult = Result<(), Box<dyn core::error::Error>>;

#[test]
fn shared_measured_goes_into_a_u_function() -> TestResult {
    let shared: SharedMeasured<f64> = SharedMeasured::new(1.2, 0.01)?;
    let out = power_law::wind_pressure_u(
        shared,
        SharedMeasured::exact(0.5),
        SharedMeasured::exact(5.0),
    )?;
    assert!(out.output.std_dev > 0.0);
    Ok(())
}

#[test]
fn from_fraction_has_no_uncertainty() -> TestResult {
    let third = Fraction::new(1, 3).ok_or("fraction")?;
    let m = Measured::<f64>::from_fraction(third).ok_or("float")?;
    assert_eq!(m.value().to_bits(), (1.0_f64 / 3.0).to_bits());
    assert_eq!(m.std_dev(), 0.0);
    Ok(())
}

#[test]
fn bad_std_dev_error_text_is_unchanged() {
    let error = Measured::new(1.0_f64, -1.0).map_err(UncertainError::from);
    assert_eq!(
        error.map(|_| ()).err().map(|e| e.to_string()).as_deref(),
        Some("std_dev is negative, infinite or NaN")
    );
}
