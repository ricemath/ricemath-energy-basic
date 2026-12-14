//! Scalar lane kernels. Each lane calls the scalar function, so a lane has the bits (or the
//! error) of that function. No fused multiply-add and no reordered sum.

use crate::error::Error;
use crate::float::Float;

/// The most lanes one kernel call handles.
pub(crate) const CHUNK: usize = 64;

/// The kernel that runs: always `"scalar"` in this part.
#[must_use]
pub fn batch_kernel() -> &'static str {
    "scalar"
}

/// One chunk of a function of two inputs.
pub(crate) fn lanes2<T: Float>(
    f: fn(T, T) -> Result<T, Error>,
    a: &[T],
    b: &[T],
    out: &mut [Result<T, Error>],
) {
    for ((o, &x), &y) in out.iter_mut().zip(a).zip(b) {
        *o = f(x, y);
    }
}

/// One chunk of a function of three inputs.
pub(crate) fn lanes3<T: Float>(
    f: fn(T, T, T) -> Result<T, Error>,
    a: &[T],
    b: &[T],
    c: &[T],
    out: &mut [Result<T, Error>],
) {
    for (((o, &x), &y), &z) in out.iter_mut().zip(a).zip(b).zip(c) {
        *o = f(x, y, z);
    }
}
