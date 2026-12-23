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

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 1e-12 + 1e-9 * expected.abs(),
        "{actual} != {expected}"
    );
}
#[test]
fn reference_derivatives_and_deviations() -> Result<(), Box<dyn std::error::Error>> {
    for line in include_str!("data/uncertain_reference.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'))
    {
        let mut fields = line.split('\t');
        let name = fields.next().ok_or("name")?;
        let parse = |text: &str| -> Result<Vec<f64>, std::num::ParseFloatError> {
            text.split(',').map(str::parse).collect()
        };
        let values = parse(fields.next().ok_or("values")?)?;
        let u = parse(fields.next().ok_or("std_dev")?)?;
        let expected = parse(fields.next().ok_or("gradient")?)?;
        let deviation: f64 = fields.next().ok_or("deviation")?.parse()?;
        let (gradient, std_dev) = match name {
            "balance_point" => {
                let p = ricemath_energy_basic::balance::balance_point_propagate(
                    values.try_into().map_err(|_| "values length")?,
                    u.try_into().map_err(|_| "std_dev length")?,
                    None,
                )?;
                (p.gradient.to_vec(), p.output.std_dev)
            }
            "degree_day_energy" => {
                let p = ricemath_energy_basic::balance::degree_day_energy_propagate(
                    values.try_into().map_err(|_| "values length")?,
                    u.try_into().map_err(|_| "std_dev length")?,
                    None,
                )?;
                (p.gradient.to_vec(), p.output.std_dev)
            }
            "ua_from_energy" => {
                let p = ricemath_energy_basic::balance::ua_from_energy_propagate(
                    values.try_into().map_err(|_| "values length")?,
                    u.try_into().map_err(|_| "std_dev length")?,
                    None,
                )?;
                (p.gradient.to_vec(), p.output.std_dev)
            }
            "hdd_single_triangle" => {
                let p = ricemath_energy_basic::daily::hdd_single_triangle_propagate(
                    values.try_into().map_err(|_| "values length")?,
                    u.try_into().map_err(|_| "std_dev length")?,
                    None,
                )?;
                (p.gradient.to_vec(), p.output.std_dev)
            }
            "cdd_single_triangle" => {
                let p = ricemath_energy_basic::daily::cdd_single_triangle_propagate(
                    values.try_into().map_err(|_| "values length")?,
                    u.try_into().map_err(|_| "std_dev length")?,
                    None,
                )?;
                (p.gradient.to_vec(), p.output.std_dev)
            }
            "hdd_double_triangle" => {
                let p = ricemath_energy_basic::daily::hdd_double_triangle_propagate(
                    values.try_into().map_err(|_| "values length")?,
                    u.try_into().map_err(|_| "std_dev length")?,
                    None,
                )?;
                (p.gradient.to_vec(), p.output.std_dev)
            }
            "cdd_double_triangle" => {
                let p = ricemath_energy_basic::daily::cdd_double_triangle_propagate(
                    values.try_into().map_err(|_| "values length")?,
                    u.try_into().map_err(|_| "std_dev length")?,
                    None,
                )?;
                (p.gradient.to_vec(), p.output.std_dev)
            }
            "hdd_mean" => {
                let p = ricemath_energy_basic::daily::hdd_mean_propagate(
                    values.try_into().map_err(|_| "values length")?,
                    u.try_into().map_err(|_| "std_dev length")?,
                    None,
                )?;
                (p.gradient.to_vec(), p.output.std_dev)
            }
            "cdd_mean" => {
                let p = ricemath_energy_basic::daily::cdd_mean_propagate(
                    values.try_into().map_err(|_| "values length")?,
                    u.try_into().map_err(|_| "std_dev length")?,
                    None,
                )?;
                (p.gradient.to_vec(), p.output.std_dev)
            }
            "hdd_met_office" => {
                let p = ricemath_energy_basic::daily::hdd_met_office_propagate(
                    values.try_into().map_err(|_| "values length")?,
                    u.try_into().map_err(|_| "std_dev length")?,
                    None,
                )?;
                (p.gradient.to_vec(), p.output.std_dev)
            }
            "cdd_met_office" => {
                let p = ricemath_energy_basic::daily::cdd_met_office_propagate(
                    values.try_into().map_err(|_| "values length")?,
                    u.try_into().map_err(|_| "std_dev length")?,
                    None,
                )?;
                (p.gradient.to_vec(), p.output.std_dev)
            }
            "sherman_grimsrud_flow" => {
                let p = ricemath_energy_basic::infiltration::sherman_grimsrud_flow_propagate(
                    values.try_into().map_err(|_| "values length")?,
                    u.try_into().map_err(|_| "std_dev length")?,
                    None,
                )?;
                (p.gradient.to_vec(), p.output.std_dev)
            }
            "enhanced_flow" => {
                let p = ricemath_energy_basic::infiltration::enhanced_flow_propagate(
                    values.try_into().map_err(|_| "values length")?,
                    u.try_into().map_err(|_| "std_dev length")?,
                    None,
                )?;
                (p.gradient.to_vec(), p.output.std_dev)
            }
            "air_changes_per_hour" => {
                let p = ricemath_energy_basic::infiltration::air_changes_per_hour_propagate(
                    values.try_into().map_err(|_| "values length")?,
                    u.try_into().map_err(|_| "std_dev length")?,
                    None,
                )?;
                (p.gradient.to_vec(), p.output.std_dev)
            }
            "ach_from_decay" => {
                let p = ricemath_energy_basic::infiltration::ach_from_decay_propagate(
                    values.try_into().map_err(|_| "values length")?,
                    u.try_into().map_err(|_| "std_dev length")?,
                    None,
                )?;
                (p.gradient.to_vec(), p.output.std_dev)
            }
            "ach_from_constant_injection" => {
                let p = ricemath_energy_basic::infiltration::ach_from_constant_injection_propagate(
                    values.try_into().map_err(|_| "values length")?,
                    u.try_into().map_err(|_| "std_dev length")?,
                    None,
                )?;
                (p.gradient.to_vec(), p.output.std_dev)
            }
            _ => return Err("unknown function".into()),
        };
        for (g, wanted) in gradient.into_iter().zip(expected) {
            close(g, wanted);
        }
        close(std_dev, deviation);
    }
    Ok(())
}

#[test]
fn balance_plain_bits_and_exact_inputs() -> Result<(), Box<dyn std::error::Error>> {
    let plain = ricemath_energy_basic::balance::balance_point(21.0_f32, 600.0_f32, 200.0_f32)?;
    let output = ricemath_energy_basic::balance::balance_point_u(
        Measured::exact(21.0_f32),
        Measured::exact(600.0_f32),
        Measured::exact(200.0_f32),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    let plain = ricemath_energy_basic::balance::balance_point(21.0_f64, 600.0_f64, 200.0_f64)?;
    let output = ricemath_energy_basic::balance::balance_point_u(
        Measured::exact(21.0_f64),
        Measured::exact(600.0_f64),
        Measured::exact(200.0_f64),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    let plain = ricemath_energy_basic::balance::degree_day_energy(200.0_f32, 2000.0_f32, 0.8_f32)?;
    let output = ricemath_energy_basic::balance::degree_day_energy_u(
        Measured::exact(200.0_f32),
        Measured::exact(2000.0_f32),
        Measured::exact(0.8_f32),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    let plain = ricemath_energy_basic::balance::degree_day_energy(200.0_f64, 2000.0_f64, 0.8_f64)?;
    let output = ricemath_energy_basic::balance::degree_day_energy_u(
        Measured::exact(200.0_f64),
        Measured::exact(2000.0_f64),
        Measured::exact(0.8_f64),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    let plain =
        ricemath_energy_basic::balance::ua_from_energy(12000000.0_f32, 2000.0_f32, 0.8_f32)?;
    let output = ricemath_energy_basic::balance::ua_from_energy_u(
        Measured::exact(12000000.0_f32),
        Measured::exact(2000.0_f32),
        Measured::exact(0.8_f32),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    let plain =
        ricemath_energy_basic::balance::ua_from_energy(12000000.0_f64, 2000.0_f64, 0.8_f64)?;
    let output = ricemath_energy_basic::balance::ua_from_energy_u(
        Measured::exact(12000000.0_f64),
        Measured::exact(2000.0_f64),
        Measured::exact(0.8_f64),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    Ok(())
}

#[test]
fn daily_plain_bits_and_exact_inputs() -> Result<(), Box<dyn std::error::Error>> {
    let plain = ricemath_energy_basic::daily::hdd_single_triangle(2.0_f32, 12.0_f32, 8.0_f32)?;
    let output = ricemath_energy_basic::daily::hdd_single_triangle_u(
        Measured::exact(2.0_f32),
        Measured::exact(12.0_f32),
        Measured::exact(8.0_f32),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    let plain = ricemath_energy_basic::daily::hdd_single_triangle(2.0_f64, 12.0_f64, 8.0_f64)?;
    let output = ricemath_energy_basic::daily::hdd_single_triangle_u(
        Measured::exact(2.0_f64),
        Measured::exact(12.0_f64),
        Measured::exact(8.0_f64),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    let plain = ricemath_energy_basic::daily::cdd_single_triangle(2.0_f32, 12.0_f32, 8.0_f32)?;
    let output = ricemath_energy_basic::daily::cdd_single_triangle_u(
        Measured::exact(2.0_f32),
        Measured::exact(12.0_f32),
        Measured::exact(8.0_f32),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    let plain = ricemath_energy_basic::daily::cdd_single_triangle(2.0_f64, 12.0_f64, 8.0_f64)?;
    let output = ricemath_energy_basic::daily::cdd_single_triangle_u(
        Measured::exact(2.0_f64),
        Measured::exact(12.0_f64),
        Measured::exact(8.0_f64),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    let plain =
        ricemath_energy_basic::daily::hdd_double_triangle(2.0_f32, 12.0_f32, 3.0_f32, 8.0_f32)?;
    let output = ricemath_energy_basic::daily::hdd_double_triangle_u(
        Measured::exact(2.0_f32),
        Measured::exact(12.0_f32),
        Measured::exact(3.0_f32),
        Measured::exact(8.0_f32),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    let plain =
        ricemath_energy_basic::daily::hdd_double_triangle(2.0_f64, 12.0_f64, 3.0_f64, 8.0_f64)?;
    let output = ricemath_energy_basic::daily::hdd_double_triangle_u(
        Measured::exact(2.0_f64),
        Measured::exact(12.0_f64),
        Measured::exact(3.0_f64),
        Measured::exact(8.0_f64),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    let plain =
        ricemath_energy_basic::daily::cdd_double_triangle(2.0_f32, 12.0_f32, 3.0_f32, 8.0_f32)?;
    let output = ricemath_energy_basic::daily::cdd_double_triangle_u(
        Measured::exact(2.0_f32),
        Measured::exact(12.0_f32),
        Measured::exact(3.0_f32),
        Measured::exact(8.0_f32),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    let plain =
        ricemath_energy_basic::daily::cdd_double_triangle(2.0_f64, 12.0_f64, 3.0_f64, 8.0_f64)?;
    let output = ricemath_energy_basic::daily::cdd_double_triangle_u(
        Measured::exact(2.0_f64),
        Measured::exact(12.0_f64),
        Measured::exact(3.0_f64),
        Measured::exact(8.0_f64),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    let plain = ricemath_energy_basic::daily::hdd_mean(2.0_f32, 12.0_f32, 8.0_f32)?;
    let output = ricemath_energy_basic::daily::hdd_mean_u(
        Measured::exact(2.0_f32),
        Measured::exact(12.0_f32),
        Measured::exact(8.0_f32),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    let plain = ricemath_energy_basic::daily::hdd_mean(2.0_f64, 12.0_f64, 8.0_f64)?;
    let output = ricemath_energy_basic::daily::hdd_mean_u(
        Measured::exact(2.0_f64),
        Measured::exact(12.0_f64),
        Measured::exact(8.0_f64),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    let plain = ricemath_energy_basic::daily::cdd_mean(2.0_f32, 12.0_f32, 8.0_f32)?;
    let output = ricemath_energy_basic::daily::cdd_mean_u(
        Measured::exact(2.0_f32),
        Measured::exact(12.0_f32),
        Measured::exact(8.0_f32),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    let plain = ricemath_energy_basic::daily::cdd_mean(2.0_f64, 12.0_f64, 8.0_f64)?;
    let output = ricemath_energy_basic::daily::cdd_mean_u(
        Measured::exact(2.0_f64),
        Measured::exact(12.0_f64),
        Measured::exact(8.0_f64),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    let plain = ricemath_energy_basic::daily::hdd_met_office(2.0_f32, 12.0_f32, 8.0_f32)?;
    let output = ricemath_energy_basic::daily::hdd_met_office_u(
        Measured::exact(2.0_f32),
        Measured::exact(12.0_f32),
        Measured::exact(8.0_f32),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    let plain = ricemath_energy_basic::daily::hdd_met_office(2.0_f64, 12.0_f64, 8.0_f64)?;
    let output = ricemath_energy_basic::daily::hdd_met_office_u(
        Measured::exact(2.0_f64),
        Measured::exact(12.0_f64),
        Measured::exact(8.0_f64),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    let plain = ricemath_energy_basic::daily::cdd_met_office(2.0_f32, 12.0_f32, 8.0_f32)?;
    let output = ricemath_energy_basic::daily::cdd_met_office_u(
        Measured::exact(2.0_f32),
        Measured::exact(12.0_f32),
        Measured::exact(8.0_f32),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    let plain = ricemath_energy_basic::daily::cdd_met_office(2.0_f64, 12.0_f64, 8.0_f64)?;
    let output = ricemath_energy_basic::daily::cdd_met_office_u(
        Measured::exact(2.0_f64),
        Measured::exact(12.0_f64),
        Measured::exact(8.0_f64),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    Ok(())
}

#[test]
fn infiltration_plain_bits_and_exact_inputs() -> Result<(), Box<dyn std::error::Error>> {
    let plain = ricemath_energy_basic::infiltration::sherman_grimsrud_flow(
        100.0_f32, 16.0_f32, 3.0_f32, 1.0_f32, 1.0_f32,
    )?;
    let output = ricemath_energy_basic::infiltration::sherman_grimsrud_flow_u(
        Measured::exact(100.0_f32),
        Measured::exact(16.0_f32),
        Measured::exact(3.0_f32),
        Measured::exact(1.0_f32),
        Measured::exact(1.0_f32),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    let plain = ricemath_energy_basic::infiltration::sherman_grimsrud_flow(
        100.0_f64, 16.0_f64, 3.0_f64, 1.0_f64, 1.0_f64,
    )?;
    let output = ricemath_energy_basic::infiltration::sherman_grimsrud_flow_u(
        Measured::exact(100.0_f64),
        Measured::exact(16.0_f64),
        Measured::exact(3.0_f64),
        Measured::exact(1.0_f64),
        Measured::exact(1.0_f64),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    let plain = ricemath_energy_basic::infiltration::enhanced_flow(
        0.05_f32, 0.6_f32, 16.0_f32, 3.0_f32, 1.0_f32, 1.0_f32, 0.8_f32,
    )?;
    let output = ricemath_energy_basic::infiltration::enhanced_flow_u(
        Measured::exact(0.05_f32),
        Measured::exact(0.6_f32),
        Measured::exact(16.0_f32),
        Measured::exact(3.0_f32),
        Measured::exact(1.0_f32),
        Measured::exact(1.0_f32),
        Measured::exact(0.8_f32),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    let plain = ricemath_energy_basic::infiltration::enhanced_flow(
        0.05_f64, 0.6_f64, 16.0_f64, 3.0_f64, 1.0_f64, 1.0_f64, 0.8_f64,
    )?;
    let output = ricemath_energy_basic::infiltration::enhanced_flow_u(
        Measured::exact(0.05_f64),
        Measured::exact(0.6_f64),
        Measured::exact(16.0_f64),
        Measured::exact(3.0_f64),
        Measured::exact(1.0_f64),
        Measured::exact(1.0_f64),
        Measured::exact(0.8_f64),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    let plain = ricemath_energy_basic::infiltration::air_changes_per_hour(0.05_f32, 360.0_f32)?;
    let output = ricemath_energy_basic::infiltration::air_changes_per_hour_u(
        Measured::exact(0.05_f32),
        Measured::exact(360.0_f32),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    let plain = ricemath_energy_basic::infiltration::air_changes_per_hour(0.05_f64, 360.0_f64)?;
    let output = ricemath_energy_basic::infiltration::air_changes_per_hour_u(
        Measured::exact(0.05_f64),
        Measured::exact(360.0_f64),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    let plain = ricemath_energy_basic::infiltration::ach_from_decay(
        1000.0_f32, 500.0_f32, 100.0_f32, 2.0_f32,
    )?;
    let output = ricemath_energy_basic::infiltration::ach_from_decay_u(
        Measured::exact(1000.0_f32),
        Measured::exact(500.0_f32),
        Measured::exact(100.0_f32),
        Measured::exact(2.0_f32),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    let plain = ricemath_energy_basic::infiltration::ach_from_decay(
        1000.0_f64, 500.0_f64, 100.0_f64, 2.0_f64,
    )?;
    let output = ricemath_energy_basic::infiltration::ach_from_decay_u(
        Measured::exact(1000.0_f64),
        Measured::exact(500.0_f64),
        Measured::exact(100.0_f64),
        Measured::exact(2.0_f64),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    let plain = ricemath_energy_basic::infiltration::ach_from_constant_injection(
        0.01_f32, 0.002_f32, 0.0004_f32, 360.0_f32,
    )?;
    let output = ricemath_energy_basic::infiltration::ach_from_constant_injection_u(
        Measured::exact(0.01_f32),
        Measured::exact(0.002_f32),
        Measured::exact(0.0004_f32),
        Measured::exact(360.0_f32),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    let plain = ricemath_energy_basic::infiltration::ach_from_constant_injection(
        0.01_f64, 0.002_f64, 0.0004_f64, 360.0_f64,
    )?;
    let output = ricemath_energy_basic::infiltration::ach_from_constant_injection_u(
        Measured::exact(0.01_f64),
        Measured::exact(0.002_f64),
        Measured::exact(0.0004_f64),
        Measured::exact(360.0_f64),
    )?;
    assert_eq!(plain.to_bits(), output.value.to_bits());
    assert_eq!(output.std_dev, 0.0);
    Ok(())
}
