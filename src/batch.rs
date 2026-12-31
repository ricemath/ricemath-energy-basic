//! Batch functions: slices in, a slice out, one result for each lane.
//! A lane has the bits, or the [`Error`], of the scalar function. All slices must have one
//! length; if not, [`BatchError`] is returned and nothing is written. Chunks have at most 64 lanes.

pub(crate) mod kernel;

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
        let Self::LengthMismatch {
            name,
            expected,
            got,
        } = self;
        write!(f, "slice {name} has length {got}, expected {expected}")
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
    op: kernel::Operation,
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
        kernel::lanes2(op, f, ca, cb, o);
    }
    Ok(())
}

fn run3<T: Float>(
    op: kernel::Operation,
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
        kernel::lanes3(op, f, ca, cb, cc, o);
    }
    Ok(())
}

/// Runs `balance_point` over many inputs in one call.
///
/// Batch of [`balance_point`]: `out[i]` is `balance_point(t_set[i], gains[i], ua[i])`.
///
/// # Usage
/// Run the scalar function over many inputs.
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
/// - [`balance_point`]: the scalar function.
/// - Background reading: [Balance point](https://en.wikipedia.org/wiki/Balance_point_temperature).
///
/// # References
///
/// - Same method as `balance_point`.
pub fn balance_point_batch<T: Float>(
    t_set: &[T],
    gains: &[T],
    ua: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    run3(
        kernel::Operation::Balance,
        balance_point::<T>,
        ["t_set", "gains", "ua", "out"],
        [t_set, gains, ua],
        out,
    )
}

/// Runs `degree_day_energy` over many inputs in one call.
///
/// Batch of [`degree_day_energy`]: `out[i]` is
/// `degree_day_energy(ua[i], degree_days[i], efficiency[i])`.
///
/// # Usage
/// Run the scalar function over many inputs.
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
/// - [`degree_day_energy`]: the scalar function.
/// - Background reading: [Degree day energy](https://en.wikipedia.org/wiki/Energy_conversion_efficiency).
///
/// # References
///
/// - Same method as `degree_day_energy`.
pub fn degree_day_energy_batch<T: Float>(
    ua: &[T],
    degree_days: &[T],
    efficiency: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    run3(
        kernel::Operation::Energy,
        degree_day_energy::<T>,
        ["ua", "degree_days", "efficiency", "out"],
        [ua, degree_days, efficiency],
        out,
    )
}

/// Runs `ua_from_energy` over many inputs in one call.
///
/// Batch of [`ua_from_energy`]: `out[i]` is
/// `ua_from_energy(energy[i], degree_days[i], efficiency[i])`.
///
/// # Usage
/// Run the scalar function over many inputs.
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
/// - [`ua_from_energy`]: the scalar function.
/// - Background reading: [Ua from energy](https://en.wikipedia.org/wiki/Heat_transfer_coefficient).
///
/// # References
///
/// - Same method as `ua_from_energy`.
pub fn ua_from_energy_batch<T: Float>(
    energy: &[T],
    degree_days: &[T],
    efficiency: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    run3(
        kernel::Operation::Ua,
        ua_from_energy::<T>,
        ["energy", "degree_days", "efficiency", "out"],
        [energy, degree_days, efficiency],
        out,
    )
}

/// Runs `air_changes_per_hour` over many inputs in one call.
///
/// Batch of [`air_changes_per_hour`]: `out[i]` is `air_changes_per_hour(flow[i], volume[i])`.
///
/// # Usage
/// Run the scalar function over many inputs.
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
/// - [`air_changes_per_hour`]: the scalar function.
/// - Background reading: [Air changes per hour](https://en.wikipedia.org/wiki/Air_changes_per_hour).
///
/// # References
///
/// - Same method as `air_changes_per_hour`.
pub fn air_changes_per_hour_batch<T: Float>(
    flow: &[T],
    volume: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    run2(
        kernel::Operation::Ach,
        air_changes_per_hour::<T>,
        ["flow", "volume", "out"],
        flow,
        volume,
        out,
    )
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
