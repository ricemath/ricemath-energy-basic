//! C `_propagate` exports: flat arrays in, flat arrays out, nothing written on error.
use super::{
    Fail, Fault, RM_ENERGYBASIC_INVALID_INPUT, RM_ENERGYBASIC_NO_VALUE,
    RM_ENERGYBASIC_UNKNOWN_ERROR,
};
use super::{RmEnergybasicErrorDetail, finish, guard, not_null, slice_in};
use ricemath_energy_basic::uncertain::{Propagated, UncertainError};
use ricemath_energy_basic::{Error, Float};
use ricemath_energy_basic::{
    balance, daily, infiltration, iso13790, monthly, power_law, rc1, sine,
};

/// Parameter names in C order; the position of a name gives the error code.
const PARAMS: [&str; 7] = [
    "value",
    "std_dev",
    "corr",
    "out",
    "out_std_dev",
    "out_note",
    "out_grad",
];

/// Caller pointers of one call.
pub(crate) struct Io<T> {
    pub value: *const T,
    pub std_dev: *const T,
    pub corr: *const T,
    pub out: *mut T,
    pub out_std_dev: *mut T,
    pub out_note: *mut i32,
    pub out_grad: *mut T,
}

const fn code(kind: i32, position: i32) -> i32 {
    kind + 256 * (position + 1)
}

fn fail(e: UncertainError) -> Fail {
    Fail::Fault(match e {
        UncertainError::BadStdDev { .. } => Fault {
            code: code(RM_ENERGYBASIC_INVALID_INPUT, 1),
            field: "std_dev",
            reason: "a standard deviation is negative, infinite or NaN",
        },
        UncertainError::BadCorrelation { reason } => Fault {
            code: code(RM_ENERGYBASIC_INVALID_INPUT, 2),
            field: "corr",
            reason,
        },
        UncertainError::Unavailable(u) => Fault {
            code: RM_ENERGYBASIC_NO_VALUE,
            field: "",
            reason: u.reason,
        },
        UncertainError::Plain(Error::InvalidInput { name, reason }) => Fault {
            code: code(RM_ENERGYBASIC_INVALID_INPUT, 0),
            field: name,
            reason,
        },
        UncertainError::Plain(Error::NoValue { reason }) => Fault {
            code: RM_ENERGYBASIC_NO_VALUE,
            field: "",
            reason,
        },
        _ => Fault {
            code: RM_ENERGYBASIC_UNKNOWN_ERROR,
            field: "",
            reason: "",
        },
    })
}

/// Writes one element.
///
/// # Safety
/// `p` is nonnull, aligned and writable at index `i`.
unsafe fn put<V>(p: *mut V, i: usize, v: V) {
    // SAFETY: the caller guarantees index `i` is inside the buffer.
    let q = unsafe { p.add(i) };
    // SAFETY: the element at `q` is aligned and writable.
    unsafe { q.write(v) }
}

/// Reads all inputs, computes every output, then writes; an error leaves all buffers unchanged.
///
/// # Safety
/// Nonnull pointers are valid for the lengths `n`, `k` and `k * n`.
pub(crate) unsafe fn body<T: Float, const N: usize, const K: usize>(
    names: [&'static str; N],
    io: &Io<T>,
    run: impl FnOnce(
        [T; N],
        [T; N],
        Option<[[T; N]; N]>,
    ) -> Result<[Propagated<T, N>; K], UncertainError>,
) -> Result<(), Fail> {
    not_null(io.value, "value")?;
    not_null(io.std_dev, "std_dev")?;
    not_null(io.out, "out")?;
    not_null(io.out_std_dev, "out_std_dev")?;
    not_null(io.out_note, "out_note")?;
    // SAFETY: the pointer is nonnull and the caller guarantees `N` readable values.
    let v = unsafe { slice_in(io.value, N, "value")? };
    // SAFETY: the pointer is nonnull and the caller guarantees `N` readable values.
    let u = unsafe { slice_in(io.std_dev, N, "std_dev")? };
    let at = |s: &[T], i: usize| s.get(i).copied().unwrap_or(T::NAN);
    let values: [T; N] = core::array::from_fn(|i| at(v, i));
    let sigma: [T; N] = core::array::from_fn(|i| at(u, i));
    let corr = if io.corr.is_null() {
        None
    } else {
        // SAFETY: a nonnull `corr` is readable for `N * N` values.
        let c = unsafe { slice_in(io.corr, N * N, "corr")? };
        Some(core::array::from_fn(|i| {
            core::array::from_fn(|j| at(c, i * N + j))
        }))
    };
    let result = run(values, sigma, corr).map_err(fail)?;
    for (k, p) in result.iter().enumerate() {
        let note = p.output.warning.map_or(0, |w| {
            names
                .iter()
                .position(|n| *n == w.input)
                .and_then(|i| i32::try_from(i).ok())
                .map_or(1, |i| code(1, i))
        });
        // SAFETY: the caller guarantees `K` writable values and notes at these nonnull pointers.
        unsafe { put(io.out, k, p.output.value) };
        // SAFETY: as above.
        unsafe { put(io.out_std_dev, k, p.output.std_dev) };
        // SAFETY: as above.
        unsafe { put(io.out_note, k, note) };
        if !io.out_grad.is_null() {
            for (j, g) in p.gradient.iter().enumerate() {
                // SAFETY: a nonnull `out_grad` is writable for `K * N` values.
                unsafe { put(io.out_grad, k * N + j, *g) };
            }
        }
    }
    Ok(())
}

macro_rules! propagate_export {
    ($f64:ident, $f32:ident, $path:path, $n:literal, $k:literal, ($($name:literal),+), $conv:expr) => {
        propagate_export!(@one $f64, f64, $path, $n, $k, ($($name),+), $conv);
        propagate_export!(@one $f32, f32, $path, $n, $k, ($($name),+), $conv);
    };
    (@one $export:ident, $t:ty, $path:path, $n:literal, $k:literal, ($($name:literal),+), $conv:expr) => {
        /// Propagates standard deviations and optional correlations through the plain function.
        /// Writes `out`, `out_std_dev`, `out_note` and a nonnull `out_grad` only on success.
        /// # Safety
        /// `value` and `std_dev` are readable for the inputs; a nonnull `corr` for their square.
        /// The outputs are writable for the output count; a nonnull `out_grad` for count times inputs.
        /// `detail` is null or valid for one struct write. No argument overlaps another.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $export(
            value: *const $t,
            std_dev: *const $t,
            corr: *const $t,
            out: *mut $t,
            out_std_dev: *mut $t,
            out_note: *mut i32,
            out_grad: *mut $t,
            detail: *mut RmEnergybasicErrorDetail,
        ) -> i32 {
            finish(guard(&PARAMS, || {
                let io = Io { value, std_dev, corr, out, out_std_dev, out_note, out_grad };
                let conv = $conv;
                // SAFETY: the caller guarantees the documented buffers; `body` checks nulls first.
                unsafe {
                    body::<$t, $n, $k>([$($name),+], &io, |v, s, c| $path(v, s, c).map(conv))
                }
            }), detail)
        }
    };
}

/// C layout of `rm_measured` and `rm_measured_f32`: nominal value, then standard deviation.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasured<T> {
    /// Nominal value.
    pub value: T,
    /// Standard deviation.
    pub std_dev: T,
}

/// C layout of `rm_measured_out` and `rm_measured_out_f32`: value, standard deviation, note.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOut<T> {
    /// Nominal result.
    pub value: T,
    /// Standard deviation of the result.
    pub std_dev: T,
    /// Note: 0, or kind + 256 * (input position + 1).
    pub note: i32,
}

macro_rules! measured_export {
    ($f64:ident, $f32:ident, $path:path, $n:literal, $k:literal, ($($a:ident),+), $conv:expr) => {
        measured_export!(@one $f64, f64, $path, $n, $k, ($($a),+), $conv);
        measured_export!(@one $f32, f32, $path, $n, $k, ($($a),+), $conv);
    };
    (@one $export:ident, $t:ty, $path:path, $n:literal, $k:literal, ($($a:ident),+), $conv:expr) => {
        /// Measured call: each real input is a value with its standard deviation, in plain order.
        /// Writes the outputs (value, standard deviation, note) only on success.
        /// # Safety
        /// `out` is writable for the output count; `detail` is null or valid for one struct write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $export(
            $($a: RmMeasured<$t>,)+
            out: *mut RmMeasuredOut<$t>,
            detail: *mut RmEnergybasicErrorDetail,
        ) -> i32 {
            finish(guard(&[$(stringify!($a)),+, "out"], || {
                not_null(out, "out")?;
                let value: [$t; $n] = [$($a.value),+];
                let sd: [$t; $n] = [$($a.std_dev),+];
                let mut o = [<$t as Float>::ZERO; $k];
                let mut os = [<$t as Float>::ZERO; $k];
                let mut on = [0_i32; $k];
                let io = Io {
                    value: value.as_ptr(),
                    std_dev: sd.as_ptr(),
                    corr: core::ptr::null(),
                    out: o.as_mut_ptr(),
                    out_std_dev: os.as_mut_ptr(),
                    out_note: on.as_mut_ptr(),
                    out_grad: core::ptr::null_mut(),
                };
                let conv = $conv;
                // SAFETY: every pointer in `io` addresses a local array of the stated length.
                unsafe {
                    body::<$t, $n, $k>([$(stringify!($a)),+], &io, |v, s, c| $path(v, s, c).map(conv))
                }?;
                for (i, ((value, std_dev), note)) in o.into_iter().zip(os).zip(on).enumerate() {
                    // SAFETY: the caller guarantees `out` is writable for `K` items.
                    unsafe { out.add(i).write(RmMeasuredOut { value, std_dev, note }) };
                }
                Ok(())
            }), detail)
        }
    };
}

include!("propagate_exports.rs");
