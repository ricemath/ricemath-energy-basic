//! Scalar lane kernels. Each lane calls the scalar function, so a lane has the bits (or the
//! error) of that function. No fused multiply-add and no reordered sum.

use crate::error::Error;
use crate::float::Float;

pub(crate) const CHUNK: usize = 64;

/// Tells you which kernel the batch functions run.
///
/// Returns the name of the kernel that the batch functions run.
///
/// # Usage
///
/// Use it to log or test which kernel runs. With SIMD enabled it is `"neon"` on ARM64,
/// or `"avx2"` when AVX2 is available.
///
/// # Examples
///
/// ```
/// assert!(["scalar", "avx2", "neon"].contains(&ricemath_energy_basic::batch_kernel()));
/// ```
///
/// # See also
///
/// - [`balance_point_batch`](crate::balance_point_batch): a batch function.
/// - Background reading: [Single instruction, multiple data](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data).
///
/// # References
///
/// - Method: `docs/methods/batch.md#batch_kernel`.
/// - Kind: definition; no outside source is named.
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    if crate::simd::available() {
        return if cfg!(target_arch = "aarch64") {
            "neon"
        } else {
            "avx2"
        };
    }
    "scalar"
}

#[derive(Clone, Copy)]
pub(crate) enum Operation {
    Balance,
    Energy,
    Ua,
    Ach,
}

pub(crate) fn lanes2<T: Float>(
    op: Operation,
    f: fn(T, T) -> Result<T, Error>,
    a: &[T],
    b: &[T],
    out: &mut [Result<T, Error>],
) {
    #[cfg(feature = "simd")]
    let n = crate::simd::lanes(op, a, b, b, out);
    #[cfg(not(feature = "simd"))]
    let n = {
        let _ = op;
        0
    };
    for ((o, &x), &y) in out.iter_mut().zip(a).zip(b).skip(n) {
        *o = f(x, y);
    }
}

pub(crate) fn lanes3<T: Float>(
    op: Operation,
    f: fn(T, T, T) -> Result<T, Error>,
    a: &[T],
    b: &[T],
    c: &[T],
    out: &mut [Result<T, Error>],
) {
    #[cfg(feature = "simd")]
    let n = crate::simd::lanes(op, a, b, c, out);
    #[cfg(not(feature = "simd"))]
    let n = {
        let _ = op;
        0
    };
    for (((o, &x), &y), &z) in out.iter_mut().zip(a).zip(b).zip(c).skip(n) {
        *o = f(x, y, z);
    }
}
