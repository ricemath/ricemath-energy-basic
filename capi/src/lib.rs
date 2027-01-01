//! Stateless C interface to `ricemath-energy-basic`.
//! Outputs are written as each function documents; returned texts are static.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_energy_basic::iso13790::{self, FiveRoneC, FiveRoneCInput};
use ricemath_energy_basic::rc_network::{self, RcNetwork};
use ricemath_energy_basic::{
    DailyMethod, DegreeDayKind, Float, PowerLawFit, TwoNode, fit, power_law, rc2, series,
};
use ricemath_energy_basic::{Error, balance, daily, infiltration, monthly, rc1, sine, whole_task};

#[rustfmt::skip]
mod forms;
pub use forms::*;
mod propagate;
pub use propagate::*;

// Core functions return errors and do not panic. A static library is the last Rust
// artifact of a firmware image, so it must hold the handler. Firmware links one Rust static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// Success.
pub const RM_ENERGYBASIC_OK: i32 = 0;
/// Invalid core input.
pub const RM_ENERGYBASIC_INVALID_INPUT: i32 = 1;
/// No finite result.
pub const RM_ENERGYBASIC_NO_VALUE: i32 = 2;
/// Null caller pointer.
pub const RM_ENERGYBASIC_NULL_POINTER: i32 = 3;
/// Caught panic.
pub const RM_ENERGYBASIC_PANIC: i32 = 4;
/// Core error variant unknown to this version.
pub const RM_ENERGYBASIC_UNKNOWN_ERROR: i32 = 5;

/// Marks `expected` as valid.
pub const RM_ENERGYBASIC_DETAIL_EXPECTED: u32 = 1;
/// Marks `found` as valid.
pub const RM_ENERGYBASIC_DETAIL_FOUND: u32 = 2;
/// Marks `index` as valid.
pub const RM_ENERGYBASIC_DETAIL_INDEX: u32 = 4;
/// Marks `expected_value` as valid.
pub const RM_ENERGYBASIC_DETAIL_EXPECTED_VALUE: u32 = 8;
/// Marks `found_value` as valid.
pub const RM_ENERGYBASIC_DETAIL_FOUND_VALUE: u32 = 16;

/// Caller-owned error information, shared by f64 and f32 functions.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmEnergybasicErrorDetail {
    /// Full status code, including the C argument position.
    pub code: i32,
    /// Validity bits for numeric details; currently always zero.
    pub set: u32,
    /// Expected integer, valid only with `RM_ENERGYBASIC_DETAIL_EXPECTED`.
    pub expected: u64,
    /// Found integer, valid only with `RM_ENERGYBASIC_DETAIL_FOUND`.
    pub found: u64,
    /// Element index, valid only with `RM_ENERGYBASIC_DETAIL_INDEX`.
    pub index: u64,
    /// Expected real, valid only with `RM_ENERGYBASIC_DETAIL_EXPECTED_VALUE`.
    pub expected_value: f64,
    /// Found real, valid only with `RM_ENERGYBASIC_DETAIL_FOUND_VALUE`.
    pub found_value: f64,
    /// Core input name as nul-terminated UTF-8, with zero-filled remainder.
    pub field: [c_char; 32],
    /// Reason as nul-terminated UTF-8, with zero-filled remainder.
    pub reason: [c_char; 128],
}

const EMPTY_DETAIL: RmEnergybasicErrorDetail = RmEnergybasicErrorDetail {
    code: 0,
    set: 0,
    expected: 0,
    found: 0,
    index: 0,
    expected_value: 0.0,
    found_value: 0.0,
    field: [0; 32],
    reason: [0; 128],
};

/// Small error retained until the C boundary writes the caller's detail struct.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}

fn copy_text<const N: usize>(out: &mut [c_char; N], text: &str) {
    out.fill(0);
    let mut end = text.len().min(N.saturating_sub(1));
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    for (slot, byte) in out.iter_mut().zip(text.bytes().take(end)) {
        *slot = c_char::from_ne_bytes([byte]);
    }
}

impl Fault {
    /// Returns a zero-filled detail with bounded, nul-terminated UTF-8 texts.
    #[must_use]
    pub fn detail(&self) -> RmEnergybasicErrorDetail {
        let mut detail = EMPTY_DETAIL;
        detail.code = self.code;
        copy_text(&mut detail.field, self.field);
        copy_text(&mut detail.reason, self.reason);
        detail
    }
}

/// Maps a core error to its C status and original core field and reason.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}

enum Fail {
    Fault(Fault),
    Null(&'static str),
    Core(Error),
}

impl From<Error> for Fail {
    fn from(e: Error) -> Self {
        Self::Core(e)
    }
}

const ALIASES: &[(&str, &str)] = &[
    ("c_air", "net"),
    ("c_mass", "net"),
    ("g_air_out", "net"),
    ("g_air_mass", "net"),
    ("g_mass_out", "net"),
    ("t_min", "days"),
    ("t_max", "days"),
    ("hours", "out"),
    ("z", "leaks"),
    ("c", "leaks"),
    ("n", "leaks"),
];

fn at(kind: i32, name: &str, params: &[&str]) -> i32 {
    params
        .iter()
        .position(|p| *p == name)
        .or_else(|| {
            ALIASES
                .iter()
                .find(|(core, _)| *core == name)
                .and_then(|(_, alias)| params.iter().position(|p| p == alias))
        })
        .and_then(|p| i32::try_from(p).ok())
        .and_then(|p| p.checked_add(1))
        .and_then(|p| p.checked_mul(256))
        .and_then(|p| p.checked_add(kind))
        .unwrap_or(kind)
}

/// Encodes a core error kind and its argument position in the C parameter list.
#[must_use]
pub fn error_code(e: &Error, params: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => at(RM_ENERGYBASIC_INVALID_INPUT, name, params),
        Error::NoValue { .. } => RM_ENERGYBASIC_NO_VALUE,
        _ => RM_ENERGYBASIC_UNKNOWN_ERROR,
    }
}

fn guard(params: &[&str], f: impl FnOnce() -> Result<(), Fail>) -> Result<(), Fault> {
    #[cfg(feature = "std")]
    let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f));
    #[cfg(not(feature = "std"))]
    let result = Ok::<_, core::convert::Infallible>(f());
    match result {
        Ok(Ok(())) => Ok(()),
        Ok(Err(Fail::Null(name))) => Err(Fault {
            code: at(RM_ENERGYBASIC_NULL_POINTER, name, params),
            field: name,
            reason: "the pointer is null",
        }),
        Ok(Err(Fail::Core(e))) => Err(fault_of(&e, params)),
        Ok(Err(Fail::Fault(fault))) => Err(fault),
        Err(_) => Err(Fault {
            code: RM_ENERGYBASIC_PANIC,
            field: "",
            reason: "the library had an internal error",
        }),
    }
}

fn finish(result: Result<(), Fault>, detail: *mut RmEnergybasicErrorDetail) -> i32 {
    let value = result.map_or_else(|fault| fault.detail(), |()| EMPTY_DETAIL);
    if !detail.is_null() {
        // SAFETY: the C caller guarantees alignment, writable storage and no overlap.
        unsafe {
            detail.write(value);
        }
    }
    value.code
}

fn not_null<T>(p: *const T, name: &'static str) -> Result<(), Fail> {
    if p.is_null() {
        Err(Fail::Null(name))
    } else {
        Ok(())
    }
}

/// C layout of the two-node network, in core field order.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmEnergybasicTwoNode<T> {
    /// Air heat capacity.
    pub c_air: T,
    /// Mass heat capacity.
    pub c_mass: T,
    /// Air to outside conductance.
    pub g_air_out: T,
    /// Air to mass conductance.
    pub g_air_mass: T,
    /// Mass to outside conductance.
    pub g_mass_out: T,
}

/// C layout of the power-law fit result.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmEnergybasicPowerLawFit<T> {
    /// Flow coefficient.
    pub c: T,
    /// Pressure exponent.
    pub n: T,
    /// Coefficient of determination.
    pub r_squared: T,
}

/// Copies a C network into the core type; the core validates its fields.
#[must_use]
pub fn two_node_in<T: Float>(s: &RmEnergybasicTwoNode<T>) -> TwoNode<T> {
    TwoNode {
        c_air: s.c_air,
        c_mass: s.c_mass,
        g_air_out: s.g_air_out,
        g_air_mass: s.g_air_mass,
        g_mass_out: s.g_mass_out,
    }
}

/// Copies the core fit result into its C layout.
#[must_use]
pub fn fit_out<T: Float>(f: &PowerLawFit<T>) -> RmEnergybasicPowerLawFit<T> {
    RmEnergybasicPowerLawFit {
        c: f.c,
        n: f.n,
        r_squared: f.r_squared,
    }
}

/// Heating degree days.
pub const RM_ENERGYBASIC_KIND_HEATING: i32 = 0;
/// Cooling degree days.
pub const RM_ENERGYBASIC_KIND_COOLING: i32 = 1;
/// Daily mean method.
pub const RM_ENERGYBASIC_METHOD_MEAN: i32 = 0;
/// UK Met Office method.
pub const RM_ENERGYBASIC_METHOD_MET_OFFICE: i32 = 1;
/// Single sine method.
pub const RM_ENERGYBASIC_METHOD_SINGLE_SINE: i32 = 2;

/// Converts a C kind code.
/// # Errors
/// Returns invalid input named `kind` for an unknown code.
pub fn kind_of(code: i32) -> Result<DegreeDayKind, Error> {
    match code {
        RM_ENERGYBASIC_KIND_HEATING => Ok(DegreeDayKind::Heating),
        RM_ENERGYBASIC_KIND_COOLING => Ok(DegreeDayKind::Cooling),
        _ => Err(Error::InvalidInput {
            name: "kind",
            reason: "the code is not 0 or 1",
        }),
    }
}

/// Converts a C daily method code.
/// # Errors
/// Returns invalid input named `method` for an unknown code.
pub fn method_of(code: i32) -> Result<DailyMethod, Error> {
    match code {
        RM_ENERGYBASIC_METHOD_MEAN => Ok(DailyMethod::Mean),
        RM_ENERGYBASIC_METHOD_MET_OFFICE => Ok(DailyMethod::MetOffice),
        RM_ENERGYBASIC_METHOD_SINGLE_SINE => Ok(DailyMethod::SingleSine),
        _ => Err(Error::InvalidInput {
            name: "method",
            reason: "the code is not 0, 1 or 2",
        }),
    }
}

macro_rules! kind {
    (real, $t:ty) => {
        $t
    };
}

macro_rules! general_kind {
    (real, $t:ty) => { $t };
    (code, $t:ty) => { i32 };
    (len, $t:ty) => { usize };
    (slice, $t:ty) => { *const $t };
    (triples, $t:ty) => { *const [$t; 3] };
    (pairs, $t:ty) => { *const [$t; 2] };
    (pair_in, $t:ty) => { *const [$t; 2] };
    (net, $t:ty) => { *const RmEnergybasicTwoNode<$t> };
    (real_out, $t:ty) => { *mut $t };
    (pair_out, $t:ty) => { *mut [$t; 2] };
    (triple_out, $t:ty) => { *mut [$t; 3] };
    (quad_out, $t:ty) => { *mut [$t; 4] };
    (fit_out, $t:ty) => { *mut RmEnergybasicPowerLawFit<$t> };
}

macro_rules! general {
    (@call neutral_body, $args:tt) => { neutral_body($args) };
    (@call stack_body, $args:tt) => { stack_body($args) };
    (@call simulate_body, $args:tt) => { simulate_body($args) };
    (@call setpoints_body, $args:tt) => { setpoints_body($args) };
    (@call simulate_two_body, $args:tt) => { simulate_two_body($args) };
    (@call bins_body, $args:tt) => { bins_body($args) };
    (@call bins_dd_body, $args:tt) => { bins_dd_body($args) };
    (@call bins_energy_body, $args:tt) => { bins_energy_body($args) };
    (@call regression_body, $args:tt) => { regression_body($args) };
    (@call variable_body, $args:tt) => { variable_body($args) };
    (@call decay_body, $args:tt) => { decay_body($args) };
    (@call hitchin_body, $args:tt) => { hitchin_body($args) };
    (@call $body:ident, ($($arg:expr,)+)) => { $body($($arg),+) };

    ($doc:literal, $f64:ident, $f32:ident, $body:ident, ($($arg:ident: $kind:ident),+)) => {
        general!(@one $doc, $f64, f64, $body, ($($arg: $kind),+));
        general!(@one $doc, $f32, f32, $body, ($($arg: $kind),+));
    };
    (@one $doc:literal, $name:ident, $t:ty, $body:ident, ($($arg:ident: $kind:ident),+)) => {
        #[doc = $doc]
        /// Scalar outputs are written only on success; buffers follow the documented core semantics.
        /// # Safety
        /// Nonnull pointers must be aligned and valid for the documented buffer lengths,
        /// including zero lengths. Inputs must be readable and outputs writable.
        /// `detail` may be null or point to one writable struct. Writable buffers must
        /// not overlap another argument. Each concurrent call uses its own storage.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: general_kind!($kind, $t)),+, detail: *mut RmEnergybasicErrorDetail) -> i32 {
            finish(guard(&[$(stringify!($arg)),+], || {
                // SAFETY: the caller guarantees valid buffers; the body checks nulls and lengths first.
                unsafe { general!(@call $body, ($($arg,)+)) }
            }), detail)
        }
    };
}

fn buffer_len<V>(_pointer: *const V, len: usize, name: &'static str) -> Result<(), Fail> {
    if len
        .checked_mul(size_of::<V>())
        .is_none_or(|bytes| bytes > isize::MAX.unsigned_abs())
    {
        return Err(Error::InvalidInput {
            name,
            reason: "the length is too large",
        }
        .into());
    }
    Ok(())
}

unsafe fn slice_in<'a, V>(p: *const V, len: usize, name: &'static str) -> Result<&'a [V], Fail> {
    buffer_len(p, len, name)?;
    // SAFETY: the caller provides a nonnull, aligned, readable buffer; its byte length was checked above.
    Ok(unsafe { core::slice::from_raw_parts(p, len) })
}

macro_rules! network_body {
    (@buffer $body:ident, ($($arg:ident: $kind:ident),+), [$($ptr:ident),+], [$($input:ident: $len:ident),*], [$output:ident: $capacity:ident], $value:expr) => {
        unsafe fn $body<T: Float>(args: ($(general_kind!($kind, T),)+)) -> Result<(), Fail> {
            let ($($arg,)+) = args;
            $(not_null($ptr, stringify!($ptr))?;)+
            $(
                // SAFETY: pointers are checked nonnull; the caller provides readable buffers.
                let $input = unsafe { slice_in($input, $len, stringify!($len))? };
            )*
            buffer_len($output, $capacity, stringify!($capacity))?;
            // SAFETY: the caller provides disjoint writable storage of the checked length.
            let $output = unsafe { core::slice::from_raw_parts_mut($output, $capacity) };
            $value
        }
    };

    ($body:ident, ($($arg:ident: $kind:ident),+), [$($ptr:ident),+], [$($input:ident: $len:ident),+], [$($out:ident: $v:ident),+], $value:expr) => {
        unsafe fn $body<T: Float>(args: ($(general_kind!($kind, T),)+)) -> Result<(), Fail> {
            let ($($arg,)+) = args;
            $(not_null($ptr, stringify!($ptr))?;)+
            $(
                // SAFETY: the caller provides readable storage; all pointers were checked nonnull.
                let $input = unsafe { slice_in($input, $len, stringify!($len))? };
            )+
            let [$($v),+] = $value;
            $(
                // SAFETY: the caller provides disjoint writable storage, checked nonnull above.
                unsafe { $out.write($v) };
            )+
            Ok(())
        }
    };

    ($($body:ident, $f:path, ($($arg:ident),*));+) => {$(
        unsafe fn $body<T: Float>(net: *const RmEnergybasicTwoNode<T>, $($arg: T,)* out: *mut [T; 2]) -> Result<(), Fail> {
            not_null(net, "net")?;
            not_null(out, "out")?;
            // SAFETY: net is nonnull and the caller guarantees a readable network.
            let net = two_node_in(unsafe { &*net });
            let value = $f(&net, $($arg),*)?;
            // SAFETY: out is nonnull and the caller guarantees writable storage.
            unsafe { out.write(value) };
            Ok(())
        }
    )+};
}
network_body! { steady_body, rc2::two_node_steady, (t_out, q_air, q_mass); tau_body, rc2::two_node_time_constants, () }

unsafe fn step_body<T: Float>(
    net: *const RmEnergybasicTwoNode<T>,
    dt: T,
    state: *const [T; 2],
    t_out: T,
    q_air: T,
    q_mass: T,
    out: *mut [T; 2],
) -> Result<(), Fail> {
    not_null(net, "net")?;
    not_null(state, "state")?;
    not_null(out, "out")?;
    // SAFETY: net is nonnull and the caller guarantees a readable network.
    let net = two_node_in(unsafe { &*net });
    // SAFETY: state is nonnull and the caller guarantees a readable pair.
    let state = unsafe { *state };
    let value = rc2::two_node_step(&net, dt, state, t_out, q_air, q_mass)?;
    // SAFETY: out is nonnull and the caller guarantees writable storage.
    unsafe { out.write(value) };
    Ok(())
}

unsafe fn fit_body<T: Float>(
    dp: *const T,
    dp_len: usize,
    q: *const T,
    q_len: usize,
    out: *mut RmEnergybasicPowerLawFit<T>,
) -> Result<(), Fail> {
    not_null(dp, "dp")?;
    not_null(q, "q")?;
    not_null(out, "out")?;
    // SAFETY: dp is nonnull and the caller guarantees its readable length.
    let dp = unsafe { slice_in(dp, dp_len, "dp_len")? };
    // SAFETY: q is nonnull and the caller guarantees its readable length.
    let q = unsafe { slice_in(q, q_len, "q_len")? };
    let value = fit_out(&fit::power_law_fit(dp, q)?);
    // SAFETY: out is nonnull and the caller guarantees writable storage.
    unsafe { out.write(value) };
    Ok(())
}

unsafe fn hourly_body<T: Float>(
    temps: *const T,
    n: usize,
    base: T,
    out: *mut T,
    f: fn(&[T], T) -> Result<T, Error>,
) -> Result<(), Fail> {
    not_null(temps, "temps")?;
    not_null(out, "out")?;
    // SAFETY: temps is nonnull and the caller guarantees its readable length.
    let temps = unsafe { slice_in(temps, n, "n")? };
    let value = f(temps, base)?;
    // SAFETY: out is nonnull and the caller guarantees writable storage.
    unsafe { out.write(value) };
    Ok(())
}

unsafe fn hdd_body<T: Float>(temps: *const T, n: usize, base: T, out: *mut T) -> Result<(), Fail> {
    // SAFETY: forwarded caller guarantees are checked by hourly_body.
    unsafe { hourly_body(temps, n, base, out, series::hdd_hourly) }
}
unsafe fn cdd_body<T: Float>(temps: *const T, n: usize, base: T, out: *mut T) -> Result<(), Fail> {
    // SAFETY: forwarded caller guarantees are checked by hourly_body.
    unsafe { hourly_body(temps, n, base, out, series::cdd_hourly) }
}

unsafe fn sum_body<T: Float>(
    days: *const [T; 2],
    n: usize,
    base: T,
    kind: i32,
    method: i32,
    out: *mut T,
) -> Result<(), Fail> {
    not_null(days, "days")?;
    not_null(out, "out")?;
    // SAFETY: days is nonnull and the caller guarantees its readable length in pairs.
    let days = unsafe { slice_in(days, n, "n")? };
    let kind = kind_of(kind)?;
    let method = method_of(method)?;
    let value = series::degree_day_sum(days, base, kind, method)?;
    // SAFETY: out is nonnull and the caller guarantees writable storage.
    unsafe { out.write(value) };
    Ok(())
}

network_body! { regression_body, (t_mean: slice, t_mean_len: len, energy: slice, energy_len: len, base: real, kind: code, intercept: real_out, slope: real_out, r_squared: real_out), [t_mean, energy, intercept, slope, r_squared], [t_mean: t_mean_len, energy: energy_len], [intercept: a, slope: b, r_squared: r], fit::degree_day_regression(t_mean, energy, base, kind_of(kind)?)? }
general! { "Reads matching temperature and energy slices; writes intercept, slope and R squared.", rm_energybasic_degree_day_regression, rm_energybasic_degree_day_regression_f32, regression_body, (t_mean: slice, t_mean_len: len, energy: slice, energy_len: len, base: real, kind: code, intercept: real_out, slope: real_out, r_squared: real_out) }
network_body! { variable_body, (t_mean: slice, t_mean_len: len, energy: slice, energy_len: len, kind: code, base_lo: real, base_hi: real, steps: len, base_out: real_out, intercept: real_out, slope: real_out, r_squared: real_out), [t_mean, energy, base_out, intercept, slope, r_squared], [t_mean: t_mean_len, energy: energy_len], [base_out: base_result, intercept: a, slope: b, r_squared: r], fit::variable_base_fit(t_mean, energy, kind_of(kind)?, base_lo, base_hi, steps)? }
general! { "Reads matching temperature and energy slices; writes base, intercept, slope and R squared.", rm_energybasic_variable_base_fit, rm_energybasic_variable_base_fit_f32, variable_body, (t_mean: slice, t_mean_len: len, energy: slice, energy_len: len, kind: code, base_lo: real, base_hi: real, steps: len, base_out: real_out, intercept: real_out, slope: real_out, r_squared: real_out) }
network_body! { decay_body, (times: slice, times_len: len, conc: slice, conc_len: len, c_out: real, out: real_out), [times, conc, out], [times: times_len, conc: conc_len], [out: value], [infiltration::ach_from_decay_series(times, conc, c_out)?] }
general! { "Reads matching time and concentration slices; writes the decay rate per time unit.", rm_energybasic_ach_from_decay_series, rm_energybasic_ach_from_decay_series_f32, decay_body, (times: slice, times_len: len, conc: slice, conc_len: len, c_out: real, out: real_out) }
network_body! { hitchin_body, (months: pairs, n: len, base: real, k: real, kind: code, out: real_out), [months, out], [months: n], [out: value], [monthly::degree_days_hitchin_months(months, base, k, kind_of(kind)?)?] }
general! { "Reads n pairs [mean temperature, days]; writes their Hitchin degree-day sum.", rm_energybasic_degree_days_hitchin_months, rm_energybasic_degree_days_hitchin_months_f32, hitchin_body, (months: pairs, n: len, base: real, k: real, kind: code, out: real_out) }

general! { "Reads one network; writes one pair [air, mass] of steady temperatures.", rm_energybasic_two_node_steady, rm_energybasic_two_node_steady_f32, steady_body, (net: net, t_out: real, q_air: real, q_mass: real, out: pair_out) }
general! { "Reads one network; writes one pair [long, short] of time constants.", rm_energybasic_two_node_time_constants, rm_energybasic_two_node_time_constants_f32, tau_body, (net: net, out: pair_out) }
general! { "Reads one network and one state pair [air, mass]; writes one pair [air, mass] after dt.", rm_energybasic_two_node_step, rm_energybasic_two_node_step_f32, step_body, (net: net, dt: real, state: pair_in, t_out: real, q_air: real, q_mass: real, out: pair_out) }
general! { "Reads `dp_len` pressures and `q_len` flows in matching order; writes one fit struct.", rm_energybasic_power_law_fit, rm_energybasic_power_law_fit_f32, fit_body, (dp: slice, dp_len: len, q: slice, q_len: len, out: fit_out) }
general! { "Reads n hourly temperatures in time order; writes one heating degree-day sum.", rm_energybasic_hdd_hourly, rm_energybasic_hdd_hourly_f32, hdd_body, (temps: slice, n: len, base: real, out: real_out) }
general! { "Reads n hourly temperatures in time order; writes one cooling degree-day sum.", rm_energybasic_cdd_hourly, rm_energybasic_cdd_hourly_f32, cdd_body, (temps: slice, n: len, base: real, out: real_out) }
general! { "Reads n daily pairs `[t_min, t_max]`; writes one degree-day sum selected by kind and method.", rm_energybasic_degree_day_sum, rm_energybasic_degree_day_sum_f32, sum_body, (days: pairs, n: len, base: real, kind: code, method: code, out: real_out) }

macro_rules! direct {
    ($doc:literal, $f64:ident, $f32:ident, $path:path, ($($arg:ident: $kind:ident),+) -> $out:ident) => {
        direct!(@one $doc, $f64, f64, $path, ($($arg: $kind),+) -> $out);
        direct!(@one $doc, $f32, f32, $path, ($($arg: $kind),+) -> $out);
    };
    (@one $doc:literal, $name:ident, $t:ty, $path:path, ($($arg:ident: $kind:ident),+) -> $out:ident) => {
        #[doc = $doc]
        /// Writes `out` only on success (code 0); leaves it unchanged on error.
        ///
        /// # Safety
        /// A nonnull `out` must be aligned, writable and valid for one output value.
        /// `detail` is null, or aligned and valid for a write of one struct, and it
        /// does not overlap another argument. The library does not check overlap.
        /// A thread or task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: kind!($kind, $t)),+, out: *mut kind!($out, $t), detail: *mut RmEnergybasicErrorDetail) -> i32 {
            finish(guard(&[$(stringify!($arg)),+, "out"], || {
                not_null(out, "out")?;
                let value = $path($($arg),+)?;
                // SAFETY: the caller guarantees a valid output pointer, checked nonnull above.
                unsafe { *out = value; }
                Ok(())
            }), detail)
        }
    };
}

direct! { "The heating degree days of one day by the mean method, `max(base - (t_min + t_max) / 2, 0)`. One temperature unit throughout; the result is in degree days.", rm_energybasic_hdd_mean, rm_energybasic_hdd_mean_f32, daily::hdd_mean, (t_min: real, t_max: real, base: real) -> real }
direct! { "The cooling degree days of one day by the mean method, `max((t_min + t_max) / 2 - base, 0)`. One temperature unit throughout; the result is in degree days.", rm_energybasic_cdd_mean, rm_energybasic_cdd_mean_f32, daily::cdd_mean, (t_min: real, t_max: real, base: real) -> real }
direct! { "The heating degree days of one day by the four-case method of the UK Met Office. One temperature unit throughout; the result is in degree days.", rm_energybasic_hdd_met_office, rm_energybasic_hdd_met_office_f32, daily::hdd_met_office, (t_min: real, t_max: real, base: real) -> real }
direct! { "The cooling degree days of one day by the four-case method of the UK Met Office. One temperature unit throughout; the result is in degree days.", rm_energybasic_cdd_met_office, rm_energybasic_cdd_met_office_f32, daily::cdd_met_office, (t_min: real, t_max: real, base: real) -> real }
direct! { "Heating degree days: the period mean of `max(base - (mean + amp sin(theta)), 0)`. One temperature unit throughout; the result is in degree days.", rm_energybasic_hdd_single_sine, rm_energybasic_hdd_single_sine_f32, sine::hdd_single_sine, (t_min: real, t_max: real, base: real) -> real }
direct! { "Cooling degree days: the period mean of `max(mean + amp sin(theta) - base, 0)`. One temperature unit throughout; the result is in degree days.", rm_energybasic_cdd_single_sine, rm_energybasic_cdd_single_sine_f32, sine::cdd_single_sine, (t_min: real, t_max: real, base: real) -> real }
direct! { "Heating degree days by `0.5 * single(t_min, t_max) + 0.5 * single(t_min_next, t_max)`. One temperature unit throughout; the result is in degree days.", rm_energybasic_hdd_double_sine, rm_energybasic_hdd_double_sine_f32, sine::hdd_double_sine, (t_min: real, t_max: real, t_min_next: real, base: real) -> real }
direct! { "Cooling degree days by `0.5 * single(t_min, t_max) + 0.5 * single(t_min_next, t_max)`. One temperature unit throughout; the result is in degree days.", rm_energybasic_cdd_double_sine, rm_energybasic_cdd_double_sine_f32, sine::cdd_double_sine, (t_min: real, t_max: real, t_min_next: real, base: real) -> real }
direct! { "Cooling degree days with the temperature capped at `upper` (horizontal cutoff). One temperature unit throughout; the result is in degree days.", rm_energybasic_cdd_single_sine_horizontal, rm_energybasic_cdd_single_sine_horizontal_f32, sine::cdd_single_sine_horizontal, (t_min: real, t_max: real, base: real, upper: real) -> real }
direct! { "Cooling degree days with no contribution while temperature exceeds `upper`. One temperature unit throughout; the result is in degree days.", rm_energybasic_cdd_single_sine_vertical, rm_energybasic_cdd_single_sine_vertical_f32, sine::cdd_single_sine_vertical, (t_min: real, t_max: real, base: real, upper: real) -> real }
direct! { "Mean of horizontal cutoffs for `(t_min, t_max)` and `(t_min_next, t_max)`. One temperature unit throughout; the result is in degree days.", rm_energybasic_cdd_double_sine_horizontal, rm_energybasic_cdd_double_sine_horizontal_f32, sine::cdd_double_sine_horizontal, (t_min: real, t_max: real, t_min_next: real, base: real, upper: real) -> real }
direct! { "Mean of vertical cutoffs for `(t_min, t_max)` and `(t_min_next, t_max)`. One temperature unit throughout; the result is in degree days.", rm_energybasic_cdd_double_sine_vertical, rm_energybasic_cdd_double_sine_vertical_f32, sine::cdd_double_sine_vertical, (t_min: real, t_max: real, t_min_next: real, base: real, upper: real) -> real }
direct! { "The monthly heating degree days of Erbs, `sigma * N^(3/2) * (h / 2 + ln(exp(-a h) + exp(a h)) / (2 a))` with `a = 1.698`, `N = days` and `h = (base - t_mean) / (sigma * sqrt(days))`. One temperature unit throughout; the result is in degree days for the month.", rm_energybasic_hdd_monthly_erbs, rm_energybasic_hdd_monthly_erbs_f32, monthly::hdd_monthly_erbs, (t_mean: real, sigma: real, base: real, days: real) -> real }
direct! { "The monthly cooling degree days of Erbs, `sigma * N^(3/2) * (h / 2 + ln(exp(-a h) + exp(a h)) / (2 a))` with `a = 1.698`, `N = days` and `h = (t_mean - base) / (sigma * sqrt(days))`. One temperature unit throughout; the result is in degree days for the month.", rm_energybasic_cdd_monthly_erbs, rm_energybasic_cdd_monthly_erbs_f32, monthly::cdd_monthly_erbs, (t_mean: real, sigma: real, base: real, days: real) -> real }
direct! { "Returns the balance-point temperature, `t_set - gains / ua`. Use consistent temperature, power and energy units; one degree day is 24 degree hours.", rm_energybasic_balance_point, rm_energybasic_balance_point_f32, balance::balance_point, (t_set: real, gains: real, ua: real) -> real }
direct! { "Returns degree-day energy, `24 * ua * degree_days / efficiency`. Use consistent temperature, power and energy units; one degree day is 24 degree hours.", rm_energybasic_degree_day_energy, rm_energybasic_degree_day_energy_f32, balance::degree_day_energy, (ua: real, degree_days: real, efficiency: real) -> real }
direct! { "Returns the heat loss coefficient, `energy * efficiency / (24 * degree_days)`. Use consistent temperature, power and energy units; one degree day is 24 degree hours.", rm_energybasic_ua_from_energy, rm_energybasic_ua_from_energy_f32, balance::ua_from_energy, (energy: real, degree_days: real, efficiency: real) -> real }
direct! { "The time constant `r c` of the node. Use consistent energy, temperature and time units.", rm_energybasic_rc1_time_constant, rm_energybasic_rc1_time_constant_f32, rc1::rc1_time_constant, (r: real, c: real) -> real }
direct! { "The steady temperature `t_out + r q` of the node. Use consistent energy, temperature and time units.", rm_energybasic_rc1_steady, rm_energybasic_rc1_steady_f32, rc1::rc1_steady, (r: real, t_out: real, q: real) -> real }
direct! { "The node temperature after one time step `dt` from `t0`, with `t_out` and `q` constant over the step: `t_ss + (t0 - t_ss) exp(-dt / (r c))`. Use consistent energy, temperature and time units.", rm_energybasic_rc1_step, rm_energybasic_rc1_step_f32, rc1::rc1_step, (r: real, c: real, dt: real, t0: real, t_out: real, q: real) -> real }
direct! { "The constant heat input over one time step `dt` that takes the node from `t0` to `t_set` at the end of the step. Use consistent energy, temperature and time units.", rm_energybasic_rc1_heat_for_setpoint, rm_energybasic_rc1_heat_for_setpoint_f32, rc1::rc1_heat_for_setpoint, (r: real, c: real, dt: real, t0: real, t_out: real, t_set: real) -> real }
direct! { "Returns the Sherman-Grimsrud flow, `ela * sqrt(c_stack * |dt| + c_wind * wind²)`. Units must agree with the coefficients; flow is volume per second and air changes are per hour.", rm_energybasic_sherman_grimsrud_flow, rm_energybasic_sherman_grimsrud_flow_f32, infiltration::sherman_grimsrud_flow, (ela: real, dt: real, wind: real, c_stack: real, c_wind: real) -> real }
direct! { "Returns the enhanced flow, `sqrt(qs² + qw²)`, where `qs = c * c_stack * |dt|^n` and `qw = c * c_wind * (shelter * wind)^(2n)`. Units must agree with the coefficients; flow is volume per second and air changes are per hour.", rm_energybasic_enhanced_flow, rm_energybasic_enhanced_flow_f32, infiltration::enhanced_flow, (c: real, n: real, dt: real, wind: real, c_stack: real, c_wind: real, shelter: real) -> real }
direct! { "Returns air changes per hour, `3600 * flow / volume`. Units must agree with the coefficients; flow is volume per second and air changes are per hour.", rm_energybasic_air_changes_per_hour, rm_energybasic_air_changes_per_hour_f32, infiltration::air_changes_per_hour, (flow: real, volume: real) -> real }
direct! { "The stack pressure difference `rho_out g height (t_in - t_out) / t_in`. Use consistent units; stack temperatures are absolute.", rm_energybasic_stack_pressure, rm_energybasic_stack_pressure_f32, power_law::stack_pressure, (rho_out: real, g: real, height: real, t_in: real, t_out: real) -> real }
direct! { "The wind pressure difference `rho cp speed^2 / 2`. Use consistent units; stack temperatures are absolute.", rm_energybasic_wind_pressure, rm_energybasic_wind_pressure_f32, power_law::wind_pressure, (rho: real, cp: real, speed: real) -> real }
direct! { "The power-law flow `sign(dp) c |dp|^n`. Use consistent units; stack temperatures are absolute.", rm_energybasic_power_law_flow, rm_energybasic_power_law_flow_f32, power_law::power_law_flow, (c: real, n: real, dp: real) -> real }
direct! { "The leakage area `c dp_ref^n sqrt(rho / (2 dp_ref)) / cd` at a reference pressure. Use consistent units; stack temperatures are absolute.", rm_energybasic_leakage_area, rm_energybasic_leakage_area_f32, power_law::leakage_area, (c: real, n: real, dp_ref: real, rho: real, cd: real) -> real }
direct! { "The superposition `(q_stack^(1/n) + q_wind^(1/n) + b (q_stack q_wind)^(1/(2n)))^n`. Use consistent units; stack temperatures are absolute.", rm_energybasic_superpose_flows, rm_energybasic_superpose_flows_f32, power_law::superpose_flows, (q_stack: real, q_wind: real, n: real, b: real) -> real }

direct! { "See the core `hdd_single_triangle` contract.", rm_energybasic_hdd_single_triangle, rm_energybasic_hdd_single_triangle_f32, daily::hdd_single_triangle, (t_min: real, t_max: real, base: real) -> real }
direct! { "See the core `hdd_double_triangle` contract.", rm_energybasic_hdd_double_triangle, rm_energybasic_hdd_double_triangle_f32, daily::hdd_double_triangle, (t_min: real, t_max: real, t_min_next: real, base: real) -> real }
direct! { "See the core `cdd_single_triangle` contract.", rm_energybasic_cdd_single_triangle, rm_energybasic_cdd_single_triangle_f32, daily::cdd_single_triangle, (t_min: real, t_max: real, base: real) -> real }
direct! { "See the core `cdd_double_triangle` contract.", rm_energybasic_cdd_double_triangle, rm_energybasic_cdd_double_triangle_f32, daily::cdd_double_triangle, (t_min: real, t_max: real, t_min_next: real, base: real) -> real }
direct! { "See the core `ach_from_decay` contract.", rm_energybasic_ach_from_decay, rm_energybasic_ach_from_decay_f32, infiltration::ach_from_decay, (c0: real, c1: real, c_out: real, dt: real) -> real }
direct! { "See the core `ach_from_constant_injection` contract.", rm_energybasic_ach_from_constant_injection, rm_energybasic_ach_from_constant_injection_f32, infiltration::ach_from_constant_injection, (rate: real, conc: real, c_out: real, volume: real) -> real }
direct! { "See the core `hdd_monthly_hitchin` contract.", rm_energybasic_hdd_monthly_hitchin, rm_energybasic_hdd_monthly_hitchin_f32, monthly::hdd_monthly_hitchin, (t_mean: real, base: real, k: real, days: real) -> real }
direct! { "See the core `cdd_monthly_hitchin` contract.", rm_energybasic_cdd_monthly_hitchin, rm_energybasic_cdd_monthly_hitchin_f32, monthly::cdd_monthly_hitchin, (t_mean: real, base: real, k: real, days: real) -> real }

/// C layout of the ISO 13790 5R1C building, in core field order.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmEnergybasicFiveRoneC<T> {
    /// Ventilation conductance.
    pub h_ve: T,
    /// Air to surface conductance.
    pub h_is: T,
    /// Window conductance.
    pub h_w: T,
    /// Surface to mass conductance.
    pub h_ms: T,
    /// Mass to outside conductance.
    pub h_em: T,
    /// Mass heat capacity.
    pub c_m: T,
}

/// C layout of the 5R1C inputs, in core field order.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmEnergybasicFiveRoneCInput<T> {
    /// Supply air temperature.
    pub t_sup: T,
    /// Outside temperature.
    pub t_ext: T,
    /// Heat flow into the air node.
    pub phi_air: T,
    /// Heat flow into the surface node.
    pub phi_surface: T,
    /// Heat flow into the mass node.
    pub phi_mass: T,
}

/// C layout of the 5R1C state, in core field order.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmEnergybasicFiveRoneCState<T> {
    /// Mass temperature at the end of the step.
    pub mass_end: T,
    /// Mass temperature mean over the step.
    pub mass_mean: T,
    /// Surface temperature.
    pub surface: T,
    /// Air temperature.
    pub air: T,
}

fn five_in<T: Float>(
    b: &RmEnergybasicFiveRoneC<T>,
    i: &RmEnergybasicFiveRoneCInput<T>,
) -> (FiveRoneC<T>, FiveRoneCInput<T>) {
    (
        FiveRoneC {
            h_ve: b.h_ve,
            h_is: b.h_is,
            h_w: b.h_w,
            h_ms: b.h_ms,
            h_em: b.h_em,
            c_m: b.c_m,
        },
        FiveRoneCInput {
            t_sup: i.t_sup,
            t_ext: i.t_ext,
            phi_air: i.phi_air,
            phi_surface: i.phi_surface,
            phi_mass: i.phi_mass,
        },
    )
}

macro_rules! five_export {
    ($doc:literal, $f64:ident, $f32:ident, $core:path) => {
        five_export!(@one $doc, $f64, f64, $core);
        five_export!(@one $doc, $f32, f32, $core);
    };
    (@one $doc:literal, $name:ident, $t:ty, $core:path) => {
        #[doc = $doc]
        /// Writes `out` only on success (code 0).
        /// # Safety
        /// Nonnull pointers must be aligned and valid: `building` and `input` readable, `out` writable.
        /// `detail` is null or valid for one struct write; no argument overlaps another.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(building: *const RmEnergybasicFiveRoneC<$t>, dt: $t, mass: $t, input: *const RmEnergybasicFiveRoneCInput<$t>, out: *mut RmEnergybasicFiveRoneCState<$t>, detail: *mut RmEnergybasicErrorDetail) -> i32 {
            finish(guard(&["building", "dt", "mass", "input", "out"], || {
                not_null(building, "building")?;
                not_null(input, "input")?;
                not_null(out, "out")?;
                // SAFETY: both pointers are nonnull and the caller guarantees readable values.
                let (b, i) = five_in(unsafe { &*building }, unsafe { &*input });
                let s = $core(&b, dt, mass, &i)?;
                // SAFETY: out is nonnull and the caller guarantees writable storage.
                unsafe { out.write(RmEnergybasicFiveRoneCState { mass_end: s.mass_end, mass_mean: s.mass_mean, surface: s.surface, air: s.air }) };
                Ok(())
            }), detail)
        }
    };
}
five_export! { "Crank-Nicolson step of the 5R1C model; reads one building and one input, writes one state.", rm_energybasic_iso13790_5r1c_step_cn, rm_energybasic_iso13790_5r1c_step_cn_f32, iso13790::iso13790_5r1c_step_cn }
five_export! { "Exact step of the 5R1C mass node; reads one building and one input, writes one state.", rm_energybasic_iso13790_5r1c_step_exact, rm_energybasic_iso13790_5r1c_step_exact_f32, iso13790::iso13790_5r1c_step_exact }

macro_rules! demand_export {
    ($f64:ident, $f32:ident) => {
        demand_export!(@one $f64, f64);
        demand_export!(@one $f32, f32);
    };
    (@one $name:ident, $t:ty) => {
        /// Heat flow that holds the air at `set_air` over one Crank-Nicolson step of the 5R1C model.
        /// Writes `out` only on success (code 0).
        /// # Safety
        /// Nonnull pointers must be aligned and valid: `building` and `input` readable, `out` writable.
        /// `detail` is null or valid for one struct write; no argument overlaps another.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(building: *const RmEnergybasicFiveRoneC<$t>, dt: $t, mass: $t, input: *const RmEnergybasicFiveRoneCInput<$t>, set_air: $t, out: *mut $t, detail: *mut RmEnergybasicErrorDetail) -> i32 {
            finish(guard(&["building", "dt", "mass", "input", "set_air", "out"], || {
                not_null(building, "building")?;
                not_null(input, "input")?;
                not_null(out, "out")?;
                // SAFETY: both pointers are nonnull and the caller guarantees readable values.
                let (b, i) = five_in(unsafe { &*building }, unsafe { &*input });
                let v = iso13790::iso13790_5r1c_demand_cn(&b, dt, mass, &i, set_air)?;
                // SAFETY: out is nonnull and the caller guarantees writable storage.
                unsafe { out.write(v) };
                Ok(())
            }), detail)
        }
    };
}
demand_export! { rm_energybasic_iso13790_5r1c_demand_cn, rm_energybasic_iso13790_5r1c_demand_cn_f32 }

/// C layout of the heating of one building for one year; the arrays start with January.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmEnergybasicHeatingYear<T> {
    /// Base temperature in degC.
    pub base_temperature: T,
    /// Heating degree days of each month in K d.
    pub degree_days: [T; 12],
    /// Heating degree days of the year in K d.
    pub degree_days_year: T,
    /// Energy that the heating system uses in each month, in kWh.
    pub energy_kwh_months: [T; 12],
    /// Energy that the heating system uses in the year, in kWh.
    pub energy_kwh_year: T,
    /// Heat that the building needs in the year, in kWh.
    pub heat_kwh_year: T,
    /// Mean heat power over the year in W.
    pub mean_power_w: T,
}

/// C layout of the heat and the energy of a year from its degree days.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmEnergybasicHeatingDegreeDays<T> {
    /// Heat that the building needs in kWh.
    pub heat_kwh: T,
    /// Energy that the heating system uses in kWh.
    pub energy_kwh: T,
}

macro_rules! heating_year_export {
    ($f64:ident, $f32:ident) => {
        heating_year_export!(@one $f64, f64);
        heating_year_export!(@one $f32, f32);
    };
    (@one $name:ident, $t:ty) => {
        /// Heating energy of a building for a year; reads 12 monthly means and 12 sigmas, writes one record.
        /// Writes `out` only on success (code 0).
        /// # Safety
        /// Nonnull pointers must be aligned and valid: the two lists readable for their lengths, `out` writable.
        /// `detail` is null or valid for one struct write; no argument overlaps another.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(mean_temperatures: *const $t, mean_temperatures_len: usize, daily_sigmas: *const $t, daily_sigmas_len: usize, leap_year: i32, t_set: $t, gains: $t, ua: $t, efficiency: $t, out: *mut RmEnergybasicHeatingYear<$t>, detail: *mut RmEnergybasicErrorDetail) -> i32 {
            finish(guard(&["mean_temperatures", "mean_temperatures_len", "daily_sigmas", "daily_sigmas_len", "leap_year", "t_set", "gains", "ua", "efficiency", "out"], || {
                not_null(mean_temperatures, "mean_temperatures")?;
                not_null(daily_sigmas, "daily_sigmas")?;
                not_null(out, "out")?;
                // SAFETY: the pointer is nonnull and the caller guarantees its readable length.
                let means = unsafe { slice_in(mean_temperatures, mean_temperatures_len, "mean_temperatures_len")? };
                // SAFETY: the pointer is nonnull and the caller guarantees its readable length.
                let sigmas = unsafe { slice_in(daily_sigmas, daily_sigmas_len, "daily_sigmas_len")? };
                if means.len() != 12 {
                    return Err(Fail::Core(Error::InvalidInput { name: "mean_temperatures_len", reason: "must be 12" }));
                }
                if sigmas.len() != 12 {
                    return Err(Fail::Core(Error::InvalidInput { name: "daily_sigmas_len", reason: "must be 12" }));
                }
                let means: [$t; 12] = array_from(means, "mean_temperatures_len")?;
                let sigmas: [$t; 12] = array_from(sigmas, "daily_sigmas_len")?;
                let y = whole_task::heating_energy_year(&means, &sigmas, leap_year != 0, t_set, gains, ua, efficiency)?;
                // SAFETY: out is nonnull and the caller guarantees writable storage.
                unsafe { out.write(RmEnergybasicHeatingYear {
                    base_temperature: y.base_temperature,
                    degree_days: y.degree_days,
                    degree_days_year: y.degree_days_year,
                    energy_kwh_months: y.energy_kwh_months,
                    energy_kwh_year: y.energy_kwh_year,
                    heat_kwh_year: y.heat_kwh_year,
                    mean_power_w: y.mean_power_w,
                }) };
                Ok(())
            }), detail)
        }
    };
}
heating_year_export! { rm_energybasic_heating_energy_year, rm_energybasic_heating_energy_year_f32 }

macro_rules! heating_dd_export {
    ($f64:ident, $f32:ident) => {
        heating_dd_export!(@one $f64, f64);
        heating_dd_export!(@one $f32, f32);
    };
    (@one $name:ident, $t:ty) => {
        /// Heat and energy of a year from its degree days; writes one record.
        /// Writes `out` only on success (code 0).
        /// # Safety
        /// A nonnull `out` must be aligned and writable.
        /// `detail` is null or valid for one struct write; no argument overlaps another.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(degree_days_year: $t, ua: $t, efficiency: $t, out: *mut RmEnergybasicHeatingDegreeDays<$t>, detail: *mut RmEnergybasicErrorDetail) -> i32 {
            finish(guard(&["degree_days_year", "ua", "efficiency", "out"], || {
                not_null(out, "out")?;
                let (heat_kwh, energy_kwh) = whole_task::heating_energy_from_degree_days(degree_days_year, ua, efficiency)?;
                // SAFETY: out is nonnull and the caller guarantees writable storage.
                unsafe { out.write(RmEnergybasicHeatingDegreeDays { heat_kwh, energy_kwh }) };
                Ok(())
            }), detail)
        }
    };
}
heating_dd_export! { rm_energybasic_heating_energy_from_degree_days, rm_energybasic_heating_energy_from_degree_days_f32 }

macro_rules! split_export {
    ($f64:ident, $f32:ident) => {
        split_export!(@one $f64, f64);
        split_export!(@one $f32, f32);
    };
    (@one $name:ident, $t:ty) => {
        /// Splits internal and solar gains into the air, surface and mass shares; writes three values.
        /// Writes `out` only on success (code 0).
        /// # Safety
        /// A nonnull `out` must be aligned and writable for three values.
        /// `detail` is null or valid for one struct write; no argument overlaps another.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(phi_int: $t, phi_sol: $t, air_fraction: $t, a_m: $t, a_t: $t, h_w: $t, h_surface: $t, out: *mut [$t; 3], detail: *mut RmEnergybasicErrorDetail) -> i32 {
            finish(guard(&["phi_int", "phi_sol", "air_fraction", "a_m", "a_t", "h_w", "h_surface", "out"], || {
                not_null(out, "out")?;
                let v = iso13790::iso13790_gain_split(phi_int, phi_sol, air_fraction, a_m, a_t, h_w, h_surface)?;
                // SAFETY: out is nonnull and the caller guarantees writable storage.
                unsafe { out.write(v) };
                Ok(())
            }), detail)
        }
    };
}
split_export! { rm_energybasic_iso13790_gain_split, rm_energybasic_iso13790_gain_split_f32 }

/// Largest node count of the C and WebAssembly `rc_network` functions.
pub const RM_ENERGYBASIC_RC_NETWORK_MAX_NODES: usize = 8;

fn item<T: Copy>(items: &[T], index: usize, name: &'static str) -> Result<T, Fail> {
    items
        .get(index)
        .copied()
        .ok_or(Fail::Core(Error::InvalidInput {
            name,
            reason: "the checked length was short",
        }))
}

fn array_from<T: Copy, const N: usize>(items: &[T], name: &'static str) -> Result<[T; N], Fail> {
    let first = item(items, 0, name)?;
    let mut out = [first; N];
    for (index, slot) in out.iter_mut().enumerate().skip(1) {
        *slot = item(items, index, name)?;
    }
    Ok(out)
}

fn matrix_from<T: Copy, const N: usize>(
    items: &[T],
    name: &'static str,
) -> Result<[[T; N]; N], Fail> {
    let first = item(items, 0, name)?;
    let mut out = [[first; N]; N];
    for (i, row) in out.iter_mut().enumerate() {
        for (j, slot) in row.iter_mut().enumerate() {
            let index = i
                .checked_mul(N)
                .and_then(|base| base.checked_add(j))
                .ok_or(Error::InvalidInput {
                    name,
                    reason: "the checked length was short",
                })?;
            *slot = item(items, index, name)?;
        }
    }
    Ok(out)
}

unsafe fn rc_net<T: Float, const N: usize>(
    cap: *const T,
    g_out: *const T,
    g: *const T,
) -> Result<RcNetwork<T, N>, Fail> {
    not_null(cap, "capacitance")?;
    not_null(g_out, "g_out")?;
    not_null(g, "g")?;
    // SAFETY: cap is nonnull and the caller guarantees N readable values.
    let cap = unsafe { slice_in(cap, N, "n")? };
    // SAFETY: g_out is nonnull and the caller guarantees N readable values.
    let g_out = unsafe { slice_in(g_out, N, "n")? };
    // SAFETY: g is nonnull and the caller guarantees N * N readable values.
    let g = unsafe { slice_in(g, N * N, "n")? };
    Ok(RcNetwork {
        capacitance: array_from(cap, "n")?,
        g_out: array_from(g_out, "n")?,
        g: matrix_from(g, "n")?,
    })
}

unsafe fn rc_vec<T: Float, const N: usize>(
    p: *const T,
    name: &'static str,
) -> Result<[T; N], Fail> {
    not_null(p, name)?;
    // SAFETY: p is nonnull and the caller guarantees N readable values.
    let s = unsafe { slice_in(p, N, "n")? };
    array_from(s, name)
}

unsafe fn rc_write<T: Float, const N: usize>(out: *mut T, v: [T; N]) -> Result<(), Fail> {
    not_null(out, "out")?;
    for (i, x) in v.into_iter().enumerate() {
        // SAFETY: out is nonnull and the caller guarantees N writable values.
        let slot = unsafe { out.add(i) };
        // SAFETY: slot is inside the N writable values.
        unsafe { slot.write(x) };
    }
    Ok(())
}

macro_rules! rc_dispatch {
    ($n:expr, $f:ident, $($arg:expr),*) => {
        match $n {
            1 => $f::<_, 1>($($arg),*), 2 => $f::<_, 2>($($arg),*), 3 => $f::<_, 3>($($arg),*), 4 => $f::<_, 4>($($arg),*),
            5 => $f::<_, 5>($($arg),*), 6 => $f::<_, 6>($($arg),*), 7 => $f::<_, 7>($($arg),*), 8 => $f::<_, 8>($($arg),*),
            _ => Err(Error::InvalidInput { name: "n", reason: "the node count is not in 1 to 8" }.into()),
        }
    };
}

unsafe fn rc_steady_n<T: Float, const N: usize>(
    cap: *const T,
    g_out: *const T,
    g: *const T,
    t_out: T,
    heat: *const T,
    out: *mut T,
) -> Result<(), Fail> {
    // SAFETY: the caller of the export guarantees the buffers; the helper checks nulls.
    let net = unsafe { rc_net::<T, N>(cap, g_out, g)? };
    // SAFETY: as above.
    let heat = unsafe { rc_vec::<T, N>(heat, "heat")? };
    let v = rc_network::rc_network_steady(&net, t_out, &heat)?;
    // SAFETY: as above.
    unsafe { rc_write(out, v) }
}

unsafe fn rc_tau_n<T: Float, const N: usize>(
    cap: *const T,
    g_out: *const T,
    g: *const T,
    out: *mut T,
) -> Result<(), Fail> {
    // SAFETY: the caller of the export guarantees the buffers; the helper checks nulls.
    let net = unsafe { rc_net::<T, N>(cap, g_out, g)? };
    let v = rc_network::rc_network_time_constants(&net)?;
    // SAFETY: as above.
    unsafe { rc_write(out, v) }
}

struct RcStep<T> {
    dt: T,
    state: *const T,
    t_out: T,
    heat: *const T,
    out: *mut T,
    exact: bool,
}

unsafe fn rc_step_body<T: Float, const N: usize>(
    cap: *const T,
    g_out: *const T,
    g: *const T,
    step: &RcStep<T>,
) -> Result<(), Fail> {
    // SAFETY: the caller of the export guarantees the buffers; the helper checks nulls.
    let net = unsafe { rc_net::<T, N>(cap, g_out, g)? };
    // SAFETY: as above.
    let state = unsafe { rc_vec::<T, N>(step.state, "state")? };
    // SAFETY: as above.
    let heat = unsafe { rc_vec::<T, N>(step.heat, "heat")? };
    let v = if step.exact {
        rc_network::rc_network_step_exact(&net, step.dt, &state, step.t_out, &heat)?
    } else {
        rc_network::rc_network_step_cn(&net, step.dt, &state, step.t_out, &heat)?
    };
    // SAFETY: as above.
    unsafe { rc_write(step.out, v) }
}

unsafe fn rc_step_exact_n<T: Float, const N: usize>(
    cap: *const T,
    g_out: *const T,
    g: *const T,
    dt: T,
    state: *const T,
    t_out: T,
    heat: *const T,
    out: *mut T,
) -> Result<(), Fail> {
    let step = RcStep {
        dt,
        state,
        t_out,
        heat,
        out,
        exact: true,
    };
    // SAFETY: the caller of the export guarantees the buffers.
    unsafe { rc_step_body::<T, N>(cap, g_out, g, &step) }
}

unsafe fn rc_step_cn_n<T: Float, const N: usize>(
    cap: *const T,
    g_out: *const T,
    g: *const T,
    dt: T,
    state: *const T,
    t_out: T,
    heat: *const T,
    out: *mut T,
) -> Result<(), Fail> {
    let step = RcStep {
        dt,
        state,
        t_out,
        heat,
        out,
        exact: false,
    };
    // SAFETY: the caller of the export guarantees the buffers.
    unsafe { rc_step_body::<T, N>(cap, g_out, g, &step) }
}

macro_rules! rc_kind {
    (r, $t:ty) => { $t };
    (p, $t:ty) => { *const $t };
    (o, $t:ty) => { *mut $t };
}

macro_rules! rc_export {
    ($doc:literal, $f64:ident, $f32:ident, ($($arg:ident: $kind:tt),*), $call:ident, ($($extra:expr),*)) => {
        rc_export!(@one $doc, $f64, f64, ($($arg: $kind),*), $call, ($($extra),*));
        rc_export!(@one $doc, $f32, f32, ($($arg: $kind),*), $call, ($($extra),*));
    };
    (@one $doc:literal, $name:ident, $t:ty, ($($arg:ident: $kind:tt),*), $call:ident, ($($extra:expr),*)) => {
        #[doc = $doc]
        /// `n` is 1 to 8. `capacitance`, `g_out`, `state` and `heat` hold `n` values and `g` holds `n * n`
        /// values in row-major order; `out` holds `n` values. Writes `out` only on success.
        /// # Safety
        /// Nonnull pointers must be aligned and valid for the lengths above; outputs must not overlap inputs.
        /// `detail` is null or valid for one struct write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(n: usize, $($arg: rc_kind!($kind, $t)),*, detail: *mut RmEnergybasicErrorDetail) -> i32 {
            finish(guard(&["n", $(stringify!($arg)),*], || {
                // SAFETY: the caller guarantees valid buffers; the body checks nulls first.
                unsafe { rc_dispatch!(n, $call, $($arg),* $(, $extra)*) }
            }), detail)
        }
    };
}
rc_export! { "Steady node temperatures of an N-node network.", rm_energybasic_rc_network_steady, rm_energybasic_rc_network_steady_f32, (capacitance: p, g_out: p, g: p, t_out: r, heat: p, out: o), rc_steady_n, () }
rc_export! { "Time constants of an N-node network.", rm_energybasic_rc_network_time_constants, rm_energybasic_rc_network_time_constants_f32, (capacitance: p, g_out: p, g: p, out: o), rc_tau_n, () }
rc_export! { "Exact step of an N-node network.", rm_energybasic_rc_network_step_exact, rm_energybasic_rc_network_step_exact_f32, (capacitance: p, g_out: p, g: p, dt: r, state: p, t_out: r, heat: p, out: o), rc_step_exact_n, () }
rc_export! { "Crank-Nicolson step of an N-node network.", rm_energybasic_rc_network_step_cn, rm_energybasic_rc_network_step_cn_f32, (capacitance: p, g_out: p, g: p, dt: r, state: p, t_out: r, heat: p, out: o), rc_step_cn_n, () }

/// Returns the low-byte error kind from a full status code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_energybasic_error_kind(code: i32) -> i32 {
    code & 255
}

/// Returns the static, nul-terminated name of a full status code's kind.
#[unsafe(no_mangle)]
pub extern "C" fn rm_energybasic_error_kind_name(code: i32) -> *const c_char {
    match rm_energybasic_error_kind(code) {
        RM_ENERGYBASIC_OK => c"ok",
        RM_ENERGYBASIC_INVALID_INPUT => c"invalid_input",
        RM_ENERGYBASIC_NO_VALUE => c"no_value",
        RM_ENERGYBASIC_NULL_POINTER => c"null_pointer",
        RM_ENERGYBASIC_PANIC => c"panic",
        RM_ENERGYBASIC_UNKNOWN_ERROR => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}

/// Returns the static, nul-terminated meaning of an output note (kind + 256 * (input position + 1)).
#[unsafe(no_mangle)]
pub extern "C" fn rm_energybasic_note_text(note: i32) -> *const c_char {
    if note == 0 {
        return c"no note".as_ptr();
    }
    match note & 255 {
        1 if note > 0 => {
            c"near_limit: an input is near a validity limit; the value is still returned"
        }
        2 if note > 0 => c"unavailable: value and std_dev are NaN",
        _ => c"unknown note",
    }
    .as_ptr()
}

/// Returns the static, nul-terminated library version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_energybasic_version() -> *const c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast()
}

direct! { "Returns the core `wind_speed_power_law` result in caller units.", rm_energybasic_wind_speed_power_law, rm_energybasic_wind_speed_power_law_f32, power_law::wind_speed_power_law, (speed_ref: real, z_ref: real, z: real, alpha: real) -> real }
direct! { "Returns the core `wind_speed_log_law` result in caller units.", rm_energybasic_wind_speed_log_law, rm_energybasic_wind_speed_log_law_f32, power_law::wind_speed_log_law, (speed_ref: real, z_ref: real, z: real, z0: real) -> real }
direct! { "Returns the core `wind_speed_site` result in caller units.", rm_energybasic_wind_speed_site, rm_energybasic_wind_speed_site_f32, power_law::wind_speed_site, (speed_met: real, z_met: real, alpha_met: real, delta_met: real, z: real, alpha: real, delta: real) -> real }
direct! { "Returns the core `wind_pressure_at_height` result in caller units.", rm_energybasic_wind_pressure_at_height, rm_energybasic_wind_pressure_at_height_f32, power_law::wind_pressure_at_height, (rho: real, cp: real, speed_ref: real, z_ref: real, z: real, alpha: real) -> real }
network_body! { neutral_body, (leaks: triples, leaks_len: len, rho_out: real, g: real, t_in: real, t_out: real, out: real_out), [leaks, out], [leaks: leaks_len], [out: value], [power_law::neutral_level(leaks, rho_out, g, t_in, t_out)?] }
general! { "Returns the core `neutral_level` result; lengths count records.", rm_energybasic_neutral_level, rm_energybasic_neutral_level_f32, neutral_body, (leaks: triples, leaks_len: len, rho_out: real, g: real, t_in: real, t_out: real, out: real_out) }
network_body! { bins_dd_body, (bin_temps: slice, bin_temps_len: len, hours: slice, hours_len: len, base: real, kind: code, out: real_out), [bin_temps, hours, out], [bin_temps: bin_temps_len, hours: hours_len], [out: value], [series::degree_days_from_bins(bin_temps, hours, base, kind_of(kind)?)?] }
general! { "Returns the core `degree_days_from_bins` result; lengths count records.", rm_energybasic_degree_days_from_bins, rm_energybasic_degree_days_from_bins_f32, bins_dd_body, (bin_temps: slice, bin_temps_len: len, hours: slice, hours_len: len, base: real, kind: code, out: real_out) }
network_body! { bins_energy_body, (bin_temps: slice, bin_temps_len: len, hours: slice, hours_len: len, ua: real, balance: real, efficiency: real, out: real_out), [bin_temps, hours, out], [bin_temps: bin_temps_len, hours: hours_len], [out: value], [series::bin_energy(bin_temps, hours, ua, balance, efficiency)?] }
general! { "Returns the core `bin_energy` result; lengths count records.", rm_energybasic_bin_energy, rm_energybasic_bin_energy_f32, bins_energy_body, (bin_temps: slice, bin_temps_len: len, hours: slice, hours_len: len, ua: real, balance: real, efficiency: real, out: real_out) }
network_body! { @buffer simulate_body, (r: real, c: real, dt: real, t0: real, t_out: slice, t_out_len: len, q: slice, q_len: len, out: real_out, out_len: len), [t_out, q, out], [t_out: t_out_len, q: q_len], [out: out_len], { rc1::rc1_simulate(r, c, dt, t0, t_out, q, out)?; Ok(()) } }
general! { "Calls core `rc1_simulate`; output buffers follow core write semantics; lengths count records.", rm_energybasic_rc1_simulate, rm_energybasic_rc1_simulate_f32, simulate_body, (r: real, c: real, dt: real, t0: real, t_out: slice, t_out_len: len, q: slice, q_len: len, out: real_out, out_len: len) }
network_body! { @buffer setpoints_body, (r: real, c: real, dt: real, t0: real, t_out: slice, t_out_len: len, t_set: slice, t_set_len: len, out: real_out, out_len: len), [t_out, t_set, out], [t_out: t_out_len, t_set: t_set_len], [out: out_len], { rc1::rc1_heat_for_setpoints(r, c, dt, t0, t_out, t_set, out)?; Ok(()) } }
general! { "Calls core `rc1_heat_for_setpoints`; output buffers follow core write semantics; lengths count records.", rm_energybasic_rc1_heat_for_setpoints, rm_energybasic_rc1_heat_for_setpoints_f32, setpoints_body, (r: real, c: real, dt: real, t0: real, t_out: slice, t_out_len: len, t_set: slice, t_set_len: len, out: real_out, out_len: len) }
network_body! { @buffer bins_body, (temps: slice, temps_len: len, lowest: real, width: real, out: real_out, out_len: len), [temps, out], [temps: temps_len], [out: out_len], { series::temperature_bins(temps, lowest, width, out)?; Ok(()) } }
general! { "Calls core `temperature_bins`; output buffers follow core write semantics; lengths count records.", rm_energybasic_temperature_bins, rm_energybasic_temperature_bins_f32, bins_body, (temps: slice, temps_len: len, lowest: real, width: real, out: real_out, out_len: len) }
// SAFETY: inflow is checked nonnull and the caller provides writable storage.
network_body! { @buffer stack_body, (leaks: triples, leaks_len: len, rho_out: real, g: real, t_in: real, t_out: real, out: real_out, out_len: len, inflow: real_out), [leaks, out, inflow], [leaks: leaks_len], [out: out_len], { let value = power_law::stack_flows(leaks, rho_out, g, t_in, t_out, out)?;
// SAFETY: inflow is checked nonnull and the caller provides writable storage.
unsafe { inflow.write(value) }; Ok(()) } }
general! { "Calls core `stack_flows`; output buffers follow core write semantics; lengths count records.", rm_energybasic_stack_flows, rm_energybasic_stack_flows_f32, stack_body, (leaks: triples, leaks_len: len, rho_out: real, g: real, t_in: real, t_out: real, out: real_out, out_len: len, inflow: real_out) }
// SAFETY: net and state are checked nonnull and the caller provides readable storage.
network_body! { @buffer simulate_two_body, (net: net, dt: real, state: pair_in, t_out: slice, t_out_len: len, q_air: slice, q_air_len: len, q_mass: slice, q_mass_len: len, out: pair_out, out_len: len), [net, state, t_out, q_air, q_mass, out], [t_out: t_out_len, q_air: q_air_len, q_mass: q_mass_len], [out: out_len], {
// SAFETY: net is checked nonnull and the caller provides readable storage.
let net = two_node_in(unsafe { &*net });
// SAFETY: state is checked nonnull and the caller provides a readable pair.
let state = unsafe { *state }; rc2::two_node_simulate(&net, dt, state, t_out, q_air, q_mass, out)?; Ok(()) } }
general! { "Calls core `two_node_simulate`; output buffers follow core write semantics; lengths count records.", rm_energybasic_two_node_simulate, rm_energybasic_two_node_simulate_f32, simulate_two_body, (net: net, dt: real, state: pair_in, t_out: slice, t_out_len: len, q_air: slice, q_air_len: len, q_mass: slice, q_mass_len: len, out: pair_out, out_len: len) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slice_length_accepts_exact_byte_limit() {
        // Given a byte-sized element, when length equals isize::MAX, then it is accepted.
        // Only the arithmetic helper is called: no buffer is allocated or dereferenced.
        let pointer = core::ptr::null::<u8>();
        assert!(buffer_len(pointer, isize::MAX.unsigned_abs() - 1, "n").is_ok());
        assert!(buffer_len(pointer, isize::MAX.unsigned_abs(), "n").is_ok());
    }

    #[test]
    fn slice_length_rejects_excess_bytes_and_multiplication_overflow() {
        // Given excessive byte counts, when checked, then each yields the length error.
        fn rejects<V>(len: usize) {
            let result = buffer_len(core::ptr::null::<V>(), len, "n");
            assert!(matches!(
                result,
                Err(Fail::Core(Error::InvalidInput {
                    name: "n",
                    reason: "the length is too large"
                }))
            ));
        }
        rejects::<u8>(isize::MAX.unsigned_abs() + 1);
        rejects::<f32>(isize::MAX.unsigned_abs() / size_of::<f32>() + 1);
        rejects::<f64>(isize::MAX.unsigned_abs() / size_of::<f64>() + 1);
        rejects::<[f64; 2]>(isize::MAX.unsigned_abs() / size_of::<[f64; 2]>() + 1);
        rejects::<f64>(usize::MAX / size_of::<f64>() + 1);
    }

    macro_rules! call {
        ($call:expr) => {{
            // SAFETY: buffers are valid locals or null; oversized lengths are rejected before access; texts are static.
            unsafe { $call }
        }};
    }

    fn equal<T: Copy + core::fmt::Debug + PartialEq>(actual: T, expected: T) {
        assert_eq!(actual, expected);
    }

    macro_rules! check {
        ($mode:ident, $f64:ident, $f32:ident, $expected:expr, ($($arg:expr),+)) => {
            check!(@one f64, $mode, $f64, $expected, ($($arg),+));
            check!(@one f32, $mode, $f32, $expected, ($($arg),+));
        };
        (@one $t:ty, bits, $f:ident, $core:expr, ($($arg:expr),+)) => {{
            type Real = $t;
            let mut out: Real = 123.0;
            let expected: Real = ($core)($($arg),+).unwrap();
            equal(call!($f($($arg),+, &raw mut out, core::ptr::null_mut())), 0);
            equal(out.to_bits(), expected.to_bits());
        }};
        (@one $t:ty, value, $f:ident, $expected:expr, ($($arg:expr),+)) => {{
            type Real = $t;
            let mut out: Real = 123.0;
            let expected: Real = $expected;
            equal(call!($f($($arg),+, &raw mut out, core::ptr::null_mut())), 0);
            equal(out.to_bits(), expected.to_bits());
        }};
        (@one $t:ty, code, $f:ident, $expected:expr, ($($arg:expr),+)) => {{
            type Real = $t;
            let mut out: Real = 123.0;
            equal(call!($f($($arg),+, &raw mut out, core::ptr::null_mut())), $expected);
            equal(out.to_bits(), Real::to_bits(123.0));
        }};
        (@one $t:ty, null, $f:ident, $expected:expr, ($($arg:expr),+)) => {{
            type Real = $t;
            equal(call!($f($($arg),+, core::ptr::null_mut::<Real>(), core::ptr::null_mut())), $expected);
        }};
    }

    macro_rules! export_probe {
        ($test:ident, $f:ident, $expected:expr, ($($arg:expr),+), $bad:ident, $code:expr, $field:literal, $start:expr, ($($out:ident),+)) => {
            #[test]
            fn $test() {
                let expected: [Real; _] = $expected;
                for mode in 0..expected.len() + 2 {
                    let $bad = mode == 1;
                    let mut values = expected.map(|_| 123.0);
                    let pointers = values.each_mut().map(core::ptr::from_mut);
                    let [$($out),+] = core::array::from_fn(|i| {
                        if mode == i + 2 { core::ptr::null_mut() } else { *pointers.get(i).unwrap() }
                    });
                    let mut detail = dirty_detail();
                    // SAFETY: pointers reference disjoint live storage or are null for boundary checks.
                    let status = unsafe { $f($($arg,)+ $($out,)+ &raw mut detail) };
                    if mode == 0 {
                        assert_eq!(status, 0);
                        assert_eq!(values.map(Real::to_bits), expected.map(Real::to_bits));
                        assert_eq!(detail, EMPTY_DETAIL);
                    } else {
                        let (code, field) = if mode == 1 { ($code, $field) }
                            else { (3 + 256 * i32::try_from($start + mode - 1).unwrap(), *[$(stringify!($out)),+].get(mode - 2).unwrap()) };
                        assert_eq!(status, code);
                        assert_eq!(detail.code, code);
                        text_matches(&detail.field, field);
                        assert_eq!(values.map(Real::to_bits), expected.map(|_| Real::to_bits(123.0)));
                    }
                }
            }
        };
    }
    macro_rules! buffer_probe {
        ($test:ident, $f:ident, $init:expr, $expected:ident, $prepare:stmt, $bad:ident, $out:ident, ($($arg:expr),+), $field:literal, $code:expr, $position:expr) => {
            #[test]
            fn $test() {
                let mut $expected = $init;
                $prepare
                for mode in 0..3 {
                    let $bad = mode == 1;
                    let mut $out = $init;

                    let mut detail = dirty_detail();
                    let output = if mode == 2 { core::ptr::null_mut() } else { $out.as_mut_ptr() };
                    // SAFETY: inputs and outputs are live disjoint arrays, or a null output under test.
                    let status = unsafe { $f($($arg,)+ output, $out.len(), &raw mut detail) };
                    assert_eq!(status, [0, $code, 3 + 256 * $position].get(mode).copied().unwrap());
                    text_matches(&detail.field, if mode == 1 { $field } else if mode == 2 { "out" } else { "" });
                    assert_eq!(detail.code, status);
                    for (got, want) in $out.iter().zip(if mode == 0 { $expected } else { $init }) { equal_bits(*got, want); }
                }
            }
        };
    }
    macro_rules! remaining_cases {
        ($wind_speed_power_law:ident, $wind_speed_log_law:ident, $wind_speed_site:ident, $wind_pressure_at_height:ident, $neutral_level:ident, $degree_days_from_bins:ident, $bin_energy:ident, $rc1_simulate:ident, $rc1_heat_for_setpoints:ident, $two_node_simulate:ident, $temperature_bins:ident, $stack_flows:ident) => {
            export_probe! { wind_speed_power_law, $wind_speed_power_law, [power_law::wind_speed_power_law(5.0, 10.0, 20.0, 0.2).unwrap()], (if bad { Real::NAN } else { 5.0 }, 10.0, 20.0, 0.2), bad, 257, "speed_ref", 4, (out) }
            export_probe! { wind_speed_log_law, $wind_speed_log_law, [power_law::wind_speed_log_law(5.0, 10.0, 20.0, 0.1).unwrap()], (if bad { Real::NAN } else { 5.0 }, 10.0, 20.0, 0.1), bad, 257, "speed_ref", 4, (out) }
            export_probe! { wind_speed_site, $wind_speed_site, [power_law::wind_speed_site(5.0, 10.0, 0.2, 300.0, 20.0, 0.3, 400.0).unwrap()], (if bad { Real::NAN } else { 5.0 }, 10.0, 0.2, 300.0, 20.0, 0.3, 400.0), bad, 257, "speed_met", 7, (out) }
            export_probe! { wind_pressure_at_height, $wind_pressure_at_height, [power_law::wind_pressure_at_height(1.2, 0.6, 5.0, 10.0, 20.0, 0.2).unwrap()], (if bad { Real::NAN } else { 1.2 }, 0.6, 5.0, 10.0, 20.0, 0.2), bad, 257, "rho", 6, (out) }
            export_probe! { neutral_level, $neutral_level, [power_law::neutral_level(&[[0.0, 0.02, 0.5], [4.0, 0.02, 0.5]], 1.2, 9.81, 300.0, 280.0).unwrap()], ([[0.0, 0.02, 0.5], [4.0, 0.02, 0.5]].as_ptr(), if bad { 0 } else { 2 }, 1.2, 9.81, 300.0, 280.0), bad, 257, "leaks", 6, (out) }
            export_probe! { degree_days_from_bins, $degree_days_from_bins, [series::degree_days_from_bins(&[10.0], &[24.0], 18.0, DegreeDayKind::Heating).unwrap()], ([10.0].as_ptr(), if bad { 0 } else { 1 }, [24.0].as_ptr(), 1, 18.0, 0), bad, 257, "bin_temps", 6, (out) }
            export_probe! { bin_energy, $bin_energy, [series::bin_energy(&[10.0], &[24.0], 2.0, 18.0, 0.5).unwrap()], ([10.0].as_ptr(), if bad { 0 } else { 1 }, [24.0].as_ptr(), 1, 2.0, 18.0, 0.5), bad, 257, "bin_temps", 7, (out) }
            buffer_probe! { rc1_simulate, $rc1_simulate, [123.0; 3], expected, rc1::rc1_simulate(0.01, 1e6, 600.0, 15.0, &[0.0, 2.0, -1.0], &[100.0, 80.0, 20.0], &mut expected).unwrap(), bad, out, (0.01, 1e6, 600.0, 15.0, [0.0, 2.0, -1.0].as_ptr(), if bad { 0 } else { 3 }, [100.0, 80.0, 20.0].as_ptr(), 3), "t_out", 1281, 9 }
            buffer_probe! { rc1_heat_for_setpoints, $rc1_heat_for_setpoints, [123.0; 3], expected, rc1::rc1_heat_for_setpoints(0.01, 1e6, 600.0, 15.0, &[0.0, 2.0, -1.0], &[20.0, 18.0, 19.0], &mut expected).unwrap(), bad, out, (0.01, 1e6, 600.0, 15.0, [0.0, 2.0, -1.0].as_ptr(), if bad { 0 } else { 3 }, [20.0, 18.0, 19.0].as_ptr(), 3), "t_out", 1281, 9 }
            buffer_probe! { two_node_simulate, $two_node_simulate, [[123.0; 2]; 1], expected, rc2::two_node_simulate(&TwoNode { c_air: 1.0, c_mass: 1.0, g_air_out: 1.0, g_air_mass: 0.0, g_mass_out: 1.0 }, 1.0, [20.0, 15.0], &[0.0], &[0.0], &[0.0], &mut expected).unwrap(), bad, out, (&RmEnergybasicTwoNode { c_air: if bad { 0.0 } else { 1.0 }, c_mass: 1.0, g_air_out: 1.0, g_air_mass: 0.0, g_mass_out: 1.0 }, 1.0, &[20.0, 15.0], [0.0].as_ptr(), 1, [0.0].as_ptr(), 1, [0.0].as_ptr(), 1), "c_air", 257, 10 }
            buffer_probe! { temperature_bins, $temperature_bins, [1.0; 2], expected, series::temperature_bins(&[0.0, 2.0, 3.0], 0.0, 2.0, &mut expected).unwrap(), bad, out, ([0.0, 2.0, 3.0].as_ptr(), if bad { 0 } else { 3 }, 0.0, 2.0), "temps", 257, 5 }
            #[test]
            fn stack_flows() {
                let leaks = [[0.0, 0.02, 0.5], [4.0, 0.02, 0.5]];
                let mut expected: [Real; 2] = [123.0; 2];
                let inflow = power_law::stack_flows(&leaks, 1.2, 9.81, 300.0, 280.0, &mut expected).unwrap();
                for mode in 0..4 {
                    let mut out = [123.0; 2]; let mut total: Real = 123.0; let mut detail = dirty_detail();
                    let flows = if mode == 2 { core::ptr::null_mut() } else { out.as_mut_ptr() };
                    let result = if mode == 3 { core::ptr::null_mut() } else { &raw mut total };
                    // SAFETY: buffers are disjoint live arrays or null pointers under test.
                    let status = unsafe { $stack_flows(leaks.as_ptr(), usize::from(mode != 1) * 2, 1.2, 9.81, 300.0, 280.0, flows, 2, result, &raw mut detail) };
                    let code = *[0, 257, 1795, 2307].get(mode).unwrap();
                    assert_eq!(status, code); assert_eq!(detail.code, code);
                    text_matches(&detail.field, *["", "leaks", "out", "inflow"].get(mode).unwrap());
                    assert_eq!(out.map(Real::to_bits), if mode == 0 { expected } else { [123.0; 2] }.map(Real::to_bits));
                    equal_bits(total, if mode == 0 { inflow } else { 123.0 });
                }
            }
        };
    }
    mod remaining_wide {
        use super::*;
        type Real = f64;
        remaining_cases! { rm_energybasic_wind_speed_power_law, rm_energybasic_wind_speed_log_law, rm_energybasic_wind_speed_site, rm_energybasic_wind_pressure_at_height, rm_energybasic_neutral_level, rm_energybasic_degree_days_from_bins, rm_energybasic_bin_energy, rm_energybasic_rc1_simulate, rm_energybasic_rc1_heat_for_setpoints, rm_energybasic_two_node_simulate, rm_energybasic_temperature_bins, rm_energybasic_stack_flows }
    }
    mod remaining_narrow {
        use super::*;
        type Real = f32;
        remaining_cases! { rm_energybasic_wind_speed_power_law_f32, rm_energybasic_wind_speed_log_law_f32, rm_energybasic_wind_speed_site_f32, rm_energybasic_wind_pressure_at_height_f32, rm_energybasic_neutral_level_f32, rm_energybasic_degree_days_from_bins_f32, rm_energybasic_bin_energy_f32, rm_energybasic_rc1_simulate_f32, rm_energybasic_rc1_heat_for_setpoints_f32, rm_energybasic_two_node_simulate_f32, rm_energybasic_temperature_bins_f32, rm_energybasic_stack_flows_f32 }
    }
    macro_rules! export_cases {
        ($hdd_single_triangle:ident, $cdd_single_triangle:ident, $hdd_double_triangle:ident, $cdd_double_triangle:ident, $ach_from_decay:ident, $ach_from_constant_injection:ident, $hdd_monthly_hitchin:ident, $cdd_monthly_hitchin:ident, $degree_day_regression:ident, $variable_base_fit:ident, $ach_from_decay_series:ident, $degree_days_hitchin_months:ident) => {
            export_probe! { hdd_single_triangle, $hdd_single_triangle, [daily::hdd_single_triangle(5.0, 15.0, 18.0).unwrap()], (if bad { Real::NAN } else { 5.0 }, 15.0, 18.0), bad, 257, "t_min", 3, (out) }
            export_probe! { cdd_single_triangle, $cdd_single_triangle, [daily::cdd_single_triangle(5.0, 15.0, 18.0).unwrap()], (if bad { Real::NAN } else { 5.0 }, 15.0, 18.0), bad, 257, "t_min", 3, (out) }
            export_probe! { hdd_double_triangle, $hdd_double_triangle, [daily::hdd_double_triangle(5.0, 15.0, 7.0, 18.0).unwrap()], (if bad { Real::NAN } else { 5.0 }, 15.0, 7.0, 18.0), bad, 257, "t_min", 4, (out) }
            export_probe! { cdd_double_triangle, $cdd_double_triangle, [daily::cdd_double_triangle(5.0, 15.0, 7.0, 18.0).unwrap()], (if bad { Real::NAN } else { 5.0 }, 15.0, 7.0, 18.0), bad, 257, "t_min", 4, (out) }
            export_probe! { ach_from_decay, $ach_from_decay, [infiltration::ach_from_decay(1000.0, 500.0, 0.0, 2.0).unwrap()], (if bad { Real::NAN } else { 1000.0 }, 500.0, 0.0, 2.0), bad, 257, "c0", 4, (out) }
            export_probe! { ach_from_constant_injection, $ach_from_constant_injection, [infiltration::ach_from_constant_injection(2.0, 2.0, 0.0, 1.0).unwrap()], (if bad { Real::NAN } else { 2.0 }, 2.0, 0.0, 1.0), bad, 257, "rate", 4, (out) }
            export_probe! { hdd_monthly_hitchin, $hdd_monthly_hitchin, [monthly::hdd_monthly_hitchin(18.0, 18.0, 0.5, 30.0).unwrap()], (if bad { Real::NAN } else { 18.0 }, 18.0, 0.5, 30.0), bad, 257, "t_mean", 4, (out) }
            export_probe! { cdd_monthly_hitchin, $cdd_monthly_hitchin, [monthly::cdd_monthly_hitchin(18.0, 18.0, 0.5, 30.0).unwrap()], (if bad { Real::NAN } else { 18.0 }, 18.0, 0.5, 30.0), bad, 257, "t_mean", 4, (out) }
            export_probe! { degree_day_regression, $degree_day_regression, fit::degree_day_regression( &[5.0, 10.0, 20.0], &[23.0, 13.0, 3.0], 15.0, DegreeDayKind::Heating ) .unwrap(), ( [5.0, 10.0, 20.0].as_ptr(), if bad { 0 } else { 3 }, [23.0, 13.0, 3.0].as_ptr(), 3, 15.0, 0 ), bad, 257, "t_mean", 6, (intercept, slope, r_squared) }
            export_probe! { variable_base_fit, $variable_base_fit, fit::variable_base_fit( &[5.0, 10.0, 20.0], &[23.0, 13.0, 3.0], DegreeDayKind::Heating, 5.0, 25.0, 40 ) .unwrap(), ( [5.0, 10.0, 20.0].as_ptr(), if bad { 0 } else { 3 }, [23.0, 13.0, 3.0].as_ptr(), 3, 0, 5.0, 25.0, 40 ), bad, 257, "t_mean", 8, (base_out, intercept, slope, r_squared) }
            export_probe! { ach_from_decay_series, $ach_from_decay_series, [ infiltration::ach_from_decay_series(&[0.0, 1.0, 2.0], &[8.0, 4.0, 2.0], 0.0) .unwrap() ], ( [0.0, 1.0, 2.0].as_ptr(), if bad { 0 } else { 3 }, [8.0, 4.0, 2.0].as_ptr(), 3, 0.0 ), bad, 257, "times", 5, (out) }
            export_probe! { degree_days_hitchin_months, $degree_days_hitchin_months, [monthly::degree_days_hitchin_months( &[[18.0, 30.0]], 18.0, 0.5, DegreeDayKind::Heating ) .unwrap()], ( [[18.0, 30.0]].as_ptr(), if bad { 0 } else { 1 }, 18.0, 0.5, 0 ), bad, 257, "months", 5, (out) }
        };
    }
    mod export_wide {
        use super::*;
        type Real = f64;
        export_cases! { rm_energybasic_hdd_single_triangle, rm_energybasic_cdd_single_triangle, rm_energybasic_hdd_double_triangle, rm_energybasic_cdd_double_triangle, rm_energybasic_ach_from_decay, rm_energybasic_ach_from_constant_injection, rm_energybasic_hdd_monthly_hitchin, rm_energybasic_cdd_monthly_hitchin, rm_energybasic_degree_day_regression, rm_energybasic_variable_base_fit, rm_energybasic_ach_from_decay_series, rm_energybasic_degree_days_hitchin_months }
    }
    mod export_narrow {
        use super::*;
        type Real = f32;
        export_cases! { rm_energybasic_hdd_single_triangle_f32, rm_energybasic_cdd_single_triangle_f32, rm_energybasic_hdd_double_triangle_f32, rm_energybasic_cdd_double_triangle_f32, rm_energybasic_ach_from_decay_f32, rm_energybasic_ach_from_constant_injection_f32, rm_energybasic_hdd_monthly_hitchin_f32, rm_energybasic_cdd_monthly_hitchin_f32, rm_energybasic_degree_day_regression_f32, rm_energybasic_variable_base_fit_f32, rm_energybasic_ach_from_decay_series_f32, rm_energybasic_degree_days_hitchin_months_f32 }
    }

    #[test]
    fn scalar_bits_match_core() {
        check! { bits, rm_energybasic_hdd_mean, rm_energybasic_hdd_mean_f32, daily::hdd_mean, (5.0, 15.0, 18.0) }
        check! { bits, rm_energybasic_cdd_mean, rm_energybasic_cdd_mean_f32, daily::cdd_mean, (5.0, 15.0, 18.0) }
        check! { bits, rm_energybasic_hdd_met_office, rm_energybasic_hdd_met_office_f32, daily::hdd_met_office, (5.0, 20.0, 15.5) }
        check! { bits, rm_energybasic_cdd_met_office, rm_energybasic_cdd_met_office_f32, daily::cdd_met_office, (6.0, 26.0, 18.0) }
        check! { bits, rm_energybasic_hdd_single_sine, rm_energybasic_hdd_single_sine_f32, sine::hdd_single_sine, (5.0, 20.0, 15.5) }
        check! { bits, rm_energybasic_cdd_single_sine, rm_energybasic_cdd_single_sine_f32, sine::cdd_single_sine, (5.0, 20.0, 15.5) }
        check! { bits, rm_energybasic_hdd_double_sine, rm_energybasic_hdd_double_sine_f32, sine::hdd_double_sine, (5.0, 20.0, 7.0, 15.5) }
        check! { bits, rm_energybasic_cdd_double_sine, rm_energybasic_cdd_double_sine_f32, sine::cdd_double_sine, (5.0, 20.0, 7.0, 15.5) }
        check! { bits, rm_energybasic_cdd_single_sine_horizontal, rm_energybasic_cdd_single_sine_horizontal_f32, sine::cdd_single_sine_horizontal, (10.0, 20.0, 0.0, 5.0) }
        check! { bits, rm_energybasic_cdd_single_sine_vertical, rm_energybasic_cdd_single_sine_vertical_f32, sine::cdd_single_sine_vertical, (10.0, 20.0, 0.0, 5.0) }
        check! { bits, rm_energybasic_cdd_double_sine_horizontal, rm_energybasic_cdd_double_sine_horizontal_f32, sine::cdd_double_sine_horizontal, (10.0, 20.0, 12.0, 0.0, 5.0) }
        check! { bits, rm_energybasic_cdd_double_sine_vertical, rm_energybasic_cdd_double_sine_vertical_f32, sine::cdd_double_sine_vertical, (10.0, 20.0, 12.0, 0.0, 5.0) }
        check! { bits, rm_energybasic_hdd_monthly_erbs, rm_energybasic_hdd_monthly_erbs_f32, monthly::hdd_monthly_erbs, (-12.0, 1.0, 18.0, 30.0) }
        check! { bits, rm_energybasic_cdd_monthly_erbs, rm_energybasic_cdd_monthly_erbs_f32, monthly::cdd_monthly_erbs, (-12.0, 1.0, 18.0, 30.0) }
        check! { bits, rm_energybasic_balance_point, rm_energybasic_balance_point_f32, balance::balance_point, (20.0, 500.0, 250.0) }
        check! { bits, rm_energybasic_degree_day_energy, rm_energybasic_degree_day_energy_f32, balance::degree_day_energy, (250.0, 3000.0, 0.9) }
        check! { bits, rm_energybasic_ua_from_energy, rm_energybasic_ua_from_energy_f32, balance::ua_from_energy, (2e6, 3000.0, 0.9) }
        check! { bits, rm_energybasic_rc1_time_constant, rm_energybasic_rc1_time_constant_f32, rc1::rc1_time_constant, (0.01, 2e6) }
        check! { bits, rm_energybasic_rc1_steady, rm_energybasic_rc1_steady_f32, rc1::rc1_steady, (0.01, 5.0, 1500.0) }
        check! { bits, rm_energybasic_rc1_step, rm_energybasic_rc1_step_f32, rc1::rc1_step, (0.01, 2e6, 3600.0, 20.0, 5.0, 1500.0) }
        check! { bits, rm_energybasic_rc1_heat_for_setpoint, rm_energybasic_rc1_heat_for_setpoint_f32, rc1::rc1_heat_for_setpoint, (0.01, 2e6, 3600.0, 20.0, 5.0, 21.0) }
        check! { bits, rm_energybasic_sherman_grimsrud_flow, rm_energybasic_sherman_grimsrud_flow_f32, infiltration::sherman_grimsrud_flow, (0.1, -20.0, 4.0, 0.05, 0.1) }
        check! { bits, rm_energybasic_enhanced_flow, rm_energybasic_enhanced_flow_f32, infiltration::enhanced_flow, (0.1, 0.65, -20.0, 4.0, 0.05, 0.1, 0.6) }
        check! { bits, rm_energybasic_air_changes_per_hour, rm_energybasic_air_changes_per_hour_f32, infiltration::air_changes_per_hour, (0.05, 100.0) }
        check! { bits, rm_energybasic_stack_pressure, rm_energybasic_stack_pressure_f32, power_law::stack_pressure, (1.2, 9.81, 3.0, 293.0, 273.0) }
        check! { bits, rm_energybasic_wind_pressure, rm_energybasic_wind_pressure_f32, power_law::wind_pressure, (1.2, 0.6, 5.0) }
        check! { bits, rm_energybasic_power_law_flow, rm_energybasic_power_law_flow_f32, power_law::power_law_flow, (0.1, 0.65, -4.0) }
        check! { bits, rm_energybasic_leakage_area, rm_energybasic_leakage_area_f32, power_law::leakage_area, (0.1, 0.65, 4.0, 1.2, 0.6) }
        check! { bits, rm_energybasic_superpose_flows, rm_energybasic_superpose_flows_f32, power_law::superpose_flows, (0.03, 0.04, 0.65, -0.3) }
    }

    #[test]
    fn exact_values() {
        check! { value, rm_energybasic_hdd_mean, rm_energybasic_hdd_mean_f32, 8.0, (5.0, 15.0, 18.0) }
        check! { value, rm_energybasic_hdd_met_office, rm_energybasic_hdd_met_office_f32, 4.125, (5.0, 20.0, 15.5) }
        check! { value, rm_energybasic_cdd_met_office, rm_energybasic_cdd_met_office_f32, 2.0, (6.0, 26.0, 18.0) }
        check! { value, rm_energybasic_cdd_single_sine_horizontal, rm_energybasic_cdd_single_sine_horizontal_f32, 5.0, (10.0, 20.0, 0.0, 5.0) }
        check! { value, rm_energybasic_cdd_double_sine_horizontal, rm_energybasic_cdd_double_sine_horizontal_f32, 5.0, (10.0, 20.0, 12.0, 0.0, 5.0) }
        check! { value, rm_energybasic_cdd_single_sine_vertical, rm_energybasic_cdd_single_sine_vertical_f32, 0.0, (10.0, 20.0, 0.0, 5.0) }
        check! { value, rm_energybasic_cdd_double_sine_vertical, rm_energybasic_cdd_double_sine_vertical_f32, 0.0, (10.0, 20.0, 12.0, 0.0, 5.0) }
    }

    #[test]
    fn errors_preserve_output() {
        check! { code, rm_energybasic_hdd_mean, rm_energybasic_hdd_mean_f32, 257, (Real::NAN, 15.0, 18.0) }
        check! { code, rm_energybasic_hdd_mean, rm_energybasic_hdd_mean_f32, 513, (10.0, 5.0, 18.0) }
        check! { code, rm_energybasic_cdd_single_sine, rm_energybasic_cdd_single_sine_f32, 769, (5.0, 15.0, Real::INFINITY) }
        check! { code, rm_energybasic_hdd_double_sine, rm_energybasic_hdd_double_sine_f32, 769, (5.0, 15.0, 20.0, 18.0) }
        check! { code, rm_energybasic_cdd_single_sine_horizontal, rm_energybasic_cdd_single_sine_horizontal_f32, 1025, (5.0, 15.0, 10.0, 10.0) }
        check! { code, rm_energybasic_cdd_single_sine_vertical, rm_energybasic_cdd_single_sine_vertical_f32, 1025, (5.0, 15.0, 10.0, Real::NAN) }
        check! { code, rm_energybasic_cdd_double_sine_vertical, rm_energybasic_cdd_double_sine_vertical_f32, 1281, (5.0, 15.0, 8.0, 10.0, 9.0) }
        check! { code, rm_energybasic_hdd_monthly_erbs, rm_energybasic_hdd_monthly_erbs_f32, 513, (-12.0, 0.0, 18.0, 30.0) }
        check! { code, rm_energybasic_hdd_monthly_erbs, rm_energybasic_hdd_monthly_erbs_f32, 1025, (-12.0, 1.0, 18.0, Real::NAN) }
        check! { code, rm_energybasic_balance_point, rm_energybasic_balance_point_f32, 769, (20.0, 500.0, 0.0) }
        check! { code, rm_energybasic_degree_day_energy, rm_energybasic_degree_day_energy_f32, 769, (250.0, 3000.0, 0.0) }
        check! { code, rm_energybasic_rc1_step, rm_energybasic_rc1_step_f32, 769, (0.01, 2e6, -1.0, 20.0, 5.0, 1500.0) }
        check! { code, rm_energybasic_rc1_heat_for_setpoint, rm_energybasic_rc1_heat_for_setpoint_f32, 769, (0.01, 2e6, 0.0, 15.0, 5.0, 20.0) }
        check! { code, rm_energybasic_enhanced_flow, rm_energybasic_enhanced_flow_f32, 513, (0.1, 1.5, -20.0, 4.0, 0.05, 0.1, 0.6) }
        check! { code, rm_energybasic_air_changes_per_hour, rm_energybasic_air_changes_per_hour_f32, 513, (0.05, 0.0) }
        check! { code, rm_energybasic_wind_pressure, rm_energybasic_wind_pressure_f32, 257, (0.0, 0.6, 5.0) }
        check! { code, rm_energybasic_superpose_flows, rm_energybasic_superpose_flows_f32, 257, (-1.0, 0.0, 0.65, 0.0) }
        check! { code, rm_energybasic_balance_point, rm_energybasic_balance_point_f32, 2, (0.0, Real::MAX, 0.5) }
    }

    #[test]
    fn null_outputs_precede_input_checks() {
        check! { null, rm_energybasic_hdd_mean, rm_energybasic_hdd_mean_f32, 1027, (5.0, 15.0, 18.0) }
        check! { null, rm_energybasic_hdd_mean, rm_energybasic_hdd_mean_f32, 1027, (Real::NAN, 15.0, 18.0) }
        check! { null, rm_energybasic_cdd_single_sine_horizontal, rm_energybasic_cdd_single_sine_horizontal_f32, 1283, (5.0, 15.0, 10.0, 20.0) }
        check! { null, rm_energybasic_cdd_single_sine_horizontal, rm_energybasic_cdd_single_sine_horizontal_f32, 1283, (Real::NAN, 15.0, 10.0, 20.0) }
        check! { null, rm_energybasic_cdd_double_sine_vertical, rm_energybasic_cdd_double_sine_vertical_f32, 1539, (5.0, 15.0, 8.0, 10.0, 20.0) }
        check! { null, rm_energybasic_cdd_double_sine_vertical, rm_energybasic_cdd_double_sine_vertical_f32, 1539, (Real::NAN, 15.0, 8.0, 10.0, 20.0) }
        check! { null, rm_energybasic_enhanced_flow, rm_energybasic_enhanced_flow_f32, 2051, (0.1, 0.65, -20.0, 4.0, 0.05, 0.1, 0.6) }
        check! { null, rm_energybasic_enhanced_flow, rm_energybasic_enhanced_flow_f32, 2051, (Real::NAN, 0.65, -20.0, 4.0, 0.05, 0.1, 0.6) }
    }

    #[test]
    fn error_metadata_and_version() {
        assert_eq!(
            error_code(
                &Error::InvalidInput {
                    name: "zz",
                    reason: "test"
                },
                &["x"]
            ),
            1
        );
        assert_eq!(error_code(&Error::NoValue { reason: "test" }, &[]), 2);
        assert_eq!(rm_energybasic_error_kind(1027), 3);
        for (code, expected) in [
            (0, c"ok"),
            (1, c"invalid_input"),
            (2, c"no_value"),
            (3, c"null_pointer"),
            (4, c"panic"),
            (5, c"unknown_error"),
            (1027, c"null_pointer"),
            (99, c"unknown"),
        ] {
            assert_eq!(
                call!(core::ffi::CStr::from_ptr(rm_energybasic_error_kind_name(
                    code
                ))),
                expected
            );
        }
        let expected = concat!(env!("CARGO_PKG_VERSION"), "\0");
        assert_eq!(
            call!(core::ffi::CStr::from_ptr(rm_energybasic_version())).to_bytes_with_nul(),
            expected.as_bytes()
        );
        assert_eq!(
            expected.strip_suffix('\0'),
            Some(ricemath_energy_basic::VERSION)
        );
    }

    #[test]
    fn detail_layout() {
        use core::mem::{offset_of, size_of};
        assert_eq!(size_of::<RmEnergybasicErrorDetail>(), 208);
        macro_rules! offset {
            ($($field:ident: $offset:literal),+) => {
                $(assert_eq!(offset_of!(RmEnergybasicErrorDetail, $field), $offset);)+
            };
        }
        offset!(code: 0, set: 4, expected: 8, found: 16, index: 24,
            expected_value: 32, found_value: 40, field: 48, reason: 80);
        assert_eq!(
            [
                RM_ENERGYBASIC_DETAIL_EXPECTED,
                RM_ENERGYBASIC_DETAIL_FOUND,
                RM_ENERGYBASIC_DETAIL_INDEX,
                RM_ENERGYBASIC_DETAIL_EXPECTED_VALUE,
                RM_ENERGYBASIC_DETAIL_FOUND_VALUE
            ],
            [1, 2, 4, 8, 16]
        );
    }

    fn text_matches<const N: usize>(text: &[c_char; N], expected: &str) {
        let bytes = text.map(|c| {
            let [byte] = c.to_ne_bytes();
            byte
        });
        let end = bytes.iter().position(|b| *b == 0).unwrap();
        assert_eq!(
            core::str::from_utf8(bytes.get(..end).unwrap()).unwrap(),
            expected
        );
        assert!(bytes.iter().skip(end).all(|b| *b == 0));
    }

    fn detail_matches(d: &RmEnergybasicErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(d.code, code);
        assert_eq!((d.set, d.expected, d.found, d.index), (0, 0, 0, 0));
        equal(d.expected_value.to_bits(), 0.0_f64.to_bits());
        equal(d.found_value.to_bits(), 0.0_f64.to_bits());
        text_matches(&d.field, field);
        text_matches(&d.reason, reason);
    }

    fn dirty_detail() -> RmEnergybasicErrorDetail {
        RmEnergybasicErrorDetail {
            code: -1,
            set: u32::MAX,
            expected: 11,
            found: 12,
            index: 13,
            expected_value: 14.0,
            found_value: 15.0,
            field: [c_char::from_ne_bytes([255]); 32],
            reason: [c_char::from_ne_bytes([255]); 128],
        }
    }

    macro_rules! detail_calls {
        ($d:tt, $test:ident, $t:ty, $hdd:ident, $rc:ident, $balance:ident, $flow:ident) => {
            #[test]
            fn $test() {
                type Real = $t;
                let mut out: Real = 123.0;
                let mut d;
                macro_rules! failure {
                    ($f:ident, ($d($arg:expr),+), $ptr:expr, $code:literal, $field:literal, $reason:literal) => {{
                        d = dirty_detail();
                        assert_eq!(call!($f($d($arg),+, $ptr, &raw mut d)), $code);
                        detail_matches(&d, $code, $field, $reason);
                        equal(out.to_bits(), Real::to_bits(123.0));
                        assert_eq!(call!($f($d($arg),+, $ptr, core::ptr::null_mut())), $code);
                        equal(out.to_bits(), Real::to_bits(123.0));
                    }};
                }
                failure!($hdd, (10.0, 5.0, 18.0), &raw mut out, 513, "t_max", "must be at least t_min");
                failure!($rc, (0.01, 2e6, -1.0, 20.0, 5.0, 1500.0), &raw mut out,
                    769, "dt", "must be finite and at least 0");
                failure!($balance, (0.0, Real::MAX, 0.5), &raw mut out,
                    2, "", "balance-point temperature is not finite");
                failure!($flow, (0.1, 0.65, -20.0, 4.0, 0.05, 0.1, 0.6), core::ptr::null_mut(),
                    2051, "out", "the pointer is null");
                assert_eq!(call!($hdd(5.0, 15.0, 18.0, &raw mut out, &raw mut d)), 0);
                equal(out.to_bits(), Real::to_bits(8.0));
                detail_matches(&d, 0, "", "");
            }
        };
    }
    detail_calls!($, details_f64, f64, rm_energybasic_hdd_mean, rm_energybasic_rc1_step,
        rm_energybasic_balance_point, rm_energybasic_enhanced_flow);
    detail_calls!($, details_f32, f32, rm_energybasic_hdd_mean_f32, rm_energybasic_rc1_step_f32,
        rm_energybasic_balance_point_f32, rm_energybasic_enhanced_flow_f32);

    #[test]
    fn core_fault_details() {
        let e = Error::InvalidInput {
            name: "t_max",
            reason: "must be at least t_min",
        };
        detail_matches(
            &fault_of(&e, &["t_min", "t_max", "base", "out"]).detail(),
            513,
            "t_max",
            "must be at least t_min",
        );
        detail_matches(
            &fault_of(
                &Error::InvalidInput {
                    name: "zz",
                    reason: "test",
                },
                &["x"],
            )
            .detail(),
            1,
            "zz",
            "test",
        );
        detail_matches(
            &fault_of(&Error::NoValue { reason: "overflow" }, &[]).detail(),
            2,
            "",
            "overflow",
        );
    }

    #[test]
    fn text_truncation() {
        for (text, expected) in [
            (
                "1234567890123456789012345678901",
                "1234567890123456789012345678901",
            ),
            (
                "12345678901234567890123456789012",
                "1234567890123456789012345678901",
            ),
            (
                "1234567890123456789012345678901234567890",
                "1234567890123456789012345678901",
            ),
            (
                "123456789012345678901234567890é",
                "123456789012345678901234567890",
            ),
        ] {
            let d = Fault {
                code: 1,
                field: text,
                reason: text,
            }
            .detail();
            text_matches(&d.field, expected);
            text_matches(&d.reason, text);
        }
        let prefix = concat!(
            "1234567890123456789012345678901234567890",
            "1234567890123456789012345678901234567890",
            "1234567890123456789012345678901234567890",
            "123456"
        );
        let mut storage = [b'a'; 140];
        for (suffix, end) in [("a", 127), ("ab", 128), ("abcdefghijklmn", 140), ("é", 128)] {
            for (slot, byte) in storage.iter_mut().zip(prefix.bytes().chain(suffix.bytes())) {
                *slot = byte;
            }
            let text = core::str::from_utf8(storage.get(..end).unwrap()).unwrap();
            let mut buf = [c_char::from_ne_bytes([255]); 128];
            copy_text(&mut buf, text);
            text_matches(
                &buf,
                text.get(..127).unwrap_or_else(|| text.get(..126).unwrap()),
            );
        }
    }

    #[cfg(feature = "std")]
    #[test]
    fn panic_details() {
        let result = guard(&[], || {
            assert_eq!(rm_energybasic_error_kind(0), 1);
            Ok(())
        });
        let mut d = dirty_detail();
        assert_eq!(finish(result, &raw mut d), 4);
        detail_matches(&d, 4, "", "the library had an internal error");
    }

    #[cfg(feature = "std")]
    #[test]
    fn concurrent_details() {
        std::thread::scope(|scope| {
            for (which, code, field) in [
                (0, 257, "t_min"),
                (1, 513, "t_max"),
                (2, 769, "base"),
                (3, 1027, "out"),
            ] {
                scope.spawn(move || {
                    macro_rules! run {
                        ($t:ty, $f:ident) => {{
                            let mut d = dirty_detail();
                            let mut out: $t = 123.0;
                            let (lo, hi, base) = match which {
                                0 => (<$t>::NAN, 15.0, 18.0),
                                1 => (10.0, 5.0, 18.0),
                                2 => (5.0, 15.0, <$t>::NAN),
                                _ => (5.0, 15.0, 18.0),
                            };
                            let ptr = if which == 3 {
                                core::ptr::null_mut()
                            } else {
                                &raw mut out
                            };
                            assert_eq!(call!($f(lo, hi, base, ptr, &raw mut d)), code);
                            assert_eq!(d.code, code);
                            text_matches(&d.field, field);
                            equal(out.to_bits(), <$t>::to_bits(123.0));
                        }};
                    }
                    run!(f64, rm_energybasic_hdd_mean);
                    run!(f32, rm_energybasic_hdd_mean_f32);
                });
            }
        });
    }

    trait Bits: Copy {
        type Output: Copy + core::fmt::Debug + PartialEq;
        fn bits(self) -> Self::Output;
    }
    fn equal_bits<T: Bits>(actual: T, expected: T) {
        equal(actual.bits(), expected.bits());
    }
    macro_rules! bits {
        ($($t:ty, $u:ty);+) => {$(
            impl Bits for $t { type Output = $u; fn bits(self) -> $u { self.to_bits() } }
            impl Bits for [$t; 2] { type Output = [$u; 2]; fn bits(self) -> Self::Output { self.map(<$t>::to_bits) } }
            impl Bits for RmEnergybasicPowerLawFit<$t> {
                type Output = [$u; 3];
                fn bits(self) -> Self::Output { [self.c, self.n, self.r_squared].map(<$t>::to_bits) }
            }
        )+};
    }
    bits!(f64, u64; f32, u32);
    macro_rules! general_check {
        ($f:ident, ($($arg:expr),+), $marker:expr, $code:expr, $expected:expr $(, $field:literal, $reason:literal)?) => {{
            let mut out = $marker;
            let mut detail = dirty_detail();
            equal(call!($f($($arg),+, &raw mut out, &raw mut detail)), $code);
            equal_bits(out, $expected);
            equal(detail.code, $code);
            $(detail_matches(&detail, $code, $field, $reason);)?
            out = $marker;
            equal(call!($f($($arg),+, &raw mut out, core::ptr::null_mut())), $code);
            equal_bits(out, $expected);
        }};
        (null, $f:ident, ($($arg:expr),+), $code:expr) => {
            equal(call!($f($($arg),+, core::ptr::null_mut(), core::ptr::null_mut())), $code);
        };
    }
    macro_rules! general_tests {
        ($module:ident, $t:ty, $steady:ident, $tau:ident, $step:ident, $fit:ident, $hdd:ident, $cdd:ident, $sum:ident) => {
            mod $module {
                use super::*;
                type Real = $t;
                fn net() -> RmEnergybasicTwoNode<Real> {
                    RmEnergybasicTwoNode { c_air: 1e6, c_mass: 2e7, g_air_out: 100.0, g_air_mass: 500.0, g_mass_out: 20.0 }
                }
                fn marker() -> RmEnergybasicPowerLawFit<Real> { RmEnergybasicPowerLawFit { c: 123.0, n: 123.0, r_squared: 123.0 } }
                #[test]
                fn bits_match_core() {
                    let n = net(); let core = two_node_in(&n); let state = [20.0, 19.0];
                    let dp = [10.0, 20.0, 30.0, 50.0]; let q = [0.4, 0.62, 0.8, 1.1];
                    let temps = [10.0, 12.0, 18.0, 20.0]; let days = [[5.0, 15.0], [8.0, 22.0], [12.0, 30.0]];
                    general_check! { $steady, (&raw const n, 5.0, 1000.0, 200.0), [123.0; 2], 0, rc2::two_node_steady(&core, 5.0, 1000.0, 200.0).unwrap(), "", "" }
                    general_check! { $tau, (&raw const n), [123.0; 2], 0, rc2::two_node_time_constants(&core).unwrap() }
                    general_check! { $step, (&raw const n, 3600.0, &raw const state, 5.0, 1000.0, 200.0), [123.0; 2], 0, rc2::two_node_step(&core, 3600.0, state, 5.0, 1000.0, 200.0).unwrap() }
                    general_check! { $fit, (dp.as_ptr(), 4, q.as_ptr(), 4), marker(), 0, fit_out(&fit::power_law_fit(&dp, &q).unwrap()) }
                    general_check! { $hdd, (temps.as_ptr(), 4, 15.0), 123.0, 0, series::hdd_hourly(&temps, 15.0).unwrap() }
                    general_check! { $cdd, (temps.as_ptr(), 4, 15.0), 123.0, 0, series::cdd_hourly(&temps, 15.0).unwrap() }
                    for (kind, k) in [(0, DegreeDayKind::Heating), (1, DegreeDayKind::Cooling)] { for (method, m) in [(0, DailyMethod::Mean), (1, DailyMethod::MetOffice), (2, DailyMethod::SingleSine)] {
                        general_check! { $sum, (days.as_ptr(), 3, 15.5, kind, method), 123.0, 0, series::degree_day_sum(&days, 15.5, k, m).unwrap() }
                    } }
                }
                #[test]
                fn errors_preserve_outputs_and_details() {
                    let n = net(); let bad = RmEnergybasicTwoNode { c_air: 0.0, ..n };
                    let disconnected = RmEnergybasicTwoNode { g_air_out: 0.0, g_air_mass: 0.0, g_mass_out: 0.0, ..n };
                    let state = [20.0, Real::NAN]; let dp = [10.0, 20.0, 30.0]; let q = [0.4, 0.62];
                    general_check! { $steady, (&raw const bad, 5.0, 1000.0, 200.0), [123.0; 2], 257, [123.0; 2], "c_air", "must be finite and greater than 0" }
                    general_check! { $steady, (&raw const n, 5.0, Real::NAN, 200.0), [123.0; 2], 769, [123.0; 2] }
                    general_check! { $step, (&raw const n, -1.0, &raw const state, 5.0, 1000.0, 200.0), [123.0; 2], 513, [123.0; 2] }
                    general_check! { $step, (&raw const n, 1.0, &raw const state, 5.0, 1000.0, 200.0), [123.0; 2], 769, [123.0; 2] }
                    general_check! { $tau, (&raw const disconnected), [123.0; 2], 2, [123.0; 2] }
                    general_check! { $fit, (dp.as_ptr(), 1, q.as_ptr(), 1), marker(), 257, marker() }
                    general_check! { $fit, (dp.as_ptr(), 3, q.as_ptr(), 2), marker(), 769, marker(), "q", "must have the length of dp" }
                    general_check! { $fit, ([10.0, 10.0].as_ptr(), 2, q.as_ptr(), 2), marker(), 2, marker() }
                    general_check! { $fit, (dp.as_ptr(), usize::MAX, q.as_ptr(), 2), marker(), 513, marker(), "dp_len", "the length is too large" }
                    general_check! { $hdd, (dp.as_ptr(), 0, 15.0), 123.0, 257, 123.0 }
                    general_check! { $hdd, (dp.as_ptr(), 3, Real::NAN), 123.0, 769, 123.0 }
                    general_check! { $hdd, (dp.as_ptr(), usize::MAX, 15.0), 123.0, 513, 123.0 }
                    for (len, kind, method, code) in [(1, 2, 0, 1025), (1, 2, 3, 1025), (0, 2, 0, 1025), (1, 0, 3, 1281), (0, 0, 0, 257)] {
                        general_check! { $sum, ([[5.0, 15.0]].as_ptr(), len, 15.5, kind, method), 123.0, code, 123.0 }
                    }
                    general_check! { $sum, ([[15.0, 5.0]].as_ptr(), 1, 15.5, 0, 0), 123.0, 257, 123.0, "t_max", "must be at least t_min" }
                    general_check! { $sum, ([[Real::NAN, 5.0]].as_ptr(), 1, 15.5, 0, 0), 123.0, 257, 123.0 }
                    general_check! { $sum, ([[5.0, 15.0]].as_ptr(), 1, Real::NAN, 0, 0), 123.0, 769, 123.0 }
                    general_check! { $sum, ([[5.0, 15.0]].as_ptr(), 1, 15.5, 2, 0), 123.0, 1025, 123.0, "kind", "the code is not 0 or 1" }
                }
                #[test]
                fn nulls_precede_core_checks() {
                    let n = net(); let nil = core::ptr::null(); let dp = [10.0, 20.0];
                    general_check! { $steady, (core::ptr::null(), 5.0, 1000.0, 200.0), [123.0; 2], 259, [123.0; 2] }
                    for dt in [1.0, Real::NAN] {
                        general_check! { $step, (&raw const n, dt, core::ptr::null(), 5.0, 1000.0, 200.0), [123.0; 2], 771, [123.0; 2], "state", "the pointer is null" }
                    }
                    general_check! { null, $tau, (&raw const n), 515 }
                    general_check! { null, $step, (&raw const n, 1.0, &[20.0, 19.0], 5.0, 1000.0, 200.0), 1795 }
                    general_check! { $fit, (nil, 2, dp.as_ptr(), 2), marker(), 259, marker() }
                    general_check! { null, $fit, (nil, 2, nil, 2), 259 }
                    general_check! { $fit, (dp.as_ptr(), 2, nil, 2), marker(), 771, marker() }
                    for len in [0, 2] { general_check! { $hdd, (nil, len, 15.0), 123.0, 259, 123.0 } }
                    general_check! { $sum, (core::ptr::null(), 0, 15.5, 0, 0), 123.0, 259, 123.0 }
                    general_check! { null, $sum, ([[5.0, 15.0]].as_ptr(), 1, 15.5, 0, 0), 1539 }
                }
                #[test]
                fn layouts() {
                    use core::mem::{offset_of, size_of};
                    equal(include_str!("lib.rs").lines().filter(|line| line.starts_with("direct! {") || line.starts_with("general! {")).count(), 60);
                    let unit = size_of::<Real>();
                    equal(size_of::<RmEnergybasicTwoNode<Real>>(), 5 * unit);
                    equal(size_of::<RmEnergybasicPowerLawFit<Real>>(), 3 * unit);
                    equal([offset_of!(RmEnergybasicTwoNode<Real>, c_air), offset_of!(RmEnergybasicTwoNode<Real>, c_mass), offset_of!(RmEnergybasicTwoNode<Real>, g_air_out), offset_of!(RmEnergybasicTwoNode<Real>, g_air_mass), offset_of!(RmEnergybasicTwoNode<Real>, g_mass_out)], [0, unit, 2 * unit, 3 * unit, 4 * unit]);
                    equal([offset_of!(RmEnergybasicPowerLawFit<Real>, c), offset_of!(RmEnergybasicPowerLawFit<Real>, n), offset_of!(RmEnergybasicPowerLawFit<Real>, r_squared)], [0, unit, 2 * unit]);
                }
            }
        };
    }
    general_tests! { general_f64, f64, rm_energybasic_two_node_steady, rm_energybasic_two_node_time_constants, rm_energybasic_two_node_step, rm_energybasic_power_law_fit, rm_energybasic_hdd_hourly, rm_energybasic_cdd_hourly, rm_energybasic_degree_day_sum }
    general_tests! { general_f32, f32, rm_energybasic_two_node_steady_f32, rm_energybasic_two_node_time_constants_f32, rm_energybasic_two_node_step_f32, rm_energybasic_power_law_fit_f32, rm_energybasic_hdd_hourly_f32, rm_energybasic_cdd_hourly_f32, rm_energybasic_degree_day_sum_f32 }
}
