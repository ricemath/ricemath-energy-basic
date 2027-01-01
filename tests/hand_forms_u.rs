//! Forms with uncertainty of the struct functions: the value is the plain result, bit for bit,
//! and the standard deviation agrees with an independent central difference (1e-6 relative).

use ricemath_energy_basic::TwoNode;
use ricemath_energy_basic::iso13790::{
    FiveRoneC, FiveRoneCInput, iso13790_5r1c_demand_cn, iso13790_5r1c_demand_cn_u,
    iso13790_5r1c_step_cn, iso13790_5r1c_step_cn_u, iso13790_5r1c_step_exact,
    iso13790_5r1c_step_exact_u,
};
use ricemath_energy_basic::rc2::{
    two_node_steady, two_node_steady_u, two_node_step, two_node_step_u,
};
use ricemath_energy_basic::uncertain::Measured;

type U = fn(
    &FiveRoneC<Measured<f64>>,
    Measured<f64>,
    Measured<f64>,
    &FiveRoneCInput<Measured<f64>>,
) -> Result<
    ricemath_energy_basic::iso13790::FiveRoneCStateU<f64>,
    ricemath_energy_basic::uncertain::UncertainError,
>;
type P = fn(
    &FiveRoneC<f64>,
    f64,
    f64,
    &FiveRoneCInput<f64>,
) -> Result<
    ricemath_energy_basic::iso13790::FiveRoneCState<f64>,
    ricemath_energy_basic::Error,
>;

const SIGMA: f64 = 0.02;

/// Given the 19 requested functions, when the form index is read, then each has a form or reason.
#[test]
fn requested_functions_have_a_measured_form_or_a_reason() {
    let groups: [(&str, &[&str]); 8] = [
        (
            include_str!("../docs/number-forms/fit.tsv"),
            &["degree_day_regression", "variable_base_fit"],
        ),
        (
            include_str!("../docs/number-forms/iso13790.tsv"),
            &[
                "iso13790_5r1c_step_cn",
                "iso13790_5r1c_step_exact",
                "iso13790_5r1c_demand_cn",
            ],
        ),
        (
            include_str!("../docs/number-forms/monthly.tsv"),
            &["degree_days_hitchin_months"],
        ),
        (
            include_str!("../docs/number-forms/power_law.tsv"),
            &["neutral_level", "stack_flows"],
        ),
        (
            include_str!("../docs/number-forms/rc2.tsv"),
            &["two_node_steady", "two_node_step"],
        ),
        (
            include_str!("../docs/number-forms/rc_network.tsv"),
            &[
                "rc_network_steady",
                "rc_network_step_exact",
                "rc_network_step_cn",
            ],
        ),
        (
            include_str!("../docs/number-forms/series.tsv"),
            &[
                "hdd_hourly",
                "cdd_hourly",
                "degree_day_sum",
                "degree_days_from_bins",
                "bin_energy",
            ],
        ),
        (
            include_str!("../docs/number-forms/whole_task.tsv"),
            &["heating_energy_year"],
        ),
    ];
    for (table, names) in groups {
        for name in names {
            let row = table
                .lines()
                .find(|line| line.split('\t').next() == Some(name))
                .unwrap_or_else(|| panic!("missing form index entry: {name}"));
            let fields: Vec<&str> = row.split('\t').collect();
            assert!(
                fields[3] == "yes"
                    || (fields[8].starts_with("uncertain: ") && !fields[8].contains("to do")),
                "{name}: needs a measured form or a reason: {row}"
            );
        }
    }
}

fn exact(v: f64) -> Measured<f64> {
    Measured::exact(v)
}

fn noisy(v: f64) -> Measured<f64> {
    Measured::new(v, SIGMA * v.abs().max(1.0)).unwrap()
}

/// Independent central difference of `f` in the input `i`.
fn slope(f: &dyn Fn(&[f64]) -> f64, x: &[f64], i: usize) -> f64 {
    let h = 1e-5 * x[i].abs().max(1.0);
    let (mut a, mut b) = (x.to_vec(), x.to_vec());
    a[i] += h;
    b[i] -= h;
    (f(&a) - f(&b)) / (2.0 * h)
}

fn expected(f: &dyn Fn(&[f64]) -> f64, x: &[f64]) -> f64 {
    let sum: f64 = (0..x.len())
        .map(|i| (slope(f, x, i) * SIGMA * x[i].abs().max(1.0)).powi(2))
        .sum();
    sum.sqrt()
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-6 * b.abs().max(1e-12), "{a} {b}");
}

const NET: [f64; 5] = [1000.0, 2000.0, 10.0, 5.0, 1.0];
const BUILDING: [f64; 6] = [20.0, 450.0, 30.0, 900.0, 50.0, 2.0e7];
const INPUT: [f64; 5] = [3.0, -2.0, 500.0, 100.0, 50.0];

fn net_of(n: [f64; 5]) -> TwoNode<f64> {
    TwoNode {
        c_air: n[0],
        c_mass: n[1],
        g_air_out: n[2],
        g_air_mass: n[3],
        g_mass_out: n[4],
    }
}

fn net_with(m: fn(f64) -> Measured<f64>) -> TwoNode<Measured<f64>> {
    let [a, b, c, d, e] = NET.map(m);
    TwoNode {
        c_air: a,
        c_mass: b,
        g_air_out: c,
        g_air_mass: d,
        g_mass_out: e,
    }
}

fn building_of(b: [f64; 6]) -> FiveRoneC<f64> {
    FiveRoneC {
        h_ve: b[0],
        h_is: b[1],
        h_w: b[2],
        h_ms: b[3],
        h_em: b[4],
        c_m: b[5],
    }
}

fn input_of(i: [f64; 5]) -> FiveRoneCInput<f64> {
    FiveRoneCInput {
        t_sup: i[0],
        t_ext: i[1],
        phi_air: i[2],
        phi_surface: i[3],
        phi_mass: i[4],
    }
}

fn building_with(m: fn(f64) -> Measured<f64>) -> FiveRoneC<Measured<f64>> {
    let [a, b, c, d, e, f] = BUILDING.map(m);
    FiveRoneC {
        h_ve: a,
        h_is: b,
        h_w: c,
        h_ms: d,
        h_em: e,
        c_m: f,
    }
}

fn input_with(m: fn(f64) -> Measured<f64>) -> FiveRoneCInput<Measured<f64>> {
    let [a, b, c, d, e] = INPUT.map(m);
    FiveRoneCInput {
        t_sup: a,
        t_ext: b,
        phi_air: c,
        phi_surface: d,
        phi_mass: e,
    }
}

#[test]
fn two_node_steady_u_matches_the_difference_quotient() {
    let x = [NET[0], NET[1], NET[2], NET[3], NET[4], 1.0, 100.0, 20.0];
    let got = two_node_steady_u(&net_with(noisy), noisy(x[5]), noisy(x[6]), noisy(x[7])).unwrap();
    let plain = two_node_steady(&net_of(NET), x[5], x[6], x[7]).unwrap();
    for k in 0..2 {
        assert_eq!(got[k].value.to_bits(), plain[k].to_bits());
        let f = |v: &[f64]| {
            two_node_steady(&net_of([v[0], v[1], v[2], v[3], v[4]]), v[5], v[6], v[7]).unwrap()[k]
        };
        close(got[k].std_dev, expected(&f, &x));
    }
}

#[test]
fn two_node_steady_u_has_slope_one_for_the_outside_temperature() {
    let t_out = Measured::new(5.0, 0.5).unwrap();
    let got = two_node_steady_u(&net_with(exact), t_out, exact(0.0), exact(0.0)).unwrap();
    close(got[0].std_dev, 0.5);
    close(got[1].std_dev, 0.5);
}

#[test]
fn two_node_step_u_matches_the_difference_quotient() {
    let x = [
        NET[0], NET[1], NET[2], NET[3], NET[4], 60.0, 20.0, 18.0, 1.0, 100.0, 20.0,
    ];
    let got = two_node_step_u(
        &net_with(noisy),
        noisy(x[5]),
        [noisy(x[6]), noisy(x[7])],
        noisy(x[8]),
        noisy(x[9]),
        noisy(x[10]),
    )
    .unwrap();
    let plain = two_node_step(&net_of(NET), x[5], [x[6], x[7]], x[8], x[9], x[10]).unwrap();
    for k in 0..2 {
        assert_eq!(got[k].value.to_bits(), plain[k].to_bits());
        let f = |v: &[f64]| {
            two_node_step(
                &net_of([v[0], v[1], v[2], v[3], v[4]]),
                v[5],
                [v[6], v[7]],
                v[8],
                v[9],
                v[10],
            )
            .unwrap()[k]
        };
        close(got[k].std_dev, expected(&f, &x));
    }
}

#[test]
fn an_exact_input_set_gives_standard_deviation_zero() {
    let got = two_node_steady_u(&net_with(exact), exact(1.0), exact(100.0), exact(0.0)).unwrap();
    assert_eq!(got[0].std_dev, 0.0);
    assert_eq!(got[1].std_dev, 0.0);
}

#[test]
fn iso13790_step_forms_match_the_difference_quotient() {
    let mut x: Vec<f64> = BUILDING.to_vec();
    x.extend([3600.0, 20.0]);
    x.extend(INPUT);
    let pairs: [(U, P); 2] = [
        (iso13790_5r1c_step_cn_u, iso13790_5r1c_step_cn),
        (iso13790_5r1c_step_exact_u, iso13790_5r1c_step_exact),
    ];
    for (form, plain) in pairs {
        let got = form(
            &building_with(noisy),
            noisy(x[6]),
            noisy(x[7]),
            &input_with(noisy),
        )
        .unwrap();
        let run = |v: &[f64]| {
            plain(
                &building_of([v[0], v[1], v[2], v[3], v[4], v[5]]),
                v[6],
                v[7],
                &input_of([v[8], v[9], v[10], v[11], v[12]]),
            )
            .unwrap()
        };
        let base = run(&x);
        let outs = [got.mass_end, got.mass_mean, got.surface, got.air];
        let picks: [fn(&ricemath_energy_basic::iso13790::FiveRoneCState<f64>) -> f64; 4] =
            [|s| s.mass_end, |s| s.mass_mean, |s| s.surface, |s| s.air];
        for (out, pick) in outs.iter().zip(picks) {
            assert_eq!(out.value.to_bits(), pick(&base).to_bits());
            close(out.std_dev, expected(&|v| pick(&run(v)), &x));
        }
    }
}

#[test]
fn iso13790_demand_u_matches_the_difference_quotient() {
    let mut x: Vec<f64> = BUILDING.to_vec();
    x.extend([3600.0, 20.0]);
    x.extend(INPUT);
    x.push(21.0);
    let got = iso13790_5r1c_demand_cn_u(
        &building_with(noisy),
        noisy(x[6]),
        noisy(x[7]),
        &input_with(noisy),
        noisy(x[13]),
    )
    .unwrap();
    let run = |v: &[f64]| {
        iso13790_5r1c_demand_cn(
            &building_of([v[0], v[1], v[2], v[3], v[4], v[5]]),
            v[6],
            v[7],
            &input_of([v[8], v[9], v[10], v[11], v[12]]),
            v[13],
        )
        .unwrap()
    };
    assert_eq!(got.value.to_bits(), run(&x).to_bits());
    close(got.std_dev, expected(&run, &x));
}

#[test]
fn heating_energy_year_u_matches_the_difference_quotient() {
    use ricemath_energy_basic::whole_task::{heating_energy_year, heating_energy_year_u};
    let means = [
        0.0, 1.0, 4.0, 8.0, 12.0, 15.0, 17.0, 17.0, 14.0, 9.0, 4.0, 1.0,
    ];
    let sigmas = [3.0; 12];
    let mut x = means.to_vec();
    x.extend([20.0, 500.0, 200.0, 0.9]);
    let mean_m: [Measured<f64>; 12] = means.map(noisy);
    let got = heating_energy_year_u(
        &mean_m,
        &sigmas,
        false,
        noisy(20.0),
        noisy(500.0),
        noisy(200.0),
        noisy(0.9),
    )
    .unwrap();
    let run = |v: &[f64]| {
        let t: [f64; 12] = v[..12].try_into().unwrap();
        heating_energy_year(&t, &sigmas, false, v[12], v[13], v[14], v[15]).unwrap()
    };
    let plain = run(&x);
    assert_eq!(
        got.energy_kwh_year.value.to_bits(),
        plain.energy_kwh_year.to_bits()
    );
    assert_eq!(
        got.degree_days[3].value.to_bits(),
        plain.degree_days[3].to_bits()
    );
    close(
        got.energy_kwh_year.std_dev,
        expected(&|v| run(v).energy_kwh_year, &x),
    );
    close(
        got.base_temperature.std_dev,
        expected(&|v| run(v).base_temperature, &x),
    );
    close(
        got.energy_kwh_months[5].std_dev,
        expected(&|v| run(v).energy_kwh_months[5], &x),
    );
}
