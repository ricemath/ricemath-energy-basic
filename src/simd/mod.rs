//! Runtime SIMD dispatch. Scalar kernels define the results.

use crate::batch::kernel::Operation;
use crate::{Error, Float};

#[cfg(target_arch = "x86_64")]
mod x86_64;

#[cfg(all(test, feature = "std"))]
std::thread_local! { static FORCE_SCALAR: core::cell::Cell<bool> = const { core::cell::Cell::new(false) }; }

pub(crate) fn available() -> bool {
    #[cfg(all(test, feature = "std"))]
    if FORCE_SCALAR.get() {
        return false;
    }
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        std::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(all(feature = "std", target_arch = "x86_64")))]
    {
        false
    }
}

pub(crate) fn lanes<T: Float>(
    op: Operation,
    a: &[T],
    b: &[T],
    c: &[T],
    out: &mut [Result<T, Error>],
) -> usize {
    #[cfg(target_arch = "x86_64")]
    if available() {
        // SAFETY: runtime dispatch checked AVX2; the callee checks complete vector lengths.
        return unsafe { x86_64::lanes(op, a, b, c, out) };
    }
    let _ = (op, a, b, c, out);
    0
}

#[cfg(all(test, feature = "std"))]
mod tests {
    #[test]
    fn forced_scalar_matches_all_batch_lanes() {
        super::FORCE_SCALAR.set(true);
        assert_eq!(crate::batch_kernel(), "scalar");
        macro_rules! check {
            ($t:ty) => {
                let a: [$t; 65] = [1.25; 65];
                let b: [$t; 65] = [2.75; 65];
                let c: [$t; 65] = [0.8; 65];
                let mut out: [Result<$t, crate::Error>; 65] = [Ok(0.0); 65];
                crate::balance_point_batch(&a, &b, &c, &mut out).unwrap();
                assert!(out.iter().all(|r| r.unwrap().to_bits()
                    == crate::balance_point(a[0], b[0], c[0]).unwrap().to_bits()));
                crate::degree_day_energy_batch(&a, &b, &c, &mut out).unwrap();
                assert!(out.iter().all(|r| {
                    r.unwrap().to_bits()
                        == crate::degree_day_energy(a[0], b[0], c[0])
                            .unwrap()
                            .to_bits()
                }));
                crate::ua_from_energy_batch(&a, &b, &c, &mut out).unwrap();
                assert!(out.iter().all(|r| r.unwrap().to_bits()
                    == crate::ua_from_energy(a[0], b[0], c[0]).unwrap().to_bits()));
                crate::air_changes_per_hour_batch(&a, &b, &mut out).unwrap();
                assert!(out.iter().all(|r| r.unwrap().to_bits()
                    == crate::air_changes_per_hour(a[0], b[0]).unwrap().to_bits()));
            };
        }
        check!(f32);
        check!(f64);
        super::FORCE_SCALAR.set(false);
    }
}
