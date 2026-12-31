//! Degree days of one day from its minimum and maximum temperature: the mean method and the
//! four-case method of the UK Met Office, plus single and double triangles for heating and cooling.
//! The specification is in `spec/triangle.yaml` and the tests are in `tests/triangle.rs`.
//!
//! The specification is in `spec/daily.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and the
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
/// Interior: `(base - t_min)^2 / (2 * (t_max - t_min))`; outside: mean method. Use one temperature unit.
/// # Usage
/// Use daily minimum and maximum temperatures and a heating base in the same unit.
/// # Errors
/// `InvalidInput` names the first nonfinite input, or `t_max` below `t_min`.
/// `NoValue` indicates arithmetic overflow.
/// # Examples
/// ```
/// assert_eq!(ricemath_energy_basic::daily::hdd_single_triangle(0.0_f64, 20.0, 10.0).unwrap(), 2.5);
/// ```
/// # See also
/// [`cdd_single_triangle`] for cooling; [`hdd_double_triangle`] for unequal half days.
///
/// # References
///
/// - Method: `docs/methods/daily.md#hdd_single_triangle`.
/// - Kind: derived; no outside source is named.
pub fn hdd_single_triangle<T: Float>(t_min: T, t_max: T, base: T) -> Result<T, Error> {
    mean_of(t_min, t_max, base)?;
    finite(triangle(-t_max, -t_min, -base), "overflow")
}

/// Cooling degree days for the linear profile of [`hdd_single_triangle`].
/// # Usage
/// Use daily minimum and maximum temperatures and a cooling base in the same unit.
/// # Errors
/// As [`hdd_single_triangle`].
/// # Examples
/// ```
/// assert_eq!(ricemath_energy_basic::daily::cdd_single_triangle(0.0_f64, 20.0, 10.0).unwrap(), 2.5);
/// ```
/// # See also
/// [`hdd_single_triangle`] for heating; [`cdd_double_triangle`] for unequal half days.
///
/// # References
///
/// - Method: `docs/methods/daily.md#cdd_single_triangle`.
/// - Kind: derived; no outside source is named.
pub fn cdd_single_triangle<T: Float>(t_min: T, t_max: T, base: T) -> Result<T, Error> {
    mean_of(t_min, t_max, base)?;
    finite(triangle(t_min, t_max, base), "overflow")
}

/// Heating degree days averaged over two linear half days with a shared maximum.
/// The minima are `t_min` and `t_min_next`; both must be at most `t_max`.
/// # Usage
/// Supply both half-day minima, their shared maximum, and the heating base in one unit.
/// # Errors
/// As [`hdd_single_triangle`], also `InvalidInput` for nonfinite `t_min_next` or
/// `t_min_next > t_max`, checked before `base`.
/// # Examples
/// ```
/// assert_eq!(ricemath_energy_basic::daily::hdd_double_triangle(0.0_f64, 20.0, 0.0, 10.0).unwrap(), 2.5);
/// ```
/// # See also
/// [`cdd_double_triangle`] for cooling; [`hdd_single_triangle`] for equal half days.
///
/// # References
///
/// - Method: `docs/methods/daily.md#hdd_double_triangle`.
/// - Kind: derived; no outside source is named.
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
/// # Usage
/// Supply both half-day minima, their shared maximum, and the cooling base in one unit.
/// # Errors
/// As [`hdd_double_triangle`].
/// # Examples
/// ```
/// assert_eq!(ricemath_energy_basic::daily::cdd_double_triangle(0.0_f64, 20.0, 0.0, 10.0).unwrap(), 2.5);
/// ```
/// # See also
/// [`hdd_double_triangle`] for heating; [`cdd_single_triangle`] for equal half days.
///
/// # References
///
/// - Method: `docs/methods/daily.md#cdd_double_triangle`.
/// - Kind: derived; no outside source is named.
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

/// Tells you how many heating degree days one day gives, when you know the lowest and the highest
/// temperature of the day. It is the simplest way to count them. Use it when the day does not cross
/// the base temperature.
///
/// The heating degree days of one day by the mean method, `max(base - (t_min + t_max) / 2, 0)`.
///
/// # Usage
///
/// Use it for the simplest daily estimate; when the temperature crosses the base within the
/// day, [`hdd_met_office`] or [`hdd_single_sine`](crate::hdd_single_sine) count the part below.
/// `t_min`, `t_max`: minimum and maximum of the day, finite, `t_max >= t_min`.
/// `base`: finite. All three in one unit; the result is in degree days of that unit.
/// In `f32`, very large values can overflow ([`Error::NoValue`]).
/// Common mistakes: swapping `t_min` and `t_max`, or a base in Celsius with data in Fahrenheit.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"t_min"`, `"t_max"` or `"base"` for an input that is not finite,
/// and `"t_max"` when `t_max < t_min`; [`Error::NoValue`] when the result overflows.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::hdd_mean;
/// fn main() -> Result<(), ricemath_energy_basic::Error> {
///     // Mean 10 degrees against a base of 18: 8 degree days.
///     assert_eq!(hdd_mean(4.0_f64, 16.0, 18.0)?, 8.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`cdd_mean`]: the cooling side of the same method.
/// - [`hdd_met_office`]: four cases that count a day crossing the base.
/// - [`hdd_single_sine`](crate::hdd_single_sine): a sine curve through the day.
/// - [`hdd_hourly`](crate::hdd_hourly): from hourly temperatures.
/// - Background reading: [Degree day](https://en.wikipedia.org/wiki/Degree_day), [Arithmetic mean](https://en.wikipedia.org/wiki/Arithmetic_mean).
///
/// # References
///
/// - Method: `docs/methods/daily.md#hdd_mean`.
/// - Kind: definition; no outside source is named.
pub fn hdd_mean<T: Float>(t_min: T, t_max: T, base: T) -> Result<T, Error> {
    let mean = mean_of(t_min, t_max, base)?;
    finite(positive_part(base - mean), "overflow")
}

/// Tells you how many cooling degree days one day gives, when you know the lowest and the highest
/// temperature of the day. It is the simplest way to count them. Use it when the day does not cross
/// the base temperature.
///
/// The cooling degree days of one day by the mean method, `max((t_min + t_max) / 2 - base, 0)`.
///
/// # Usage
///
/// Use it for the simplest cooling estimate; [`cdd_met_office`] counts a day that crosses the base.
/// `t_min`, `t_max`: minimum and maximum of the day, finite, `t_max >= t_min`.
/// `base`: finite. All three in one unit; the result is in degree days of that unit.
/// In `f32`, very large values can overflow ([`Error::NoValue`]).
/// Common mistakes: swapping `t_min` and `t_max`, or reusing the heating base for cooling.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"t_min"`, `"t_max"` or `"base"` for an input that is not finite,
/// and `"t_max"` when `t_max < t_min`; [`Error::NoValue`] when the result overflows.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::cdd_mean;
/// fn main() -> Result<(), ricemath_energy_basic::Error> {
///     // Mean 25 degrees against a base of 18: 7 degree days.
///     assert_eq!(cdd_mean(20.0_f64, 30.0, 18.0)?, 7.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`hdd_mean`]: the heating side of the same method.
/// - [`cdd_met_office`]: four cases that count a day crossing the base.
/// - [`cdd_single_sine`](crate::cdd_single_sine): a sine curve through the day.
/// - [`cdd_hourly`](crate::cdd_hourly): from hourly temperatures.
/// - Background reading: [Degree day](https://en.wikipedia.org/wiki/Degree_day), [Arithmetic mean](https://en.wikipedia.org/wiki/Arithmetic_mean).
///
/// # References
///
/// - Method: `docs/methods/daily.md#cdd_mean`.
/// - Kind: definition; no outside source is named.
pub fn cdd_mean<T: Float>(t_min: T, t_max: T, base: T) -> Result<T, Error> {
    let mean = mean_of(t_min, t_max, base)?;
    finite(positive_part(mean - base), "overflow")
}

/// Tells you how many heating degree days one day gives, also when the temperature crosses the base
/// during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
///
/// The heating degree days of one day by the four-case method of the UK Met Office.
///
/// With `mean = (t_min + t_max) / 2`: `base - mean` when `t_max <= base`;
/// `(base - t_min) / 2 - (t_max - base) / 4` when `mean <= base < t_max`;
/// `(base - t_min) / 4` when `t_min < base < mean`; 0 when `t_min >= base`.
///
/// # Usage
///
/// Use it for the Met Office rule from a daily minimum and maximum; [`hdd_mean`] is simpler.
/// `t_min`, `t_max`: finite, `t_max >= t_min`. `base`: finite.
/// All three in one unit; the result is in degree days of that unit.
/// In `f32`, very large values can overflow ([`Error::NoValue`]).
/// Common mistakes: swapping `t_min` and `t_max`, or mixing Celsius and Fahrenheit.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"t_min"`, `"t_max"` or `"base"` for an input that is not finite,
/// and `"t_max"` when `t_max < t_min`; [`Error::NoValue`] when the result overflows.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::hdd_met_office;
/// fn main() -> Result<(), ricemath_energy_basic::Error> {
///     // (15.5 - 5) / 2 - (20 - 15.5) / 4 = 4.125.
///     assert_eq!(hdd_met_office(5.0_f64, 20.0, 15.5)?, 4.125);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`cdd_met_office`]: the cooling side of the same method.
/// - [`hdd_mean`]: uses only the daily mean.
/// - [`hdd_single_sine`](crate::hdd_single_sine): a sine curve through the day.
/// - [`hdd_double_sine`](crate::hdd_double_sine): also uses the next day's minimum.
/// - Background reading: [Degree day](https://en.wikipedia.org/wiki/Degree_day), [Met Office](https://en.wikipedia.org/wiki/Met_Office).
///
/// # References
///
/// - Method: `docs/methods/daily.md#hdd_met_office`.
/// - Kind: algorithm; no outside source is named.
/// - Open gap: no source was read for this method.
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

/// Tells you how many cooling degree days one day gives, also when the temperature crosses the base
/// during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
///
/// The cooling degree days of one day by the four-case method of the UK Met Office.
///
/// With `mean = (t_min + t_max) / 2`: `mean - base` when `t_min >= base`;
/// `(t_max - base) / 2 - (base - t_min) / 4` when `t_min < base <= mean`;
/// `(t_max - base) / 4` when `mean < base < t_max`; 0 when `t_max <= base`.
///
/// # Usage
///
/// Use it for the Met Office cooling rule from a daily minimum and maximum; [`cdd_mean`] is simpler.
/// `t_min`, `t_max`: finite, `t_max >= t_min`. `base`: finite.
/// All three in one unit; the result is in degree days of that unit.
/// In `f32`, very large values can overflow ([`Error::NoValue`]).
/// Common mistakes: swapping `t_min` and `t_max`, or mixing Celsius and Fahrenheit.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"t_min"`, `"t_max"` or `"base"` for an input that is not finite,
/// and `"t_max"` when `t_max < t_min`; [`Error::NoValue`] when the result overflows.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::cdd_met_office;
/// fn main() -> Result<(), ricemath_energy_basic::Error> {
///     // The mean 16 is below the base 18, t_max = 26 is above it: (26 - 18) / 4 = 2.
///     assert_eq!(cdd_met_office(6.0_f64, 26.0, 18.0)?, 2.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`hdd_met_office`]: the heating side of the same method.
/// - [`cdd_mean`]: uses only the daily mean.
/// - [`cdd_single_sine`](crate::cdd_single_sine): a sine curve through the day.
/// - [`cdd_double_sine`](crate::cdd_double_sine): also uses the next day's minimum.
/// - Background reading: [Degree day](https://en.wikipedia.org/wiki/Degree_day), [Met Office](https://en.wikipedia.org/wiki/Met_Office).
///
/// # References
///
/// - Method: `docs/methods/daily.md#cdd_met_office`.
/// - Kind: algorithm; no outside source is named.
/// - Open gap: no source was read for this method.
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

#[rustfmt::skip]
#[path = "generated/daily.rs"]
mod forms;
pub use forms::*;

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

mod uncertainty;
pub use uncertainty::{
    cdd_double_triangle_propagate, cdd_double_triangle_u, cdd_mean_propagate, cdd_mean_u,
    cdd_met_office_propagate, cdd_met_office_u, cdd_single_triangle_propagate,
    cdd_single_triangle_u, hdd_double_triangle_propagate, hdd_double_triangle_u,
    hdd_mean_propagate, hdd_mean_u, hdd_met_office_propagate, hdd_met_office_u,
    hdd_single_triangle_propagate, hdd_single_triangle_u,
};
