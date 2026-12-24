//! Given measured inputs, the superposition, first-order room and sine degree-day `_u` forms keep
//! plain bits, warn near limits and joins, refuse a missing slope, and match a fixed-seed
//! Monte Carlo run.
use ricemath_energy_basic::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_energy_basic::{Float, power_law, rc1, sine};
type TestResult = Result<(), Box<dyn core::error::Error>>;

fn m(v: f64, u: f64) -> Result<Measured<f64>, UncertainError> {
    Measured::new(v, u)
}
fn e(v: f64) -> Measured<f64> {
    Measured::exact(v)
}
/// Fixed-seed generator for the Monte Carlo checks (xorshift64*, normal by Box-Muller).
struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let bits = self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11;
        // The 53 bits are split in two exact halves, so no cast loses precision.
        let high = f64::from(u32::try_from(bits >> 32).unwrap_or(0));
        let low = f64::from(u32::try_from(bits & 0xffff_ffff).unwrap_or(0));
        (high * 4_294_967_296.0 + low + 0.5) / 9_007_199_254_740_992.0
    }
    fn normal(&mut self) -> f64 {
        (-2.0 * self.unit().ln()).sqrt() * (core::f64::consts::TAU * self.unit()).cos()
    }
}
/// Standard deviation of `f` over 20 000 draws of inputs `x` with deviations `u` and one
/// correlation `rho` between the first two inputs.
fn sampled<const N: usize>(
    x: [f64; N],
    u: [f64; N],
    rho: f64,
    seed: u64,
    f: impl Fn([f64; N]) -> Result<f64, ricemath_energy_basic::Error>,
) -> Result<f64, Box<dyn core::error::Error>> {
    let mut rng = Rng(seed);
    let (mut s, mut s2) = (0.0, 0.0);
    let n = 20_000;
    for _ in 0..n {
        let mut z = [0.0; N];
        for v in &mut z {
            *v = rng.normal();
        }
        if N > 1 {
            z[1] = rho * z[0] + (1.0 - rho * rho).sqrt() * z[1];
        }
        let mut p = x;
        for i in 0..N {
            p[i] += u[i] * z[i];
        }
        let v = f(p)?;
        s += v;
        s2 += v * v;
    }
    let mean = s / f64::from(n);
    Ok((s2 / f64::from(n) - mean * mean).sqrt())
}

macro_rules! bits {
    ($plain:path, $uncertain:path, [$($v:expr),+]) => {{
        let plain: f64 = $plain($($v),+)?;
        let output = $uncertain($(Measured::exact(<f64 as Float>::from_f64($v))),+)?;
        assert_eq!(plain.to_bits(), output.value.to_bits());
        assert_eq!(output.std_dev, 0.0);
        let plain = $plain($(<f32 as Float>::from_f64($v)),+)?;
        let output = $uncertain($(Measured::exact(<f32 as Float>::from_f64($v))),+)?;
        assert_eq!(plain.to_bits(), output.value.to_bits());
        assert_eq!(output.std_dev, 0.0);
    }};
}

#[test]
fn plain_bits_and_exact_inputs() -> TestResult {
    bits!(
        power_law::superpose_flows,
        power_law::superpose_flows_u,
        [0.02, 0.03, 0.65, 0.1]
    );
    bits!(
        rc1::rc1_time_constant,
        rc1::rc1_time_constant_u,
        [0.01, 1e6]
    );
    Ok(())
}

#[test]
fn plain_bits_and_exact_inputs_of_rc1() -> TestResult {
    bits!(rc1::rc1_steady, rc1::rc1_steady_u, [0.01, 5.0, 1000.0]);
    bits!(
        rc1::rc1_step,
        rc1::rc1_step_u,
        [0.01, 1e6, 600.0, 20.0, 0.0, 500.0]
    );
    bits!(
        rc1::rc1_heat_for_setpoint,
        rc1::rc1_heat_for_setpoint_u,
        [0.01, 1e6, 3600.0, 18.0, 0.0, 20.0]
    );
    Ok(())
}

#[test]
fn plain_bits_and_exact_inputs_of_sine() -> TestResult {
    bits!(
        sine::hdd_single_sine,
        sine::hdd_single_sine_u,
        [2.0, 12.0, 8.0]
    );
    bits!(
        sine::cdd_single_sine,
        sine::cdd_single_sine_u,
        [2.0, 12.0, 8.0]
    );
    bits!(
        sine::hdd_double_sine,
        sine::hdd_double_sine_u,
        [2.0, 12.0, 3.0, 8.0]
    );
    bits!(
        sine::cdd_double_sine,
        sine::cdd_double_sine_u,
        [2.0, 12.0, 3.0, 8.0]
    );
    Ok(())
}

#[test]
fn plain_bits_and_exact_inputs_of_the_cutoffs() -> TestResult {
    bits!(
        sine::cdd_single_sine_horizontal,
        sine::cdd_single_sine_horizontal_u,
        [2.0, 12.0, 6.0, 9.0]
    );
    bits!(
        sine::cdd_single_sine_vertical,
        sine::cdd_single_sine_vertical_u,
        [2.0, 12.0, 6.0, 9.0]
    );
    bits!(
        sine::cdd_double_sine_horizontal,
        sine::cdd_double_sine_horizontal_u,
        [2.0, 12.0, 3.0, 6.0, 9.0]
    );
    bits!(
        sine::cdd_double_sine_vertical,
        sine::cdd_double_sine_vertical_u,
        [2.0, 12.0, 3.0, 6.0, 9.0]
    );
    Ok(())
}

#[test]
fn uncertain_value_keeps_plain_bits_and_f32_rounds_once() -> TestResult {
    let a = sine::cdd_double_sine_vertical_u(
        m(2.0, 0.3)?,
        m(12.0, 0.3)?,
        e(3.0),
        m(6.0, 0.2)?,
        m(9.0, 0.2)?,
    )?;
    assert_eq!(
        a.value.to_bits(),
        sine::cdd_double_sine_vertical(2.0_f64, 12.0, 3.0, 6.0, 9.0)?.to_bits()
    );
    assert!(a.std_dev > 0.0);
    let a = rc1::rc1_step_u(
        Measured::new(0.01_f32, 0.001)?,
        Measured::exact(1e6),
        Measured::exact(600.0),
        Measured::new(20.0, 0.5)?,
        Measured::exact(0.0),
        Measured::exact(500.0),
    )?;
    assert_eq!(
        a.value.to_bits(),
        rc1::rc1_step(0.01_f32, 1e6, 600.0, 20.0, 0.0, 500.0)?.to_bits()
    );
    assert!(a.std_dev.is_finite() && a.std_dev > 0.0);
    Ok(())
}

#[test]
fn negative_std_dev_and_bad_correlation_are_refused() {
    let r = rc1::rc1_steady_propagate([0.01, 5.0, 1000.0], [0.0, -1.0, 0.0], None);
    assert!(matches!(
        r,
        Err(UncertainError::BadStdDev { input: "t_out" })
    ));
    let r = sine::hdd_single_sine_propagate([2.0, 12.0, 8.0], [0.0, 0.0, f64::NAN], None);
    assert!(matches!(
        r,
        Err(UncertainError::BadStdDev { input: "base" })
    ));
    let skew = [[1.0, 0.5, 0.0], [0.4, 1.0, 0.0], [0.0, 0.0, 1.0]];
    assert!(sine::hdd_single_sine_propagate([2.0, 12.0, 8.0], [0.1; 3], Some(skew)).is_err());
    let not_psd = [[1.0, 2.0, 0.0], [2.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    assert!(sine::hdd_single_sine_propagate([2.0, 12.0, 8.0], [0.1; 3], Some(not_psd)).is_err());
}

#[test]
fn nominal_outside_range_is_the_plain_error() {
    assert!(rc1::rc1_time_constant_u(e(-1.0), e(1.0)).is_err());
    assert!(sine::hdd_single_sine_u(e(12.0), e(2.0), e(5.0)).is_err());
    assert!(sine::cdd_single_sine_horizontal_u(e(2.0), e(12.0), e(8.0), e(5.0)).is_err());
    assert!(power_law::superpose_flows_u(e(-0.1), e(0.2), e(0.5), e(0.0)).is_err());
}

#[test]
fn gradient_holds_exact_inputs() -> TestResult {
    let p = rc1::rc1_step_propagate([0.01, 1e6, 600.0, 20.0, 0.0, 500.0], [0.0; 6], None)?;
    assert_eq!(p.output.std_dev, 0.0);
    let (e_, t0) = (1.0 - (-600.0_f64 / 1e4).exp(), 20.0);
    assert!((p.gradient[3] - (1.0 - e_)).abs() < 1e-12);
    assert!((p.gradient[4] - e_).abs() < 1e-12);
    assert!((p.gradient[5] - 0.01 * e_).abs() < 1e-12);
    assert!(t0 > 0.0 && p.gradient[1].abs() > 0.0);
    let s = sine::hdd_double_sine_propagate([2.0, 12.0, 3.0, 8.0], [0.0; 4], None)?;
    assert_eq!(s.output.std_dev, 0.0);
    assert!(s.gradient.iter().all(|g| g.is_finite()));
    Ok(())
}

#[test]
fn sine_joins_warn_near_limit_and_name_the_input() -> TestResult {
    // base within 2 standard deviations of t_max, of t_min, and of both for the double day.
    let a = sine::hdd_single_sine_u(e(2.0), e(12.0), m(11.5, 0.4)?)?;
    let w = a.warning.ok_or("warning")?;
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "base"));
    let a = sine::cdd_single_sine_u(e(2.0), e(12.0), m(2.5, 0.4)?)?;
    assert_eq!(a.warning.map(|w| w.input), Some("base"));
    let a = sine::cdd_double_sine_u(e(2.0), e(12.0), e(5.0), m(5.15, 0.1)?)?;
    assert_eq!(a.warning.map(|w| w.input), Some("base"));
    let far = sine::hdd_single_sine_u(e(2.0), e(12.0), m(7.0, 0.4)?)?;
    assert!(far.warning.is_none());
    // t_max within 2 standard deviations of t_min.
    let a = sine::hdd_single_sine_u(e(10.0), m(10.5, 0.4)?, e(5.0))?;
    assert_eq!(a.warning.map(|w| w.input), Some("t_max"));
    let a = sine::hdd_double_sine_u(e(2.0), e(12.0), m(11.8, 0.2)?, e(5.0))?;
    assert_eq!(a.warning.map(|w| w.input), Some("t_min_next"));
    // upper close to base
    let a = sine::cdd_single_sine_horizontal_u(e(2.0), e(12.0), m(6.0, 0.0)?, m(6.2, 0.2)?)?;
    assert_eq!(a.warning.map(|w| w.input), Some("upper"));
    // an exact input at the join gives no warning and a plain result
    let a = sine::hdd_single_sine_u(e(2.0), e(12.0), e(12.0))?;
    assert!(a.warning.is_none());
    Ok(())
}

#[test]
fn sine_corners_match_monte_carlo_with_linked_inputs() -> TestResult {
    // base just under t_max, base and t_max linked: the spread must not be understated.
    let (x, u) = ([2.0, 12.0, 11.7], [0.0, 0.4, 0.4]);
    let r = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.9], [0.0, 0.9, 1.0]];
    let p = sine::hdd_single_sine_propagate(x, u, Some(r))?;
    assert_eq!(p.output.warning.map(|w| w.input), Some("base"));
    // linked: draw (t_max, base) with correlation 0.9
    let mut rng = Rng(99);
    let (mut s, mut s2) = (0.0, 0.0);
    let n = 20_000;
    for _ in 0..n {
        let (z1, z2) = (rng.normal(), rng.normal());
        let t = 12.0 + 0.4 * z1;
        let b = 11.7 + 0.4 * (0.9 * z1 + (1.0_f64 - 0.81).sqrt() * z2);
        let v = sine::hdd_single_sine(2.0, t, b)?;
        s += v;
        s2 += v * v;
    }
    let mean = s / f64::from(n);
    let linked = (s2 / f64::from(n) - mean * mean).sqrt();
    assert!(
        p.output.std_dev >= 0.99 * linked,
        "{} < {linked}",
        p.output.std_dev
    );
    // cooling near t_min, double day
    let (x, u) = ([2.0, 12.0, 4.0, 3.0], [0.0, 0.0, 0.3, 0.6]);
    let p = sine::cdd_double_sine_propagate(x, u, None)?;
    assert!(p.output.warning.is_some());
    let sd = sampled(x, u, 0.0, 6, |p| {
        sine::cdd_double_sine(p[0], p[1], p[2], p[3])
    })?;
    assert!(p.output.std_dev >= 0.99 * sd, "{} < {sd}", p.output.std_dev);
    Ok(())
}

#[test]
fn smooth_interior_matches_monte_carlo() -> TestResult {
    let (x, u) = ([2.0, 12.0, 6.0, 9.0], [0.2, 0.3, 0.3, 0.2]);
    let p = sine::cdd_single_sine_vertical_propagate(x, u, None)?;
    assert!(p.output.warning.is_none());
    let sd = sampled(x, u, 0.0, 11, |p| {
        sine::cdd_single_sine_vertical(p[0], p[1], p[2], p[3])
    })?;
    assert!(
        (p.output.std_dev / sd - 1.0).abs() < 0.05,
        "{} vs {sd}",
        p.output.std_dev
    );
    let (x, u) = (
        [0.01, 1e6, 600.0, 20.0, 0.0, 500.0],
        [0.001, 1e5, 60.0, 0.5, 0.5, 20.0],
    );
    let p = rc1::rc1_step_propagate(x, u, None)?;
    let sd = sampled(x, u, 0.0, 12, |p| {
        rc1::rc1_step(p[0], p[1], p[2], p[3], p[4], p[5])
    })?;
    assert!(
        (p.output.std_dev / sd - 1.0).abs() < 0.05,
        "{} vs {sd}",
        p.output.std_dev
    );
    let (x, u) = ([0.02, 0.03, 0.65, 0.1], [0.002, 0.003, 0.03, 0.02]);
    let sd = sampled(x, u, 0.5, 13, |p| {
        power_law::superpose_flows(p[0], p[1], p[2], p[3])
    })?;
    let linked = [
        [1.0, 0.5, 0.0, 0.0],
        [0.5, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    let p = power_law::superpose_flows_propagate(x, u, Some(linked))?;
    assert!(
        (p.output.std_dev / sd - 1.0).abs() < 0.05,
        "{} vs {sd}",
        p.output.std_dev
    );
    let (x, u) = (
        [0.01, 1e6, 3600.0, 18.0, 0.0, 20.0],
        [0.001, 1e5, 300.0, 0.5, 0.5, 0.5],
    );
    let p = rc1::rc1_heat_for_setpoint_propagate(x, u, None)?;
    let sd = sampled(x, u, 0.0, 14, |p| {
        rc1::rc1_heat_for_setpoint(p[0], p[1], p[2], p[3], p[4], p[5])
    })?;
    assert!(
        (p.output.std_dev / sd - 1.0).abs() < 0.05,
        "{} vs {sd}",
        p.output.std_dev
    );
    Ok(())
}

#[test]
fn vertical_cutoff_edge_has_no_single_slope() -> TestResult {
    // upper at the day maximum: the slope for upper is infinite on one side.
    let r = sine::cdd_single_sine_vertical_u(e(2.0), e(12.0), e(6.0), m(11.8, 0.3)?);
    assert!(matches!(r, Err(UncertainError::Unavailable(u)) if u.reason.contains("upper")));
    let r = sine::cdd_single_sine_vertical_u(e(2.0), e(12.0), e(0.0), m(2.2, 0.3)?);
    assert!(matches!(r, Err(UncertainError::Unavailable(u)) if u.reason.contains("upper")));
    // upper exact: the base alone has a slope there
    let a = sine::cdd_single_sine_vertical_u(e(2.0), e(12.0), m(6.0, 0.3)?, e(12.0))?;
    assert!(a.std_dev > 0.0);
    // the full gradient is promised: unavailable also with exact inputs at the edge
    let r = sine::cdd_single_sine_vertical_propagate([2.0, 12.0, 0.0, 2.0], [0.0; 4], None);
    assert!(matches!(r, Err(UncertainError::Unavailable(_))));
    // horizontal cutoff at the same point is smooth
    let a = sine::cdd_single_sine_horizontal_u(e(2.0), e(12.0), e(6.0), m(11.8, 0.3)?)?;
    assert_eq!(a.warning.map(|w| w.input), Some("upper"));
    Ok(())
}

#[test]
fn collapsed_day_has_no_single_slope() -> TestResult {
    let r = sine::hdd_single_sine_u(e(10.0), e(10.0), m(10.0, 0.1)?);
    assert!(matches!(r, Err(UncertainError::Unavailable(_))));
    let a = sine::hdd_single_sine_u(e(10.0), e(10.0), e(10.0))?;
    assert_eq!((a.value, a.std_dev), (0.0, 0.0));
    let r = sine::hdd_single_sine_propagate([10.0, 10.0, 10.0], [0.0; 3], None);
    assert!(matches!(r, Err(UncertainError::Unavailable(_))));
    // away from the collapsed day's mean the slope is plain
    let a = sine::hdd_single_sine_u(e(10.0), e(10.0), m(15.0, 0.1)?)?;
    assert!((a.std_dev - 0.1).abs() < 1e-12);
    Ok(())
}

#[test]
fn superpose_edges() -> TestResult {
    // q_stack = 0 with a mixed term: the slope for q_stack is infinite (square root at 0).
    let r = power_law::superpose_flows_u(m(0.0, 0.01)?, e(0.03), e(1.0), e(0.1));
    assert!(matches!(r, Err(UncertainError::Unavailable(u)) if u.reason.contains("q_stack")));
    // exact q_stack: its infinite slope is not used
    let a = power_law::superpose_flows_u(e(0.0), m(0.03, 0.001)?, e(1.0), e(0.1))?;
    assert!((a.std_dev - 0.001).abs() < 1e-12);
    // the full gradient refuses it also for exact inputs
    let r = power_law::superpose_flows_propagate([0.0, 0.03, 1.0, 0.1], [0.0; 4], None);
    assert!(matches!(r, Err(UncertainError::Unavailable(_))));
    // all inputs exact: the plain value and zero
    let a = power_law::superpose_flows_u(e(0.0), e(0.03), e(1.0), e(0.1))?;
    assert_eq!(a.std_dev, 0.0);
    // inside the range near the edge: the normal result with near_limit
    let a = power_law::superpose_flows_u(m(0.001, 0.001)?, e(0.03), e(0.65), e(0.1))?;
    assert_eq!(a.warning.map(|w| w.input), Some("q_stack"));
    // b = 0 removes the mixed term: the slope at q_stack = 0 is finite for n = 1
    let a = power_law::superpose_flows_u(m(0.0, 0.01)?, e(0.03), e(1.0), e(0.0))?;
    assert!((a.std_dev - 0.01).abs() < 1e-12);
    // n at its upper range edge warns
    let a = power_law::superpose_flows_u(e(0.02), e(0.03), m(0.99, 0.01)?, e(0.0))?;
    assert_eq!(a.warning.map(|w| w.input), Some("n"));
    // a negative b can bring the sum near zero
    let a = power_law::superpose_flows_u(e(0.02), e(0.02), e(1.0), m(-1.95, 0.05)?)?;
    assert_eq!(a.warning.map(|w| w.input), Some("b"));
    Ok(())
}

#[test]
fn rc1_ranges_warn() -> TestResult {
    let a = rc1::rc1_time_constant_u(m(0.01, 0.006)?, e(1e6))?;
    assert_eq!(a.warning.map(|w| w.input), Some("r"));
    let a = rc1::rc1_step_u(e(0.01), e(1e6), m(30.0, 20.0)?, e(20.0), e(0.0), e(0.0))?;
    assert_eq!(a.warning.map(|w| w.input), Some("dt"));
    let a = rc1::rc1_heat_for_setpoint_u(e(0.01), e(1e6), m(1.0, 0.8)?, e(18.0), e(0.0), e(20.0))?;
    assert_eq!(a.warning.map(|w| w.input), Some("dt"));
    Ok(())
}
