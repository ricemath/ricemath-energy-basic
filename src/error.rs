//! The error type of every function, and the shared input checks.
//!
//! Design point C3 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order of its arguments (a slice element by element, after the scalars that
//! come before it), and computes nothing before they pass. The first input that fails is the
//! name in the error.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: NaN, infinite, or outside its domain (for example a negative
    /// capacitance, a daily maximum below the daily minimum, or an empty slice).
    InvalidInput {
        /// The name of the argument (for example `"t_max"`, `"base"`, `"temps"`, `"c_air"`).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the method gives no finite value there (for example a fit
    /// through points that all have the same pressure, or an overflow).
    NoValue {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// The domain of an input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Rule {
    /// Finite, of any sign (a temperature, a pressure difference).
    Finite,
    /// Finite and greater than 0 (a resistance, a capacitance, a volume).
    Positive,
    /// Finite and at least 0 (a wind speed, a conductance, a leakage area).
    NonNegative,
}

/// Checks one input against its rule.
pub(crate) fn check<T: Float>(name: &'static str, v: T, rule: Rule) -> Result<(), Error> {
    let (ok, reason) = match rule {
        Rule::Finite => (v.is_finite(), "must be finite"),
        Rule::Positive => (
            v.is_finite() && v > T::ZERO,
            "must be finite and greater than 0",
        ),
        Rule::NonNegative => (
            v.is_finite() && v >= T::ZERO,
            "must be finite and at least 0",
        ),
    };
    if ok {
        Ok(())
    } else {
        Err(Error::InvalidInput { name, reason })
    }
}

/// Checks a daily pair: both finite (`t_min` first) and `t_max >= t_min`.
pub(crate) fn check_day<T: Float>(t_min: T, t_max: T) -> Result<(), Error> {
    check("t_min", t_min, Rule::Finite)?;
    check("t_max", t_max, Rule::Finite)?;
    if t_max >= t_min {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name: "t_max",
            reason: "must be at least t_min",
        })
    }
}

/// Gives `Ok(v)` for a finite `v`, else `Error::NoValue` with the reason.
pub(crate) fn finite<T: Float>(v: T, reason: &'static str) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::NoValue { reason })
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, Rule, check, check_day, finite};

    #[test]
    fn checks() {
        assert_eq!(check("t", -40.0_f64, Rule::Finite), Ok(()));
        assert_eq!(check("r", 1e-300_f64, Rule::Positive), Ok(()));
        assert_eq!(check("g", 0.0_f32, Rule::NonNegative), Ok(()));
        assert_eq!(check("g", -0.0_f64, Rule::NonNegative), Ok(()));
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(matches!(
                check("t", bad, Rule::Finite),
                Err(Error::InvalidInput { name: "t", .. })
            ));
        }
        for bad in [0.0_f32, -1.0, f32::NAN, f32::INFINITY] {
            assert!(matches!(
                check("r", bad, Rule::Positive),
                Err(Error::InvalidInput { name: "r", .. })
            ));
        }
        for bad in [-1e-30_f64, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                check("g", bad, Rule::NonNegative),
                Err(Error::InvalidInput { name: "g", .. })
            ));
        }
    }

    #[test]
    fn days_and_values() {
        assert_eq!(check_day(1.0_f64, 1.0), Ok(()));
        assert!(matches!(
            check_day(2.0_f32, 1.0),
            Err(Error::InvalidInput { name: "t_max", .. })
        ));
        assert!(matches!(
            check_day(f64::NAN, f64::NAN),
            Err(Error::InvalidInput { name: "t_min", .. })
        ));
        assert_eq!(finite(2.5_f64, "x"), Ok(2.5));
        assert_eq!(
            finite(f32::INFINITY, "x"),
            Err(Error::NoValue { reason: "x" })
        );
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "t_max",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input t_max: x");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
