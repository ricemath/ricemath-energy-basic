//! NEON arithmetic in scalar operation order. No fused operations.

use crate::batch::kernel::Operation;
use crate::{Error, Float, air_changes_per_hour, balance_point, degree_day_energy, ua_from_energy};
use core::arch::aarch64::{
    vdivq_f32, vdivq_f64, vdupq_n_f32, vdupq_n_f64, vld1q_f32, vld1q_f64, vmulq_f32, vmulq_f64,
    vst1q_f32, vst1q_f64, vsubq_f32, vsubq_f64,
};

fn finish<T: Float>(op: Operation, a: T, b: T, c: T, value: T) -> Result<T, Error> {
    let valid = a.is_finite()
        && b.is_finite()
        && c.is_finite()
        && match op {
            Operation::Balance => c > T::ZERO,
            Operation::Energy => a >= T::ZERO && b >= T::ZERO && c > T::ZERO,
            Operation::Ua => a >= T::ZERO && b > T::ZERO && c > T::ZERO,
            Operation::Ach => a >= T::ZERO && b > T::ZERO,
        };
    if valid && value.is_finite() {
        return Ok(value);
    }
    match op {
        Operation::Balance => balance_point(a, b, c),
        Operation::Energy => degree_day_energy(a, b, c),
        Operation::Ua => ua_from_energy(a, b, c),
        Operation::Ach => air_changes_per_hour(a, b),
    }
}

macro_rules! vector {
    ($name:ident, $t:ty, $n:expr, $load:ident, $store:ident, $set:ident, $mul:ident, $div:ident, $sub:ident) => {
        #[target_feature(enable = "neon")]
        unsafe fn $name(op: Operation, a: *const $t, b: *const $t, c: *const $t) -> [$t; $n] {
            // SAFETY: caller supplies at least one complete vector of initialized elements.
            let x = unsafe { $load(a) };
            // SAFETY: same vector length guarantee for the second input.
            let y = unsafe { $load(b) };
            // SAFETY: same vector length guarantee for the third input.
            let z = unsafe { $load(c) };
            let k = $set(24.0);
            let v = match op {
                Operation::Balance => $sub(x, $div(y, z)),
                Operation::Energy => $div($mul($mul(k, x), y), z),
                Operation::Ua => $div($mul(x, z), $mul(k, y)),
                Operation::Ach => $div($mul($set(3600.0), x), y),
            };
            let mut result = [0.0; $n];
            // SAFETY: result contains exactly one vector of writable elements; alignment is not required.
            unsafe { $store(result.as_mut_ptr(), v) };
            result
        }
    };
}
vector!(
    f64s,
    f64,
    2,
    vld1q_f64,
    vst1q_f64,
    vdupq_n_f64,
    vmulq_f64,
    vdivq_f64,
    vsubq_f64
);
vector!(
    f32s,
    f32,
    4,
    vld1q_f32,
    vst1q_f32,
    vdupq_n_f32,
    vmulq_f32,
    vdivq_f32,
    vsubq_f32
);

#[target_feature(enable = "neon")]
pub(super) unsafe fn lanes<T: Float>(
    op: Operation,
    a: &[T],
    b: &[T],
    c: &[T],
    out: &mut [Result<T, Error>],
) -> usize {
    let width = if T::MANTISSA_DIGITS == 53 { 2 } else { 4 };
    let n = a.len().min(b.len()).min(c.len()).min(out.len()) / width * width;
    for start in (0..n).step_by(width) {
        let (Some(a), Some(b), Some(c)) = (a.get(start..), b.get(start..), c.get(start..)) else {
            break;
        };
        let values = if T::MANTISSA_DIGITS == 53 {
            // SAFETY: full vector remains; sealed Float with 53 mantissa bits is f64.
            let v = unsafe { f64s(op, a.as_ptr().cast(), b.as_ptr().cast(), c.as_ptr().cast()) };
            let mut values = [T::ZERO; 4];
            for (dst, src) in values.iter_mut().zip(v) {
                *dst = T::from_f64(src);
            }
            values
        } else {
            // SAFETY: full vector remains; the other sealed Float type is f32.
            unsafe { f32s(op, a.as_ptr().cast(), b.as_ptr().cast(), c.as_ptr().cast()) }
                .map(|v| T::from_f64(f64::from(v)))
        };
        for ((((o, &x), &y), &z), v) in out
            .iter_mut()
            .skip(start)
            .zip(a)
            .zip(b)
            .zip(c)
            .take(width)
            .zip(values)
        {
            *o = finish(op, x, y, z, v);
        }
    }
    n
}

#[cfg(test)]
mod tests {
    use super::{Operation, lanes};

    #[test]
    fn complete_vectors_leave_tail_for_scalar() {
        let input = [1.0_f64; 5];
        let mut out = [Ok(-1.0); 5];
        // SAFETY: NEON is required on ARM64; the input slices have equal lengths.
        let done = unsafe { lanes(Operation::Energy, &input, &input, &input, &mut out) };
        assert_eq!(done, 4);
        assert_eq!(out, [Ok(24.0), Ok(24.0), Ok(24.0), Ok(24.0), Ok(-1.0)]);

        let input = [1.0_f32; 5];
        let mut out = [Ok(-1.0); 5];
        // SAFETY: NEON is required on ARM64; the input slices have equal lengths.
        let done = unsafe { lanes(Operation::Energy, &input, &input, &input, &mut out) };
        assert_eq!(done, 4);
        assert_eq!(out, [Ok(24.0), Ok(24.0), Ok(24.0), Ok(24.0), Ok(-1.0)]);
    }
}
