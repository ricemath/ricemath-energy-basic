//! Tests of `whole_task`: the worked examples of the task text, bit equality with the direct
//! calls, and the input errors.

use ricemath_energy_basic::Error;
use ricemath_energy_basic::balance::{balance_point, degree_day_energy};
use ricemath_energy_basic::monthly::hdd_monthly_erbs;
use ricemath_energy_basic::uncertain::Measured;
use ricemath_energy_basic::whole_task::{
    HeatingYear, heating_energy_from_degree_days, heating_energy_from_degree_days_u,
    heating_energy_year,
};

const MEAN: [f64; 12] = [
    0.5, 1.5, 5.0, 9.0, 14.0, 17.0, 19.0, 18.5, 14.5, 9.5, 4.5, 1.5,
];
const SIGMA: [f64; 12] = [3.0; 12];

fn close(a: f64, b: f64, rel: f64) {
    assert!((a - b).abs() <= rel * b.abs(), "{a} vs {b}");
}

const DATA: &str = include_str!("data/whole_task.tsv");

/// Reads one reference value (made by `tools/oracle/gen_whole_task.py`).
fn reference(function: &str, case: &str, field: &str) -> f64 {
    for line in DATA.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = line.split('\t').collect();
        if c.len() == 4 && c[0] == function && c[1] == case && c[2] == field {
            return c[3].parse().expect("number");
        }
    }
    panic!("no reference row {function} {case} {field}");
}

fn check_year(case: &str, y: &HeatingYear<f64>) {
    let r = |f: &str| reference("heating_energy_year", case, f);
    close(y.base_temperature, r("base_temperature"), 1e-9);
    close(y.degree_days_year, r("degree_days_year"), 1e-9);
    close(y.energy_kwh_year, r("energy_kwh_year"), 1e-9);
    close(y.heat_kwh_year, r("heat_kwh_year"), 1e-9);
    close(y.mean_power_w, r("mean_power_w"), 1e-9);
    for i in 0..12 {
        close(y.degree_days[i], r(&format!("degree_days_{}", i + 1)), 1e-9);
        close(
            y.energy_kwh_months[i],
            r(&format!("energy_kwh_months_{}", i + 1)),
            1e-9,
        );
    }
}

#[test]
fn example_one_house_with_boiler() {
    let y = heating_energy_year(&MEAN, &SIGMA, false, 20.0, 500.0, 200.0, 0.9).unwrap();
    check_year("house_boiler", &y);
}

#[test]
fn example_two_heat_pump_leap_year() {
    let y = heating_energy_year(&[5.0; 12], &[2.0; 12], true, 20.0, 0.0, 150.0, 3.0).unwrap();
    check_year("heat_pump_leap", &y);
}

#[test]
fn fields_equal_direct_calls() {
    for leap in [false, true] {
        let y = heating_energy_year(&MEAN, &SIGMA, leap, 20.0, 500.0, 200.0, 0.9).unwrap();
        let base = balance_point(20.0_f64, 500.0, 200.0).unwrap();
        assert_eq!(y.base_temperature.to_bits(), base.to_bits());
        let days = [
            31.0,
            if leap { 29.0 } else { 28.0 },
            31.0,
            30.0,
            31.0,
            30.0,
            31.0,
            31.0,
            30.0,
            31.0,
            30.0,
            31.0,
        ];
        let mut sum = 0.0_f64;
        for i in 0..12 {
            let dd = hdd_monthly_erbs(MEAN[i], SIGMA[i], base, days[i]).unwrap();
            assert_eq!(y.degree_days[i].to_bits(), dd.to_bits());
            let e = degree_day_energy(200.0, dd, 0.9).unwrap() / 1000.0;
            assert_eq!(y.energy_kwh_months[i].to_bits(), e.to_bits());
            sum += dd;
        }
        assert_eq!(y.degree_days_year.to_bits(), sum.to_bits());
        let e = degree_day_energy(200.0, sum, 0.9).unwrap() / 1000.0;
        let h = degree_day_energy(200.0, sum, 1.0).unwrap() / 1000.0;
        assert_eq!(y.energy_kwh_year.to_bits(), e.to_bits());
        assert_eq!(y.heat_kwh_year.to_bits(), h.to_bits());
        let hours = if leap { 8784.0 } else { 8760.0 };
        assert_eq!(y.mean_power_w.to_bits(), (h * 1000.0 / hours).to_bits());
    }
}

#[test]
fn f32_runs() {
    let m: [f32; 12] = [
        0.5, 1.5, 5.0, 9.0, 14.0, 17.0, 19.0, 18.5, 14.5, 9.5, 4.5, 1.5,
    ];
    let y = heating_energy_year(&m, &[3.0_f32; 12], false, 20.0, 500.0, 200.0, 0.9).unwrap();
    assert!((y.energy_kwh_year - 18363.629).abs() < 2.0);
}

#[test]
fn from_degree_days_example_and_bits() {
    let (h, e) = heating_energy_from_degree_days(2000.0_f64, 200.0, 0.8).unwrap();
    close(
        h,
        reference("heating_energy_from_degree_days", "example", "heat_kwh"),
        1e-9,
    );
    close(
        e,
        reference("heating_energy_from_degree_days", "example", "energy_kwh"),
        1e-9,
    );
    assert_eq!(
        h.to_bits(),
        (degree_day_energy(200.0_f64, 2000.0, 1.0).unwrap() / 1000.0).to_bits()
    );
    assert_eq!(
        e.to_bits(),
        (degree_day_energy(200.0_f64, 2000.0, 0.8).unwrap() / 1000.0).to_bits()
    );
}

#[test]
fn measured_form_matches_plain() {
    let (h, e) = heating_energy_from_degree_days_u(
        Measured::new(2000.0_f64, 10.0).unwrap(),
        Measured::new(200.0, 5.0).unwrap(),
        Measured::new(0.8, 0.01).unwrap(),
    )
    .unwrap();
    let (ph, pe) = heating_energy_from_degree_days(2000.0_f64, 200.0, 0.8).unwrap();
    close(h.value, ph, 1e-12);
    close(e.value, pe, 1e-12);
    assert!(e.std_dev > 0.0 && h.std_dev > 0.0);
}

fn name_of(r: &Result<impl Sized, Error>) -> &'static str {
    match *r {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "none",
    }
}

#[test]
fn bad_inputs_name_the_argument() {
    let bad = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    for b in bad {
        let mut m = MEAN;
        m[6] = b;
        assert_eq!(
            name_of(&heating_energy_year(
                &m, &SIGMA, false, 20.0, 0.0, 200.0, 0.9
            )),
            "mean_temperatures"
        );
        assert_eq!(
            name_of(&heating_energy_year(
                &MEAN, &SIGMA, false, b, 0.0, 200.0, 0.9
            )),
            "t_set"
        );
        assert_eq!(
            name_of(&heating_energy_year(
                &MEAN, &SIGMA, false, 20.0, b, 200.0, 0.9
            )),
            "gains"
        );
        assert_eq!(
            name_of(&heating_energy_year(
                &MEAN, &SIGMA, false, 20.0, 0.0, b, 0.9
            )),
            "ua"
        );
        assert_eq!(
            name_of(&heating_energy_year(
                &MEAN, &SIGMA, false, 20.0, 0.0, 200.0, b
            )),
            "efficiency"
        );
        assert_eq!(
            name_of(&heating_energy_from_degree_days(b, 200.0, 0.9)),
            "degree_days_year"
        );
        assert_eq!(
            name_of(&heating_energy_from_degree_days(2000.0, b, 0.9)),
            "ua"
        );
        assert_eq!(
            name_of(&heating_energy_from_degree_days(2000.0, 200.0, b)),
            "efficiency"
        );
    }
    for b in [f64::NAN, f64::INFINITY, 0.0, -1.0] {
        let mut s = SIGMA;
        s[2] = b;
        assert_eq!(
            name_of(&heating_energy_year(
                &MEAN, &s, false, 20.0, 0.0, 200.0, 0.9
            )),
            "daily_sigmas"
        );
    }
    for b in [0.0, -1.0] {
        assert_eq!(
            name_of(&heating_energy_year(
                &MEAN, &SIGMA, false, 20.0, 0.0, b, 0.9
            )),
            "ua"
        );
        assert_eq!(
            name_of(&heating_energy_year(
                &MEAN, &SIGMA, false, 20.0, 0.0, 200.0, b
            )),
            "efficiency"
        );
    }
    assert_eq!(
        name_of(&heating_energy_year(
            &MEAN, &SIGMA, false, 20.0, -1.0, 200.0, 0.9
        )),
        "gains"
    );
}

#[test]
fn month_number_is_in_the_reason() {
    let mut m = MEAN;
    m[2] = f64::NAN;
    match heating_energy_year(&m, &SIGMA, false, 20.0, 0.0, 200.0, 0.9) {
        Err(Error::InvalidInput { reason, .. }) => assert!(reason.contains("month 3")),
        _ => panic!("no error"),
    }
}
