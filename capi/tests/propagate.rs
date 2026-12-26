//! `_propagate` exports: reference replay, correlation, limits, seams, errors, pointers, threads.
#![cfg(test)]

use core::ptr::{null, null_mut};
use ricemath_energy_basic::{
    balance, daily, infiltration, iso13790, monthly, power_law, rc1, sine,
};
use ricemath_energy_basic_capi::*;

type Fun64 = unsafe extern "C" fn(
    *const f64,
    *const f64,
    *const f64,
    *mut f64,
    *mut f64,
    *mut i32,
    *mut f64,
    *mut RmEnergybasicErrorDetail,
) -> i32;
type Fun32 = unsafe extern "C" fn(
    *const f32,
    *const f32,
    *const f32,
    *mut f32,
    *mut f32,
    *mut i32,
    *mut f32,
    *mut RmEnergybasicErrorDetail,
) -> i32;

include!("propagate/table.rs");

/// First output value of a one- or three-output result.
trait First {
    fn first(&self) -> f64;
}
impl<const N: usize> First for ricemath_energy_basic::uncertain::Propagated<f64, N> {
    fn first(&self) -> f64 {
        self.output.value
    }
}
impl<const N: usize, const K: usize> First
    for [ricemath_energy_basic::uncertain::Propagated<f64, N>; K]
{
    fn first(&self) -> f64 {
        <[_]>::first(self).map_or(f64::NAN, |p| p.output.value)
    }
}

/// What one call returns.
#[derive(Clone, Debug, PartialEq)]
struct Out {
    status: i32,
    value: Vec<f64>,
    std_dev: Vec<f64>,
    note: Vec<i32>,
    grad: Vec<f64>,
}

/// Output `k` of a result as a one-output result.
fn take(o: &Out, k: usize) -> Out {
    let n = o.grad.len() / o.value.len();
    Out {
        status: o.status,
        value: vec![o.value[k]],
        std_dev: vec![o.std_dev[k]],
        note: vec![o.note[k]],
        grad: o.grad[k * n..(k + 1) * n].to_vec(),
    }
}

fn detail() -> RmEnergybasicErrorDetail {
    RmEnergybasicErrorDetail {
        code: -1,
        set: u32::MAX,
        expected: 11,
        found: 22,
        index: 33,
        expected_value: 44.0,
        found_value: 55.0,
        field: [90; 32],
        reason: [90; 128],
    }
}

fn call64(f: Fun64, k: usize, v: &[f64], u: &[f64], r: Option<&[f64]>, grad: bool) -> Out {
    let mut out = (
        vec![-7.0; k],
        vec![-8.0; k],
        vec![-9_i32; k],
        vec![-6.0; k * v.len()],
    );
    let mut d = detail();
    // SAFETY: every buffer has the length the export documents.
    let status = unsafe {
        f(
            v.as_ptr(),
            u.as_ptr(),
            r.map_or(null(), <[f64]>::as_ptr),
            out.0.as_mut_ptr(),
            out.1.as_mut_ptr(),
            out.2.as_mut_ptr(),
            if grad { out.3.as_mut_ptr() } else { null_mut() },
            &raw mut d,
        )
    };
    assert_eq!(status, d.code);
    Out {
        status,
        value: out.0,
        std_dev: out.1,
        note: out.2,
        grad: out.3,
    }
}

macro_rules! replay {
    ($(($name:literal, $f64:ident, $f32:ident, $n:literal, $k:literal, $rust:path)),* $(,)?) => {
        fn row(name: &str, v: &[f64], u: &[f64]) -> Option<(Out, Out, f64)> {
            match name {
                $($name => {
                    let a64: [f64; $n] = v.try_into().ok()?;
                    let s64: [f64; $n] = u.try_into().ok()?;
                    let bits = $rust(a64, s64, None).ok()?;
                    let c = call64($f64, $k, v, u, None, true);
                    let a32: Vec<f32> = v.iter().map(|x| <f32 as ricemath_energy_basic::Float>::from_f64(*x)).collect();
                    let s32: Vec<f32> = u.iter().map(|x| <f32 as ricemath_energy_basic::Float>::from_f64(*x)).collect();
                    let mut o = ([0.0_f32; $k], [0.0_f32; $k], [0_i32; $k], vec![0.0_f32; $k * $n]);
                    // SAFETY: the buffers have the documented lengths.
                    let status = unsafe { $f32(a32.as_ptr(), s32.as_ptr(), null(), o.0.as_mut_ptr(), o.1.as_mut_ptr(), o.2.as_mut_ptr(), o.3.as_mut_ptr(), null_mut()) };
                    let c32 = Out { status, value: o.0.iter().map(|x| f64::from(*x)).collect(), std_dev: o.1.iter().map(|x| f64::from(*x)).collect(), note: o.2.to_vec(), grad: o.3.iter().map(|x| f64::from(*x)).collect() };
                    Some((c, c32, bits.first()))
                })*
                _ => None,
            }
        }
    };
}
propagate_table!(replay);

#[test]
fn replay_reference_through_c_exports() {
    let text = include_str!("../../tests/data/uncertain_reference.tsv");
    let mut rows = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        let parse = |s: &str| -> Vec<f64> { s.split(',').map(|x| x.parse().unwrap()).collect() };
        let (v, u, g) = (parse(f[1]), parse(f[2]), parse(f[3]));
        let want: f64 = f[4].parse().unwrap();
        let (base, k) = match f[0].strip_prefix("iso13790_gain_split_") {
            Some("air") => ("iso13790_gain_split", 0),
            Some("surface") => ("iso13790_gain_split", 1),
            Some(_) => ("iso13790_gain_split", 2),
            None => (f[0], 0),
        };
        let (c, c32, plain) = row(base, &v, &u).unwrap_or_else(|| panic!("row {}", f[0]));
        let (c, c32) = (take(&c, k), take(&c32, k));
        assert_eq!(c.status, 0, "{}", f[0]);
        if k == 0 {
            assert_eq!(
                c.value[0].to_bits(),
                plain.to_bits(),
                "{} nominal bits",
                f[0]
            );
        }
        let close = |a: f64, b: f64, rel: f64| (a - b).abs() <= rel * b.abs() + 1e-12;
        assert!(close(c.std_dev[0], want, 1e-9), "{} std_dev", f[0]);
        for (a, b) in c.grad.iter().zip(&g) {
            assert!(close(*a, *b, 1e-9), "{} gradient {a} {b}", f[0]);
        }
        assert_eq!(c32.status, 0, "{} f32", f[0]);
        assert!(
            close(c32.std_dev[0], want, 2e-3) || want.abs() < 1e-6,
            "{} f32 std_dev",
            f[0]
        );
        rows += 1;
    }
    assert!(rows >= 40);
}

fn bp(u: &[f64], r: Option<&[f64]>, grad: bool) -> Out {
    call64(
        rm_energybasic_balance_point_propagate,
        1,
        &[21.0, 600.0, 200.0],
        u,
        r,
        grad,
    )
}

#[test]
fn correlation_identity_exact_and_variance_formula() {
    let u = [0.5, 30.0, 5.0];
    let eye = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    let none = bp(&u, None, true);
    assert_eq!(none, bp(&u, Some(&eye), true));
    let r = [1.0, 0.3, -0.2, 0.3, 1.0, 0.5, -0.2, 0.5, 1.0];
    let linked = bp(&u, Some(&r), true);
    let mut var = 0.0;
    for i in 0..3 {
        for j in 0..3 {
            var += linked.grad[i] * linked.grad[j] * u[i] * u[j] * r[i * 3 + j];
        }
    }
    assert!((linked.std_dev[0] - var.sqrt()).abs() <= 1e-9 * var.sqrt());
    let exact = bp(&[0.0; 3], None, true);
    assert_eq!(exact.std_dev[0], 0.0);
    assert!(exact.grad.iter().all(|g| *g != 0.0 && g.is_finite()));
    let one = bp(&[0.0, 30.0, 0.0], Some(&r), true);
    assert_eq!(one.grad, exact.grad);
    assert_eq!(bp(&u, None, false).std_dev, none.std_dev);
    let bad = [1.0, 0.3, 0.0, 0.2, 1.0, 0.0, 0.0, 0.0, 1.0];
    let e = bp(&u, Some(&bad), true);
    assert_eq!(e.status, 1 + 256 * 3);
    assert_eq!(e.value, vec![-7.0]);
}

#[test]
fn near_limit_note_names_the_input() {
    let inside = call64(
        rm_energybasic_degree_day_energy_propagate,
        1,
        &[200.0, 2000.0, 0.5],
        &[1.0, 10.0, 0.01],
        None,
        true,
    );
    assert_eq!((inside.status, inside.note[0]), (0, 0));
    let edge = call64(
        rm_energybasic_degree_day_energy_propagate,
        1,
        &[200.0, 2000.0, 0.05],
        &[1.0, 10.0, 0.04],
        None,
        true,
    );
    assert_eq!(edge.status, 0);
    assert_eq!(edge.note[0], 1 + 256 * 3, "efficiency is input 3");
    assert!(edge.std_dev[0].is_finite());
}

#[test]
fn corner_reports_near_limit_and_keeps_gradient() {
    // mean = base: a corner of hdd_mean.
    let v = [5.0, 15.0, 10.0];
    let c = call64(
        rm_energybasic_hdd_mean_propagate,
        1,
        &v,
        &[0.1, 0.1, 0.1],
        None,
        true,
    );
    assert_eq!(c.status, 0);
    assert_eq!(c.note[0] & 255, 1);
    assert!(c.std_dev[0] > 0.0 && c.std_dev[0].is_finite());
    assert!(c.grad.iter().all(|g| g.is_finite()));
    let exact = call64(
        rm_energybasic_hdd_mean_propagate,
        1,
        &v,
        &[0.0; 3],
        None,
        true,
    );
    assert_eq!(exact.std_dev[0], 0.0);
    assert!(exact.grad.iter().all(|g| g.is_finite()));
}

#[test]
fn invalid_calls_leave_every_buffer_unchanged() {
    let good = [21.0, 600.0, 200.0];
    for (u, v, code, field) in [
        ([-1.0, 0.0, 0.0], good, 513, "std_dev"),
        ([0.0, f64::INFINITY, 0.0], good, 513, "std_dev"),
        ([0.0, 0.0, f64::NAN], good, 513, "std_dev"),
    ] {
        let mut o = ([1.0], [2.0], [3_i32], [4.0; 3]);
        let mut d = detail();
        // SAFETY: the buffers have the documented lengths.
        let s = unsafe {
            rm_energybasic_balance_point_propagate(
                v.as_ptr(),
                u.as_ptr(),
                null(),
                o.0.as_mut_ptr(),
                o.1.as_mut_ptr(),
                o.2.as_mut_ptr(),
                o.3.as_mut_ptr(),
                &raw mut d,
            )
        };
        assert_eq!(s, code);
        assert_eq!(
            d.field
                .iter()
                .take(7)
                .map(|c| char::from(c.to_ne_bytes()[0]))
                .collect::<String>(),
            field
        );
        assert_eq!((o.0, o.1, o.2, o.3), ([1.0], [2.0], [3], [4.0; 3]));
    }
    // A nominal error keeps the plain field and reason.
    let plain = balance::balance_point(f64::NAN, 600.0, 200.0).unwrap_err();
    let e = call64(
        rm_energybasic_balance_point_propagate,
        1,
        &[f64::NAN, 600.0, 200.0],
        &[0.0; 3],
        None,
        true,
    );
    assert_eq!(e.status, 257);
    assert_eq!(e.value, vec![-7.0]);
    assert!(format!("{plain}").contains("t_set"));
    // Required NULL pointers: first null in parameter order counts, nothing is written.
    let (u, mut o) = ([0.0; 3], ([1.0], [2.0], [3_i32]));
    // SAFETY: null pointers are the case under test; the others are valid.
    let s = unsafe {
        rm_energybasic_balance_point_propagate(
            good.as_ptr(),
            null(),
            null(),
            o.0.as_mut_ptr(),
            o.1.as_mut_ptr(),
            o.2.as_mut_ptr(),
            null_mut(),
            null_mut(),
        )
    };
    assert_eq!(s, 3 + 256 * 2);
    // SAFETY: as above.
    let s = unsafe {
        rm_energybasic_balance_point_propagate(
            good.as_ptr(),
            u.as_ptr(),
            null(),
            null_mut(),
            o.1.as_mut_ptr(),
            o.2.as_mut_ptr(),
            null_mut(),
            null_mut(),
        )
    };
    assert_eq!(s, 3 + 256 * 4);
    assert_eq!((o.0, o.1, o.2), ([1.0], [2.0], [3]));
}

#[test]
fn three_outputs_row_major_gradient() {
    let v = [100.0, 200.0, 0.5, 80.0, 100.0, 10.0, 3.45];
    let c = call64(
        rm_energybasic_iso13790_gain_split_propagate,
        3,
        &v,
        &[0.0; 7],
        None,
        true,
    );
    assert_eq!(c.status, 0);
    let p = iso13790::iso13790_gain_split_propagate(v, [0.0; 7], None).unwrap();
    for k in 0..3 {
        assert_eq!(c.value[k].to_bits(), p[k].output.value.to_bits());
        for j in 0..7 {
            assert_eq!(c.grad[k * 7 + j].to_bits(), p[k].gradient[j].to_bits());
        }
    }
}

#[test]
fn f32_runs_and_nominal_matches_plain() {
    let v = [21.0_f32, 600.0, 200.0];
    let (mut a, mut b, mut n, mut g) = (0.0_f32, 0.0_f32, 0_i32, [0.0_f32; 3]);
    // SAFETY: the buffers have the documented lengths.
    let s = unsafe {
        rm_energybasic_balance_point_propagate_f32(
            v.as_ptr(),
            [0.1_f32; 3].as_ptr(),
            null(),
            &raw mut a,
            &raw mut b,
            &raw mut n,
            g.as_mut_ptr(),
            null_mut(),
        )
    };
    assert_eq!(s, 0);
    assert_eq!(
        a.to_bits(),
        balance::balance_point(21.0_f32, 600.0, 200.0)
            .unwrap()
            .to_bits()
    );
    assert!(b > 0.0);
}

#[test]
fn four_threads_match_serial() {
    let u = [0.5, 30.0, 5.0];
    let serial = (bp(&u, None, true), bp(&u, None, false));
    std::thread::scope(|s| {
        let hs: Vec<_> = (0..4)
            .map(|_| {
                s.spawn(|| {
                    for _ in 0..200 {
                        let with = bp(&u, None, true);
                        let without = bp(&u, None, false);
                        assert_eq!(with, serial.0);
                        assert_eq!(without.status, 0);
                        assert_eq!(without.std_dev, serial.1.std_dev);
                        assert_eq!(without.note, serial.1.note);
                    }
                })
            })
            .collect();
        for h in hs {
            h.join().unwrap();
        }
    });
}

#[test]
fn table_covers_every_in_scope_function() {
    let scope = include_str!("../../docs/uncertainty-scope.md");
    let yes = scope.lines().filter(|l| l.contains("| yes |")).count();
    macro_rules! count { ($(($name:literal, $a:ident, $b:ident, $n:literal, $k:literal, $r:path)),* $(,)?) => { [$($name),*].len() }; }
    macro_rules! counted { ($($t:tt)*) => { count!($($t)*) }; }
    let _ = (
        daily::hdd_mean::<f64>,
        infiltration::enhanced_flow::<f64>,
        monthly::hdd_monthly_erbs::<f64>,
    );
    let _ = (
        power_law::power_law_flow::<f64>,
        rc1::rc1_steady::<f64>,
        sine::hdd_single_sine::<f64>,
    );
    let _: Fun32 = rm_energybasic_balance_point_propagate_f32;
    macro_rules! n { ($($t:tt)*) => { counted!($($t)*) }; }
    assert_eq!(propagate_table!(n), yes);
}

#[test]
fn jump_with_no_available_output_is_rejected_and_isolation_is_per_output() {
    // A collapsed day at its base: the only output has direction-dependent slopes.
    let c = call64(
        rm_energybasic_hdd_single_sine_propagate,
        1,
        &[10.0, 10.0, 10.0],
        &[0.1, 0.1, 0.1],
        None,
        true,
    );
    assert_ne!(c.status, 0);
    assert_eq!(c.value[0].to_bits(), (-7.0_f64).to_bits());
    assert_eq!(c.std_dev[0].to_bits(), (-8.0_f64).to_bits());
    assert_eq!(c.note, vec![-9]);
    assert!(c.grad.iter().all(|g| g.to_bits() == (-6.0_f64).to_bits()));
    // The only multi-output export has no jump: all three outputs stay available.
    let v = [100.0, 200.0, 0.5, 80.0, 100.0, 10.0, 3.45];
    let g = call64(
        rm_energybasic_iso13790_gain_split_propagate,
        3,
        &v,
        &[0.1; 7],
        None,
        false,
    );
    assert_eq!(g.status, 0);
    assert!(g.value.iter().chain(&g.std_dev).all(|x| x.is_finite()));
}
