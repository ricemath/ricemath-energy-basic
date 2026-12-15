//! Runtime SIMD dispatch. Scalar kernels define the results.

use crate::batch::kernel::Operation;
use crate::{Error, Float};

#[cfg(target_arch = "aarch64")]
mod aarch64;
#[cfg(target_arch = "x86_64")]
mod x86_64;

#[cfg(all(test, feature = "std"))]
std::thread_local! { static FORCE_SCALAR: core::cell::Cell<bool> = const { core::cell::Cell::new(false) }; }

pub(crate) fn available() -> bool {
    #[cfg(all(test, feature = "std", not(target_arch = "aarch64")))]
    if FORCE_SCALAR.get() {
        return false;
    }
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        std::is_x86_feature_detected!("avx2")
    }
    #[cfg(target_arch = "aarch64")]
    {
        #[cfg(all(test, feature = "std"))]
        let enabled = !FORCE_SCALAR.get();
        #[cfg(not(all(test, feature = "std")))]
        let enabled = true;
        enabled
    }
    #[cfg(not(any(target_arch = "aarch64", all(feature = "std", target_arch = "x86_64"))))]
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
    #[cfg(target_arch = "aarch64")]
    if available() {
        // SAFETY: NEON is required on ARM64; the callee checks complete vector lengths.
        return unsafe { aarch64::lanes(op, a, b, c, out) };
    }
    let _ = (op, a, b, c, out);
    0
}

#[cfg(all(test, feature = "std"))]
#[path = "../../tests/batch.rs"]
mod batch_cases;

#[cfg(all(test, feature = "std"))]
mod tests {
    #[test]
    fn forced_scalar_matches_all_batch_lanes() {
        super::FORCE_SCALAR.set(true);
        assert_eq!(crate::batch_kernel(), "scalar");
        super::batch_cases::lanes_equal_scalar_f32();
        super::batch_cases::lanes_equal_scalar_f64();
        super::batch_cases::wrong_length_errors_and_writes_nothing();
        super::FORCE_SCALAR.set(false);
    }
}
