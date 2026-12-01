//! Degree days of one day from its minimum and maximum temperature: the mean method and the
//! four-case method of the UK Met Office, for heating and for cooling.
//!
//! Row: seed. Spec: `spec/daily.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and the
//! `_f32` twin), functions `hdd_mean`, `cdd_mean`, `hdd_met_office` and `cdd_met_office`.
//!
//! The temperatures and the base are in one temperature unit (degrees Celsius or Fahrenheit,
//! or kelvin); the result is in degree days of that unit for the one day. Inputs are checked
//! first: `t_min`, `t_max` and `base` finite, and `t_max >= t_min`. Method (design point C7
//! of `PLAN.md`; the tolerance factors of the fixture rows were measured for this operation
//! order, `tools/oracle/mirror.py`):
//!
//! ```text
//! mean = 0.5 * t_min + 0.5 * t_max            (no overflow of t_min + t_max)
//! hdd_mean = max(base - mean, 0)      cdd_mean = max(mean - base, 0)
//! hdd_met_office:  t_max <= base:   base - mean
//!                  mean <= base:    0.5 * (base - t_min) - 0.25 * (t_max - base)
//!                  t_min < base:    0.25 * (base - t_min)
//!                  else:            0
//! cdd_met_office:  t_min >= base:   mean - base
//!                  mean >= base:    0.5 * (t_max - base) - 0.25 * (base - t_min)
//!                  t_max > base:    0.25 * (t_max - base)
//!                  else:            0
//! ```
//!
//! The four cases join without a jump. For every day `hdd - cdd = base - mean` in both
//! methods (route P).

use crate::error::{Error, Rule, check, check_day, finite};
use crate::float::Float;

/// Triangle area after validation; heating reflects the cooling profile about zero.
fn triangle<T: Float>(t_min: T, t_max: T, base: T) -> T {
    if base <= t_min {
        T::HALF * t_min + T::HALF * t_max - base
    } else if base >= t_max {
        T::ZERO
    } else {
        let height = t_max - base;
        height * height / (T::TWO * (t_max - t_min))
    }
}

/// Checks all triangle inputs before evaluating either half day.
fn triangle_inputs<T: Float>(lo: T, hi: T, next: T, base: T) -> Result<(), Error> {
    check_day(lo, hi)?;
    check("t_min_next", next, Rule::Finite)?;
    if next > hi {
        return Err(Error::InvalidInput {
            name: "t_min_next",
            reason: "must be at most t_max",
        });
    }
    check("base", base, Rule::Finite)
}

/// Heating degree days for a linear rise from `t_min` to `t_max` and linear fall.
///
/// Interior area: `(base - t_min)^2 / (2 * (t_max - t_min))`.
/// Outside the range, use the mean method. All temperatures use one unit.
///
/// # Errors
///
/// `InvalidInput` names the first nonfinite input, or `t_max` below `t_min`.
/// `NoValue` indicates arithmetic overflow.
///
/// # Examples
/// ```
/// use ricemath_energy_basic::daily::hdd_single_triangle;
/// assert_eq!(hdd_single_triangle(0.0_f64, 20.0, 10.0)?, 2.5);
/// # Ok::<(), ricemath_energy_basic::Error>(())
/// ```
pub fn hdd_single_triangle<T: Float>(t_min: T, t_max: T, base: T) -> Result<T, Error> {
    mean_of(t_min, t_max, base)?;
    finite(triangle(-t_max, -t_min, -base), "overflow")
}

/// Cooling degree days for the linear profile of [`hdd_single_triangle`].
///
/// Interior area: `(t_max - base)^2 / (2 * (t_max - t_min))`.
///
/// # Errors
/// As [`hdd_single_triangle`].
///
/// # Examples
/// ```
/// use ricemath_energy_basic::daily::cdd_single_triangle;
/// assert_eq!(cdd_single_triangle(0.0_f64, 20.0, 10.0)?, 2.5);
/// # Ok::<(), ricemath_energy_basic::Error>(())
/// ```
pub fn cdd_single_triangle<T: Float>(t_min: T, t_max: T, base: T) -> Result<T, Error> {
    mean_of(t_min, t_max, base)?;
    finite(triangle(t_min, t_max, base), "overflow")
}

/// Heating degree days averaged over two linear half days with a shared maximum.
///
/// The minima are `t_min` and `t_min_next`; both must be at most `t_max`.
///
/// # Errors
/// As [`hdd_single_triangle`], also `InvalidInput` for nonfinite `t_min_next` or
/// `t_min_next > t_max`, checked before `base`.
///
/// # Examples
/// ```
/// use ricemath_energy_basic::daily::hdd_double_triangle;
/// assert_eq!(hdd_double_triangle(0.0_f64, 20.0, 0.0, 10.0)?, 2.5);
/// # Ok::<(), ricemath_energy_basic::Error>(())
/// ```
pub fn hdd_double_triangle<T: Float>(
    t_min: T,
    t_max: T,
    t_min_next: T,
    base: T,
) -> Result<T, Error> {
    triangle_inputs(t_min, t_max, t_min_next, base)?;
    finite(
        T::HALF * triangle(-t_max, -t_min, -base) + T::HALF * triangle(-t_max, -t_min_next, -base),
        "overflow",
    )
}

/// Cooling degree days for the two half days of [`hdd_double_triangle`].
///
/// # Errors
/// As [`hdd_double_triangle`].
///
/// # Examples
/// ```
/// use ricemath_energy_basic::daily::cdd_double_triangle;
/// assert_eq!(cdd_double_triangle(0.0_f64, 20.0, 0.0, 10.0)?, 2.5);
/// # Ok::<(), ricemath_energy_basic::Error>(())
/// ```
pub fn cdd_double_triangle<T: Float>(
    t_min: T,
    t_max: T,
    t_min_next: T,
    base: T,
) -> Result<T, Error> {
    triangle_inputs(t_min, t_max, t_min_next, base)?;
    finite(
        T::HALF * triangle(t_min, t_max, base) + T::HALF * triangle(t_min_next, t_max, base),
        "overflow",
    )
}

/// Checks the inputs and gives the daily mean.
fn mean_of<T: Float>(t_min: T, t_max: T, base: T) -> Result<T, Error> {
    check_day(t_min, t_max)?;
    check("base", base, Rule::Finite)?;
    Ok(T::HALF * t_min + T::HALF * t_max)
}

/// `v` when it is greater than 0, else 0.
fn positive_part<T: Float>(v: T) -> T {
    if v > T::ZERO { v } else { T::ZERO }
}

/// The heating degree days of one day by the mean method, `max(base - (t_min + t_max) / 2, 0)`.
///
/// `t_min` and `t_max` are the minimum and the maximum temperature of the day and `base` the
/// base temperature, all finite, with `t_max >= t_min`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"t_min"`, `"t_max"` or `"base"` for an input that is not finite,
/// and `"t_max"` when `t_max < t_min`; [`Error::NoValue`] when the result overflows.
///
/// # Example
///
/// ```
/// use ricemath_energy_basic::daily::hdd_mean;
/// // Mean 10 degrees against a base of 18: 8 degree days.
/// assert_eq!(hdd_mean(4.0_f64, 16.0, 18.0).unwrap(), 8.0);
/// assert_eq!(hdd_mean(20.0_f64, 30.0, 18.0).unwrap(), 0.0);
/// ```
pub fn hdd_mean<T: Float>(t_min: T, t_max: T, base: T) -> Result<T, Error> {
    let mean = mean_of(t_min, t_max, base)?;
    finite(positive_part(base - mean), "overflow")
}

/// The cooling degree days of one day by the mean method, `max((t_min + t_max) / 2 - base, 0)`.
///
/// The inputs are those of [`hdd_mean`].
///
/// # Errors
///
/// As [`hdd_mean`].
///
/// # Example
///
/// ```
/// use ricemath_energy_basic::daily::cdd_mean;
/// assert_eq!(cdd_mean(20.0_f64, 30.0, 18.0).unwrap(), 7.0);
/// ```
pub fn cdd_mean<T: Float>(t_min: T, t_max: T, base: T) -> Result<T, Error> {
    let mean = mean_of(t_min, t_max, base)?;
    finite(positive_part(mean - base), "overflow")
}

/// The heating degree days of one day by the four-case method of the UK Met Office.
///
/// With `mean = (t_min + t_max) / 2`: `base - mean` when `t_max <= base`;
/// `(base - t_min) / 2 - (t_max - base) / 4` when `mean <= base < t_max`;
/// `(base - t_min) / 4` when `t_min < base < mean`; 0 when `t_min >= base`. The inputs are
/// those of [`hdd_mean`].
///
/// # Errors
///
/// As [`hdd_mean`].
///
/// # Example
///
/// ```
/// use ricemath_energy_basic::daily::hdd_met_office;
/// // t_max = 20 is above the base 15.5, the mean 12.5 is below it:
/// // (15.5 - 5) / 2 - (20 - 15.5) / 4 = 5.25 - 1.125 = 4.125.
/// assert_eq!(hdd_met_office(5.0_f64, 20.0, 15.5).unwrap(), 4.125);
/// ```
pub fn hdd_met_office<T: Float>(t_min: T, t_max: T, base: T) -> Result<T, Error> {
    let mean = mean_of(t_min, t_max, base)?;
    let quarter = T::from_f64(0.25);
    let dd = if t_max <= base {
        base - mean
    } else if mean <= base {
        T::HALF * (base - t_min) - quarter * (t_max - base)
    } else if t_min < base {
        quarter * (base - t_min)
    } else {
        T::ZERO
    };
    finite(dd, "overflow")
}

/// The cooling degree days of one day by the four-case method of the UK Met Office.
///
/// With `mean = (t_min + t_max) / 2`: `mean - base` when `t_min >= base`;
/// `(t_max - base) / 2 - (base - t_min) / 4` when `t_min < base <= mean`;
/// `(t_max - base) / 4` when `mean < base < t_max`; 0 when `t_max <= base`. The inputs are
/// those of [`hdd_mean`].
///
/// # Errors
///
/// As [`hdd_mean`].
///
/// # Example
///
/// ```
/// use ricemath_energy_basic::daily::cdd_met_office;
/// // The mean 16 is below the base 18, t_max = 26 is above it: (26 - 18) / 4 = 2.
/// assert_eq!(cdd_met_office(6.0_f64, 26.0, 18.0).unwrap(), 2.0);
/// ```
pub fn cdd_met_office<T: Float>(t_min: T, t_max: T, base: T) -> Result<T, Error> {
    let mean = mean_of(t_min, t_max, base)?;
    let quarter = T::from_f64(0.25);
    let dd = if t_min >= base {
        mean - base
    } else if mean >= base {
        T::HALF * (t_max - base) - quarter * (base - t_min)
    } else if t_max > base {
        quarter * (t_max - base)
    } else {
        T::ZERO
    };
    finite(dd, "overflow")
}

#[cfg(test)]
mod tests {
    use super::{cdd_mean, cdd_met_office, hdd_mean, hdd_met_office};
    use crate::error::Error;

    #[test]
    fn cases_of_the_met_office_method() {
        // All below the base, base inside the upper half, base inside the lower half, all above.
        assert_eq!(hdd_met_office(0.0_f64, 10.0, 15.5).unwrap(), 10.5);
        assert_eq!(hdd_met_office(10.0_f64, 18.0, 15.5).unwrap(), 2.125);
        assert_eq!(hdd_met_office(14.0_f64, 30.0, 15.5).unwrap(), 0.375);
        assert_eq!(hdd_met_office(16.0_f64, 20.0, 15.5).unwrap(), 0.0);
        assert_eq!(cdd_met_office(20.0_f64, 30.0, 18.0).unwrap(), 7.0);
        assert_eq!(cdd_met_office(10.0_f32, 18.0, 18.0).unwrap(), 0.0);
    }

    #[test]
    fn heating_minus_cooling_is_base_minus_mean() {
        for (lo, hi) in [(-5.0_f64, 3.0), (10.0, 22.0), (14.0, 30.0), (19.0, 25.0)] {
            let b = 18.0;
            let m = 0.5 * lo + 0.5 * hi;
            let d1 = hdd_mean(lo, hi, b).unwrap() - cdd_mean(lo, hi, b).unwrap();
            let d2 = hdd_met_office(lo, hi, b).unwrap() - cdd_met_office(lo, hi, b).unwrap();
            assert!((d1 - (b - m)).abs() < 1e-12);
            assert!((d2 - (b - m)).abs() < 1e-12);
        }
    }

    #[test]
    fn errors() {
        assert!(matches!(
            hdd_mean(5.0_f64, 4.0, 18.0),
            Err(Error::InvalidInput { name: "t_max", .. })
        ));
        assert!(matches!(
            cdd_met_office(1.0_f32, 2.0, f32::NAN),
            Err(Error::InvalidInput { name: "base", .. })
        ));
        assert!(matches!(
            hdd_met_office(-3e38_f32, -3e38, 3e38),
            Err(Error::NoValue { .. })
        ));
    }
}
