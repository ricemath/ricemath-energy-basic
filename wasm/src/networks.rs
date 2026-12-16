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

/// The arguments not yet taken.
struct Args<'a, T>(&'a [T]);

impl<T: Copy> Args<'_, T> {
    fn list(&mut self, length: usize) -> Result<*const T, Fault> {
        let (head, tail) = self.0.split_at_checked(length).ok_or(COUNT)?;
        self.0 = tail;
        Ok(head.as_ptr())
    }
    fn one(&mut self) -> Result<T, Fault> {
        let (&value, tail) = self.0.split_first().ok_or(COUNT)?;
        self.0 = tail;
        Ok(value)
    }
    fn end(&self) -> Result<(), Fault> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(COUNT)
        }
    }
}

macro_rules! networks {
    ($name:ident, $t:ty; $step_cn:ident, $step_exact:ident, $demand:ident, $split:ident, $steady:ident, $tau:ident, $net_exact:ident, $net_cn:ident) => {
        fn $name(
            function: u32,
            args: &[f64],
            out: &mut Vec<f64>,
            d: &mut RmEnergybasicErrorDetail,
        ) -> Result<i32, Fault> {
            let v: Vec<$t> = args.iter().map(|v| <$t as Float>::from_f64(*v)).collect();
            let mut a = Args(&v);
            let n: usize = if (4..=7).contains(&function) {
                whole(*args.first().ok_or(COUNT)?)?
            } else {
                0
            };
            if (4..=7).contains(&function) && !(1..=16).contains(&n) {
                return Err(Fault::BadCall("n must be 1 to 16"));
            }
            let mut result: [$t; 16] = [0.0; 16];
            let r = result.as_mut_ptr();
            // Every unsafe call below follows `end`: each list has the length that its function
            // (and n) requires, and result holds the longest output.
            let (code, count) = match function {
                0..=2 => {
                    let (b, dt, mass, i) = (a.list(6)?, a.one()?, a.one()?, a.list(5)?);
                    if function == 2 {
                        let set_air = a.one()?;
                        a.end()?;
                        // SAFETY: the argument lengths are checked above.
                        (unsafe { capi::$demand(b, dt, mass, i, set_air, r, d) }, 1)
                    } else {
                        a.end()?;
                        let step = if function == 0 {
                            capi::$step_cn
                        } else {
                            capi::$step_exact
                        };
                        // SAFETY: the argument lengths are checked above.
                        (unsafe { step(b, dt, mass, i, r.cast(), d) }, 4)
                    }
                }
                3 => {
                    let (b, c, e, f, g, h, i) = (
                        a.one()?,
                        a.one()?,
                        a.one()?,
                        a.one()?,
                        a.one()?,
                        a.one()?,
                        a.one()?,
                    );
                    a.end()?;
                    // SAFETY: the output holds the 3 values.
                    (unsafe { capi::$split(b, c, e, f, g, h, i, r.cast(), d) }, 3)
                }
                4..=7 => {
                    a.one()?;
                    let (c, o, g) = (a.list(n)?, a.list(n)?, a.list(n * n)?);
                    let code = if function == 4 {
                        let (t_out, heat) = (a.one()?, a.list(n)?);
                        a.end()?;
                        // SAFETY: every buffer has the length that n requires.
                        unsafe { capi::$steady(c, n, o, g, t_out, heat, r, d) }
                    } else if function == 5 {
                        a.end()?;
                        // SAFETY: every buffer has the length that n requires.
                        unsafe { capi::$tau(c, n, o, g, r, d) }
                    } else {
                        let (dt, state, t_out, heat) = (a.one()?, a.list(n)?, a.one()?, a.list(n)?);
                        a.end()?;
                        let step = if function == 6 {
                            capi::$net_exact
                        } else {
                            capi::$net_cn
                        };
                        // SAFETY: every buffer has the length that n requires.
                        unsafe { step(c, n, o, g, dt, state, t_out, heat, r, d) }
                    };
                    (code, n)
                }
                _ => return Err(Fault::BadCall("unknown function number")),
            };
            out.extend(result.into_iter().take(count).map(f64::from));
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
