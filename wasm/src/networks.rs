//! The 5R1C model and RC network calls, numbered apart from the main function table.
//!
//! | number | function | arguments | results |
//! |---|---|---|---|
//! | 0, 1 | 5R1C step CN, exact | 6 building, dt, mass, 5 input | 4 |
//! | 2 | 5R1C demand CN | 6 building, dt, mass, 5 input, `set_air` | 1 |
//! | 3 | gain split | 7 | 3 |
//! | 4 | network steady | n, capacitance, `g_out`, g, `t_out`, heat | n |
//! | 5 | network time constants | n, capacitance, `g_out`, g | n |
//! | 6, 7 | network step exact, CN | n, capacitance, `g_out`, g, dt, state, `t_out`, heat | n |
use crate::{EMPTY_DETAIL, Fault, whole};
use ricemath_energy_basic::Float;
use ricemath_energy_basic_capi as capi;

macro_rules! networks {
    ($name:ident, $t:ty; $step_cn:ident, $step_exact:ident, $demand:ident, $split:ident, $steady:ident, $tau:ident, $net_exact:ident, $net_cn:ident) => {
        fn $name(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
            let mut detail = EMPTY_DETAIL;
            let v: Vec<$t> = args.iter().map(|v| <$t>::from_f64(*v)).collect();
            let count = || Fault::BadCall("wrong argument count");
            let mut result: Vec<$t>;
            let code = match function {
                0..=2 => {
                    let demand = function == 2;
                    if v.len() != if demand { 14 } else { 13 } {
                        return Err(count());
                    }
                    let (building, rest) = v.split_at(6);
                    let [dt, mass, input @ ..] = rest else {
                        return Err(count());
                    };
                    result = vec![0.0; if demand { 1 } else { 4 }];
                    if demand {
                        let [input @ .., set_air] = input else {
                            return Err(count());
                        };
                        // SAFETY: the lengths are checked above; the output is a distinct buffer.
                        unsafe {
                            capi::$demand(
                                building.as_ptr(),
                                *dt,
                                *mass,
                                input.as_ptr(),
                                *set_air,
                                result.as_mut_ptr(),
                                &raw mut detail,
                            )
                        }
                    } else {
                        let step = if function == 0 {
                            capi::$step_cn
                        } else {
                            capi::$step_exact
                        };
                        // SAFETY: the lengths are checked above; the output holds 4 values.
                        unsafe {
                            step(
                                building.as_ptr(),
                                *dt,
                                *mass,
                                input.as_ptr(),
                                result.as_mut_ptr().cast(),
                                &raw mut detail,
                            )
                        }
                    }
                }
                3 => {
                    let &[a, b, c, d, e, f, g] = v.as_slice() else {
                        return Err(count());
                    };
                    result = vec![0.0; 3];
                    // SAFETY: the output holds 3 values.
                    unsafe {
                        capi::$split(
                            a,
                            b,
                            c,
                            d,
                            e,
                            f,
                            g,
                            result.as_mut_ptr().cast(),
                            &raw mut detail,
                        )
                    }
                }
                4..=7 => {
                    let n: usize = whole(*args.first().ok_or_else(count)?)?;
                    if !(1..=16).contains(&n) {
                        return Err(Fault::BadCall("n must be 1 to 16"));
                    }
                    let base = 2 * n + n * n;
                    let extra = match function {
                        4 => 1 + n,
                        5 => 0,
                        _ => 2 + 2 * n,
                    };
                    if v.len() != 1 + base + extra {
                        return Err(count());
                    }
                    let (_, rest) = v.split_at(1);
                    let (capacitance, rest) = rest.split_at(n);
                    let (g_out, rest) = rest.split_at(n);
                    let (g, rest) = rest.split_at(n * n);
                    let (c, o, m) = (capacitance.as_ptr(), g_out.as_ptr(), g.as_ptr());
                    result = vec![0.0; n];
                    let r = result.as_mut_ptr();
                    match (function, rest) {
                        (4, [t_out, heat @ ..]) => {
                            // SAFETY: every buffer has the length that n requires.
                            unsafe {
                                capi::$steady(c, n, o, m, *t_out, heat.as_ptr(), r, &raw mut detail)
                            }
                        }
                        (5, []) => {
                            // SAFETY: every buffer has the length that n requires.
                            unsafe { capi::$tau(c, n, o, m, r, &raw mut detail) }
                        }
                        (_, [dt, rest @ ..]) => {
                            let (state, rest) = rest.split_at(n);
                            let [t_out, heat @ ..] = rest else {
                                return Err(count());
                            };
                            let step = if function == 6 {
                                capi::$net_exact
                            } else {
                                capi::$net_cn
                            };
                            // SAFETY: every buffer has the length that n requires.
                            unsafe {
                                step(
                                    c,
                                    n,
                                    o,
                                    m,
                                    *dt,
                                    state.as_ptr(),
                                    *t_out,
                                    heat.as_ptr(),
                                    r,
                                    &raw mut detail,
                                )
                            }
                        }
                        _ => return Err(count()),
                    }
                }
                _ => return Err(Fault::BadCall("unknown function number")),
            };
            if code != 0 {
                return Err(Fault::Code(code, Box::new(detail)));
            }
            out.extend(result.into_iter().map(Float::to_f64));
            Ok(())
        }
    };
}
networks! { call_f64, f64; rm_energybasic_iso13790_5r1c_step_cn, rm_energybasic_iso13790_5r1c_step_exact, rm_energybasic_iso13790_5r1c_demand_cn, rm_energybasic_iso13790_gain_split, rm_energybasic_rc_network_steady, rm_energybasic_rc_network_time_constants, rm_energybasic_rc_network_step_exact, rm_energybasic_rc_network_step_cn }
networks! { call_f32, f32; rm_energybasic_iso13790_5r1c_step_cn_f32, rm_energybasic_iso13790_5r1c_step_exact_f32, rm_energybasic_iso13790_5r1c_demand_cn_f32, rm_energybasic_iso13790_gain_split_f32, rm_energybasic_rc_network_steady_f32, rm_energybasic_rc_network_time_constants_f32, rm_energybasic_rc_network_step_exact_f32, rm_energybasic_rc_network_step_cn_f32 }

/// Calls a 5R1C or network function in the precision selected by T.
/// Clears out first and writes the widened results on success.
/// # Errors
/// Returns a bad call for an unknown number or argument shape, or the C error.
pub fn call_network<T: Float>(
    function: u32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    out.clear();
    if T::MANTISSA_DIGITS == 24 {
        call_f32(function, args, out)
    } else {
        call_f64(function, args, out)
    }
}
