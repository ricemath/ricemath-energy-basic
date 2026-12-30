//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_energy_basic::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// Like `close`, with an absolute scale for results near zero.
fn near(what: &str, got: f64, want: f64, tolerance: f64, scale: f64) {
    assert!(
        (got - want).abs() <= tolerance * scale,
        "{what}: {got:e}, not {want:e}"
    );
}

#[test]
fn balance_energy_and_ua_are_inverse_functions() {
    law(
        1,
        [(1.0, 1000.0), (100.0, 5000.0), (0.3, 4.0)],
        |[ua, dd, eff]| {
            let energy = degree_day_energy(ua, dd, eff).unwrap();
            close("ua", ua_from_energy(energy, dd, eff).unwrap(), ua, 1e-12);
        },
    );
}

#[test]
fn sine_heating_minus_cooling_is_base_minus_mean() {
    law(
        2,
        [(-10.0, 10.0), (11.0, 30.0), (-5.0, 35.0)],
        |[lo, hi, base]| {
            let diff =
                hdd_single_sine(lo, hi, base).unwrap() - cdd_single_sine(lo, hi, base).unwrap();
            near("sine", diff, base - f64::midpoint(lo, hi), 1e-9, 40.0);
        },
    );
}

#[test]
fn daily_heating_degree_days_grow_with_the_base() {
    law(
        3,
        [(-10.0, 10.0), (11.0, 30.0), (-5.0, 15.0), (0.0, 10.0)],
        |[lo, hi, base, up]| {
            for method in [hdd_mean, hdd_met_office, hdd_single_sine] {
                let a = method(lo, hi, base).unwrap();
                let b = method(lo, hi, base + up).unwrap();
                assert!(a <= b + 1e-12, "order: {a} > {b}");
            }
        },
    );
}

#[test]
fn power_law_fit_recovers_exact_data() {
    law(4, [(0.005, 0.1), (0.5, 1.0)], |[c, n]| {
        let dp = [2.0, 5.0, 10.0, 20.0, 50.0, 100.0];
        let q = dp.map(|p: f64| c * p.powf(n));
        let fit = power_law_fit(&dp, &q).unwrap();
        close("c", fit.c, c, 1e-9);
        close("n", fit.n, n, 1e-9);
    });
}

#[test]
fn decay_rate_is_recovered_from_the_decay() {
    law(
        5,
        [(0.1, 3.0), (0.25, 2.0), (400.0, 450.0), (1000.0, 5000.0)],
        |[ach, dt, out, c0]| {
            let c1 = out + (c0 - out) * (-ach * dt).exp();
            close(
                "ach",
                infiltration::ach_from_decay(c0, c1, out, dt).unwrap(),
                ach,
                1e-9,
            );
        },
    );
}

#[test]
fn air_changes_scale_with_the_flow() {
    law(
        6,
        [(0.001, 1.0), (50.0, 800.0), (1.5, 8.0)],
        |[flow, volume, k]| {
            let base = air_changes_per_hour(flow, volume).unwrap();
            close(
                "ach",
                air_changes_per_hour(k * flow, volume).unwrap(),
                k * base,
                1e-12,
            );
        },
    );
}

#[test]
fn gain_split_keeps_the_total_less_the_part_that_goes_to_no_node() {
    law(
        7,
        [
            (0.0, 500.0),
            (0.0, 500.0),
            (0.0, 1.0),
            (0.1, 3.0),
            (3.0, 8.0),
            (0.0, 2.0),
            (1.0, 9.0),
        ],
        |[i, s, f, a_m, a_t, h_w, h_s]| {
            let split = iso13790::iso13790_gain_split(i, s, f, a_m, a_t, h_w, h_s).unwrap();
            // The documented part `h_w / (h_surface * a_t)` of the rest goes to no node.
            let lost = h_w / (h_s * a_t) * ((1.0 - f) * i + s);
            near(
                "total",
                split.iter().sum::<f64>(),
                i + s - lost,
                1e-12,
                i + s,
            );
        },
    );
}

#[test]
fn monthly_degree_days_scale_with_the_temperature_unit() {
    law(
        8,
        [
            (-5.0, 10.0),
            (0.5, 5.0),
            (12.0, 20.0),
            (15.0, 31.0),
            (1.5, 4.0),
        ],
        |[mean, sigma, base, days, k]| {
            // A change of the temperature unit scales the three temperatures and the result alike.
            let one = hdd_monthly_erbs(mean, sigma, base, days).unwrap();
            let scaled = hdd_monthly_erbs(k * mean, k * sigma, k * base, days).unwrap();
            close("unit", scaled, k * one, 1e-12);
            let up = hdd_monthly_erbs(mean, sigma, base + 1.0, days).unwrap();
            assert!(one <= up + 1e-12, "order: {one} > {up}");
        },
    );
}

#[test]
fn leakage_area_matches_the_flow_at_the_reference_pressure() {
    law(
        9,
        [
            (0.005, 0.1),
            (0.5, 1.0),
            (4.0, 75.0),
            (1.1, 1.3),
            (0.5, 0.8),
        ],
        |[c, n, dp, rho, cd]| {
            let flow = power_law_flow(c, n, dp).unwrap();
            let area = leakage_area(c, n, dp, rho, cd).unwrap();
            close("area", area * cd * (2.0 * dp / rho).sqrt(), flow, 1e-12);
        },
    );
}

#[test]
fn wind_profiles_return_the_reference_speed_at_the_reference_height() {
    law(
        10,
        [(1.0, 20.0), (5.0, 20.0), (0.1, 0.4), (0.01, 1.0)],
        |[speed, z, alpha, z0]| {
            close(
                "power",
                power_law::wind_speed_power_law(speed, z, z, alpha).unwrap(),
                speed,
                1e-12,
            );
            close(
                "log",
                power_law::wind_speed_log_law(speed, z, z, z0).unwrap(),
                speed,
                1e-12,
            );
        },
    );
}

#[test]
fn rc1_heat_for_setpoint_reaches_the_setpoint() {
    law(
        11,
        [
            (0.001, 0.05),
            (1.0e6, 1.0e8),
            (600.0, 7200.0),
            (10.0, 25.0),
            (-10.0, 15.0),
            (16.0, 24.0),
        ],
        |[r, c, dt, t0, out, set]| {
            let q = rc1_heat_for_setpoint(r, c, dt, t0, out, set).unwrap();
            close(
                "setpoint",
                rc1_step(r, c, dt, t0, out, q).unwrap(),
                set,
                1e-9,
            );
        },
    );
}

#[test]
fn rc1_steady_temperature_is_a_fixed_point() {
    law(
        12,
        [
            (0.001, 0.05),
            (1.0e6, 1.0e8),
            (600.0, 7200.0),
            (-10.0, 15.0),
            (0.0, 3000.0),
        ],
        |[r, c, dt, out, q]| {
            let steady = rc1_steady(r, out, q).unwrap();
            close(
                "fixed",
                rc1_step(r, c, dt, steady, out, q).unwrap(),
                steady,
                1e-9,
            );
        },
    );
}

#[test]
fn two_node_steady_state_is_a_fixed_point() {
    law(
        13,
        [
            (1.0e5, 1.0e6),
            (1.0e6, 1.0e7),
            (50.0, 300.0),
            (200.0, 900.0),
            (5.0, 60.0),
            (-10.0, 10.0),
            (0.0, 2000.0),
        ],
        |[ca, cm, ga, gm, go, out, q]| {
            let net = TwoNode {
                c_air: ca,
                c_mass: cm,
                g_air_out: ga,
                g_air_mass: gm,
                g_mass_out: go,
            };
            let steady = two_node_steady(&net, out, q, 0.0).unwrap();
            let after = two_node_step(&net, 900.0, steady, out, q, 0.0).unwrap();
            for (got, want) in after.into_iter().zip(steady) {
                near("fixed", got, want, 1e-8, 30.0);
            }
        },
    );
}

#[test]
fn rc_network_exact_steps_compose() {
    law(
        14,
        [
            (1.0e5, 1.0e6),
            (1.0e6, 1.0e7),
            (50.0, 300.0),
            (5.0, 60.0),
            (600.0, 3600.0),
            (10.0, 25.0),
            (-10.0, 10.0),
        ],
        |[c0, c1, link, out_g, dt, t0, out]| {
            let net = rc_network::RcNetwork {
                capacitance: [c0, c1],
                g_out: [out_g, out_g],
                g: [[0.0, link], [link, 0.0]],
            };
            let heat = [500.0, 0.0];
            let once =
                rc_network::rc_network_step_exact(&net, 2.0 * dt, &[t0, t0], out, &heat).unwrap();
            let half = rc_network::rc_network_step_exact(&net, dt, &[t0, t0], out, &heat).unwrap();
            let twice = rc_network::rc_network_step_exact(&net, dt, &half, out, &heat).unwrap();
            for (got, want) in twice.into_iter().zip(once) {
                near("semigroup", got, want, 1e-8, 30.0);
            }
        },
    );
}

#[test]
fn hourly_degree_days_grow_with_the_base() {
    law(
        15,
        [(-10.0, 30.0), (-10.0, 30.0), (-10.0, 30.0), (0.0, 10.0)],
        |[a, b, c, up]| {
            let temps = [a, b, c];
            let base = 15.0;
            assert!(
                hdd_hourly(&temps, base).unwrap() <= hdd_hourly(&temps, base + up).unwrap() + 1e-12
            );
            assert!(
                cdd_hourly(&temps, base + up).unwrap() <= cdd_hourly(&temps, base).unwrap() + 1e-12
            );
        },
    );
}

#[test]
fn bin_degree_days_scale_with_the_hours() {
    law(
        16,
        [(1.0, 100.0), (1.0, 100.0), (1.5, 4.0)],
        |[h0, h1, k]| {
            let temps = [0.0, 10.0];
            let one =
                series::degree_days_from_bins(&temps, &[h0, h1], 15.0, DegreeDayKind::Heating)
                    .unwrap();
            let more = series::degree_days_from_bins(
                &temps,
                &[k * h0, k * h1],
                15.0,
                DegreeDayKind::Heating,
            )
            .unwrap();
            close("hours", more, k * one, 1e-12);
        },
    );
}

#[test]
fn whole_task_energy_is_the_heat_over_the_efficiency() {
    law(
        17,
        [(500.0, 4000.0), (50.0, 500.0), (0.3, 4.0)],
        |[dd, ua, eff]| {
            let (heat, energy) = whole_task::heating_energy_from_degree_days(dd, ua, eff).unwrap();
            close("energy", energy * eff, heat, 1e-12);
        },
    );
}

#[test]
fn degree_day_sum_is_the_sum_of_the_days() {
    law(
        18,
        [
            (-10.0, 10.0),
            (11.0, 30.0),
            (-10.0, 10.0),
            (11.0, 30.0),
            (5.0, 20.0),
        ],
        |[a, b, c, d, base]| {
            let both = degree_day_sum(
                &[[a, b], [c, d]],
                base,
                DegreeDayKind::Heating,
                DailyMethod::Mean,
            )
            .unwrap();
            let one = hdd_mean(a, b, base).unwrap() + hdd_mean(c, d, base).unwrap();
            near("sum", both, one, 1e-12, 40.0);
        },
    );
}
