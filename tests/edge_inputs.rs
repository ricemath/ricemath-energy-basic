//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.
//!
// not here: version: gives a text, no number argument
// not here: error_kind: C-header helper that maps an error to a code, no number argument
// not here: error_kind_name: C-header helper that gives a text, no number argument
// not here: note_text: C-header helper that gives a text, no number argument
// not here: batch_kernel: names the kernel that the batch functions use, no number argument

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_energy_basic::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

const KINDS: [DegreeDayKind; 2] = [DegreeDayKind::Heating, DegreeDayKind::Cooling];

fn five_r_one_c(h: [f64; 6]) -> iso13790::FiveRoneC<f64> {
    iso13790::FiveRoneC {
        h_ve: h[0],
        h_is: h[1],
        h_w: h[2],
        h_ms: h[3],
        h_em: h[4],
        c_m: h[5],
    }
}

fn two_node(n: [f64; 5]) -> TwoNode<f64> {
    TwoNode {
        c_air: n[0],
        c_mass: n[1],
        g_air_out: n[2],
        g_air_mass: n[3],
        g_mass_out: n[4],
    }
}

#[test]
fn balance_and_daily() {
    sweeps! {
        balance_point(a = 20.0, b = 500.0, c = 200.0) => balance_point(a, b, c);
        degree_day_energy(a = 200.0, b = 2000.0, c = 0.9) => degree_day_energy(a, b, c);
        ua_from_energy(a = 1.0e6, b = 2000.0, c = 0.9) => ua_from_energy(a, b, c);
        hdd_mean(a = 2.0, b = 12.0, c = 15.0) => hdd_mean(a, b, c);
        cdd_mean(a = 12.0, b = 22.0, c = 15.0) => cdd_mean(a, b, c);
        hdd_met_office(a = 2.0, b = 12.0, c = 15.0) => hdd_met_office(a, b, c);
        cdd_met_office(a = 12.0, b = 22.0, c = 15.0) => cdd_met_office(a, b, c);
        hdd_single_triangle(a = 2.0, b = 12.0, c = 15.0) => daily::hdd_single_triangle(a, b, c);
        cdd_single_triangle(a = 12.0, b = 22.0, c = 15.0) => daily::cdd_single_triangle(a, b, c);
        hdd_double_triangle(a = 2.0, b = 12.0, c = 3.0, d = 15.0) => daily::hdd_double_triangle(a, b, c, d);
        cdd_double_triangle(a = 12.0, b = 22.0, c = 13.0, d = 15.0) => daily::cdd_double_triangle(a, b, c, d);
        hdd_single_sine(a = 2.0, b = 12.0, c = 15.0) => hdd_single_sine(a, b, c);
        cdd_single_sine(a = 12.0, b = 22.0, c = 15.0) => cdd_single_sine(a, b, c);
        hdd_double_sine(a = 2.0, b = 12.0, c = 3.0, d = 15.0) => hdd_double_sine(a, b, c, d);
        cdd_double_sine(a = 12.0, b = 22.0, c = 13.0, d = 15.0) => cdd_double_sine(a, b, c, d);
        cdd_single_sine_horizontal(a = 12.0, b = 22.0, c = 15.0, d = 20.0) => sine::cdd_single_sine_horizontal(a, b, c, d);
        cdd_single_sine_vertical(a = 12.0, b = 22.0, c = 15.0, d = 20.0) => sine::cdd_single_sine_vertical(a, b, c, d);
        cdd_double_sine_horizontal(a = 12.0, b = 22.0, c = 13.0, d = 15.0, e = 20.0) => sine::cdd_double_sine_horizontal(a, b, c, d, e);
        cdd_double_sine_vertical(a = 12.0, b = 22.0, c = 13.0, d = 15.0, e = 20.0) => sine::cdd_double_sine_vertical(a, b, c, d, e);
    }
}

#[test]
fn monthly_and_whole_task() {
    sweeps! {
        hdd_monthly_erbs(a = 5.0, b = 2.0, c = 15.0, d = 30.0) => hdd_monthly_erbs(a, b, c, d);
        cdd_monthly_erbs(a = 20.0, b = 2.0, c = 15.0, d = 30.0) => cdd_monthly_erbs(a, b, c, d);
        hdd_monthly_hitchin(a = 5.0, b = 15.0, c = 1.0, d = 30.0) => monthly::hdd_monthly_hitchin(a, b, c, d);
        cdd_monthly_hitchin(a = 20.0, b = 15.0, c = 1.0, d = 30.0) => monthly::cdd_monthly_hitchin(a, b, c, d);
        degree_days_hitchin_months(a = 5.0, b = 31.0, c = 15.0, d = 1.0) => {
            let months = [[a, b], [7.0, 28.0]];
            KINDS.iter().map(|k| monthly::degree_days_hitchin_months(&months, c, d, *k)).collect::<Result<Vec<_>, _>>()
        };
        heating_energy_year(a = 5.0, b = 2.0, c = 20.0, d = 500.0, e = 200.0, f = 0.9) => {
            let mut m = [5.0; 12];
            m[0] = a;
            let mut s = [2.0; 12];
            s[11] = b;
            whole_task::heating_energy_year(&m, &s, false, c, d, e, f)
        };
        heating_energy_from_degree_days(a = 2000.0, b = 200.0, c = 0.8) => whole_task::heating_energy_from_degree_days(a, b, c);
    }
}

#[test]
fn infiltration_and_power_law() {
    sweeps! {
        sherman_grimsrud_flow(a = 0.05, b = 10.0, c = 3.0, d = 0.0001, e = 0.0001) => sherman_grimsrud_flow(a, b, c, d, e);
        enhanced_flow(a = 0.02, b = 0.65, c = 10.0, d = 3.0, e = 0.0001, f = 0.0001, g = 1.0) => enhanced_flow(a, b, c, d, e, f, g);
        air_changes_per_hour(a = 0.05, b = 300.0) => air_changes_per_hour(a, b);
        ach_from_decay(a = 1000.0, b = 800.0, c = 400.0, d = 1.0) => infiltration::ach_from_decay(a, b, c, d);
        ach_from_decay_series(a = 0.0, b = 1.0, c = 1000.0, d = 800.0, e = 400.0) => {
            infiltration::ach_from_decay_series(&[a, b, 2.0], &[c, d, 650.0], e)
        };
        ach_from_constant_injection(a = 1.0, b = 1000.0, c = 400.0, d = 300.0) => infiltration::ach_from_constant_injection(a, b, c, d);
        stack_pressure(a = 1.2, b = 9.81, c = 5.0, d = 293.0, e = 273.0) => stack_pressure(a, b, c, d, e);
        wind_pressure(a = 1.2, b = 0.6, c = 5.0) => wind_pressure(a, b, c);
        wind_speed_power_law(a = 5.0, b = 10.0, c = 20.0, d = 0.25) => power_law::wind_speed_power_law(a, b, c, d);
        wind_speed_log_law(a = 5.0, b = 10.0, c = 20.0, d = 0.1) => power_law::wind_speed_log_law(a, b, c, d);
        wind_speed_site(a = 5.0, b = 10.0, c = 0.14, d = 270.0, e = 20.0, f = 0.25, g = 400.0) => power_law::wind_speed_site(a, b, c, d, e, f, g);
        wind_pressure_at_height(a = 1.2, b = 0.6, c = 5.0, d = 10.0, e = 20.0, f = 0.25) => power_law::wind_pressure_at_height(a, b, c, d, e, f);
        power_law_flow(a = 0.02, b = 0.65, c = 4.0) => power_law_flow(a, b, c);
        leakage_area(a = 0.02, b = 0.65, c = 4.0, d = 1.2, e = 0.6) => leakage_area(a, b, c, d, e);
        superpose_flows(a = 0.02, b = 0.03, c = 1.0, d = 0.5) => superpose_flows(a, b, c, d);
        neutral_level(a = 0.02, b = 0.5, c = 1.2, d = 293.0, e = 273.0) => {
            let leaks = [[4.0, 0.02, 0.5], [0.0, a, b]];
            power_law::neutral_level(&leaks, c, 9.81, d, e)
        };
        stack_flows(a = 0.02, b = 0.5, c = 1.2, d = 293.0, e = 273.0) => {
            let leaks = [[4.0, 0.02, 0.5], [0.0, a, b]];
            let mut out = [0.0; 2];
            power_law::stack_flows(&leaks, c, 9.81, d, e, &mut out)
        };
    }
}

#[test]
fn fits_and_series() {
    sweeps! {
        power_law_fit(a = 2.0, b = 4.0, c = 8.0, d = 0.1, e = 0.2, f = 0.4) => power_law_fit(&[a, b, c], &[d, e, f]);
        degree_day_regression(a = 2.0, b = 8.0, c = 20.0, d = 12.0, e = 10.0) => {
            KINDS.iter().map(|k| fit::degree_day_regression(&[a, b, 14.0, 18.0], &[c, d, 3.0, 6.0], e, *k)).collect::<Result<Vec<_>, _>>()
        };
        variable_base_fit(a = 2.0, b = 8.0, c = 20.0, d = 12.0, e = 10.0, f = 18.0) => {
            KINDS.iter().map(|k| fit::variable_base_fit(&[a, b, 14.0, 5.0, 11.0], &[c, d, 4.0, 16.0, 9.0], *k, e, f, 4)).collect::<Result<Vec<_>, _>>()
        };
        hdd_hourly(a = 2.0, b = 12.0, c = 15.0) => hdd_hourly(&[a, b, 20.0], c);
        cdd_hourly(a = 2.0, b = 22.0, c = 15.0) => cdd_hourly(&[a, b, 20.0], c);
        degree_day_sum(a = 2.0, b = 12.0, c = 15.0) => {
            let mut all = Vec::new();
            for k in KINDS {
                for m in [DailyMethod::Mean, DailyMethod::MetOffice, DailyMethod::SingleSine] {
                    all.push(degree_day_sum(&[[a, b], [3.0, 14.0]], c, k, m)?);
                }
            }
            Ok::<_, Error>(all)
        };
        temperature_bins(a = 3.0, b = 7.0, c = 0.0, d = 2.0) => {
            let mut hours = [0.0; 6];
            series::temperature_bins(&[a, b, 5.0], c, d, &mut hours).map(|()| hours)
        };
        degree_days_from_bins(a = 1.0, b = 3.0, c = 10.0, d = 20.0, e = 15.0) => {
            KINDS.iter().map(|k| series::degree_days_from_bins(&[a, b, 20.0], &[c, d, 5.0], e, *k)).collect::<Result<Vec<_>, _>>()
        };
        bin_energy(a = 1.0, b = 3.0, c = 10.0, d = 20.0, e = 200.0, f = 15.0, g = 0.9) => {
            series::bin_energy(&[a, b, 20.0], &[c, d, 5.0], e, f, g)
        };
    }
}

#[test]
fn thermal_models() {
    sweeps! {
        rc1_time_constant(a = 0.01, b = 1.0e7) => rc1_time_constant(a, b);
        rc1_steady(a = 0.01, b = 5.0, c = 1000.0) => rc1_steady(a, b, c);
        rc1_step(a = 0.01, b = 1.0e7, c = 3600.0, d = 20.0, e = 5.0, f = 1000.0) => rc1_step(a, b, c, d, e, f);
        rc1_heat_for_setpoint(a = 0.01, b = 1.0e7, c = 3600.0, d = 18.0, e = 5.0, f = 20.0) => rc1_heat_for_setpoint(a, b, c, d, e, f);
        rc1_simulate(a = 0.01, b = 1.0e7, c = 3600.0, d = 18.0, e = 5.0, f = 1000.0) => {
            let mut out = [0.0; 2];
            rc1::rc1_simulate(a, b, c, d, &[e, 6.0], &[f, 900.0], &mut out).map(|()| out)
        };
        rc1_heat_for_setpoints(a = 0.01, b = 1.0e7, c = 3600.0, d = 18.0, e = 5.0, f = 20.0) => {
            let mut out = [0.0; 2];
            rc1::rc1_heat_for_setpoints(a, b, c, d, &[e, 6.0], &[f, 21.0], &mut out).map(|()| out)
        };
        two_node_steady(a = 1.0e6, b = 1.0e7, c = 100.0, d = 500.0, e = 20.0, f = 5.0, g = 1000.0) => {
            two_node_steady(&two_node([a, b, c, d, e]), f, g, 0.0)
        };
        two_node_time_constants(a = 1.0e6, b = 1.0e7, c = 100.0, d = 500.0, e = 20.0) => {
            two_node_time_constants(&two_node([a, b, c, d, e]))
        };
        two_node_step(a = 1.0e6, b = 1.0e7, c = 100.0, d = 500.0, e = 20.0, f = 3600.0, g = 18.0, h = 5.0) => {
            two_node_step(&two_node([a, b, c, d, e]), f, [g, 17.0], h, 1000.0, 0.0)
        };
        two_node_simulate(a = 1.0e6, b = 1.0e7, c = 100.0, d = 500.0, e = 20.0, f = 3600.0, g = 18.0, h = 5.0) => {
            let mut out = [[0.0; 2]; 2];
            rc2::two_node_simulate(&two_node([a, b, c, d, e]), f, [g, 17.0], &[h, 6.0], &[1000.0, 0.0], &[0.0, 0.0], &mut out).map(|()| out)
        };
        rc_network_steady(a = 1.0e6, b = 1.0e7, c = 100.0, d = 20.0, e = 5.0, f = 1000.0) => {
            rc_network::rc_network_steady(&network(a, b, c, d), e, &[f, 0.0])
        };
        rc_network_time_constants(a = 1.0e6, b = 1.0e7, c = 100.0, d = 20.0) => {
            rc_network::rc_network_time_constants(&network(a, b, c, d))
        };
        rc_network_step_exact(a = 1.0e6, b = 1.0e7, c = 100.0, d = 20.0, e = 3600.0, f = 18.0, g = 5.0) => {
            rc_network::rc_network_step_exact(&network(a, b, c, d), e, &[f, 17.0], g, &[1000.0, 0.0])
        };
        rc_network_step_cn(a = 1.0e6, b = 1.0e7, c = 100.0, d = 20.0, e = 3600.0, f = 18.0, g = 5.0) => {
            rc_network::rc_network_step_cn(&network(a, b, c, d), e, &[f, 17.0], g, &[1000.0, 0.0])
        };
    }
}

fn network(c0: f64, c1: f64, link: f64, out: f64) -> rc_network::RcNetwork<f64, 2> {
    rc_network::RcNetwork {
        capacitance: [c0, c1],
        g_out: [out, out],
        g: [[0.0, link], [link, 0.0]],
    }
}

#[test]
fn iso13790() {
    let input = |a: f64, b: f64, c: f64, d: f64, e: f64| iso13790::FiveRoneCInput {
        t_sup: a,
        t_ext: b,
        phi_air: c,
        phi_surface: d,
        phi_mass: e,
    };
    sweeps! {
        iso13790_5r1c_step_cn(a = 50.0, b = 200.0, c = 20.0, d = 80.0, e = 100.0, f = 1.0e7, g = 3600.0, h = 2.0e7, i = 5.0, j = 100.0) => {
            iso13790::iso13790_5r1c_step_cn(&five_r_one_c([a, b, c, d, e, f]), g, h, &input(i, i, j, j, 0.0))
        };
        iso13790_5r1c_step_exact(a = 50.0, b = 200.0, c = 20.0, d = 80.0, e = 100.0, f = 1.0e7, g = 3600.0, h = 2.0e7, i = 5.0, j = 100.0) => {
            iso13790::iso13790_5r1c_step_exact(&five_r_one_c([a, b, c, d, e, f]), g, h, &input(i, i, j, j, 0.0))
        };
        iso13790_5r1c_demand_cn(a = 50.0, b = 200.0, c = 20.0, d = 80.0, e = 100.0, f = 1.0e7, g = 3600.0, h = 2.0e7, i = 5.0, j = 20.0) => {
            iso13790::iso13790_5r1c_demand_cn(&five_r_one_c([a, b, c, d, e, f]), g, h, &input(i, i, 100.0, 100.0, 0.0), j)
        };
        iso13790_gain_split(a = 100.0, b = 200.0, c = 0.5, d = 2.0, e = 3.0, f = 1.0, g = 9.0) => {
            iso13790::iso13790_gain_split(a, b, c, d, e, f, g)
        };
    }
}

#[test]
fn empty_lists_and_wrong_lengths_do_not_panic() {
    let name = "lists";
    run(name, &[], || power_law_fit::<f64>(&[], &[]));
    run(name, &[], || power_law_fit(&[1.0, 2.0], &[1.0]));
    run(name, &[], || power_law_fit(&[1.0], &[1.0, 2.0]));
    run(name, &[], || {
        fit::degree_day_regression(&[], &[], 15.0, DegreeDayKind::Heating)
    });
    run(name, &[], || {
        fit::degree_day_regression(&[1.0, 2.0, 3.0], &[1.0], 15.0, DegreeDayKind::Heating)
    });
    run(name, &[], || {
        fit::variable_base_fit(&[], &[], DegreeDayKind::Heating, 10.0, 20.0, 4)
    });
    run(name, &[], || {
        fit::variable_base_fit(
            &[1.0, 2.0, 3.0],
            &[1.0],
            DegreeDayKind::Heating,
            10.0,
            20.0,
            4,
        )
    });
    run(name, &[], || {
        fit::variable_base_fit(
            &[1.0, 2.0, 3.0],
            &[1.0, 2.0, 3.0],
            DegreeDayKind::Heating,
            10.0,
            20.0,
            0,
        )
    });
    run(name, &[], || {
        infiltration::ach_from_decay_series(&[], &[], 400.0)
    });
    run(name, &[], || {
        infiltration::ach_from_decay_series(&[0.0, 1.0], &[1.0], 400.0)
    });
    run(name, &[], || {
        monthly::degree_days_hitchin_months(&[], 15.0, 1.0, DegreeDayKind::Heating)
    });
    run(name, &[], || {
        power_law::neutral_level(&[], 1.2, 9.81, 293.0, 273.0)
    });
}

#[test]
fn wrong_lengths_in_flows_and_one_node_do_not_panic() {
    let name = "lists";
    let mut none: [f64; 0] = [];
    run(name, &[], || {
        power_law::stack_flows(&[], 1.2, 9.81, 293.0, 273.0, &mut none)
    });
    let mut one = [0.0];
    run(name, &[], || {
        power_law::stack_flows(
            &[[0.0, 0.02, 0.5], [4.0, 0.02, 0.5]],
            1.2,
            9.81,
            293.0,
            273.0,
            &mut one,
        )
    });
    run(name, &[], || {
        rc1::rc1_simulate(0.01, 1.0e7, 3600.0, 18.0, &[], &[], &mut none)
    });
    run(name, &[], || {
        rc1::rc1_simulate(0.01, 1.0e7, 3600.0, 18.0, &[1.0, 2.0], &[1.0], &mut one)
    });
    run(name, &[], || {
        rc1::rc1_simulate(
            0.01,
            1.0e7,
            3600.0,
            18.0,
            &[1.0, 2.0],
            &[1.0, 2.0],
            &mut one,
        )
    });
    run(name, &[], || {
        rc1::rc1_heat_for_setpoints(0.01, 1.0e7, 3600.0, 18.0, &[], &[], &mut none)
    });
    run(name, &[], || {
        rc1::rc1_heat_for_setpoints(0.01, 1.0e7, 3600.0, 18.0, &[1.0, 2.0], &[1.0], &mut one)
    });
}

#[test]
fn wrong_lengths_in_two_node_and_series_do_not_panic() {
    let name = "lists";
    let mut none: [f64; 0] = [];
    let mut no_pairs: [[f64; 2]; 0] = [];
    let mut one_pair = [[0.0; 2]];
    let pair = two_node([1.0e6, 1.0e7, 100.0, 500.0, 20.0]);
    run(name, &[], || {
        rc2::two_node_simulate(&pair, 3600.0, [18.0; 2], &[], &[], &[], &mut no_pairs)
    });
    run(name, &[], || {
        rc2::two_node_simulate(
            &pair,
            3600.0,
            [18.0; 2],
            &[1.0, 2.0],
            &[1.0],
            &[1.0, 2.0],
            &mut one_pair,
        )
    });
    run(name, &[], || hdd_hourly(&[], 15.0));
    run(name, &[], || cdd_hourly(&[], 15.0));
    run(name, &[], || {
        degree_day_sum(&[], 15.0, DegreeDayKind::Heating, DailyMethod::Mean)
    });
    run(name, &[], || {
        series::temperature_bins(&[], 0.0, 1.0, &mut none)
    });
    run(name, &[], || {
        series::temperature_bins(&[1.0], 0.0, 1.0, &mut none)
    });
    run(name, &[], || {
        series::degree_days_from_bins(&[], &[], 15.0, DegreeDayKind::Heating)
    });
    run(name, &[], || {
        series::degree_days_from_bins(&[1.0, 2.0], &[1.0], 15.0, DegreeDayKind::Heating)
    });
    run(name, &[], || series::bin_energy(&[], &[], 1.0, 15.0, 0.9));
    run(name, &[], || {
        series::bin_energy(&[1.0, 2.0], &[1.0], 1.0, 15.0, 0.9)
    });
}
