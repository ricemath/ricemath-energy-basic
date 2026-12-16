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
use ricemath_energy_basic_capi::{self as capi, RmEnergybasicErrorDetail};

const COUNT: Fault = Fault::BadCall("wrong argument count");

macro_rules! networks {
    ($module:ident, $t:ty; $step_cn:ident, $step_exact:ident, $demand:ident, $split:ident, $steady:ident, $tau:ident, $net_exact:ident, $net_cn:ident) => {
        mod $module {
            use super::{COUNT, Fault, RmEnergybasicErrorDetail, capi, whole};

            type Detail = RmEnergybasicErrorDetail;
            type Outcome = Result<(i32, Vec<$t>), Fault>;

            fn five(function: u32, v: &[$t], detail: &mut Detail) -> Outcome {
                let (building, rest) = v.split_at_checked(6).ok_or(COUNT)?;
                let [dt, mass, rest @ ..] = rest else {
                    return Err(COUNT);
                };
                let (input, set_air) = rest.split_at_checked(5).ok_or(COUNT)?;
                let (b, i) = (building.as_ptr(), input.as_ptr());
                let mut result = vec![0.0; 4];
                let r = result.as_mut_ptr();
                let code = match (function, set_air) {
                    (0 | 1, []) => {
                        let step = if function == 0 {
                            capi::$step_cn
                        } else {
                            capi::$step_exact
                        };
                        // SAFETY: the lengths are checked above; the output holds 4 values.
                        unsafe { step(b, *dt, *mass, i, r.cast(), detail) }
                    }
                    (2, [set_air]) => {
                        result.truncate(1);
                        // SAFETY: the lengths are checked above; the output holds 1 value.
                        unsafe { capi::$demand(b, *dt, *mass, i, *set_air, r, detail) }
                    }
                    _ => return Err(COUNT),
                };
                Ok((code, result))
            }

            fn split(v: &[$t], detail: &mut Detail) -> Outcome {
                let &[a, b, c, d, e, f, g] = v else {
                    return Err(COUNT);
                };
                let mut result = vec![0.0; 3];
                let r = result.as_mut_ptr().cast();
                // SAFETY: the output holds 3 values.
                let code = unsafe { capi::$split(a, b, c, d, e, f, g, r, detail) };
                Ok((code, result))
            }

            fn network(function: u32, args: &[f64], v: &[$t], detail: &mut Detail) -> Outcome {
                let n: usize = whole(*args.first().ok_or(COUNT)?)?;
                if !(1..=16).contains(&n) {
                    return Err(Fault::BadCall("n must be 1 to 16"));
                }
                let (_, rest) = v.split_at_checked(1).ok_or(COUNT)?;
                let (capacitance, rest) = rest.split_at_checked(n).ok_or(COUNT)?;
                let (g_out, rest) = rest.split_at_checked(n).ok_or(COUNT)?;
                let (g, rest) = rest.split_at_checked(n * n).ok_or(COUNT)?;
                let (c, o, m) = (capacitance.as_ptr(), g_out.as_ptr(), g.as_ptr());
                let mut result = vec![0.0; n];
                let r = result.as_mut_ptr();
                let code = match (function, rest) {
                    (4, [t_out, heat @ ..]) if heat.len() == n => {
                        // SAFETY: every buffer has the length that n requires.
                        unsafe { capi::$steady(c, n, o, m, *t_out, heat.as_ptr(), r, detail) }
                    }
                    (5, []) => {
                        // SAFETY: every buffer has the length that n requires.
                        unsafe { capi::$tau(c, n, o, m, r, detail) }
                    }
                    (6 | 7, [dt, rest @ ..]) if rest.len() == 2 * n + 1 => {
                        let (state, rest) = rest.split_at(n);
                        let [t_out, heat @ ..] = rest else {
                            return Err(COUNT);
                        };
                        let step = if function == 6 {
                            capi::$net_exact
                        } else {
                            capi::$net_cn
                        };
                        let (s, h) = (state.as_ptr(), heat.as_ptr());
                        // SAFETY: every buffer has the length that n requires.
                        unsafe { step(c, n, o, m, *dt, s, *t_out, h, r, detail) }
                    }
                    _ => return Err(COUNT),
                };
                Ok((code, result))
            }

            pub(super) fn call(function: u32, args: &[f64], detail: &mut Detail) -> Outcome {
                let v: Vec<$t> = args
                    .iter()
                    .map(|v| <$t as ricemath_energy_basic::Float>::from_f64(*v))
                    .collect();
                match function {
                    0..=2 => five(function, &v, detail),
                    3 => split(&v, detail),
                    4..=7 => network(function, args, &v, detail),
                    _ => Err(Fault::BadCall("unknown function number")),
                }
            }
        }
    };
}
networks! { double, f64; rm_energybasic_iso13790_5r1c_step_cn, rm_energybasic_iso13790_5r1c_step_exact, rm_energybasic_iso13790_5r1c_demand_cn, rm_energybasic_iso13790_gain_split, rm_energybasic_rc_network_steady, rm_energybasic_rc_network_time_constants, rm_energybasic_rc_network_step_exact, rm_energybasic_rc_network_step_cn }
networks! { single, f32; rm_energybasic_iso13790_5r1c_step_cn_f32, rm_energybasic_iso13790_5r1c_step_exact_f32, rm_energybasic_iso13790_5r1c_demand_cn_f32, rm_energybasic_iso13790_gain_split_f32, rm_energybasic_rc_network_steady_f32, rm_energybasic_rc_network_time_constants_f32, rm_energybasic_rc_network_step_exact_f32, rm_energybasic_rc_network_step_cn_f32 }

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
    let mut detail = EMPTY_DETAIL;
    let code = if T::MANTISSA_DIGITS == 24 {
        let (code, result) = single::call(function, args, &mut detail)?;
        out.extend(result.into_iter().map(f64::from));
        code
    } else {
        let (code, result) = double::call(function, args, &mut detail)?;
        out.extend(result);
        code
    };
    if code != 0 {
        out.clear();
        return Err(Fault::Code(code, Box::new(detail)));
    }
    Ok(())
}
