//! Runtime SIMD dispatch. Scalar kernels define the results.

use crate::batch::kernel::Operation;
use crate::{Error, Float};

#[cfg(target_arch = "x86_64")]
mod x86_64;

#[cfg(all(test, feature = "std"))]
std::thread_local! { static FORCE_SCALAR: core::cell::Cell<bool> = const { core::cell::Cell::new(false) }; }

pub(crate) fn available() -> bool {
    #[cfg(all(test, feature = "std"))]
    if FORCE_SCALAR.get() { return false; }
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    { std::is_x86_feature_detected!("avx2") }
    #[cfg(not(all(feature = "std", target_arch = "x86_64")))]
    { false }
}

pub(crate) fn lanes<T: Float>(op: Operation, a: &[T], b: &[T], c: &[T], out: &mut [Result<T, Error>]) -> usize {
    #[cfg(target_arch = "x86_64")]
    if available() {
        // SAFETY: runtime dispatch checked AVX2; the callee checks complete vector lengths.
        return unsafe { x86_64::lanes(op, a, b, c, out) };
    }
    let _ = (op, a, b, c, out);
    0
}
