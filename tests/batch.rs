//! Batch functions: each lane has the bits or the error of the scalar function.

use ricemath_energy_basic::{
    BatchError, Error, Float, air_changes_per_hour, air_changes_per_hour_batch, balance_point,
    balance_point_batch, batch_kernel, degree_day_energy, degree_day_energy_batch, ua_from_energy,
    ua_from_energy_batch,
};

const COUNTS: [usize; 14] = [0, 1, 2, 3, 4, 5, 7, 8, 9, 63, 64, 65, 67, 200];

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

fn chk<T: Float>(out: &[Result<T, Error>], scalar: impl Fn(usize) -> Result<T, Error>) {
    for (i, r) in out.iter().enumerate() {
        assert_eq!(bits(r), bits(&scalar(i)));
    }
}

macro_rules! lanes_match {
    ($t:ty) => {{
        for &n in &COUNTS {
            for bad_column in 0..3 {
                for bad in [
                    None,
                    Some((n / 2, f64::NAN)),
                    Some((n / 2, f64::INFINITY)),
                    Some((n / 2, -1.0)),
                    Some((n / 2, 0.0)),
                    Some((n / 2, -0.0)),
                    Some((n / 2, <$t>::MAX.into())),
                    Some((n / 2, <$t>::MIN_POSITIVE.into())),
                    Some((n / 2, <$t>::from_bits(1).into())),
                ] {
                    let (a, b, c) = (
                        column::<$t>(n, 1, if bad_column == 0 { bad } else { None }),
                        column::<$t>(n, 2, if bad_column == 1 { bad } else { None }),
                        column::<$t>(n, 3, if bad_column == 2 { bad } else { None }),
                    );
                    let mut out = vec![Ok(<$t as Float>::from_f64(0.0)); n];
                    balance_point_batch(&a, &b, &c, &mut out).unwrap();
                    chk(&out, |i| balance_point(a[i], b[i], c[i]));
                    degree_day_energy_batch(&a, &b, &c, &mut out).unwrap();
                    chk(&out, |i| degree_day_energy(a[i], b[i], c[i]));
                    ua_from_energy_batch(&a, &b, &c, &mut out).unwrap();
                    chk(&out, |i| ua_from_energy(a[i], b[i], c[i]));
                    air_changes_per_hour_batch(&a, &b, &mut out).unwrap();
                    chk(&out, |i| air_changes_per_hour(a[i], b[i]));
                }
            }
        }
    }};
}

#[test]
pub(crate) fn lanes_equal_scalar_f64() {
    lanes_match!(f64);
}

#[test]
pub(crate) fn lanes_equal_scalar_f32() {
    lanes_match!(f32);
}

#[test]
pub(crate) fn wrong_length_errors_and_writes_nothing() {
    let a = [1.0_f64; 3];
    let sentinel = Ok(-5.0_f64);
    let (mut s, mut o) = ([sentinel; 2], [sentinel; 3]);
    let t = [1.0_f64; 2];
    let e = |name, got| {
        Err(BatchError::LengthMismatch {
            name,
            expected: 3,
            got,
        })
    };
    assert_eq!(balance_point_batch(&a, &t, &a, &mut o), e("gains", 2));
    assert_eq!(balance_point_batch(&a, &a, &t, &mut o), e("ua", 2));
    assert_eq!(balance_point_batch(&a, &a, &a, &mut s), e("out", 2));
    assert_eq!(
        degree_day_energy_batch(&a, &t, &a, &mut o),
        e("degree_days", 2)
    );
    assert_eq!(degree_day_energy_batch(&a, &a, &a, &mut s), e("out", 2));
    assert_eq!(ua_from_energy_batch(&a, &a, &t, &mut o), e("efficiency", 2));
    assert_eq!(air_changes_per_hour_batch(&a, &t, &mut o), e("volume", 2));
    assert_eq!(air_changes_per_hour_batch(&a, &a, &mut s), e("out", 2));
    assert_eq!((o, s), ([sentinel; 3], [sentinel; 2]));
    assert!(e("out", 2).unwrap_err().to_string().contains("out"));
}

#[test]
fn dispatch_matches_processor_and_feature() {
    let expected = if cfg!(all(feature = "simd", target_arch = "aarch64")) {
        "neon"
    } else {
        "scalar"
    };
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    let expected = if std::is_x86_feature_detected!("avx2") {
        "avx2"
    } else {
        expected
    };

    assert_eq!(batch_kernel(), expected);
}
