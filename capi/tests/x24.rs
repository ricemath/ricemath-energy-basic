//! Given/When/Then: the C functions of the 5R1C model and the N-node network return the same
//! values as the core functions on every row of `tests/data/iso13790.tsv` and
//! `tests/data/rc_network.tsv`, in both precisions, and report bad input with an error code.
use core::ptr::{null, null_mut};
use ricemath_energy_basic::Float;
use ricemath_energy_basic::iso13790::{self, FiveRoneC, FiveRoneCInput, FiveRoneCState};
use ricemath_energy_basic::rc_network::{self, RcNetwork};
use ricemath_energy_basic_capi::*;

type RowError = &'static str;

fn parse<T: Float>(text: &str) -> Result<T, RowError> {
    let value = text.parse::<f64>().map_err(|_| "bad number")?;
    Ok(T::from_f64(value))
}

fn list<T: Float>(field: &str) -> Result<Vec<T>, RowError> {
    let mut out = Vec::new();
    for part in field.split(';') {
        out.push(parse(part)?);
    }
    Ok(out)
}

fn cell<'a>(fields: &[&'a str], index: usize) -> Result<&'a str, RowError> {
    fields.get(index).copied().ok_or("short row")
}

fn nth<T: Copy>(items: &[T], index: usize) -> Result<T, RowError> {
    items.get(index).copied().ok_or("short list")
}

fn same<T: Float>(got: &[T], want: &[T]) -> Result<(), RowError> {
    if got.len() != want.len() {
        return Err("length");
    }
    for (got, want) in got.iter().zip(want) {
        if got.to_f64().to_bits() != want.to_f64().to_bits() {
            return Err("bits");
        }
    }
    Ok(())
}

fn five<T: Float>(values: &[T]) -> Result<FiveRoneC<T>, RowError> {
    Ok(FiveRoneC {
        h_ve: nth(values, 0)?,
        h_is: nth(values, 1)?,
        h_w: nth(values, 2)?,
        h_ms: nth(values, 3)?,
        h_em: nth(values, 4)?,
        c_m: nth(values, 5)?,
    })
}

fn five_c<T: Float>(values: &[T]) -> Result<RmEnergybasicFiveRoneC<T>, RowError> {
    let core = five(values)?;
    Ok(RmEnergybasicFiveRoneC {
        h_ve: core.h_ve,
        h_is: core.h_is,
        h_w: core.h_w,
        h_ms: core.h_ms,
        h_em: core.h_em,
        c_m: core.c_m,
    })
}

fn input<T: Float>(values: &[T]) -> Result<FiveRoneCInput<T>, RowError> {
    Ok(FiveRoneCInput {
        t_sup: nth(values, 2)?,
        t_ext: nth(values, 3)?,
        phi_air: nth(values, 4)?,
        phi_surface: nth(values, 5)?,
        phi_mass: nth(values, 6)?,
    })
}

fn input_c<T: Float>(values: &[T]) -> Result<RmEnergybasicFiveRoneCInput<T>, RowError> {
    let core = input(values)?;
    Ok(RmEnergybasicFiveRoneCInput {
        t_sup: core.t_sup,
        t_ext: core.t_ext,
        phi_air: core.phi_air,
        phi_surface: core.phi_surface,
        phi_mass: core.phi_mass,
    })
}

fn state_of<T: Float>(state: FiveRoneCState<T>) -> [T; 4] {
    [state.mass_end, state.mass_mean, state.surface, state.air]
}

fn array_n<T: Float, const N: usize>(values: &[T]) -> Result<[T; N], RowError> {
    let first = nth(values, 0)?;
    let mut out = [first; N];
    for (index, slot) in out.iter_mut().enumerate().skip(1) {
        *slot = nth(values, index)?;
    }
    Ok(out)
}

struct NetIn<'a, T> {
    kind: &'a str,
    cap: &'a [T],
    g_out: &'a [T],
    g: &'a [T],
    heat: &'a [T],
    state: &'a [T],
    t_out: T,
    dt: T,
}

macro_rules! suite {
    ($module:ident, $t:ty,
     $cn:ident, $exact:ident, $demand:ident, $split:ident,
     $steady:ident, $tau:ident, $rexact:ident, $rcn:ident) => {
        mod $module {
            use super::*;

            fn split_row(fields: &[&str]) -> Result<(), RowError> {
                let args = list::<$t>(cell(fields, 2)?)?;
                let want = iso13790::iso13790_gain_split(
                    nth(&args, 0)?,
                    nth(&args, 1)?,
                    nth(&args, 2)?,
                    nth(&args, 3)?,
                    nth(&args, 4)?,
                    nth(&args, 5)?,
                    nth(&args, 6)?,
                )
                .map_err(|_| "core split")?;
                let mut got = [<$t>::from_f64(0.0); 3];
                // SAFETY: `got` is a writable local and `detail` is null.
                let code = unsafe {
                    $split(
                        nth(&args, 0)?,
                        nth(&args, 1)?,
                        nth(&args, 2)?,
                        nth(&args, 3)?,
                        nth(&args, 4)?,
                        nth(&args, 5)?,
                        nth(&args, 6)?,
                        &raw mut got,
                        null_mut(),
                    )
                };
                if code != 0 {
                    return Err("c split");
                }
                same(&got, &want)
            }

            fn demand_row(building: &[$t], step: &[$t]) -> Result<(), RowError> {
                let core_b = five(building)?;
                let core_i = input(step)?;
                let c_b = five_c(building)?;
                let c_i = input_c(step)?;
                let want = iso13790::iso13790_5r1c_demand_cn(
                    &core_b,
                    nth(step, 0)?,
                    nth(step, 1)?,
                    &core_i,
                    nth(step, 7)?,
                )
                .map_err(|_| "core demand")?;
                let mut got = <$t>::from_f64(0.0);
                // SAFETY: the structs and `got` are live locals and `detail` is null.
                let code = unsafe {
                    $demand(
                        &raw const c_b,
                        nth(step, 0)?,
                        nth(step, 1)?,
                        &raw const c_i,
                        nth(step, 7)?,
                        &raw mut got,
                        null_mut(),
                    )
                };
                if code != 0 {
                    return Err("c demand");
                }
                same(&[got], &[want])
            }

            type StepFn = unsafe extern "C" fn(
                *const RmEnergybasicFiveRoneC<$t>,
                $t,
                $t,
                *const RmEnergybasicFiveRoneCInput<$t>,
                *mut RmEnergybasicFiveRoneCState<$t>,
                *mut RmEnergybasicErrorDetail,
            ) -> i32;

            fn step_row(kind: &str, building: &[$t], step: &[$t]) -> Result<(), RowError> {
                let core_b = five(building)?;
                let core_i = input(step)?;
                let c_b = five_c(building)?;
                let c_i = input_c(step)?;
                let (want, call): (FiveRoneCState<$t>, StepFn) = if kind == "cn" {
                    (
                        iso13790::iso13790_5r1c_step_cn(
                            &core_b,
                            nth(step, 0)?,
                            nth(step, 1)?,
                            &core_i,
                        )
                        .map_err(|_| "core cn")?,
                        $cn,
                    )
                } else {
                    (
                        iso13790::iso13790_5r1c_step_exact(
                            &core_b,
                            nth(step, 0)?,
                            nth(step, 1)?,
                            &core_i,
                        )
                        .map_err(|_| "core exact")?,
                        $exact,
                    )
                };
                let mut got = RmEnergybasicFiveRoneCState {
                    mass_end: <$t>::from_f64(0.0),
                    mass_mean: <$t>::from_f64(0.0),
                    surface: <$t>::from_f64(0.0),
                    air: <$t>::from_f64(0.0),
                };
                // SAFETY: the structs and `got` are live locals and `detail` is null.
                let code = unsafe {
                    call(
                        &raw const c_b,
                        nth(step, 0)?,
                        nth(step, 1)?,
                        &raw const c_i,
                        &raw mut got,
                        null_mut(),
                    )
                };
                if code != 0 {
                    return Err("c step");
                }
                same(
                    &[got.mass_end, got.mass_mean, got.surface, got.air],
                    &state_of(want),
                )
            }

            fn iso_row(fields: &[&str]) -> Result<(), RowError> {
                let kind = cell(fields, 0)?;
                if kind == "split" {
                    return split_row(fields);
                }
                let building = list::<$t>(cell(fields, 1)?)?;
                let step = list::<$t>(cell(fields, 2)?)?;
                if kind == "demand" {
                    demand_row(&building, &step)
                } else {
                    step_row(kind, &building, &step)
                }
            }

            #[test]
            fn iso13790_rows_match_core() -> Result<(), RowError> {
                let mut rows = 0_u32;
                for line in include_str!("../../tests/data/iso13790.tsv")
                    .lines()
                    .skip(1)
                {
                    let fields: Vec<_> = line.split('\t').collect();
                    iso_row(&fields)?;
                    rows += 1;
                }
                if rows == 0 {
                    return Err("no iso rows");
                }
                Ok(())
            }

            fn rc_net<const N: usize>(
                cap: &[$t],
                g_out: &[$t],
                g: &[$t],
            ) -> Result<RcNetwork<$t, N>, RowError> {
                Ok(RcNetwork {
                    capacitance: array_n(cap)?,
                    g_out: array_n(g_out)?,
                    g: {
                        let flat = array_n::<$t, N>(g)?;
                        let mut matrix = [flat; N];
                        let mut cursor = g;
                        for row in &mut matrix {
                            *row = array_n(cursor)?;
                            let rest = cursor.get(N..).ok_or("short conductance")?;
                            cursor = rest;
                        }
                        matrix
                    },
                })
            }

            fn rc_call<const N: usize>(
                row: &NetIn<'_, $t>,
                got: &mut [$t],
            ) -> Result<i32, RowError> {
                let out = got.as_mut_ptr();
                let (p, q, r) = (row.cap.as_ptr(), row.g_out.as_ptr(), row.g.as_ptr());
                let heat = row.heat.as_ptr();
                let state = row.state.as_ptr();
                match row.kind {
                    "steady" => Ok(
                        // SAFETY: each buffer length is the node count, or its square for `g`.
                        unsafe { $steady(N, p, q, r, row.t_out, heat, out, null_mut()) },
                    ),
                    // SAFETY: the three input buffers and `out` stay live for this call.
                    "tau" => Ok(unsafe { $tau(N, p, q, r, out, null_mut()) }),
                    // SAFETY: state and heat have one value per node.
                    "exact" => Ok(unsafe {
                        $rexact(N, p, q, r, row.dt, state, row.t_out, heat, out, null_mut())
                    }),
                    // SAFETY: state and heat have one value per node.
                    _ => Ok(unsafe {
                        $rcn(N, p, q, r, row.dt, state, row.t_out, heat, out, null_mut())
                    }),
                }
            }

            fn rc_want<const N: usize>(
                kind: &str,
                net: &RcNetwork<$t, N>,
                heat: &[$t; N],
                state: &[$t; N],
                t_out: $t,
                dt: $t,
            ) -> Result<[$t; N], RowError> {
                let value = match kind {
                    "steady" => rc_network::rc_network_steady(net, t_out, heat),
                    "tau" => rc_network::rc_network_time_constants(net),
                    "exact" => rc_network::rc_network_step_exact(net, dt, state, t_out, heat),
                    _ => rc_network::rc_network_step_cn(net, dt, state, t_out, heat),
                };
                value.map_err(|_| "core network")
            }

            fn rc_one<const N: usize>(fields: &[&str]) -> Result<(), RowError> {
                let parts: Vec<_> = cell(fields, 2)?.split('|').collect();
                let cap = list::<$t>(cell(&parts, 0)?)?;
                let g_out = list::<$t>(cell(&parts, 1)?)?;
                let g = list::<$t>(cell(&parts, 2)?)?;
                let heat = list::<$t>(cell(&parts, 3)?)?;
                let t_out = list::<$t>(cell(&parts, 4)?)?;
                let state = list::<$t>(cell(&parts, 5)?)?;
                let dt = list::<$t>(cell(&parts, 6)?)?;
                let kind = cell(fields, 0)?;
                let row = NetIn {
                    kind,
                    cap: &cap,
                    g_out: &g_out,
                    g: &g,
                    heat: &heat,
                    state: &state,
                    t_out: nth(&t_out, 0)?,
                    dt: nth(&dt, 0)?,
                };
                let net = rc_net::<N>(&cap, &g_out, &g)?;
                let heat_a = array_n::<$t, N>(&heat)?;
                let state_a = array_n::<$t, N>(&state)?;
                let mut got = vec![<$t>::from_f64(0.0); N];
                if rc_call::<N>(&row, &mut got)? != 0 {
                    return Err("c network");
                }
                let want = rc_want(kind, &net, &heat_a, &state_a, row.t_out, row.dt)?;
                same(&got, &want)
            }

            fn rc_row(fields: &[&str]) -> Result<(), RowError> {
                let parts: Vec<_> = cell(fields, 2)?.split('|').collect();
                let n = cell(&parts, 0)?.split(';').count();
                match n {
                    3 => rc_one::<3>(fields),
                    4 => rc_one::<4>(fields),
                    5 => rc_one::<5>(fields),
                    _ => Err("unexpected node count"),
                }
            }

            #[test]
            fn rc_network_rows_match_core() -> Result<(), RowError> {
                let mut rows = 0_u32;
                for line in include_str!("../../tests/data/rc_network.tsv")
                    .lines()
                    .skip(1)
                {
                    let fields: Vec<_> = line.split('\t').collect();
                    rc_row(&fields)?;
                    rows += 1;
                }
                if rows == 0 {
                    return Err("no network rows");
                }
                Ok(())
            }

            #[test]
            fn rc_network_rejects_bad_calls() {
                let one = [<$t>::from_f64(1.0)];
                let mut out = [<$t>::from_f64(0.0); 1];
                let mut detail = core::mem::MaybeUninit::<RmEnergybasicErrorDetail>::zeroed();
                // SAFETY: the buffers are valid; the null and size cases are checked by the callee.
                let code = unsafe {
                    $tau(
                        9,
                        one.as_ptr(),
                        one.as_ptr(),
                        one.as_ptr(),
                        out.as_mut_ptr(),
                        detail.as_mut_ptr(),
                    )
                };
                assert_ne!(code, 0);
                assert_eq!(out.first().copied(), Some(<$t>::from_f64(0.0)));
                // SAFETY: a null capacitance pointer is the case under test.
                let missing = unsafe {
                    $tau(
                        1,
                        null(),
                        one.as_ptr(),
                        one.as_ptr(),
                        out.as_mut_ptr(),
                        null_mut(),
                    )
                };
                assert_ne!(missing, 0);
                // SAFETY: a zero node count is the case under test.
                let empty = unsafe {
                    $tau(
                        0,
                        one.as_ptr(),
                        one.as_ptr(),
                        one.as_ptr(),
                        out.as_mut_ptr(),
                        null_mut(),
                    )
                };
                assert_ne!(empty, 0);
            }
        }
    };
}

suite!(
    wide,
    f64,
    rm_energybasic_iso13790_5r1c_step_cn,
    rm_energybasic_iso13790_5r1c_step_exact,
    rm_energybasic_iso13790_5r1c_demand_cn,
    rm_energybasic_iso13790_gain_split,
    rm_energybasic_rc_network_steady,
    rm_energybasic_rc_network_time_constants,
    rm_energybasic_rc_network_step_exact,
    rm_energybasic_rc_network_step_cn
);
suite!(
    narrow,
    f32,
    rm_energybasic_iso13790_5r1c_step_cn_f32,
    rm_energybasic_iso13790_5r1c_step_exact_f32,
    rm_energybasic_iso13790_5r1c_demand_cn_f32,
    rm_energybasic_iso13790_gain_split_f32,
    rm_energybasic_rc_network_steady_f32,
    rm_energybasic_rc_network_time_constants_f32,
    rm_energybasic_rc_network_step_exact_f32,
    rm_energybasic_rc_network_step_cn_f32
);
