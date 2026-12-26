//! The float trait of the crate: the operations that the methods need, for `f32` and `f64`.
//!
//! Design point C1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so
//! a function gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    num_core::measured::MeasuredFloat
    + Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// A quiet NaN.
    const NAN: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;
    /// The circle constant pi, rounded to the type.
    const PI: Self;

    /// The value nearest to `v`.
    fn from_f64(v: f64) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// The real cube root (libm).
    #[must_use]
    fn cbrt(self) -> Self;
    /// `self` raised to the power `p` (libm `pow`).
    #[must_use]
    fn powf(self, p: Self) -> Self;
    /// `e` raised to the power `self` (libm).
    #[must_use]
    fn exp(self) -> Self;
    /// `exp(self) - 1`, exact also for small `self` (libm).
    #[must_use]
    fn exp_m1(self) -> Self;
    /// The natural logarithm (libm).
    #[must_use]
    fn ln(self) -> Self;
    /// `ln(1 + self)`, exact also for small `self` (libm).
    #[must_use]
    fn ln_1p(self) -> Self;
    /// The sine of `self` in radians (libm).
    #[must_use]
    fn sin(self) -> Self;
    /// The cosine of `self` in radians (libm).
    #[must_use]
    fn cos(self) -> Self;
    /// The arcsine in radians, in `[-pi/2, pi/2]` (libm).
    #[must_use]
    fn asin(self) -> Self;
    /// True for NaN.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    fn is_finite(self) -> bool;
}

impl Float for f32 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;
    const TWO: Self = 2.0;
    const HALF: Self = 0.5;
    const NAN: Self = Self::NAN;
    const EPSILON: Self = Self::EPSILON;
    const MAX: Self = Self::MAX;
    const MIN_POSITIVE: Self = Self::MIN_POSITIVE;
    const MANTISSA_DIGITS: u32 = Self::MANTISSA_DIGITS;
    const PI: Self = core::f32::consts::PI;

    #[inline]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the rounding of f64 to the nearest f32 is the purpose of this function"
    )]
    fn from_f64(v: f64) -> Self {
        v as f32
    }
    #[inline]
    fn to_f64(self) -> f64 {
        f64::from(self)
    }
    #[inline]
    fn abs(self) -> Self {
        libm::fabsf(self)
    }
    #[inline]
    fn sqrt(self) -> Self {
        libm::sqrtf(self)
    }
    #[inline]
    fn cbrt(self) -> Self {
        libm::cbrtf(self)
    }
    #[inline]
    fn powf(self, p: Self) -> Self {
        libm::powf(self, p)
    }
    #[inline]
    fn exp(self) -> Self {
        libm::expf(self)
    }
    #[inline]
    fn exp_m1(self) -> Self {
        libm::expm1f(self)
    }
    #[inline]
    fn ln(self) -> Self {
        libm::logf(self)
    }
    #[inline]
    fn ln_1p(self) -> Self {
        libm::log1pf(self)
    }
    #[inline]
    fn sin(self) -> Self {
        libm::sinf(self)
    }
    #[inline]
    fn cos(self) -> Self {
        libm::cosf(self)
    }
    #[inline]
    fn asin(self) -> Self {
        libm::asinf(self)
    }
    #[inline]
    fn is_nan(self) -> bool {
        Self::is_nan(self)
    }
    #[inline]
    fn is_finite(self) -> bool {
        Self::is_finite(self)
    }
}

impl Float for f64 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;
    const TWO: Self = 2.0;
    const HALF: Self = 0.5;
    const NAN: Self = Self::NAN;
    const EPSILON: Self = Self::EPSILON;
    const MAX: Self = Self::MAX;
    const MIN_POSITIVE: Self = Self::MIN_POSITIVE;
    const MANTISSA_DIGITS: u32 = Self::MANTISSA_DIGITS;
    const PI: Self = core::f64::consts::PI;

    #[inline]
    fn from_f64(v: f64) -> Self {
        v
    }
    #[inline]
    fn to_f64(self) -> f64 {
        self
    }
    #[inline]
    fn abs(self) -> Self {
        libm::fabs(self)
    }
    #[inline]
    fn sqrt(self) -> Self {
        libm::sqrt(self)
    }
    #[inline]
    fn cbrt(self) -> Self {
        libm::cbrt(self)
    }
    #[inline]
    fn powf(self, p: Self) -> Self {
        libm::pow(self, p)
    }
    #[inline]
    fn exp(self) -> Self {
        libm::exp(self)
    }
    #[inline]
    fn exp_m1(self) -> Self {
        libm::expm1(self)
    }
    #[inline]
    fn ln(self) -> Self {
        libm::log(self)
    }
    #[inline]
    fn ln_1p(self) -> Self {
        libm::log1p(self)
    }
    #[inline]
    fn sin(self) -> Self {
        libm::sin(self)
    }
    #[inline]
    fn cos(self) -> Self {
        libm::cos(self)
    }
    #[inline]
    fn asin(self) -> Self {
        libm::asin(self)
    }
    #[inline]
    fn is_nan(self) -> bool {
        Self::is_nan(self)
    }
    #[inline]
    fn is_finite(self) -> bool {
        Self::is_finite(self)
    }
}

#[cfg(test)]
mod tests {
    use super::Float;

    #[test]
    fn libm_functions_are_used() {
        assert_eq!(Float::sqrt(4.0_f64), 2.0);
        assert_eq!(Float::sqrt(9.0_f32), 3.0);
        assert_eq!(Float::cbrt(27.0_f64), 3.0);
        assert_eq!(Float::cbrt(-8.0_f32), -2.0);
        assert_eq!(Float::powf(2.0_f64, 10.0), 1024.0);
        assert_eq!(Float::powf(4.0_f32, 0.5), 2.0);
        assert_eq!(Float::ln(1.0_f64), 0.0);
        assert_eq!(Float::exp(0.0_f32), 1.0);
        assert_eq!(Float::exp_m1(0.0_f64), 0.0);
        assert_eq!(Float::ln_1p(0.0_f32), 0.0);
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert_eq!(Float::abs(-2.5_f32), 2.5);
        assert_eq!(Float::sin(0.0_f64), 0.0);
        assert_eq!(Float::cos(0.0_f32), 1.0);
        assert!((Float::asin(1.0_f64) - <f64 as Float>::PI / 2.0).abs() <= f64::EPSILON);
        assert!((Float::asin(-1.0_f32) + <f32 as Float>::PI / 2.0).abs() <= f32::EPSILON);
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert_eq!(<f32 as Float>::from_f64(0.1), 0.1_f32);
        assert_eq!(<f64 as Float>::from_f64(0.1), 0.1_f64);
        assert_eq!(Float::to_f64(0.5_f32), 0.5);
        assert!(Float::is_nan(<f64 as Float>::NAN));
        assert!(Float::is_nan(<f32 as Float>::NAN));
        assert!(!Float::is_finite(f32::INFINITY));
        assert!(Float::is_finite(1.0_f64));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert_eq!(
            (<f64 as Float>::TWO * <f64 as Float>::HALF).to_bits(),
            1.0_f64.to_bits()
        );
        assert_eq!(
            (<f32 as Float>::ONE - <f32 as Float>::ZERO).to_bits(),
            1.0_f32.to_bits()
        );
        assert_eq!(<f32 as Float>::MAX.to_bits(), f32::MAX.to_bits());
        assert_eq!(<f64 as Float>::EPSILON.to_bits(), f64::EPSILON.to_bits());
        assert_eq!(
            <f64 as Float>::MIN_POSITIVE.to_bits(),
            f64::MIN_POSITIVE.to_bits()
        );
    }

    #[test]
    fn from_f64_f32_matches_the_hardware_rounding() {
        let mut x: u64 = 0x9e37_79b9_7f4a_7c15;
        for e in [
            0_u64, 1, 2, 800, 896, 897, 898, 920, 950, 969, 970, 971, 1000, 1023, 1150, 1151, 1152,
            1500, 2046, 2047,
        ] {
            for f in [
                0_u64,
                1,
                0x1f_ffff_ffff,
                0x2000_0000,
                0x1fff_ffff,
                0x2000_0001,
                0xf_ffff_ffff_ffff,
                0xf_ffff_e000_0000,
                1 << 51,
            ] {
                for s in [0_u64, 1] {
                    check_rounding((s << 63) | (e << 52) | f);
                }
            }
        }
        for _ in 0..200_000 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            check_rounding(x);
        }
    }

    // Integer round-ties-to-even of one f64 bit pattern. Not an f64-to-f32 cast:
    // that cast is the body of `from_f64`, which this reference is checked against.
    fn f64_bits_to_f32_bits(bits: u64) -> u32 {
        let sign = u32::try_from(bits >> 63).expect("the sign bit is 0 or 1") << 31;
        let exp = (bits >> 52) & 0x7ff;
        let frac = bits & 0x000f_ffff_ffff_ffff;
        if exp == 0 {
            // Every f64 subnormal is smaller than the smallest f32 subnormal.
            return sign;
        }
        if exp == 0x7ff {
            return f32_bits_non_finite(sign, frac);
        }
        finite_to_f32(sign, exp, frac)
    }

    fn f32_bits_non_finite(sign: u32, frac: u64) -> u32 {
        if frac == 0 {
            return sign | 0x7f80_0000;
        }
        // High 23 fraction bits, with the quiet bit set, as the hardware cast does.
        let payload = u32::try_from(frac >> 29).expect("23 fraction bits fit in u32");
        sign | 0x7f80_0000 | payload | 0x0040_0000
    }

    fn finite_to_f32(sign: u32, exp: u64, frac: u64) -> u32 {
        let unbiased = i32::try_from(exp).expect("the biased exponent fits in i32") - 1023;
        if unbiased >= 128 {
            return sign | 0x7f80_0000;
        }
        if unbiased < -150 {
            return sign;
        }
        let wide = frac | (1_u64 << 52);
        let (shift, exp_field) = if unbiased < -126 {
            let extra = -126 - unbiased;
            (
                u32::try_from(29 + extra).expect("the subnormal shift fits in u32"),
                0,
            )
        } else {
            (
                29,
                u32::try_from(unbiased + 127).expect("the f32 exponent fits in u32"),
            )
        };
        round_to_f32(sign, wide, shift, exp_field)
    }

    fn round_to_f32(sign: u32, wide: u64, shift: u32, mut exp_field: u32) -> u32 {
        let kept = wide >> shift;
        let rest = shift - 1;
        let round_bit = (wide >> rest) & 1;
        let sticky = wide & ((1_u64 << rest) - 1);
        let mut mantissa = kept;
        // Ties to even: round up above half, or at half when the kept bit is odd.
        if round_bit == 1 && (sticky != 0 || (mantissa & 1) == 1) {
            mantissa += 1;
        }
        if mantissa >= (1 << 24) {
            mantissa >>= 1;
            exp_field += 1;
        } else if exp_field == 0 && mantissa >= (1 << 23) {
            // A subnormal that rounds up to the smallest normal.
            exp_field = 1;
        }
        if exp_field >= 255 {
            return sign | 0x7f80_0000;
        }
        let frac_bits =
            u32::try_from(mantissa & 0x007f_ffff).expect("the f32 fraction fits in u32");
        sign | (exp_field << 23) | frac_bits
    }

    fn check_rounding(b: u64) {
        let v = f64::from_bits(b);
        let got = <f32 as Float>::from_f64(v);
        // IEEE 754 leaves the sign and payload of a NaN from a conversion open
        // (RISC-V and x86-64 differ), so a NaN is checked only as a NaN.
        if Float::is_nan(v) {
            assert!(Float::is_nan(got), "{b:#x}");
            return;
        }
        assert_eq!(got.to_bits(), f64_bits_to_f32_bits(b), "{b:#x}");
    }

    #[test]
    fn nan_input_gives_nan_and_negative_zero_keeps_its_sign() {
        // Only the NaN-ness is fixed: the sign and payload are not (IEEE 754).
        let nan = <f32 as Float>::from_f64(f64::from_bits(0xfff0_0000_0000_0001));
        assert!(Float::is_nan(nan));
        let quiet = <f32 as Float>::from_f64(f64::from_bits(0x7ff8_0000_0000_0000));
        assert!(Float::is_nan(quiet));
        // -0.0 keeps its sign bit through the conversion.
        assert_eq!(
            <f32 as Float>::from_f64(-0.0_f64).to_bits(),
            (-0.0_f32).to_bits()
        );
        assert_eq!(
            <f32 as Float>::from_f64(0.0_f64).to_bits(),
            0.0_f32.to_bits()
        );
    }
}
