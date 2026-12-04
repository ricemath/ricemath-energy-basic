//! Stateless C interface to `ricemath-energy-basic`.
//! Outputs are written as each function documents; returned texts are static.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_energy_basic::{
    DailyMethod, DegreeDayKind, Float, PowerLawFit, TwoNode, fit, power_law, rc2, series,
};
use ricemath_energy_basic::{Error, balance, daily, infiltration, monthly, rc1, sine};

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

KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 73041 bytes)
