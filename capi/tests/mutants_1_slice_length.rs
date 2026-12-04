//! C-visible behavior around empty and short slices, with arithmetic limits tested privately.

use core::{ffi::c_char, ptr};
use ricemath_energy_basic::{Error, series};
use ricemath_energy_basic_capi as capi;

fn dirty_detail() -> capi::RmEnergybasicErrorDetail {
    capi::RmEnergybasicErrorDetail {
        code: -1,
        set: u32::MAX,
        expected: 11,
        found: 22,
        index: 33,
        expected_value: 44.0,
        found_value: 55.0,
        field: [90; 32],
        reason: [90; 128],
    }
}

fn text<const N: usize>(value: &str) -> [c_char; N] {
    let mut result = [0; N];
    for (slot, byte) in result.iter_mut().zip(value.bytes()) {
        *slot = c_char::from_ne_bytes([byte]);
    }
    result
}

fn check_detail(detail: capi::RmEnergybasicErrorDetail, code: i32, field: &str, reason: &str) {
    assert_eq!(
        detail,
        capi::RmEnergybasicErrorDetail {
            code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: text(field),
            reason: text(reason),
        }
    );
    assert_eq!(capi::rm_energybasic_error_kind(code), code & 255);
    // SAFETY: the exported metadata function returns a static nul-terminated string.
    let name = unsafe { core::ffi::CStr::from_ptr(capi::rm_energybasic_error_kind_name(code)) };
    assert_eq!(
        name.to_bytes(),
        match code & 255 {
            0 => b"ok".as_slice(),
            1 => b"invalid_input".as_slice(),
            _ => b"null_pointer".as_slice(),
        }
    );
}

macro_rules! slice_cases {
    ($test:ident, $real:ty, $export:ident) => {
        #[test]
        fn $test() {
            // Given readable storage, when an empty or short slice is passed, then C matches core.
            let temps: [$real; 2] = [10.0, 20.0];
            for len in 0..=temps.len() {
                let input = temps.get(..len).unwrap_or_default();
                let mut out: $real = -123.0;
                let mut detail = dirty_detail();
                // SAFETY: the input prefix is readable; output and detail are disjoint locals.
                let code = unsafe {
                    capi::$export(temps.as_ptr(), len, 18.0, &raw mut out, &raw mut detail)
                };
                match series::hdd_hourly(input, 18.0) {
                    Ok(expected) => {
                        assert_eq!(code, 0);
                        assert_eq!(out.to_bits(), expected.to_bits());
                        check_detail(detail, 0, "", "");
                    }
                    Err(Error::InvalidInput { name, reason }) => {
                        assert_eq!(code, 257);
                        assert_eq!(out.to_bits(), <$real>::to_bits(-123.0));
                        check_detail(detail, code, name, reason);
                    }
                    other => assert!(other.is_ok(), "unexpected core result: {other:?}"),
                }
            }

            // Given a null input with zero length, when called, then the pointer error wins.
            let mut out: $real = -123.0;
            let mut detail = dirty_detail();
            let code = {
                // SAFETY: the null input is rejected before access; writable locals are disjoint.
                unsafe { capi::$export(ptr::null(), 0, 18.0, &raw mut out, &raw mut detail) }
            };
            assert_eq!(code, 259);
            assert_eq!(out.to_bits(), <$real>::to_bits(-123.0));
            check_detail(detail, code, "temps", "the pointer is null");
        }
    };
}

slice_cases!(short_slices_f64_match_core, f64, rm_energybasic_hdd_hourly);
slice_cases!(
    short_slices_f32_match_core,
    f32,
    rm_energybasic_hdd_hourly_f32
);

#[test]
fn packed_status_kinds_have_exact_names() {
    // Given each status kind, when packed with an argument position, then metadata stays exact.
    for (kind, expected) in [
        (0, "ok"),
        (1, "invalid_input"),
        (2, "no_value"),
        (3, "null_pointer"),
        (4, "panic"),
        (5, "unknown_error"),
        (255, "unknown"),
    ] {
        for position_bits in [0, 256, 65_280] {
            let code = position_bits + kind;
            assert_eq!(capi::rm_energybasic_error_kind(code), kind);
            // SAFETY: the exported function returns a static nul-terminated string.
            let name =
                unsafe { core::ffi::CStr::from_ptr(capi::rm_energybasic_error_kind_name(code)) };
            assert_eq!(name.to_bytes(), expected.as_bytes());
        }
    }
}
