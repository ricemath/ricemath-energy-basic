//! Upper-cutoff oracle replay and independent properties.
use ricemath_energy_basic::sine::{
    cdd_double_sine_horizontal, cdd_double_sine_vertical, cdd_single_sine,
    cdd_single_sine_horizontal, cdd_single_sine_vertical,
};

#[test]
fn cutoff_outside_range() {
    assert_eq!(cdd_single_sine_horizontal(10.0_f64, 20.0, 0.0, 30.0), cdd_single_sine(10.0, 20.0, 0.0));
    assert_eq!(cdd_single_sine_vertical(10.0_f64, 20.0, 0.0, 5.0), Ok(0.0));
    assert_eq!(cdd_double_sine_horizontal(10.0_f32, 20.0, 12.0, 0.0, 5.0), Ok(5.0));
    assert_eq!(cdd_double_sine_vertical(10.0_f32, 20.0, 12.0, 0.0, 5.0), Ok(0.0));
}
