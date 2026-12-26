//! Independent standard uncertainties and optional correlations for scalar building calculations.
//!
//! Plain calls remain available without these types. Standard deviations use the input's unit;
//! for temperatures they represent differences. Correlations are dimensionless.
use crate::{Error, Float};
use core::fmt;

/// A nominal value and a finite, nonnegative standard deviation.
///
/// # References
///
/// - Method of `Measured::new`, `exact`, `value` and `std_dev`: `docs/methods/uncertain.md#measured`.
/// - No outside source is named: the type is a definition.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}
impl<T: Float> Measured<T> {
    /// Constructs a measurement; the receiving function validates the nominal value.
    /// # Usage
    /// Supply a standard deviation in the same unit as the value.
    /// # Errors
    /// Returns `BadStdDev` for negative or nonfinite uncertainty.
    /// # Examples
    /// ```
    /// use ricemath_energy_basic::uncertain::Measured;
    /// assert_eq!(Measured::new(20.0_f64, 0.2).unwrap().std_dev(), 0.2);
    /// ```
    /// # See also
    /// [`Self::exact`].
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if !std_dev.is_finite() || std_dev < T::ZERO {
            return Err(UncertainError::BadStdDev { input: "" });
        }
        Ok(Self { value, std_dev })
    }
    /// Constructs an exact input.
    /// # Usage
    /// Use when the input has no uncertainty.
    /// # Examples
    /// ```
    /// use ricemath_energy_basic::uncertain::Measured;
    /// assert_eq!(Measured::exact(3.0_f64).std_dev(), 0.0);
    /// ```
    /// # See also
    /// [`Self::new`].
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }
    /// Returns the nominal value.
    /// # Usage
    /// Read the value without its uncertainty.
    /// # Examples
    /// ```
    /// use ricemath_energy_basic::uncertain::Measured;
    /// assert_eq!(Measured::exact(3.0_f64).value(), 3.0);
    /// ```
    /// # See also
    /// [`Self::std_dev`].
    #[must_use]
    pub fn value(self) -> T {
        self.value
    }
    /// Returns the standard deviation.
    /// # Usage
    /// Read uncertainty in the input's unit.
    /// # Examples
    /// ```
    /// use ricemath_energy_basic::uncertain::Measured;
    /// assert_eq!(Measured::exact(3.0_f64).std_dev(), 0.0);
    /// ```
    /// # See also
    /// [`Self::value`].
    #[must_use]
    pub fn std_dev(self) -> T {
        self.std_dev
    }
}
/// A condition that requires the caller's attention.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// Two standard deviations reach a limit or a formula seam.
    NearLimit,
}
/// A warning that names the affected input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// Kind of warning.
    pub kind: WarningKind,
    /// Input that reaches the limit.
    pub input: &'static str,
}
impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "near_limit: {}", self.input)
    }
}
/// A value with its standard uncertainty and any warning.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Uncertain<T> {
    /// Nominal result, with the plain call's bits.
    pub value: T,
    /// Standard deviation, in the output unit.
    pub std_dev: T,
    /// A limit or seam reached by the input uncertainty.
    pub warning: Option<Warning>,
}
impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(warning) = self.warning {
            write!(f, " (warning: {warning})")?;
        }
        Ok(())
    }
}
/// Explains why an output has no finite linear uncertainty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// Reason, including the affected input when applicable.
    pub reason: &'static str,
}
impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}
/// One field of a calculation with independently available outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;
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
