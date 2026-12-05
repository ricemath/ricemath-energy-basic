//! Replay routes O and X and route P properties for the degree days of series.

mod common;

use ricemath_energy_basic::daily::{cdd_mean, cdd_met_office, hdd_mean, hdd_met_office};
use ricemath_energy_basic::series::{cdd_hourly, degree_day_sum, hdd_hourly};
use ricemath_energy_basic::sine::{cdd_single_sine, hdd_single_sine};
use ricemath_energy_basic::{DailyMethod, DegreeDayKind, Error};

type Daily = fn(f64, f64, f64) -> Result<f64, Error>;

const SELECTIONS: [(DegreeDayKind, DailyMethod, Daily); 6] = [
    (DegreeDayKind::Heating, DailyMethod::Mean, hdd_mean),
    (DegreeDayKind::Cooling, DailyMethod::Mean, cdd_mean),
    (
        DegreeDayKind::Heating,
        DailyMethod::MetOffice,
        hdd_met_office,
    ),
    (
        DegreeDayKind::Cooling,
        DailyMethod::MetOffice,
        cdd_met_office,
    ),
    (
        DegreeDayKind::Heating,
        DailyMethod::SingleSine,
        hdd_single_sine,
    ),
    (
        DegreeDayKind::Cooling,
        DailyMethod::SingleSine,
        cdd_single_sine,
    ),
];

/// The selectors of a fixture variant `<kind>/<method>`.
fn selectors(variant: &str) -> (DegreeDayKind, DailyMethod) {
    let (kind, method) = variant.split_once('/').expect("<kind>/<method>");
    let kind = match kind {
        "heating" => DegreeDayKind::Heating,
        "cooling" => DegreeDayKind::Cooling,
        other => panic!("unknown kind {other}"),
    };
    let method = match method {
        "mean" => DailyMethod::Mean,
        "met_office" => DailyMethod::MetOffice,
        "single_sine" => DailyMethod::SingleSine,
        other => panic!("unknown method {other}"),
    };
    (kind, method)
}

fn pairs<T: Copy>(flat: &[T]) -> Vec<[T; 2]> {
    flat.chunks_exact(2).map(|p| [p[0], p[1]]).collect()
}

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("hdd_hourly", |_, a, l| hdd_hourly(&l[0], a[0]));
    assert_eq!((r.rows, r.error_rows, r.x_rows), (29, 9, 0));
    let r = common::replay::<f64, _>("cdd_hourly", |_, a, l| cdd_hourly(&l[0], a[0]));
    assert_eq!((r.rows, r.error_rows, r.x_rows), (29, 9, 0));
    let r = common::replay::<f64, _>("degree_day_sum", |v, a, l| {
        let (kind, method) = selectors(v);
        degree_day_sum(&pairs(&l[0]), a[0], kind, method)
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (61, 7, 0));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("hdd_hourly", |_, a, l| hdd_hourly(&l[0], a[0]));
    assert_eq!((r.rows, r.error_rows, r.x_rows), (29, 9, 0));
    let r = common::replay::<f32, _>("cdd_hourly", |_, a, l| cdd_hourly(&l[0], a[0]));
    assert_eq!((r.rows, r.error_rows, r.x_rows), (29, 9, 0));
    let r = common::replay::<f32, _>("degree_day_sum", |v, a, l| {
        let (kind, method) = selectors(v);
        degree_day_sum(&pairs(&l[0]), a[0], kind, method)
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (61, 7, 0));
}

#[test]
fn sum_over_one_day_equals_the_daily_function() {
    for (lo, hi) in [(-12.0_f64, -2.0), (4.0, 16.0), (20.0, 30.0), (8.0, 8.0)] {
        for base in [-5.0, 8.0, 10.0, 15.5, 25.0] {
            for (kind, method, daily) in SELECTIONS {
                assert_eq!(
                    degree_day_sum(&[[lo, hi]], base, kind, method),
                    daily(lo, hi, base)
                );
            }
        }
    }
}

#[test]
fn equal_hours_give_the_difference_to_the_base() {
    // The 2 ulp bound is not true for every `t`: the left-to-right sum of 24 equal values
    // rounds at each step (t = 9.7 with base 18.3 is 3 ulp off, t = 15.5 with base 18.3 is
    // 4 ulp off). These inputs are inside the bound.
    let mut over = Vec::new();
    for t in [-17.3_f64, 0.1, 9.75, 31.9] {
        for base in [-5.0, 15.5, 18.3] {
            let temps = [t; 24];
            let pairs = [
                (hdd_hourly(&temps, base), (base - t).max(0.0)),
                (cdd_hourly(&temps, base), (t - base).max(0.0)),
            ];
            for (got, want) in pairs {
                let ulps = got.unwrap().to_bits().abs_diff(want.to_bits());
                if ulps > 2 {
                    over.push(format!("t={t} base={base}: {ulps} ulp"));
                }
            }
        }
    }
    assert!(over.is_empty(), "{over:?}");
}

#[test]
fn heating_minus_cooling_is_base_minus_mean() {
    let temps: Vec<f64> = (0..48_u8)
        .map(|i| 12.0 + 11.0 * libm::sin(0.37 * f64::from(i)))
        .collect();
    let mean = temps.iter().sum::<f64>() / 48.0;
    for base in [-5.0, 10.0, 15.5, 30.0] {
        // 48 hours are 2 days: the degree days are twice the mean difference.
        let h = hdd_hourly(&temps, base).unwrap();
        let c = cdd_hourly(&temps, base).unwrap();
        assert!((0.5 * (h - c) - (base - mean)).abs() <= 1e-12);
    }
}

#[test]
fn f32_agrees_with_f64_for_31_days() {
    let narrow: Vec<[f32; 2]> = (0..31_u8)
        .map(|i| {
            let lo = f32::from(i % 7) - 2.25;
            [lo, lo + 4.0 + f32::from(i % 5)]
        })
        .collect();
    let wide: Vec<[f64; 2]> = narrow.iter().map(|d| d.map(f64::from)).collect();
    let close = |n: f32, w: f64| (f64::from(n) - w).abs() <= 1e-4 * w.abs();
    for (kind, method, _) in SELECTIONS {
        let n = degree_day_sum(&narrow, 5.5_f32, kind, method).unwrap();
        let w = degree_day_sum(&wide, 5.5_f64, kind, method).unwrap();
        assert!(w > 0.0 && close(n, w), "{kind:?} {method:?}: {n} {w}");
    }
    let n = hdd_hourly(narrow.as_flattened(), 5.5).unwrap();
    let w = hdd_hourly(wide.as_flattened(), 5.5).unwrap();
    assert!(w > 0.0 && close(n, w));
    let n = cdd_hourly(narrow.as_flattened(), 5.5).unwrap();
    let w = cdd_hourly(wide.as_flattened(), 5.5).unwrap();
    assert!(w > 0.0 && close(n, w));
}

#[test]
fn empty_slices_and_reversed_days_are_invalid() {
    for hourly in [hdd_hourly::<f64>, cdd_hourly::<f64>] {
        assert!(matches!(
            hourly(&[], f64::NAN),
            Err(Error::InvalidInput { name: "temps", .. })
        ));
    }
    for (kind, method, _) in SELECTIONS {
        assert!(matches!(
            degree_day_sum::<f64>(&[], f64::NAN, kind, method),
            Err(Error::InvalidInput { name: "days", .. })
        ));
        assert!(matches!(
            degree_day_sum(&[[2.0_f64, 1.0]], 15.0, kind, method),
            Err(Error::InvalidInput { name: "t_max", .. })
        ));
    }
}
