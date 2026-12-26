//! Given measured inputs, verify nominal bits, exact derivatives, correlations and corners.
use ricemath_energy_basic::uncertain::{Measured, UncertainError};
use ricemath_energy_basic::{
    Float, balance, daily, infiltration, iso13790, monthly, power_law, rc1, sine,
};
type TestResult = Result<(), Box<dyn core::error::Error>>;
fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 1e-12 + 1e-9 * expected.abs(),
        "{actual} != {expected}"
    );
}
macro_rules! bits {
    ($plain:path, $uncertain:path, [$($v:expr),+]) => {{
        let plain: f64 = $plain($($v),+)?;
        let output = $uncertain($(Measured::exact(<f64 as Float>::from_f64($v))),+)?;
        assert_eq!(plain.to_bits(), output.value.to_bits()); assert_eq!(output.std_dev,0.0);
        let plain = $plain($(<f32 as Float>::from_f64($v)),+)?;
        let output = $uncertain($(Measured::exact(<f32 as Float>::from_f64($v))),+)?;
        assert_eq!(plain.to_bits(), output.value.to_bits()); assert_eq!(output.std_dev,0.0);
    }};
}
#[test]
fn balance_plain_bits_and_exact_inputs() -> TestResult {
    bits!(
        balance::balance_point,
        balance::balance_point_u,
        [21.0, 600.0, 200.0]
    );
    bits!(
        balance::degree_day_energy,
        balance::degree_day_energy_u,
        [200.0, 2000.0, 0.8]
    );
    bits!(
        balance::ua_from_energy,
        balance::ua_from_energy_u,
        [12_000_000.0, 2000.0, 0.8]
    );
    Ok(())
}
#[test]
fn daily_plain_bits_and_exact_inputs() -> TestResult {
    bits!(
        daily::hdd_single_triangle,
        daily::hdd_single_triangle_u,
        [2.0, 12.0, 8.0]
    );
    bits!(
        daily::cdd_single_triangle,
        daily::cdd_single_triangle_u,
        [2.0, 12.0, 8.0]
    );
    bits!(
        daily::hdd_double_triangle,
        daily::hdd_double_triangle_u,
        [2.0, 12.0, 3.0, 8.0]
    );
    bits!(
        daily::cdd_double_triangle,
        daily::cdd_double_triangle_u,
        [2.0, 12.0, 3.0, 8.0]
    );
    Ok(())
}
#[test]
fn daily_mean_and_met_office_bits() -> TestResult {
    bits!(daily::hdd_mean, daily::hdd_mean_u, [2.0, 12.0, 8.0]);
    bits!(daily::cdd_mean, daily::cdd_mean_u, [2.0, 12.0, 8.0]);
    bits!(
        daily::hdd_met_office,
        daily::hdd_met_office_u,
        [2.0, 12.0, 8.0]
    );
    bits!(
        daily::cdd_met_office,
        daily::cdd_met_office_u,
        [2.0, 12.0, 8.0]
    );
    Ok(())
}
#[test]
fn infiltration_plain_bits_and_exact_inputs() -> TestResult {
    bits!(
        infiltration::sherman_grimsrud_flow,
        infiltration::sherman_grimsrud_flow_u,
        [100.0, 16.0, 3.0, 1.0, 1.0]
    );
    bits!(
        infiltration::enhanced_flow,
        infiltration::enhanced_flow_u,
        [0.05, 0.6, 16.0, 3.0, 1.0, 1.0, 0.8]
    );
    bits!(
        infiltration::air_changes_per_hour,
        infiltration::air_changes_per_hour_u,
        [0.05, 360.0]
    );
    Ok(())
}
#[test]
fn tracer_plain_bits() -> TestResult {
    bits!(
        infiltration::ach_from_decay,
        infiltration::ach_from_decay_u,
        [1000.0, 500.0, 100.0, 2.0]
    );
    bits!(
        infiltration::ach_from_constant_injection,
        infiltration::ach_from_constant_injection_u,
        [0.01, 0.002, 0.0004, 360.0]
    );
    Ok(())
}
type Replayed = Result<(Vec<f64>, f64), Box<dyn core::error::Error>>;
fn replay_row(name: &str, values: Vec<f64>, u: Vec<f64>) -> Replayed {
    Ok({
        macro_rules! replay {
            ($f:path) => {{
                let p = $f(
                    values.try_into().map_err(|_| "values length")?,
                    u.try_into().map_err(|_| "std_dev length")?,
                    None,
                )?;
                (p.gradient.to_vec(), p.output.std_dev)
            }};
        }
        match name {
            "balance_point" => replay!(balance::balance_point_propagate),
            "degree_day_energy" => replay!(balance::degree_day_energy_propagate),
            "ua_from_energy" => replay!(balance::ua_from_energy_propagate),
            "hdd_single_triangle" => replay!(daily::hdd_single_triangle_propagate),
            "cdd_single_triangle" => replay!(daily::cdd_single_triangle_propagate),
            "hdd_double_triangle" => replay!(daily::hdd_double_triangle_propagate),
            "cdd_double_triangle" => replay!(daily::cdd_double_triangle_propagate),
            "hdd_mean" => replay!(daily::hdd_mean_propagate),
            "cdd_mean" => replay!(daily::cdd_mean_propagate),
            "hdd_met_office" => replay!(daily::hdd_met_office_propagate),
            "cdd_met_office" => replay!(daily::cdd_met_office_propagate),
            "sherman_grimsrud_flow" => replay!(infiltration::sherman_grimsrud_flow_propagate),
            "enhanced_flow" => replay!(infiltration::enhanced_flow_propagate),
            "air_changes_per_hour" => replay!(infiltration::air_changes_per_hour_propagate),
            "ach_from_decay" => replay!(infiltration::ach_from_decay_propagate),
            "ach_from_constant_injection" => {
                replay!(infiltration::ach_from_constant_injection_propagate)
            }
            "hdd_monthly_erbs" => replay!(monthly::hdd_monthly_erbs_propagate),
            "cdd_monthly_erbs" => replay!(monthly::cdd_monthly_erbs_propagate),
            "hdd_monthly_hitchin" => replay!(monthly::hdd_monthly_hitchin_propagate),
            "cdd_monthly_hitchin" => replay!(monthly::cdd_monthly_hitchin_propagate),
            "stack_pressure" => replay!(power_law::stack_pressure_propagate),
            "wind_pressure" => replay!(power_law::wind_pressure_propagate),
            "wind_speed_power_law" => replay!(power_law::wind_speed_power_law_propagate),
            "wind_speed_log_law" => replay!(power_law::wind_speed_log_law_propagate),
            "wind_speed_site" => replay!(power_law::wind_speed_site_propagate),
            "wind_pressure_at_height" => replay!(power_law::wind_pressure_at_height_propagate),
            "power_law_flow" => replay!(power_law::power_law_flow_propagate),
            "leakage_area" => replay!(power_law::leakage_area_propagate),
            "superpose_flows" => replay!(power_law::superpose_flows_propagate),
            "rc1_time_constant" => replay!(rc1::rc1_time_constant_propagate),
            "rc1_steady" => replay!(rc1::rc1_steady_propagate),
            "rc1_step" => replay!(rc1::rc1_step_propagate),
            "rc1_heat_for_setpoint" => replay!(rc1::rc1_heat_for_setpoint_propagate),
            "hdd_single_sine" => replay!(sine::hdd_single_sine_propagate),
            "cdd_single_sine" => replay!(sine::cdd_single_sine_propagate),
            "hdd_double_sine" => replay!(sine::hdd_double_sine_propagate),
            "cdd_double_sine" => replay!(sine::cdd_double_sine_propagate),
            "cdd_single_sine_horizontal" => replay!(sine::cdd_single_sine_horizontal_propagate),
            "cdd_single_sine_vertical" => replay!(sine::cdd_single_sine_vertical_propagate),
            "cdd_double_sine_horizontal" => replay!(sine::cdd_double_sine_horizontal_propagate),
            "cdd_double_sine_vertical" => replay!(sine::cdd_double_sine_vertical_propagate),
            "iso13790_gain_split_air" => {
                let p = iso13790::iso13790_gain_split_propagate(
                    values.try_into().map_err(|_| "values length")?,
                    u.try_into().map_err(|_| "std_dev length")?,
                    None,
                )?;
                let p = p[0];
                (p.gradient.to_vec(), p.output.std_dev)
            }
            "iso13790_gain_split_surface" => {
                let p = iso13790::iso13790_gain_split_propagate(
                    values.try_into().map_err(|_| "values length")?,
                    u.try_into().map_err(|_| "std_dev length")?,
                    None,
                )?;
                let p = p[1];
                (p.gradient.to_vec(), p.output.std_dev)
            }
            "iso13790_gain_split_mass" => {
                let p = iso13790::iso13790_gain_split_propagate(
                    values.try_into().map_err(|_| "values length")?,
                    u.try_into().map_err(|_| "std_dev length")?,
                    None,
                )?;
                let p = p[2];
                (p.gradient.to_vec(), p.output.std_dev)
            }
            _ => return Err("unknown function".into()),
        }
    })
}
#[test]
fn reference_derivatives_and_deviations() -> TestResult {
    for line in include_str!("data/uncertain_reference.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'))
    {
        let mut fields = line.split('\t');
        let name = fields.next().ok_or("name")?;
        let parse = |text: &str| -> Result<Vec<f64>, core::num::ParseFloatError> {
            text.split(',').map(str::parse).collect()
        };
        let values = parse(fields.next().ok_or("values")?)?;
        let u = parse(fields.next().ok_or("std_dev")?)?;
        let expected = parse(fields.next().ok_or("gradient")?)?;
        let deviation: f64 = fields.next().ok_or("deviation")?.parse()?;
        let (gradient, std_dev) = replay_row(name, values, u)?;
        for (g, wanted) in gradient.into_iter().zip(expected) {
            close(g, wanted);
        }
        close(std_dev, deviation);
    }
    Ok(())
}
#[test]
fn measurement_validation_and_display() -> TestResult {
    for bad in [-1.0, f64::INFINITY, f64::NAN] {
        assert!(matches!(
            Measured::new(1.0, bad),
            Err(UncertainError::BadStdDev { input: "" })
        ));
    }
    assert!(Measured::new(f64::NAN, 0.0).is_ok());
    let p = balance::balance_point_u(
        Measured::exact(20.0),
        Measured::exact(1.0),
        Measured::new(1.0, 0.6)?,
    )?;
    assert!(p.to_string().contains("warning: near_limit: ua"));
    assert!(matches!(
        balance::balance_point_propagate([20.0, 1.0, 1.0], [0.0, -1.0, 0.0], None),
        Err(UncertainError::BadStdDev { input: "gains" })
    ));
    Ok(())
}
#[test]
fn correlations_validate_and_preserve_exact_cancellation() -> TestResult {
    let values = [20.0, 1.0, 1.0];
    let u = [1.0, 1.0, 0.0];
    let p = balance::balance_point_propagate(
        values,
        u,
        Some([[1.0, 1.0, 0.0], [1.0, 1.0, 0.0], [0.0, 0.0, 1.0]]),
    )?;
    assert_eq!(p.output.std_dev, 0.0);
    for r in [
        [[1.0, 0.2, 0.0], [0.1, 1.0, 0.0], [0.0, 0.0, 1.0]],
        [[0.9, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        [[1.0, 1.1, 0.0], [1.1, 1.0, 0.0], [0.0, 0.0, 1.0]],
        [[1.0, 0.9, 0.9], [0.9, 1.0, -0.9], [0.9, -0.9, 1.0]],
        [[1.0, f64::NAN, 0.0], [f64::NAN, 1.0, 0.0], [0.0, 0.0, 1.0]],
    ] {
        assert!(matches!(
            balance::balance_point_propagate(values, u, Some(r)),
            Err(UncertainError::BadCorrelation { .. })
        ));
    }
    Ok(())
}
#[test]
fn daily_seams_from_both_sides_and_linked_inputs() -> TestResult {
    for seam in [2.0_f64, 7.0, 12.0] {
        for offset in [-0.01, 0.0, 0.01] {
            let base = Measured::new(seam + offset, 0.1)?;
            let output =
                daily::hdd_met_office_u(Measured::exact(2.0), Measured::exact(12.0), base)?;
            assert!(output.warning.is_some());
            assert_eq!(
                output.value.to_bits(),
                daily::hdd_met_office(2.0, 12.0, seam + offset)?.to_bits()
            );
            let output =
                daily::cdd_met_office_u(Measured::new(2.0, 0.1)?, Measured::new(12.0, 0.1)?, base)?;
            assert!(output.warning.is_some());
        }
    }
    let r = [[1.0, -0.7, 0.2], [-0.7, 1.0, 0.1], [0.2, 0.1, 1.0]];
    let p = daily::hdd_met_office_propagate([2.0, 12.0, 7.0], [0.1, 0.2, 0.1], Some(r))?;
    assert!(p.output.warning.is_some());
    let bits = p.gradient.map(f64::to_bits);
    assert!(
        bits == [-0.25_f64, 0.0, 0.25].map(f64::to_bits)
            || bits == [-0.5_f64, -0.25, 0.75].map(f64::to_bits)
    );
    Ok(())
}
#[test]
fn missing_slopes_respect_exact_inputs_and_full_gradient() -> TestResult {
    let exact = infiltration::sherman_grimsrud_flow_u(
        Measured::exact(1.0),
        Measured::exact(0.0),
        Measured::exact(0.0),
        Measured::exact(1.0),
        Measured::exact(1.0),
    )?;
    assert_eq!(exact.std_dev, 0.0);
    assert!(
        infiltration::sherman_grimsrud_flow_propagate([1.0, 0.0, 0.0, 1.0, 1.0], [0.0; 5], None)
            .is_err()
    );
    assert!(
        infiltration::sherman_grimsrud_flow_u(
            Measured::exact(1.0),
            Measured::new(0.0, 0.1)?,
            Measured::exact(0.0),
            Measured::exact(1.0),
            Measured::exact(1.0)
        )
        .is_err()
    );
    assert!(daily::hdd_single_triangle_propagate([2.0, 2.0, 2.0], [0.0; 3], None).is_err());
    let exact = daily::hdd_single_triangle_u(
        Measured::exact(2.0),
        Measured::exact(2.0),
        Measured::exact(2.0),
    )?;
    assert_eq!(exact.std_dev, 0.0);
    Ok(())
}
fn normal(state: &mut u64) -> f64 {
    let mut sum = -6.0;
    for _ in 0..12 {
        *state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        sum += f64::from(u32::try_from(*state >> 32).unwrap_or(0)) / 4_294_967_296.0;
    }
    sum
}
fn monte_carlo<const N: usize>(
    values: [f64; N],
    u: [f64; N],
    linked: bool,
    call: impl Fn([f64; N]) -> Result<f64, ricemath_energy_basic::Error>,
) -> Result<f64, ricemath_energy_basic::Error> {
    let mut state = 0xa5e4_271c_98b3_d062;
    let mut mean = 0.0;
    let mut sum = 0.0;
    for count in 1..=30_000 {
        let shared = normal(&mut state);
        let mut sample = values;
        for (index, ((x, &nominal), &sigma)) in sample.iter_mut().zip(&values).zip(&u).enumerate() {
            let z = if linked && index < 2 {
                shared
            } else {
                normal(&mut state)
            };
            *x = nominal + sigma * z;
        }
        let output = call(sample)?;
        let delta = output - mean;
        mean += delta / f64::from(count);
        sum += delta * (output - mean);
    }
    Ok((sum / 29_999.0).sqrt())
}
#[test]
fn five_functions_match_fixed_seed_monte_carlo_including_linked_corner() -> TestResult {
    let p = balance::balance_point_propagate([21.0, 600.0, 200.0], [0.01, 0.1, 0.1], None)?;
    let mc = monte_carlo(
        [21.0, 600.0, 200.0],
        [0.01, 0.1, 0.1],
        false,
        |[a, b, c]| balance::balance_point(a, b, c),
    )?;
    assert!(p.output.std_dev >= 0.99 * mc);
    let p = daily::hdd_mean_propagate([2.0, 12.0, 7.0], [0.1, 0.1, 0.1], None)?;
    let mc = monte_carlo([2.0, 12.0, 7.0], [0.1, 0.1, 0.1], false, |[a, b, c]| {
        daily::hdd_mean(a, b, c)
    })?;
    assert!(p.output.std_dev >= 0.99 * mc);
    let r = [[1.0, 1.0, 0.0], [1.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let p = daily::hdd_met_office_propagate([2.0, 12.0, 7.0], [0.1, 0.2, 0.1], Some(r))?;
    let mc = monte_carlo([2.0, 12.0, 7.0], [0.1, 0.2, 0.1], true, |[a, b, c]| {
        daily::hdd_met_office(a, b, c)
    })?;
    assert!(p.output.std_dev >= 0.99 * mc);
    let p =
        daily::cdd_double_triangle_propagate([2.0, 12.0, 3.0, 8.0], [0.1, 0.1, 0.1, 0.1], None)?;
    let mc = monte_carlo(
        [2.0, 12.0, 3.0, 8.0],
        [0.1, 0.1, 0.1, 0.1],
        false,
        |[a, b, c, d]| daily::cdd_double_triangle(a, b, c, d),
    )?;
    assert!(p.output.std_dev >= 0.99 * mc);
    let p = infiltration::sherman_grimsrud_flow_propagate(
        [100.0, 16.0, 3.0, 1.0, 1.0],
        [0.01, 0.01, 0.001, 0.001, 0.001],
        None,
    )?;
    let mc = monte_carlo(
        [100.0, 16.0, 3.0, 1.0, 1.0],
        [0.01, 0.01, 0.001, 0.001, 0.001],
        false,
        |[a, b, c, d, e]| infiltration::sherman_grimsrud_flow(a, b, c, d, e),
    )?;
    assert!(p.output.std_dev >= 0.99 * mc);
    Ok(())
}
#[test]
fn each_bounded_input_warns() -> TestResult {
    macro_rules! limits { ($f:path,$values:expr,[$($index:expr),+]) => { check_limits($f,$values,&[$($index),+])? }; }
    limits!(balance::balance_point_propagate, [20.0, 1.0, 1.0], [2]);
    limits!(
        balance::degree_day_energy_propagate,
        [1.0, 1.0, 1.0],
        [0, 1, 2]
    );
    limits!(
        balance::ua_from_energy_propagate,
        [1.0, 1.0, 1.0],
        [0, 1, 2]
    );
    limits!(
        infiltration::sherman_grimsrud_flow_propagate,
        [1.0, 16.0, 3.0, 1.0, 1.0],
        [0, 2, 3, 4]
    );
    limits!(
        infiltration::enhanced_flow_propagate,
        [1.0, 0.6, 16.0, 3.0, 1.0, 1.0, 1.0],
        [0, 1, 3, 4, 5, 6]
    );
    limits!(
        infiltration::air_changes_per_hour_propagate,
        [1.0, 1.0],
        [0, 1]
    );
    limits!(
        infiltration::ach_from_decay_propagate,
        [150.0, 125.0, 100.0, 2.0],
        [0, 1, 2, 3]
    );
    limits!(
        infiltration::ach_from_constant_injection_propagate,
        [1.0, 125.0, 100.0, 2.0],
        [0, 1, 2, 3]
    );
    let p = daily::hdd_double_triangle_propagate(
        [2.0, 2.01, 2.0, 20.0],
        [0.01, 0.01, 0.01, 0.0],
        None,
    )?;
    assert!(p.output.warning.is_some());
    Ok(())
}
#[test]
fn smooth_triangle_seam_has_zero_gradient_but_positive_sampling_spread() -> TestResult {
    let point = [2.0, 12.0, 3.0, 12.0];
    let u = [0.0, 0.0, 0.0, 0.1];
    let p = daily::cdd_double_triangle_propagate(point, u, None)?;
    assert_eq!(p.gradient, [0.0; 4]);
    assert_eq!(p.output.std_dev, 0.0);
    assert!(p.output.warning.is_some());
    let mc = monte_carlo(point, u, false, |[a, b, c, d]| {
        daily::cdd_double_triangle(a, b, c, d)
    })?;
    assert!(mc > 0.0, "cross-seam sampling has nonzero quadratic spread");
    Ok(())
}
type Propagator<const N: usize> =
    fn(
        [f64; N],
        [f64; N],
        Option<[[f64; N]; N]>,
    ) -> Result<ricemath_energy_basic::uncertain::Propagated<f64, N>, UncertainError>;
fn check_limits<const N: usize>(
    call: Propagator<N>,
    values: [f64; N],
    indices: &[usize],
) -> TestResult {
    for &index in indices {
        let mut u = [0.0; N];
        if let (Some(std), Some(value)) = (u.get_mut(index), values.get(index)) {
            *std = value.abs() * 0.51;
        }
        assert!(call(values, u, None)?.output.warning.is_some());
    }
    Ok(())
}
