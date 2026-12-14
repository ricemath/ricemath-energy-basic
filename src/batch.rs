//! Batch functions: slices in, a slice out, one result for each lane.
//!
//! A lane has the same bits, or the same [`Error`], as the scalar function for that element.
//! The input slices and the output slice must have the same length; if not, the function
//! returns [`BatchError`] and writes nothing. The work runs in chunks of at most 64 lanes. No
//! function here allocates.

mod kernel;

use core::fmt;

use crate::balance::{balance_point, degree_day_energy, ua_from_energy};
use crate::error::Error;
use crate::float::Float;
use crate::infiltration::air_changes_per_hour;

pub use kernel::batch_kernel;

/// A slice has the wrong length.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// An input or the output has a length other than that of the first input.
    LengthMismatch {
        /// The name of the slice.
        name: &'static str,
        /// The length of the first input.
        expected: usize,
        /// The length of this slice.
        got: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch {
                name,
                expected,
                got,
            } => write!(f, "slice {name} has length {got}, expected {expected}"),
        }
    }
}

impl core::error::Error for BatchError {}

fn same(name: &'static str, expected: usize, got: usize) -> Result<(), BatchError> {
    if expected == got {
        Ok(())
    } else {
        Err(BatchError::LengthMismatch {
            name,
            expected,
            got,
        })
    }
}

fn run2<T: Float>(
    f: fn(T, T) -> Result<T, Error>,
    names: [&'static str; 3],
    a: &[T],
    b: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    same(names[1], a.len(), b.len())?;
    same(names[2], a.len(), out.len())?;
    let chunks = a.chunks(kernel::CHUNK).zip(b.chunks(kernel::CHUNK));
    for ((ca, cb), o) in chunks.zip(out.chunks_mut(kernel::CHUNK)) {
        kernel::lanes2(f, ca, cb, o);
    }
    Ok(())
}

fn run3<T: Float>(
    f: fn(T, T, T) -> Result<T, Error>,
    names: [&'static str; 4],
    ins: [&[T]; 3],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    let n0 = ins[0].len();
    same(names[1], n0, ins[1].len())?;
    same(names[2], n0, ins[2].len())?;
    same(names[3], n0, out.len())?;
    let [a, b, c] = ins;
    let chunks = a
        .chunks(kernel::CHUNK)
        .zip(b.chunks(kernel::CHUNK))
        .zip(c.chunks(kernel::CHUNK));
    for (((ca, cb), cc), o) in chunks.zip(out.chunks_mut(kernel::CHUNK)) {
        kernel::lanes3(f, ca, cb, cc, o);
    }
    Ok(())
}

/// Batch of [`balance_point`]: `out[i]` is `balance_point(t_set[i], gains[i], ua[i])`.
///
/// # Usage
///
/// Use it to run the scalar function over many inputs. Chosen: three inputs, a divide and a subtract, no search and no transcendental call.
///
/// # Errors
///
/// [`BatchError`] when a length differs from `t_set.len()`; nothing is written then. A lane
/// that fails holds the [`Error`] of the scalar function.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::balance_point_batch;
/// let mut out = [Ok(0.0_f64); 1];
/// balance_point_batch(&[21.0], &[600.0], &[200.0], &mut out).unwrap();
/// assert_eq!(out[0], Ok(18.0));
/// ```
///
/// # See also
///
/// - [`balance_point`]: the scalar function.
pub fn balance_point_batch<T: Float>(
    t_set: &[T],
    gains: &[T],
    ua: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    run3(
        balance_point::<T>,
        ["t_set", "gains", "ua", "out"],
        [t_set, gains, ua],
        out,
    )
}

/// Batch of [`degree_day_energy`]: `out[i]` is
/// `degree_day_energy(ua[i], degree_days[i], efficiency[i])`.
///
/// # Usage
///
/// Use it to run the scalar function over many inputs. Chosen: a fixed product and a divide.
///
/// # Errors
///
/// [`BatchError`] when a length differs from `ua.len()`; nothing is written then. A lane that
/// fails holds the [`Error`] of the scalar function.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::degree_day_energy_batch;
/// let mut out = [Ok(0.0_f64); 1];
/// degree_day_energy_batch(&[200.0], &[2000.0], &[0.8], &mut out).unwrap();
/// assert!((out[0].unwrap() - 12.0e6).abs() < 1e-3);
/// ```
///
/// # See also
///
/// - [`degree_day_energy`]: the scalar function.
pub fn degree_day_energy_batch<T: Float>(
    ua: &[T],
    degree_days: &[T],
    efficiency: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    run3(
        degree_day_energy::<T>,
        ["ua", "degree_days", "efficiency", "out"],
        [ua, degree_days, efficiency],
        out,
    )
}

/// Batch of [`ua_from_energy`]: `out[i]` is
/// `ua_from_energy(energy[i], degree_days[i], efficiency[i])`.
///
/// # Usage
///
/// Use it to run the scalar function over many inputs. Chosen: a fixed product and a divide.
///
/// # Errors
///
/// [`BatchError`] when a length differs from `energy.len()`; nothing is written then. A lane
/// that fails holds the [`Error`] of the scalar function.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::ua_from_energy_batch;
/// let mut out = [Ok(0.0_f64); 1];
/// ua_from_energy_batch(&[12.0e6], &[2000.0], &[0.8], &mut out).unwrap();
/// assert!(out[0].is_ok());
/// ```
///
/// # See also
///
/// - [`ua_from_energy`]: the scalar function.
pub fn ua_from_energy_batch<T: Float>(
    energy: &[T],
    degree_days: &[T],
    efficiency: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    run3(
        ua_from_energy::<T>,
        ["energy", "degree_days", "efficiency", "out"],
        [energy, degree_days, efficiency],
        out,
    )
}

/// Batch of [`air_changes_per_hour`]: `out[i]` is `air_changes_per_hour(flow[i], volume[i])`.
///
/// # Usage
///
/// Use it to run the scalar function over many inputs. Chosen: one multiply and one divide.
///
/// # Errors
///
/// [`BatchError`] when a length differs from `flow.len()`; nothing is written then. A lane
/// that fails holds the [`Error`] of the scalar function.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::air_changes_per_hour_batch;
/// let mut out = [Ok(0.0_f64); 1];
/// air_changes_per_hour_batch(&[0.05], &[180.0], &mut out).unwrap();
/// assert_eq!(out[0], Ok(1.0));
/// ```
///
/// # See also
///
/// - [`air_changes_per_hour`]: the scalar function.
pub fn air_changes_per_hour_batch<T: Float>(
    flow: &[T],
    volume: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    run2(
        air_changes_per_hour::<T>,
        ["flow", "volume", "out"],
        flow,
        volume,
        out,
    )
}
