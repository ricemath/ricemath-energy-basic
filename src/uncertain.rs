//! Independent standard uncertainties and optional correlations for scalar building calculations.
//!
//! Plain calls remain available without these types. Standard deviations use the input's unit;
//! for temperatures they represent differences. Correlations are dimensionless.
//!
//! `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` are the types of
//! `ricemath-core`, shared by the ricemath libraries; this module exports them again.
use crate::{Error, Float};
use core::fmt;

pub use num_core::Fraction;
pub use num_core::measured::{Field, Measured, Unavailable, Uncertain, Warning, WarningKind};

/// Failure of an uncertainty calculation; plain errors retain their original text.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation is negative or nonfinite.
    BadStdDev {
        /// Input name, or empty at construction.
        input: &'static str,
    },
    /// A supplied correlation matrix is invalid.
    BadCorrelation {
        /// Explanation of the invalid matrix.
        reason: &'static str,
    },
    /// The sole output has no finite linear uncertainty.
    Unavailable(Unavailable),
    /// An error returned by the plain function.
    Plain(Error),
}
impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => f.write_str("std_dev is negative, infinite or NaN"),
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(reason) => reason.fmt(f),
            Self::Plain(error) => error.fmt(f),
        }
    }
}
impl core::error::Error for UncertainError {}
impl From<num_core::measured::UncertainError> for UncertainError {
    fn from(error: num_core::measured::UncertainError) -> Self {
        match error {
            num_core::measured::UncertainError::BadStdDev { input } => Self::BadStdDev { input },
            num_core::measured::UncertainError::BadCorrelation { reason } => {
                Self::BadCorrelation { reason }
            }
            num_core::measured::UncertainError::Unavailable(reason) => Self::Unavailable(reason),
            _ => Self::BadStdDev { input: "" },
        }
    }
}
impl From<Error> for UncertainError {
    fn from(error: Error) -> Self {
        Self::Plain(error)
    }
}
/// A propagated uncertainty and the complete gradient in input order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// Output and warning.
    pub output: Uncertain<T>,
    /// Partial derivatives, including exact inputs.
    pub gradient: [T; N],
}

pub(crate) fn unavailable(reason: &'static str) -> UncertainError {
    UncertainError::Unavailable(Unavailable { reason })
}
pub(crate) fn near(input: &'static str) -> Option<Warning> {
    if input.is_empty() {
        None
    } else {
        Some(Warning {
            kind: WarningKind::NearLimit,
            input,
        })
    }
}

/// A Cholesky factor is used both to validate PSD and to evaluate a nonnegative variance.
pub(crate) fn factor<T: Float, const N: usize>(
    r: Option<[[T; N]; N]>,
) -> Result<[[f64; N]; N], UncertainError> {
    let mut a = [[0.0; N]; N];
    for (i, row) in a.iter_mut().enumerate() {
        for (j, cell) in row.iter_mut().enumerate() {
            *cell = if let Some(r) = r {
                r.get(i)
                    .and_then(|row| row.get(j))
                    .copied()
                    .unwrap_or(T::NAN)
                    .to_f64()
            } else {
                f64::from(u8::from(i == j))
            };
        }
    }
    for (i, row) in a.iter().enumerate() {
        for (j, &v) in row.iter().enumerate() {
            if !v.is_finite()
                || v.abs() > 1.0
                || (v - a
                    .get(j)
                    .and_then(|row| row.get(i))
                    .copied()
                    .unwrap_or(f64::NAN))
                .abs()
                    > 0.0
                || (i == j && (v - 1.0).abs() > 0.0)
            {
                return Err(UncertainError::BadCorrelation {
                    reason: "must be finite, symmetric and have unit diagonal",
                });
            }
        }
    }
    let mut l = [[0.0; N]; N];
    for i in 0..N {
        for j in 0..=i {
            let mut v = a
                .get(i)
                .and_then(|row| row.get(j))
                .copied()
                .unwrap_or(f64::NAN);
            for k in 0..j {
                v -= l.get(i).and_then(|row| row.get(k)).copied().unwrap_or(0.0)
                    * l.get(j).and_then(|row| row.get(k)).copied().unwrap_or(0.0);
            }
            if i == j {
                if v < -64.0 * f64::EPSILON {
                    return Err(UncertainError::BadCorrelation {
                        reason: "must be positive semidefinite",
                    });
                }
                if let Some(cell) = l.get_mut(i).and_then(|row| row.get_mut(j)) {
                    *cell = libm::sqrt(v.max(0.0));
                }
            } else if let Some(diagonal) = l
                .get(j)
                .and_then(|row| row.get(j))
                .copied()
                .filter(|v| *v > 0.0)
            {
                if let Some(cell) = l.get_mut(i).and_then(|row| row.get_mut(j)) {
                    *cell = v / diagonal;
                }
            } else if v.abs() > 64.0 * f64::EPSILON {
                return Err(UncertainError::BadCorrelation {
                    reason: "must be positive semidefinite",
                });
            }
        }
    }
    Ok(l)
}
pub(crate) fn deviation<const N: usize>(g: [f64; N], u: [f64; N], l: &[[f64; N]; N]) -> f64 {
    let mut result = 0.0;
    for j in 0..N {
        let mut term = 0.0;
        for ((&g, &u), row) in g.iter().zip(&u).zip(l).skip(j) {
            if u != 0.0 {
                term += g * u * row.get(j).copied().unwrap_or(0.0);
            }
        }
        result = libm::hypot(result, term);
    }
    result
}
pub(crate) fn prepare<T: Float, const N: usize>(
    u: [T; N],
    names: [&'static str; N],
    r: Option<[[T; N]; N]>,
) -> Result<([f64; N], [[f64; N]; N]), UncertainError> {
    for (v, name) in u.iter().zip(names) {
        if !v.is_finite() || *v < T::ZERO {
            return Err(UncertainError::BadStdDev { input: name });
        }
    }
    Ok((u.map(Float::to_f64), factor(r)?))
}
pub(crate) fn finish<T: Float, const N: usize>(
    value: T,
    g: [f64; N],
    u: [f64; N],
    l: &[[f64; N]; N],
    warning: Option<Warning>,
    full: bool,
) -> Result<Propagated<T, N>, UncertainError> {
    let gradient = g.map(T::from_f64);
    if gradient
        .iter()
        .zip(u)
        .any(|(v, u)| !v.is_finite() && (full || u > 0.0))
    {
        return Err(unavailable("input has no finite single derivative"));
    }
    let std_dev = T::from_f64(deviation(g, u, l));
    if !std_dev.is_finite() {
        return Err(unavailable("output standard deviation is not finite"));
    }
    Ok(Propagated {
        output: Uncertain {
            value,
            std_dev,
            warning,
        },
        gradient,
    })
}

#[cfg(test)]
mod tests {
    use super::deviation;

    #[test]
    fn deviation_never_turns_overflow_into_zero() {
        let independent = [[1.0, 0.0], [0.0, 1.0]];
        assert_eq!(deviation([1.0e200, 1.0], [0.0, 1.0], &independent), 1.0);

        // Cholesky factor for a two-input correlation of -0.5.
        let negative_correlation = [[1.0, 0.0], [-0.5, libm::sqrt(0.75)]];
        let correlated = deviation([1.0e200, 1.0e200], [1.0, 1.0], &negative_correlation);
        assert!(correlated.is_finite() && (correlated / 1.0e200 - 1.0).abs() < 1.0e-15);

        assert_eq!(deviation([3.0, 4.0], [1.0, 1.0], &independent), 5.0);
    }
}
