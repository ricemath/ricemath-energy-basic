//! The 5R1C model and RC network calls: function numbers 100 and up.
//!
//! | number | function | arguments | results |
//! |---|---|---|---|
//! | 100, 101 | 5R1C step CN, exact | 6 building, dt, mass, 5 input | 4 |
//! | 102 | 5R1C demand CN | 6 building, dt, mass, 5 input, `set_air` | 1 |
//! | 103 | gain split | 7 | 3 |
//! | 104 | network steady | n, capacitance, `g_out`, g, `t_out`, heat | n |
//! | 105 | network time constants | n, capacitance, `g_out`, g | n |
//! | 106, 107 | network step exact, CN | n, capacitance, `g_out`, g, dt, state, `t_out`, heat | n |
use crate::{EMPTY_DETAIL, Fault, whole};
use ricemath_energy_basic::Float;
use ricemath_energy_basic_capi::{self as capi, RmEnergybasicErrorDetail};

macro_rules! networks {
    ($name:ident, $t:ty; $step_cn:ident, $step_exact:ident, $demand:ident, $split:ident, $steady:ident, $tau:ident, $net_exact:ident, $net_cn:ident) => {
        /// `v` must have the length that `function` and `n` require.
        #[rustfmt::skip]
        unsafe fn $name(function: u32, v: &[$t], n: usize, r: &mut [$t; 16], d: &mut RmEnergybasicErrorDetail) -> i32 {
            let p = |i: usize| v.as_ptr().wrapping_add(i);
            let x = |i: usize| v.get(i).copied().unwrap_or_default();
            let r = r.as_mut_ptr();
            // Start of g and of the values that follow it.
            let (g, q) = (1 + 2 * n, 1 + 2 * n + n * n);
            // SAFETY: the caller checked the length of v; r holds the longest output.
            unsafe {
                match function {
                    100 => capi::$step_cn(p(0), x(6), x(7), p(8), r.cast(), d),
                    101 => capi::$step_exact(p(0), x(6), x(7), p(8), r.cast(), d),
                    102 => capi::$demand(p(0), x(6), x(7), p(8), x(13), r, d),
                    103 => capi::$split(x(0), x(1), x(2), x(3), x(4), x(5), x(6), r.cast(), d),
                    104 => capi::$steady(p(1), n, p(1 + n), p(g), x(q), p(q + 1), r, d),
                    105 => capi::$tau(p(1), n, p(1 + n), p(g), r, d),
                    106 => capi::$net_exact(p(1), n, p(1 + n), p(g), x(q), p(q + 1), x(q + 1 + n), p(q + 2 + n), r, d),
                    _ => capi::$net_cn(p(1), n, p(1 + n), p(g), x(q), p(q + 1), x(q + 1 + n), p(q + 2 + n), r, d),
                }
            }
        }
    };
}
networks! { double, f64; rm_energybasic_iso13790_5r1c_step_cn, rm_energybasic_iso13790_5r1c_step_exact, rm_energybasic_iso13790_5r1c_demand_cn, rm_energybasic_iso13790_gain_split, rm_energybasic_rc_network_steady, rm_energybasic_rc_network_time_constants, rm_energybasic_rc_network_step_exact, rm_energybasic_rc_network_step_cn }
networks! { single, f32; rm_energybasic_iso13790_5r1c_step_cn_f32, rm_energybasic_iso13790_5r1c_step_exact_f32, rm_energybasic_iso13790_5r1c_demand_cn_f32, rm_energybasic_iso13790_gain_split_f32, rm_energybasic_rc_network_steady_f32, rm_energybasic_rc_network_time_constants_f32, rm_energybasic_rc_network_step_exact_f32, rm_energybasic_rc_network_step_cn_f32 }

/// Runs function 100 to 107 and writes the widened results to `out`.
pub(crate) fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let n: usize = match function {
        104..=107 => whole(args.first().copied().unwrap_or(0.0))?,
        _ => 0,
    };
    if (104..=107).contains(&function) && !(1..=16).contains(&n) {
        return Err(Fault::BadCall("n must be 1 to 16"));
    }
    let (length, count) = match function {
        100 | 101 => (13, 4),
        102 => (14, 1),
        103 => (7, 3),
        104 => (2 + 3 * n + n * n, n),
        105 => (1 + 2 * n + n * n, n),
        106 | 107 => (3 + 4 * n + n * n, n),
        _ => return Err(Fault::BadCall("unknown function number")),
    };
    if args.len() != length {
        return Err(Fault::BadCall("wrong argument count"));
    }
    let mut detail = EMPTY_DETAIL;
    let code = if T::MANTISSA_DIGITS == 24 {
        let v: Vec<f32> = args.iter().map(|v| f32::from_f64(*v)).collect();
        let mut r = [0.0; 16];
        // SAFETY: the length of v is checked above.
        let code = unsafe { single(function, &v, n, &mut r, &mut detail) };
        out.extend(r.into_iter().take(count).map(f64::from));
        code
    } else {
        let mut r = [0.0; 16];
        // SAFETY: the length of args is checked above.
        let code = unsafe { double(function, args, n, &mut r, &mut detail) };
        out.extend(r.into_iter().take(count));
        code
    };
    if code != 0 {
        out.clear();
        return Err(Fault::Code(code, Box::new(detail)));
    }
    Ok(())
}
