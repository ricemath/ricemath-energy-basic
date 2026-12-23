//! Given measured inputs, uncertainty preserves nominal bits and exposes exact gradients.
use ricemath_energy_basic::balance::{balance_point_propagate, balance_point_u};
use ricemath_energy_basic::uncertain::Measured;

#[test]
fn measured_balance_preserves_plain_value_and_full_gradient()
-> Result<(), Box<dyn std::error::Error>> {
    let output = balance_point_u(
        Measured::exact(21.0_f64),
        Measured::new(600.0, 10.0)?,
        Measured::new(200.0, 2.0)?,
    )?;
    assert_eq!(
        output.value.to_bits(),
        ricemath_energy_basic::balance_point(21.0_f64, 600.0, 200.0)?.to_bits()
    );
    let propagated = balance_point_propagate([21.0_f64, 600.0, 200.0], [0.0, 10.0, 2.0], None)?;
    assert_eq!(propagated.gradient, [1.0, -0.005, 0.015]);
    assert!((output.std_dev - 0.0034_f64.sqrt()).abs() < 1e-14);
    Ok(())
}
