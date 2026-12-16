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

macro_rules! networks {
    ($name:ident, $t:ty; $step_cn:ident, $step_exact:ident, $demand:ident, $split:ident, $steady:ident, $tau:ident, $net_exact:ident, $net_cn:ident) => {
        fn $name(
            function: u32,
            args: &[f64],
            out: &mut Vec<f64>,
            d: &mut RmEnergybasicErrorDetail,
        ) -> Result<i32, Fault> {
            const COUNT: Fault = Fault::BadCall("wrong argument count");
            let v: Vec<$t> = args.iter().map(|v| <$t as Float>::from_f64(*v)).collect();
            let n: usize = if (4..=7).contains(&function) {
                whole(*args.first().ok_or(COUNT)?)?
            } else {
                0
            };
            if (4..=7).contains(&function) && !(1..=16).contains(&n) {
                return Err(Fault::BadCall("n must be 1 to 16"));
            }
            let net = 1 + 2 * n + n * n;
            let (length, results) = match function {
                0 | 1 => (13, 4),
                2 => (14, 1),
                3 => (7, 3),
                4 => (net + 1 + n, n),
                5 => (net, n),
                6 | 7 => (net + 2 + 2 * n, n),
                _ => return Err(Fault::BadCall("unknown function number")),
            };
            if v.len() != length {
                return Err(COUNT);
            }
            let mut result: Vec<$t> = vec![0.0; results];
            let r = result.as_mut_ptr();
            let at = |i: usize| v[i..].as_ptr();
            let (c, o, g) = (at(1), at(1 + n), at(1 + 2 * n));
            // SAFETY: the argument count is checked above, so every input has the length that
            // its function (and n) requires; result has the output length of that function.
            let code = unsafe {
                match function {
                    0 => capi::$step_cn(at(0), v[6], v[7], at(8), r.cast(), d),
                    1 => capi::$step_exact(at(0), v[6], v[7], at(8), r.cast(), d),
                    2 => capi::$demand(at(0), v[6], v[7], at(8), v[13], r, d),
                    3 => capi::$split(v[0], v[1], v[2], v[3], v[4], v[5], v[6], r.cast(), d),
                    4 => capi::$steady(c, n, o, g, v[net], at(net + 1), r, d),
                    5 => capi::$tau(c, n, o, g, r, d),
                    6 => capi::$net_exact(
                        c,
                        n,
                        o,
                        g,
                        v[net],
                        at(net + 1),
                        v[net + 1 + n],
                        at(net + 2 + n),
                        r,
                        d,
                    ),
                    _ => capi::$net_cn(
                        c,
                        n,
                        o,
                        g,
                        v[net],
                        at(net + 1),
                        v[net + 1 + n],
                        at(net + 2 + n),
                        r,
                        d,
                    ),
                }
            };
            out.extend(result.into_iter().map(f64::from));
            Ok(code)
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
    let run = if T::MANTISSA_DIGITS == 24 {
        single
    } else {
        double
    };
    let code = run(function, args, out, &mut detail)?;
    if code != 0 {
        out.clear();
        return Err(Fault::Code(code, Box::new(detail)));
    }
    Ok(())
}
