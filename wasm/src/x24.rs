//! WebAssembly calls 60 to 67: the 5R1C model and the RC network, over the C functions.
use super::{EMPTY_DETAIL, Fault};
use ricemath_energy_basic::Float;
use ricemath_energy_basic_capi::{
    self as capi, RM_ENERGYBASIC_RC_NETWORK_MAX_NODES, RmEnergybasicFiveRoneC,
    RmEnergybasicFiveRoneCInput, RmEnergybasicFiveRoneCState,
};

/// First call number of this part.
pub(crate) const FIRST: u32 = 60;

fn status(code: i32, detail: Box<capi::RmEnergybasicErrorDetail>) -> Result<(), Fault> {
    if code == 0 {
        Ok(())
    } else {
        Err(Fault::Code(code, detail))
    }
}

fn take<'a>(args: &mut &'a [f64], count: usize) -> Result<&'a [f64], Fault> {
    let (head, tail) = args
        .split_at_checked(count)
        .ok_or(Fault::BadCall("wrong argument count"))?;
    *args = tail;
    Ok(head)
}

fn scalar(args: &mut &[f64]) -> Result<f64, Fault> {
    take(args, 1)?
        .first()
        .copied()
        .ok_or(Fault::BadCall("wrong argument count"))
}

fn nodes(args: &mut &[f64]) -> Result<usize, Fault> {
    let v = scalar(args)?;
    (1..=RM_ENERGYBASIC_RC_NETWORK_MAX_NODES)
        .find(|k| u8::try_from(*k).is_ok_and(|k| f64::from(k).to_bits() == v.to_bits()))
        .ok_or(Fault::BadCall("node count must be 1 to 8"))
}

fn done(args: &[f64]) -> Result<(), Fault> {
    if args.is_empty() {
        Ok(())
    } else {
        Err(Fault::BadCall("wrong argument count"))
    }
}

macro_rules! part {
    ($name:ident, $t:ty; $step_cn:ident, $step_exact:ident, $demand:ident, $split:ident,
     $steady:ident, $tau:ident, $rc_exact:ident, $rc_cn:ident) => {
        mod $name {
            use super::*;

            fn real(args: &mut &[f64]) -> Result<$t, Fault> {
                Ok(<$t>::from_f64(scalar(args)?))
            }
            fn reals(args: &mut &[f64], count: usize) -> Result<Vec<$t>, Fault> {
                Ok(take(args, count)?
                    .iter()
                    .map(|v| <$t>::from_f64(*v))
                    .collect())
            }
            fn building(args: &mut &[f64]) -> Result<RmEnergybasicFiveRoneC<$t>, Fault> {
                Ok(RmEnergybasicFiveRoneC {
                    h_ve: real(args)?,
                    h_is: real(args)?,
                    h_w: real(args)?,
                    h_ms: real(args)?,
                    h_em: real(args)?,
                    c_m: real(args)?,
                })
            }
            fn input(args: &mut &[f64]) -> Result<RmEnergybasicFiveRoneCInput<$t>, Fault> {
                Ok(RmEnergybasicFiveRoneCInput {
                    t_sup: real(args)?,
                    t_ext: real(args)?,
                    phi_air: real(args)?,
                    phi_surface: real(args)?,
                    phi_mass: real(args)?,
                })
            }
            pub fn call(function: u32, mut args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
                let args = &mut args;
                let mut detail = Box::new(EMPTY_DETAIL);
                match function {
                    60 | 61 => {
                        let b = building(args)?;
                        let dt = real(args)?;
                        let mass = real(args)?;
                        let i = input(args)?;
                        done(args)?;
                        let z = <$t>::from_f64(0.0);
                        let mut s = RmEnergybasicFiveRoneCState {
                            mass_end: z,
                            mass_mean: z,
                            surface: z,
                            air: z,
                        };
                        // SAFETY: all pointers are distinct live locals.
                        let code = unsafe {
                            if function == 60 {
                                capi::$step_cn(
                                    &raw const b,
                                    dt,
                                    mass,
                                    &raw const i,
                                    &raw mut s,
                                    &raw mut *detail,
                                )
                            } else {
                                capi::$step_exact(
                                    &raw const b,
                                    dt,
                                    mass,
                                    &raw const i,
                                    &raw mut s,
                                    &raw mut *detail,
                                )
                            }
                        };
                        status(code, detail)?;
                        out.extend([s.mass_end, s.mass_mean, s.surface, s.air].map(|v| v.to_f64()));
                    }
                    62 => {
                        let (b, dt, mass, i) =
                            (building(args)?, real(args)?, real(args)?, input(args)?);
                        let set_air = real(args)?;
                        done(args)?;
                        let mut v = <$t>::from_f64(0.0);
                        // SAFETY: all pointers are distinct live locals.
                        let code = unsafe {
                            capi::$demand(
                                &raw const b,
                                dt,
                                mass,
                                &raw const i,
                                set_air,
                                &raw mut v,
                                &raw mut *detail,
                            )
                        };
                        status(code, detail)?;
                        out.push(v.to_f64());
                    }
                    63 => {
                        let a = reals(args, 7)?;
                        done(args)?;
                        let [p, q, r, s, t, u, w] = a[..] else {
                            return Err(Fault::BadCall("wrong argument count"));
                        };
                        let mut v = [<$t>::from_f64(0.0); 3];
                        // SAFETY: out is a live local array of three values.
                        let code = unsafe {
                            capi::$split(p, q, r, s, t, u, w, &raw mut v, &raw mut *detail)
                        };
                        status(code, detail)?;
                        out.extend(v.map(|x| x.to_f64()));
                    }
                    64..=67 => {
                        let n = nodes(args)?;
                        let cap = reals(args, n)?;
                        let g_out = reals(args, n)?;
                        let g = reals(args, n * n)?;
                        let mut v = vec![<$t>::from_f64(0.0); n];
                        // SAFETY: every buffer holds the length the C function documents.
                        let code = unsafe {
                            match function {
                                64 => {
                                    let t_out = real(args)?;
                                    let heat = reals(args, n)?;
                                    done(args)?;
                                    capi::$steady(
                                        n,
                                        cap.as_ptr(),
                                        g_out.as_ptr(),
                                        g.as_ptr(),
                                        t_out,
                                        heat.as_ptr(),
                                        v.as_mut_ptr(),
                                        &raw mut *detail,
                                    )
                                }
                                65 => {
                                    done(args)?;
                                    capi::$tau(
                                        n,
                                        cap.as_ptr(),
                                        g_out.as_ptr(),
                                        g.as_ptr(),
                                        v.as_mut_ptr(),
                                        &raw mut *detail,
                                    )
                                }
                                _ => {
                                    let dt = real(args)?;
                                    let state = reals(args, n)?;
                                    let t_out = real(args)?;
                                    let heat = reals(args, n)?;
                                    done(args)?;
                                    if function == 66 {
                                        capi::$rc_exact(
                                            n,
                                            cap.as_ptr(),
                                            g_out.as_ptr(),
                                            g.as_ptr(),
                                            dt,
                                            state.as_ptr(),
                                            t_out,
                                            heat.as_ptr(),
                                            v.as_mut_ptr(),
                                            &raw mut *detail,
                                        )
                                    } else {
                                        capi::$rc_cn(
                                            n,
                                            cap.as_ptr(),
                                            g_out.as_ptr(),
                                            g.as_ptr(),
                                            dt,
                                            state.as_ptr(),
                                            t_out,
                                            heat.as_ptr(),
                                            v.as_mut_ptr(),
                                            &raw mut *detail,
                                        )
                                    }
                                }
                            }
                        };
                        status(code, detail)?;
                        out.extend(v.iter().map(|x| x.to_f64()));
                    }
                    _ => return Err(Fault::BadCall("unknown function number")),
                }
                Ok(())
            }
        }
    };
}
part!(f64_part, f64; rm_energybasic_iso13790_5r1c_step_cn, rm_energybasic_iso13790_5r1c_step_exact, rm_energybasic_iso13790_5r1c_demand_cn, rm_energybasic_iso13790_gain_split, rm_energybasic_rc_network_steady, rm_energybasic_rc_network_time_constants, rm_energybasic_rc_network_step_exact, rm_energybasic_rc_network_step_cn);
part!(f32_part, f32; rm_energybasic_iso13790_5r1c_step_cn_f32, rm_energybasic_iso13790_5r1c_step_exact_f32, rm_energybasic_iso13790_5r1c_demand_cn_f32, rm_energybasic_iso13790_gain_split_f32, rm_energybasic_rc_network_steady_f32, rm_energybasic_rc_network_time_constants_f32, rm_energybasic_rc_network_step_exact_f32, rm_energybasic_rc_network_step_cn_f32);

/// Calls function 60 to 67 in the precision selected by T; clears `out` first.
pub(crate) fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if T::MANTISSA_DIGITS == 24 {
        f32_part::call(function, args, out)
    } else {
        f64_part::call(function, args, out)
    }
}
