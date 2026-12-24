//! Given measured inputs, the monthly, power law and gain split `_u` forms keep plain bits,
//! warn near limits and corners, and refuse a missing slope.
use ricemath_energy_basic::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_energy_basic::{iso13790, monthly, power_law};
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

#[test]
fn plain_bits_and_exact_inputs() -> TestResult {
    let a = monthly::hdd_monthly_erbs_u(e(10.0), e(3.0), e(15.0), e(30.0))?;
    assert_eq!(
        a.value.to_bits(),
        monthly::hdd_monthly_erbs(10.0_f64, 3.0, 15.0, 30.0)?.to_bits()
    );
    assert_eq!(a.std_dev, 0.0);
    let a = monthly::cdd_monthly_hitchin_u(e(20.0), e(15.0), e(0.4), e(30.0))?;
    assert_eq!(
        a.value.to_bits(),
        monthly::cdd_monthly_hitchin(20.0_f64, 15.0, 0.4, 30.0)?.to_bits()
    );
    let a = power_law::wind_speed_log_law_u(e(5.0), e(10.0), e(20.0), e(0.1))?;
    assert_eq!(
        a.value.to_bits(),
        power_law::wind_speed_log_law(5.0_f64, 10.0, 20.0, 0.1)?.to_bits()
    );
    let a = power_law::leakage_area_u(e(f64::from(0.01_f32)), e(0.65), e(4.0), e(1.2), e(0.6))?;
    assert_eq!(a.std_dev, 0.0);
    let g = iso13790::iso13790_gain_split_u(
        e(100.0),
        e(200.0),
        e(0.5),
        e(80.0),
        e(100.0),
        e(10.0),
        e(3.45),
    )?;
    let plain = iso13790::iso13790_gain_split(100.0_f64, 200.0, 0.5, 80.0, 100.0, 10.0, 3.45)?;
    for (u, p) in g.iter().zip(plain) {
        assert_eq!(u.value.to_bits(), p.to_bits());
        assert_eq!(u.std_dev, 0.0);
    }
    Ok(())
}

#[test]
fn f32_forms_round_once() -> TestResult {
    let a = monthly::hdd_monthly_hitchin_u(
        Measured::exact(10.0_f32),
        Measured::exact(15.0),
        Measured::new(0.4, 0.01)?,
        Measured::exact(30.0),
    )?;
    assert_eq!(
        a.value.to_bits(),
        monthly::hdd_monthly_hitchin(10.0_f32, 15.0, 0.4, 30.0)?.to_bits()
    );
    assert!(a.std_dev > 0.0);
    Ok(())
}

#[test]
fn negative_std_dev_names_the_input() {
    let r = power_law::wind_pressure_propagate([1.2, 0.5, 5.0], [0.0, -1.0, 0.0], None);
    assert!(matches!(r, Err(UncertainError::BadStdDev { input: "cp" })));
    let r = power_law::wind_pressure_propagate([1.2, 0.5, 5.0], [0.0, f64::NAN, 0.0], None);
    assert!(r.is_err());
}

#[test]
fn bad_correlation_is_refused() {
    let r = [[1.0, 0.5, 0.0], [0.4, 1.0, 0.0], [0.0, 0.0, 1.0]];
    assert!(power_law::wind_pressure_propagate([1.2, 0.5, 5.0], [0.1; 3], Some(r)).is_err());
    let r = [[1.0, 2.0, 0.0], [2.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    assert!(power_law::wind_pressure_propagate([1.2, 0.5, 5.0], [0.1; 3], Some(r)).is_err());
}

#[test]
fn gradient_holds_exact_inputs() -> TestResult {
    let p = power_law::wind_pressure_propagate([1.2, 0.5, 5.0], [0.0, 0.0, 0.0], None)?;
    assert_eq!(p.output.std_dev, 0.0);
    assert!((p.gradient[2] - 1.2_f64 * 0.5 * 5.0).abs() < 1e-12);
    Ok(())
}

#[test]
fn near_limit_names_the_input() -> TestResult {
    let a = power_law::wind_pressure_u(m(1.2, 0.0)?, m(0.5, 0.0)?, m(0.1, 0.06)?)?;
    let w = a.warning.ok_or("warning")?;
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "speed"));
    let a = power_law::leakage_area_u(e(0.01), m(0.95, 0.03)?, e(4.0), e(1.2), e(0.6))?;
    assert_eq!(a.warning.ok_or("warning")?.input, "n");
    let a = power_law::wind_speed_log_law_u(e(5.0), e(10.0), e(20.0), m(0.1, 0.01)?)?;
    assert!(a.warning.is_none());
    let a = power_law::wind_speed_log_law_u(e(5.0), e(10.0), e(20.0), m(9.0, 0.6)?)?;
    assert_eq!(a.warning.ok_or("warning")?.input, "z0");
    let g = iso13790::iso13790_gain_split_u(
        e(100.0),
        e(200.0),
        m(0.99, 0.01)?,
        e(80.0),
        e(100.0),
        e(10.0),
        e(3.45),
    )?;
    assert_eq!(g[0].warning.ok_or("warning")?.input, "air_fraction");
    Ok(())
}

#[test]
fn nominal_outside_range_is_the_plain_error() {
    assert!(power_law::wind_pressure_u(e(1.2), e(0.5), e(-1.0)).is_err());
    assert!(monthly::hdd_monthly_erbs_u(e(1.0), e(0.0), e(2.0), e(30.0)).is_err());
}

#[test]
fn corner_at_the_join_warns_and_matches_monte_carlo() -> TestResult {
    // Hitchin at x = base - t_mean = 0 and linked inputs: the corner rule gives the full slope.
    let u = [0.5, 0.5];
    let r = [[1.0, 0.8], [0.8, 1.0]];
    let p = monthly::hdd_monthly_hitchin_propagate(
        [15.0, 15.0, 0.4, 30.0],
        [u[0], u[1], 0.0, 0.0],
        Some([
            [1.0, 0.8, 0.0, 0.0],
            [0.8, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ]),
    )?;
    assert_eq!(
        p.output.warning.ok_or("warning")?.kind,
        WarningKind::NearLimit
    );
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let (mut s, mut s2) = (0.0, 0.0);
    let n = 20_000;
    for _ in 0..n {
        let (z1, z2) = (rng.normal(), rng.normal());
        let t = 15.0 + u[0] * z1;
        let b = 15.0 + u[1] * (r[0][1] * z1 + (1.0 - r[0][1] * r[0][1]).sqrt() * z2);
        let v = monthly::hdd_monthly_hitchin(t, b, 0.4, 30.0)?;
        s += v;
        s2 += v * v;
    }
    let mean = s / f64::from(n);
    let sd = (s2 / f64::from(n) - mean * mean).sqrt();
    assert!(p.output.std_dev >= 0.99 * sd, "{} < {sd}", p.output.std_dev);
    Ok(())
}

#[test]
fn flow_cusp_has_no_slope_but_stays_exact_when_all_inputs_exact() -> TestResult {
    let r = power_law::power_law_flow_u(e(0.01), e(0.65), m(0.0, 0.1)?);
    assert!(matches!(r, Err(UncertainError::Unavailable(u)) if u.reason.contains("dp")));
    let a = power_law::power_law_flow_u(m(0.01, 0.001)?, m(0.65, 0.01)?, e(0.0))?;
    assert_eq!((a.value, a.std_dev), (0.0, 0.0));
    let p = power_law::power_law_flow_propagate([0.01, 0.65, 0.0], [0.0; 3], None);
    assert!(matches!(p, Err(UncertainError::Unavailable(_))));
    // n = 1: the slope is c on both sides.
    let a = power_law::power_law_flow_u(e(0.01), e(1.0), m(0.0, 0.1)?)?;
    assert!((a.std_dev - 0.001).abs() < 1e-15);
    Ok(())
}

#[test]
fn flow_cusp_within_two_deviations_is_unavailable_and_far_from_it_matches_monte_carlo() -> TestResult
{
    // A cusp (n < 1) has an unbounded slope at dp = 0: a linear spread there is wrong (it fell 17% under
    // the sampled one at dp = u), so within 2 standard deviations the output is unavailable.
    let near = power_law::power_law_flow_u(e(0.01), e(0.65), m(0.05, 0.05)?);
    assert!(matches!(near, Err(UncertainError::Unavailable(u)) if u.reason.contains("dp")));
    let (dp, u) = (0.5, 0.05);
    let a = power_law::power_law_flow_u(e(0.01), e(0.65), m(dp, u)?)?;
    let mut rng = Rng(12345);
    let (mut s, mut s2) = (0.0, 0.0);
    let n = 20_000;
    for _ in 0..n {
        let v = power_law::power_law_flow(0.01, 0.65, dp + u * rng.normal())?;
        s += v;
        s2 += v * v;
    }
    let mean = s / f64::from(n);
    let sd = (s2 / f64::from(n) - mean * mean).sqrt();
    assert!((a.std_dev / sd - 1.0).abs() < 0.03, "{} vs {sd}", a.std_dev);
    Ok(())
}

#[test]
fn smooth_functions_match_monte_carlo() -> TestResult {
    let a = power_law::wind_speed_site_u(
        m(5.0, 0.2)?,
        e(10.0),
        m(0.15, 0.01)?,
        e(270.0),
        e(20.0),
        m(0.3, 0.02)?,
        e(460.0),
    )?;
    let mut rng = Rng(777);
    let (mut s, mut s2) = (0.0, 0.0);
    let n = 20_000;
    for _ in 0..n {
        let v = power_law::wind_speed_site(
            5.0 + 0.2 * rng.normal(),
            10.0,
            0.15 + 0.01 * rng.normal(),
            270.0,
            20.0,
            0.3 + 0.02 * rng.normal(),
            460.0,
        )?;
        s += v;
        s2 += v * v;
    }
    let mean = s / f64::from(n);
    let sd = (s2 / f64::from(n) - mean * mean).sqrt();
    assert!((a.std_dev / sd - 1.0).abs() < 0.03, "{} vs {sd}", a.std_dev);
    Ok(())
}
