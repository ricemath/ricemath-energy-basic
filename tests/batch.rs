//! Batch functions: each lane has the bits or the error of the scalar function.

use ricemath_energy_basic::{
    BatchError, Error, Float, air_changes_per_hour, air_changes_per_hour_batch, balance_point,
    balance_point_batch, batch_kernel, degree_day_energy, degree_day_energy_batch, ua_from_energy,
    ua_from_energy_batch,
};

const COUNTS: [usize; 6] = [0, 1, 63, 64, 65, 200];

fn bits<T: Float>(r: &Result<T, Error>) -> Result<u64, Error> {
    r.map(|v| v.to_f64().to_bits())
}

/// A lane input derived from the lane index; `bad` puts a bad value in one lane.
fn column<T: Float>(n: usize, seed: usize, bad: Option<(usize, f64)>) -> Vec<T> {
    (0..n)
        .map(|i| {
            let v = match bad {
                Some((at, x)) if at == i => x,
                _ => 1.0 + f64::from(u32::try_from((i * 7 + seed * 13) % 29).unwrap_or(0)) * 0.37,
            };
            T::from_f64(v)
        })
        .collect()
}

macro_rules! lanes_match {
    ($t:ty) => {{
        for &n in &COUNTS {
            for bad in [
                None,
                Some((n / 2, f64::NAN)),
                Some((n / 2, f64::INFINITY)),
                Some((n / 2, -1.0)),
            ] {
                let (a, b, c) = (
                    column::<$t>(n, 1, bad),
                    column::<$t>(n, 2, None),
                    column::<$t>(n, 3, None),
                );
                let mut out = vec![Ok(<$t as Float>::from_f64(0.0)); n];
                balance_point_batch(&a, &b, &c, &mut out).unwrap();
                for i in 0..n {
                    assert_eq!(bits(&out[i]), bits(&balance_point(a[i], b[i], c[i])));
                }
                degree_day_energy_batch(&a, &b, &c, &mut out).unwrap();
                for i in 0..n {
                    assert_eq!(bits(&out[i]), bits(&degree_day_energy(a[i], b[i], c[i])));
                }
                ua_from_energy_batch(&a, &b, &c, &mut out).unwrap();
                for i in 0..n {
                    assert_eq!(bits(&out[i]), bits(&ua_from_energy(a[i], b[i], c[i])));
                }
                air_changes_per_hour_batch(&a, &b, &mut out).unwrap();
                for i in 0..n {
                    assert_eq!(bits(&out[i]), bits(&air_changes_per_hour(a[i], b[i])));
                }
                if bad.is_some() && n > 0 {
                    let errs = out.iter().filter(|r| r.is_err()).count();
                    assert!(errs <= 1);
                }
            }
        }
    }};
}

#[test]
fn lanes_equal_scalar_f64() {
    lanes_match!(f64);
}

#[test]
fn lanes_equal_scalar_f32() {
    lanes_match!(f32);
}

#[test]
fn wrong_length_errors_and_writes_nothing() {
    let a = [1.0_f64; 3];
    let sentinel = Ok(-5.0_f64);
    let mut short = [sentinel; 2];
    let mut ok = [sentinel; 3];
    let two = [1.0_f64; 2];
    let e = |name, got| {
        Err(BatchError::LengthMismatch {
            name,
            expected: 3,
            got,
        })
    };
    assert_eq!(balance_point_batch(&a, &two, &a, &mut ok), e("gains", 2));
    assert_eq!(balance_point_batch(&a, &a, &two, &mut ok), e("ua", 2));
    assert_eq!(balance_point_batch(&a, &a, &a, &mut short), e("out", 2));
    assert_eq!(
        degree_day_energy_batch(&a, &two, &a, &mut ok),
        e("degree_days", 2)
    );
    assert_eq!(degree_day_energy_batch(&a, &a, &a, &mut short), e("out", 2));
    assert_eq!(
        ua_from_energy_batch(&a, &a, &two, &mut ok),
        e("efficiency", 2)
    );
    assert_eq!(
        air_changes_per_hour_batch(&a, &two, &mut ok),
        e("volume", 2)
    );
    assert_eq!(air_changes_per_hour_batch(&a, &a, &mut short), e("out", 2));
    assert_eq!(ok, [sentinel; 3]);
    assert_eq!(short, [sentinel; 2]);
    assert!(format!("{}", e("out", 2).unwrap_err()).contains("out"));
}

#[test]
fn kernel_is_scalar() {
    assert_eq!(batch_kernel(), "scalar");
}
