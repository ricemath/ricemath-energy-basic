//! Degree days of one day by the single sine and the double sine methods, for heating and
//! for cooling.
//!
//! The specification is in `spec/sine.yaml` and the tests are in `tests/sine.rs`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn hdd_single_sine<T: Float>(t_min: T, t_max: T, base: T) -> Result<T, Error>
//! pub fn cdd_single_sine<T: Float>(t_min: T, t_max: T, base: T) -> Result<T, Error>
//! pub fn hdd_double_sine<T: Float>(t_min: T, t_max: T, t_min_next: T, base: T) -> Result<T, Error>
//! pub fn cdd_double_sine<T: Float>(t_min: T, t_max: T, t_min_next: T, base: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, functions `hdd_single_sine`, `cdd_single_sine`, `hdd_double_sine`, `cdd_double_sine`.
//! Inputs are checked first, in the order of the arguments, with
//! `crate::error::check(name, v, Rule::Finite | Rule::Positive | Rule::NonNegative)` (and
//! `crate::error::check_day(t_min, t_max)` for a day); a result that is not finite is
//! `Error::NoValue` through `crate::error::finite(v, reason)`. `c(x)` below is
//! `T::from_f64(x)`; `exp`, `exp_m1`, `ln`, `ln_1p`, `sqrt`, `asin`, `pow` (`powf`) and
//! `abs` are the `Float` methods (libm). Keep the operation order: the tolerance factors of
//! the fixture rows were measured for it (`tools/oracle/mirror.py`).
//!
//! The temperature of the day is `mean + amp sin(theta)` over one period; the degree days are
//! the mean over the period of the part below (heating) or above (cooling) the base. The
//! double sine method takes the mean of two single sine values: the day from `t_min` to
//! `t_max`, and the day from `t_min_next` (the minimum of the next day) to `t_max`.
//! Inputs: `t_min`, `t_max` finite with `t_max >= t_min` (`check_day`); for the double sine
//! then `t_min_next` finite (`Rule::Finite`) and `t_min_next <= t_max`, else
//! `InvalidInput { name: "t_min_next", reason: "must be at most t_max" }`; then `base` finite.
//!
//! Method:
//!
//! ```text
//! mean = c(0.5) * t_min + c(0.5) * t_max;  amp = c(0.5) * t_max - c(0.5) * t_min
//! hdd: base >= t_max: base - mean;  base <= t_min: 0;  else
//!      s = (base - mean) / amp;  th = asin(s);  cs = sqrt((1 - s) * (1 + s))
//!      hdd = ((base - mean) * (half_pi + th) + amp * cs) / pi
//! cdd: base <= t_min: mean - base;  base >= t_max: 0;  else (s, th, cs as above)
//!      cdd = ((mean - base) * (half_pi - th) + amp * cs) / pi
//! pi = T::PI, half_pi = T::PI * T::HALF
//! double: c(0.5) * single(t_min, t_max, base) + c(0.5) * single(t_min_next, t_max, base)
//! ```
//!
//! `sqrt((1 - s) * (1 + s))` is `cos(asin(s))` without the cancellation of `sqrt(1 - s * s)`
//! when the base is near `t_min` or `t_max` (a hard case of the fixtures). Property: for every
//! day `hdd - cdd = base - mean` (single sine).

use crate::error::{Error, Rule, check, check_day, finite};
use crate::float::Float;

/// Heating single sine after input checks, in the specified operation order.
fn heating<T: Float>(t_min: T, t_max: T, base: T) -> T {
    let mean = T::HALF * t_min + T::HALF * t_max;
    let amp = T::HALF * t_max - T::HALF * t_min;
    if base >= t_max {
        base - mean
    } else if base <= t_min {
        T::ZERO
    } else {
        let s = (base - mean) / amp;
        let th = s.asin();
        let cs = ((T::ONE - s) * (T::ONE + s)).sqrt();
        let half_pi = T::PI * T::HALF;
        ((base - mean) * (half_pi + th) + amp * cs) / T::PI
    }
}

/// Cooling single sine after input checks, in the specified operation order.
fn cooling<T: Float>(t_min: T, t_max: T, base: T) -> T {
    let mean = T::HALF * t_min + T::HALF * t_max;
    let amp = T::HALF * t_max - T::HALF * t_min;
    if base <= t_min {
        mean - base
    } else if base >= t_max {
        T::ZERO
    } else {
        let s = (base - mean) / amp;
        let th = s.asin();
        let cs = ((T::ONE - s) * (T::ONE + s)).sqrt();
        let half_pi = T::PI * T::HALF;
        ((mean - base) * (half_pi - th) + amp * cs) / T::PI
    }
}

/// Checks double sine inputs in argument order before either single sine is computed.
fn check_double<T: Float>(t_min: T, t_max: T, t_min_next: T, base: T) -> Result<(), Error> {
    check_day(t_min, t_max)?;
    check("t_min_next", t_min_next, Rule::Finite)?;
    if t_min_next > t_max {
        return Err(Error::InvalidInput {
            name: "t_min_next",
            reason: "must be at most t_max",
        });
    }
    check("base", base, Rule::Finite)
}

/// Tells you how many heating degree days one day gives, when you assume that the temperature moves
/// up and down like a smooth wave. Use it when you have only the lowest and the highest temperature
/// of the day, and you want a better value than the mean method.
///
/// Heating degree days: the period mean of `max(base - (mean + amp sin(theta)), 0)`.
///
/// # Usage
///
/// Use daily extrema to estimate heating degree days with a sinusoidal day;
/// use [`hdd_double_sine`] when the next day's minimum is available.
/// `t_min`, `t_max` and `base` must be finite, with `t_max >= t_min`, all in one
/// temperature unit (for example degrees Celsius). The result is degree days
/// in that unit. Equal extrema are valid; bases at or below `t_min` give zero.
/// Do not reverse the extrema or expect this daily estimate to use hourly data.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first nonfinite input, or `"t_max"` when below
/// `t_min`. [`Error::NoValue`] means the calculation has no finite result.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::hdd_single_sine;
/// assert_eq!(hdd_single_sine(4.0_f64, 16.0, 18.0).unwrap(), 8.0);
/// ```
///
/// # See also
///
/// [`cdd_single_sine`] counts cooling; [`hdd_double_sine`] uses the next minimum;
/// [`crate::degree_day_sum`] sums multiple days.
/// - Background reading: [Degree day](https://en.wikipedia.org/wiki/Degree_day), [Sine wave](https://en.wikipedia.org/wiki/Sine_wave).
///
/// # References
///
/// - Method: `docs/methods/sine.md#hdd_single_sine`.
/// - Baskerville, G. L.; Emin, P. (1969), Rapid Estimation of Heat Accumulation from Maximum and Minimum Temperatures (not read; the formula is not yet traced to this work).
pub fn hdd_single_sine<T: Float>(t_min: T, t_max: T, base: T) -> Result<T, Error> {
    check_day(t_min, t_max)?;
    check("base", base, Rule::Finite)?;
    finite(heating(t_min, t_max, base), "overflow")
}

/// Tells you how many cooling degree days one day gives, when you assume that the temperature moves
/// up and down like a smooth wave. Use it when you have only the lowest and the highest temperature
/// of the day, and you want a better value than the mean method.
///
/// Cooling degree days: the period mean of `max(mean + amp sin(theta) - base, 0)`.
///
/// # Usage
///
/// Use daily extrema to estimate cooling degree days with a sinusoidal day;
/// use [`cdd_double_sine`] when the next day's minimum is available.
/// `t_min`, `t_max` and `base` must be finite, with `t_max >= t_min`, all in one
/// temperature unit (for example degrees Celsius). The result is degree days
/// in that unit. Equal extrema are valid; bases at or above `t_max` give zero.
/// Do not reverse the extrema or mix temperature units.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first nonfinite input, or `"t_max"` when below
/// `t_min`. [`Error::NoValue`] means the calculation has no finite result.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::cdd_single_sine;
/// assert_eq!(cdd_single_sine(20.0_f64, 30.0, 18.0).unwrap(), 7.0);
/// ```
///
/// # See also
///
/// [`hdd_single_sine`] counts heating; [`cdd_double_sine`] uses the next minimum;
/// [`crate::degree_day_sum`] sums multiple days.
/// - Background reading: [Degree day](https://en.wikipedia.org/wiki/Degree_day), [Sine wave](https://en.wikipedia.org/wiki/Sine_wave).
///
/// # References
///
/// - Method: `docs/methods/sine.md#cdd_single_sine`.
/// - Baskerville, G. L.; Emin, P. (1969), Rapid Estimation of Heat Accumulation from Maximum and Minimum Temperatures (not read; the formula is not yet traced to this work).
pub fn cdd_single_sine<T: Float>(t_min: T, t_max: T, base: T) -> Result<T, Error> {
    check_day(t_min, t_max)?;
    check("base", base, Rule::Finite)?;
    finite(cooling(t_min, t_max, base), "overflow")
}

/// Tells you how many heating degree days one day gives, when you also know the lowest temperature
/// of the next day. The night then has a better shape than in the single sine method. Use it when
/// you have a series of daily values.
///
/// Heating degree days by `0.5 * single(t_min, t_max) + 0.5 * single(t_min_next, t_max)`.
///
/// # Usage
///
/// Use this heating estimate when the next day's minimum is known; use
/// [`hdd_single_sine`] when only the current day's extrema are available.
/// All inputs must be finite, `t_min <= t_max` and `t_min_next <= t_max`.
/// Use one temperature unit (for example degrees Celsius); the result is degree
/// days in that unit. Equal extrema are valid. `t_min_next` is the next day's
/// minimum, not its maximum; it must not exceed the current `t_max`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument: nonfinite inputs,
/// `"t_max"` below `t_min`, or `"t_min_next"` above `t_max`.
/// [`Error::NoValue`] means the calculation has no finite result.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::hdd_double_sine;
/// assert_eq!(hdd_double_sine(4.0_f64, 16.0, 8.0, 18.0).unwrap(), 7.0);
/// ```
///
/// # See also
///
/// [`hdd_single_sine`] uses one pair of extrema; [`cdd_double_sine`] counts cooling.
/// - Background reading: [Degree day](https://en.wikipedia.org/wiki/Degree_day), [Sine wave](https://en.wikipedia.org/wiki/Sine_wave).
///
/// # References
///
/// - Method: `docs/methods/sine.md#hdd_double_sine`.
/// - Allen, J. C. (1976), A Modified Sine Wave Method for Calculating Degree Days 1 (not read; the formula is not yet traced to this work).
pub fn hdd_double_sine<T: Float>(t_min: T, t_max: T, t_min_next: T, base: T) -> Result<T, Error> {
    check_double(t_min, t_max, t_min_next, base)?;
    finite(
        T::HALF * heating(t_min, t_max, base) + T::HALF * heating(t_min_next, t_max, base),
        "overflow",
    )
}

/// Tells you how many cooling degree days one day gives, when you also know the lowest temperature
/// of the next day. The night then has a better shape than in the single sine method. Use it when
/// you have a series of daily values.
///
/// Cooling degree days by `0.5 * single(t_min, t_max) + 0.5 * single(t_min_next, t_max)`.
///
/// # Usage
///
/// Use this cooling estimate when the next day's minimum is known; use
/// [`cdd_single_sine`] when only the current day's extrema are available.
/// All inputs must be finite, `t_min <= t_max` and `t_min_next <= t_max`.
/// Use one temperature unit (for example degrees Celsius); the result is degree
/// days in that unit. Equal extrema are valid. Do not pass the next day's maximum
/// as `t_min_next` or mix temperature units.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument: nonfinite inputs,
/// `"t_max"` below `t_min`, or `"t_min_next"` above `t_max`.
/// [`Error::NoValue`] means the calculation has no finite result.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::cdd_double_sine;
/// assert_eq!(cdd_double_sine(20.0_f64, 30.0, 22.0, 18.0).unwrap(), 7.5);
/// ```
///
/// # See also
///
/// [`cdd_single_sine`] uses one pair of extrema; [`hdd_double_sine`] counts heating.
/// - Background reading: [Degree day](https://en.wikipedia.org/wiki/Degree_day), [Sine wave](https://en.wikipedia.org/wiki/Sine_wave).
///
/// # References
///
/// - Method: `docs/methods/sine.md#cdd_double_sine`.
/// - Allen, J. C. (1976), A Modified Sine Wave Method for Calculating Degree Days 1 (not read; the formula is not yet traced to this work).
pub fn cdd_double_sine<T: Float>(t_min: T, t_max: T, t_min_next: T, base: T) -> Result<T, Error> {
    check_double(t_min, t_max, t_min_next, base)?;
    finite(
        T::HALF * cooling(t_min, t_max, base) + T::HALF * cooling(t_min_next, t_max, base),
        "overflow",
    )
}

/// Checks the upper cutoff after the ordinary sine arguments.
fn check_upper<T: Float>(base: T, upper: T) -> Result<(), Error> {
    check("upper", upper, Rule::Finite)?;
    if upper <= base {
        return Err(Error::InvalidInput {
            name: "upper",
            reason: "must be greater than base",
        });
    }
    Ok(())
}

/// Cutoff cooling after input checks; vertical removes the capped contribution.
fn cutoff<T: Float>(lo: T, hi: T, base: T, upper: T, vertical: bool) -> T {
    let horizontal = cooling(lo, hi, base) - cooling(lo, hi, upper);
    if !vertical || upper >= hi {
        return horizontal;
    }
    let fraction = if upper < lo {
        T::ONE
    } else {
        let mean = T::HALF * lo + T::HALF * hi;
        let amp = T::HALF * hi - T::HALF * lo;
        (T::PI * T::HALF - ((upper - mean) / amp).asin()) / T::PI
    };
    horizontal - (upper - base) * fraction
}

/// Cooling degree days with the temperature capped at `upper` (horizontal cutoff).
///
/// Uses `cdd(base) - cdd(upper)`. Temperatures use one unit; the result is degree days.
/// Inputs must be finite, `t_min <= t_max`, and `upper > base`.
///
/// # Usage
///
/// Use this cutoff to cap the daily cooling contribution at `upper - base`.
/// Supply the daily extrema, base, and upper cutoff in one temperature unit.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument, including `"upper"`
/// for a nonfinite cutoff or one at or below `base`. [`Error::NoValue`] means overflow.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::sine::cdd_single_sine_horizontal;
/// assert_eq!(cdd_single_sine_horizontal(10.0_f64, 20.0, 0.0, 5.0).unwrap(), 5.0);
/// ```
///
/// # See also
///
/// [`cdd_single_sine_vertical`] excludes periods above the cutoff;
/// [`cdd_double_sine_horizontal`] accepts different half-day minima.
///
/// # References
///
/// - Method: `docs/methods/sine.md#cdd_single_sine_horizontal`.
/// - Baskerville, G. L.; Emin, P. (1969), Rapid Estimation of Heat Accumulation from Maximum and Minimum Temperatures (not read; the formula is not yet traced to this work).
pub fn cdd_single_sine_horizontal<T: Float>(
    t_min: T,
    t_max: T,
    base: T,
    upper: T,
) -> Result<T, Error> {
    check_day(t_min, t_max)?;
    check("base", base, Rule::Finite)?;
    check_upper(base, upper)?;
    finite(cutoff(t_min, t_max, base, upper, false), "overflow")
}

/// Cooling degree days with no contribution while temperature exceeds `upper`.
///
/// Subtracts `(upper - base)` times the fraction above `upper` from the horizontal
/// cutoff. For an interior cutoff that fraction is `(pi/2 - asin(s_upper))/pi`.
/// Temperatures use one unit; inputs are finite, `t_min <= t_max`, `upper > base`.
///
/// # Usage
///
/// Use this cutoff when temperatures above `upper` contribute no cooling degree days.
/// Supply the daily extrema, base, and upper cutoff in one temperature unit.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument, including `"upper"`
/// for a nonfinite cutoff or one at or below `base`. [`Error::NoValue`] means overflow.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::sine::cdd_single_sine_vertical;
/// assert_eq!(cdd_single_sine_vertical(10.0_f64, 20.0, 0.0, 5.0).unwrap(), 0.0);
/// ```
///
/// # See also
///
/// [`cdd_single_sine_horizontal`] caps the contribution above the cutoff;
/// [`cdd_double_sine_vertical`] accepts different half-day minima.
///
/// # References
///
/// - Method: `docs/methods/sine.md#cdd_single_sine_vertical`.
/// - Baskerville, G. L.; Emin, P. (1969), Rapid Estimation of Heat Accumulation from Maximum and Minimum Temperatures (not read; the formula is not yet traced to this work).
pub fn cdd_single_sine_vertical<T: Float>(
    t_min: T,
    t_max: T,
    base: T,
    upper: T,
) -> Result<T, Error> {
    check_day(t_min, t_max)?;
    check("base", base, Rule::Finite)?;
    check_upper(base, upper)?;
    finite(cutoff(t_min, t_max, base, upper, true), "overflow")
}

/// Mean of horizontal cutoffs for `(t_min, t_max)` and `(t_min_next, t_max)`.
///
/// Each half uses [`cdd_single_sine_horizontal`]. Temperatures use one unit.
/// Inputs are finite, both minima are at most `t_max`, and `upper > base`.
///
/// # Usage
///
/// Supply the two half-day minima and shared maximum to average their capped
/// cooling contributions, using one temperature unit for all inputs.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument in signature order.
/// [`Error::NoValue`] means the calculation has no finite result.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::sine::cdd_double_sine_horizontal;
/// assert_eq!(cdd_double_sine_horizontal(10.0_f64, 20.0, 12.0, 0.0, 5.0).unwrap(), 5.0);
/// ```
///
/// # See also
///
/// [`cdd_single_sine_horizontal`] uses equal half days;
/// [`cdd_double_sine_vertical`] excludes periods above the cutoff.
///
/// # References
///
/// - Method: `docs/methods/sine.md#cdd_double_sine_horizontal`.
/// - Allen, J. C. (1976), A Modified Sine Wave Method for Calculating Degree Days 1 (not read; the formula is not yet traced to this work).
pub fn cdd_double_sine_horizontal<T: Float>(
    t_min: T,
    t_max: T,
    t_min_next: T,
    base: T,
    upper: T,
) -> Result<T, Error> {
    check_double(t_min, t_max, t_min_next, base)?;
    check_upper(base, upper)?;
    finite(
        T::HALF * cutoff(t_min, t_max, base, upper, false)
            + T::HALF * cutoff(t_min_next, t_max, base, upper, false),
        "overflow",
    )
}

/// Mean of vertical cutoffs for `(t_min, t_max)` and `(t_min_next, t_max)`.
///
/// Each half uses [`cdd_single_sine_vertical`]. Temperatures use one unit.
/// Inputs are finite, both minima are at most `t_max`, and `upper > base`.
///
/// # Usage
///
/// Supply the two half-day minima and shared maximum to average cooling
/// contributions below the upper cutoff, using one temperature unit for all inputs.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument in signature order.
/// [`Error::NoValue`] means the calculation has no finite result.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::sine::cdd_double_sine_vertical;
/// assert_eq!(cdd_double_sine_vertical(10.0_f64, 20.0, 12.0, 0.0, 5.0).unwrap(), 0.0);
/// ```
///
/// # See also
///
/// [`cdd_single_sine_vertical`] uses equal half days;
/// [`cdd_double_sine_horizontal`] caps contributions above the cutoff.
///
/// # References
///
/// - Method: `docs/methods/sine.md#cdd_double_sine_vertical`.
/// - Allen, J. C. (1976), A Modified Sine Wave Method for Calculating Degree Days 1 (not read; the formula is not yet traced to this work).
pub fn cdd_double_sine_vertical<T: Float>(
    t_min: T,
    t_max: T,
    t_min_next: T,
    base: T,
    upper: T,
) -> Result<T, Error> {
    check_double(t_min, t_max, t_min_next, base)?;
    check_upper(base, upper)?;
    finite(
        T::HALF * cutoff(t_min, t_max, base, upper, true)
            + T::HALF * cutoff(t_min_next, t_max, base, upper, true),
        "overflow",
    )
}

mod uncertainty;
pub use uncertainty::{
    cdd_double_sine_horizontal_propagate, cdd_double_sine_horizontal_u, cdd_double_sine_propagate,
    cdd_double_sine_u, cdd_double_sine_vertical_propagate, cdd_double_sine_vertical_u,
    cdd_single_sine_horizontal_propagate, cdd_single_sine_horizontal_u, cdd_single_sine_propagate,
    cdd_single_sine_u, cdd_single_sine_vertical_propagate, cdd_single_sine_vertical_u,
    hdd_double_sine_propagate, hdd_double_sine_u, hdd_single_sine_propagate, hdd_single_sine_u,
};

#[rustfmt::skip]
#[path = "generated/sine.rs"]
mod forms;
pub use forms::*;
