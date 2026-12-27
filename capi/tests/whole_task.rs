//! Given/When/Then: the C functions of the whole task "heating energy of a year" give the same
//! bits as the Rust functions, agree with the reference rows of `tests/data/whole_task.tsv`, and
//! report bad input with the argument position and the core name.
#![cfg(test)]

use core::ptr::{null, null_mut};
use ricemath_energy_basic::{Float, whole_task};
use ricemath_energy_basic_capi::*;

const DATA: &str = include_str!("../../tests/data/whole_task.tsv");
const MEAN: [f64; 12] = [
    0.5, 1.5, 5.0, 9.0, 14.0, 17.0, 19.0, 18.5, 14.5, 9.5, 4.5, 1.5,
];

fn reference(function: &str, case: &str, field: &str) -> f64 {
    for line in DATA.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = line.split('\t').collect();
        if c.len() == 4 && c[0] == function && c[1] == case && c[2] == field {
            return c[3].parse().expect("number");
        }
    }
    panic!("no reference row {function} {case} {field}");
}

fn empty_detail() -> RmEnergybasicErrorDetail {
    RmEnergybasicErrorDetail {
        code: -1,
        set: u32::MAX,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}

fn zero_year() -> RmEnergybasicHeatingYear<f64> {
    RmEnergybasicHeatingYear {
        base_temperature: 0.0,
        degree_days: [0.0; 12],
        degree_days_year: 0.0,
        energy_kwh_months: [0.0; 12],
        energy_kwh_year: 0.0,
        heat_kwh_year: 0.0,
        mean_power_w: 0.0,
    }
}

fn call(
    mean: &[f64],
    sigma: &[f64],
    leap: i32,
    args: [f64; 4],
) -> (i32, RmEnergybasicHeatingYear<f64>, RmEnergybasicErrorDetail) {
    let mut out = zero_year();
    let mut detail = empty_detail();
    // SAFETY: all pointers are valid for the given lengths.
    let code = unsafe {
        rm_energybasic_heating_energy_year(
            mean.as_ptr(),
            mean.len(),
            sigma.as_ptr(),
            sigma.len(),
            leap,
            args[0],
            args[1],
            args[2],
            args[3],
            &raw mut out,
            &raw mut detail,
        )
    };
    (code, out, detail)
}

fn field_of(d: &RmEnergybasicErrorDetail) -> String {
    d.field
        .iter()
        .take_while(|c| **c != 0)
        .map(|c| char::from(c.to_ne_bytes()[0]))
        .collect()
}

#[test]
fn year_matches_rust_bits_and_reference() {
    let (code, y, _) = call(&MEAN, &[3.0; 12], 0, [20.0, 500.0, 200.0, 0.9]);
    assert_eq!(code, 0);
    let r =
        whole_task::heating_energy_year(&MEAN, &[3.0; 12], false, 20.0, 500.0, 200.0, 0.9).unwrap();
    assert_eq!(y.base_temperature.to_bits(), r.base_temperature.to_bits());
    assert_eq!(y.degree_days_year.to_bits(), r.degree_days_year.to_bits());
    assert_eq!(y.energy_kwh_year.to_bits(), r.energy_kwh_year.to_bits());
    assert_eq!(y.heat_kwh_year.to_bits(), r.heat_kwh_year.to_bits());
    assert_eq!(y.mean_power_w.to_bits(), r.mean_power_w.to_bits());
    for i in 0..12 {
        assert_eq!(y.degree_days[i].to_bits(), r.degree_days[i].to_bits());
        assert_eq!(
            y.energy_kwh_months[i].to_bits(),
            r.energy_kwh_months[i].to_bits()
        );
    }
    let want = reference("heating_energy_year", "house_boiler", "energy_kwh_year");
    assert!((y.energy_kwh_year - want).abs() <= 1e-9 * want.abs());
    let (code, y, _) = call(&[5.0; 12], &[2.0; 12], 1, [20.0, 0.0, 150.0, 3.0]);
    assert_eq!(code, 0);
    let r =
        whole_task::heating_energy_year(&[5.0_f64; 12], &[2.0; 12], true, 20.0, 0.0, 150.0, 3.0)
            .unwrap();
    assert_eq!(y.energy_kwh_year.to_bits(), r.energy_kwh_year.to_bits());
}

#[test]
fn year_f32_matches_rust_bits() {
    let mean: Vec<f32> = MEAN.iter().map(|v| f32::from_f64(*v)).collect();
    let sigma = [3.0_f32; 12];
    let mut out = RmEnergybasicHeatingYear::<f32> {
        base_temperature: 0.0,
        degree_days: [0.0; 12],
        degree_days_year: 0.0,
        energy_kwh_months: [0.0; 12],
        energy_kwh_year: 0.0,
        heat_kwh_year: 0.0,
        mean_power_w: 0.0,
    };
    // SAFETY: all pointers are valid for the given lengths.
    let code = unsafe {
        rm_energybasic_heating_energy_year_f32(
            mean.as_ptr(),
            12,
            sigma.as_ptr(),
            12,
            0,
            20.0,
            500.0,
            200.0,
            0.9,
            &raw mut out,
            null_mut(),
        )
    };
    assert_eq!(code, 0);
    let m: [f32; 12] = mean.clone().try_into().unwrap();
    let r =
        whole_task::heating_energy_year(&m, &sigma, false, 20.0, 500.0, 200.0, 0.9_f32).unwrap();
    assert_eq!(out.energy_kwh_year.to_bits(), r.energy_kwh_year.to_bits());
}

#[test]
fn year_bad_input_names_the_argument() {
    let (code, _, d) = call(&MEAN, &[3.0; 12], 0, [20.0, 500.0, 0.0, 0.9]);
    assert_eq!(code, 1 + 256 * 8);
    assert_eq!(field_of(&d), "ua");
    let (code, _, d) = call(&MEAN, &[3.0; 12], 0, [f64::NAN, 500.0, 200.0, 0.9]);
    assert_eq!(code, 1 + 256 * 6);
    assert_eq!(field_of(&d), "t_set");
    let mut bad = MEAN;
    bad[3] = f64::INFINITY;
    let (code, _, d) = call(&bad, &[3.0; 12], 0, [20.0, 500.0, 200.0, 0.9]);
    assert_eq!(code, 1 + 256);
    assert_eq!(field_of(&d), "mean_temperatures");
    let (code, _, d) = call(&MEAN[..11], &[3.0; 12], 0, [20.0, 500.0, 200.0, 0.9]);
    assert_eq!(code, 1 + 256 * 2);
    assert_eq!(field_of(&d), "mean_temperatures_len");
}

#[test]
fn year_null_pointer_is_refused() {
    let mut out = zero_year();
    // SAFETY: null pointers are checked by the function; the others are valid.
    let code = unsafe {
        rm_energybasic_heating_energy_year(
            null(),
            12,
            [3.0; 12].as_ptr(),
            12,
            0,
            20.0,
            500.0,
            200.0,
            0.9,
            &raw mut out,
            null_mut(),
        )
    };
    assert_eq!(code, 3 + 256);
    // SAFETY: as above.
    let code = unsafe {
        rm_energybasic_heating_energy_year(
            MEAN.as_ptr(),
            12,
            [3.0; 12].as_ptr(),
            12,
            0,
            20.0,
            500.0,
            200.0,
            0.9,
            null_mut(),
            null_mut(),
        )
    };
    assert_eq!(code, 3 + 256 * 10);
}

#[test]
fn degree_days_matches_rust_and_refuses_bad_input() {
    let mut out = RmEnergybasicHeatingDegreeDays {
        heat_kwh: 0.0,
        energy_kwh: 0.0,
    };
    // SAFETY: out is valid.
    let code = unsafe {
        rm_energybasic_heating_energy_from_degree_days(2000.0, 200.0, 0.8, &raw mut out, null_mut())
    };
    assert_eq!(code, 0);
    let (h, e) = whole_task::heating_energy_from_degree_days(2000.0_f64, 200.0, 0.8).unwrap();
    assert_eq!(out.heat_kwh.to_bits(), h.to_bits());
    assert_eq!(out.energy_kwh.to_bits(), e.to_bits());
    let mut d = empty_detail();
    // SAFETY: out and d are valid.
    let code = unsafe {
        rm_energybasic_heating_energy_from_degree_days(
            f64::NAN,
            200.0,
            0.8,
            &raw mut out,
            &raw mut d,
        )
    };
    assert_eq!(code, 1 + 256);
    assert_eq!(field_of(&d), "degree_days_year");
    // SAFETY: a null out is checked.
    let code = unsafe {
        rm_energybasic_heating_energy_from_degree_days(1.0, 200.0, 0.8, null_mut(), null_mut())
    };
    assert_eq!(code, 3 + 256 * 4);
}
