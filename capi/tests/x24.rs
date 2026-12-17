//! Given/When/Then: the C functions of the 5R1C model and the N-node network return the same
//! values as the core functions on every row of `tests/data/iso13790.tsv` and
//! `tests/data/rc_network.tsv`, in both precisions, and report bad input with an error code.
#![expect(
    clippy::indexing_slicing,
    clippy::too_many_lines,
    clippy::unwrap_used,
    reason = "a replay test of fixed-layout rows: a bad index or parse must fail the test"
)]
use core::ptr::{null, null_mut};
use ricemath_energy_basic::Float;
use ricemath_energy_basic::iso13790::{self, FiveRoneC, FiveRoneCInput};
use ricemath_energy_basic::rc_network::{self, RcNetwork};
use ricemath_energy_basic_capi::*;

fn list<T: Float>(field: &str) -> Vec<T> {
    field
        .split(';')
        .map(|v| T::from_f64(v.parse().unwrap()))
        .collect()
}

fn same<T: Float>(got: &[T], want: &[T], line: &str) {
    assert_eq!(got.len(), want.len(), "{line}");
    for (g, w) in got.iter().zip(want) {
        assert_eq!(g.to_f64().to_bits(), w.to_f64().to_bits(), "{line}");
    }
}

macro_rules! suite {
    ($module:ident, $t:ty, $sfx:literal,
     $cn:ident, $exact:ident, $demand:ident, $split:ident,
     $steady:ident, $tau:ident, $rexact:ident, $rcn:ident) => {
        mod $module {
            use super::*;

            #[test]
            fn iso13790_rows_match_core() {
                let mut rows = 0;
                for line in include_str!("../../tests/data/iso13790.tsv")
                    .lines()
                    .skip(1)
                {
                    let f: Vec<_> = line.split('\t').collect();
                    rows += 1;
                    if f[0] == "split" {
                        let a: Vec<$t> = list(f[2]);
                        let want =
                            iso13790::iso13790_gain_split(a[0], a[1], a[2], a[3], a[4], a[5], a[6])
                                .unwrap();
                        let mut got = [<$t>::from_f64(0.0); 3];
                        // SAFETY: all pointers are valid for one call.
                        let code = unsafe {
                            $split(
                                a[0],
                                a[1],
                                a[2],
                                a[3],
                                a[4],
                                a[5],
                                a[6],
                                &raw mut got,
                                null_mut(),
                            )
                        };
                        assert_eq!(code, 0, "{line}");
                        same(&got, &want, line);
                        continue;
                    }
                    let b: Vec<$t> = list(f[1]);
                    let s: Vec<$t> = list(f[2]);
                    let building = RmEnergybasicFiveRoneC {
                        h_ve: b[0],
                        h_is: b[1],
                        h_w: b[2],
                        h_ms: b[3],
                        h_em: b[4],
                        c_m: b[5],
                    };
                    let input = RmEnergybasicFiveRoneCInput {
                        t_sup: s[2],
                        t_ext: s[3],
                        phi_air: s[4],
                        phi_surface: s[5],
                        phi_mass: s[6],
                    };
                    let core_b = FiveRoneC {
                        h_ve: b[0],
                        h_is: b[1],
                        h_w: b[2],
                        h_ms: b[3],
                        h_em: b[4],
                        c_m: b[5],
                    };
                    let core_i = FiveRoneCInput {
                        t_sup: s[2],
                        t_ext: s[3],
                        phi_air: s[4],
                        phi_surface: s[5],
                        phi_mass: s[6],
                    };
                    if f[0] == "demand" {
                        let want =
                            iso13790::iso13790_5r1c_demand_cn(&core_b, s[0], s[1], &core_i, s[7])
                                .unwrap();
                        let mut got = <$t>::from_f64(0.0);
                        // SAFETY: all pointers are valid for one call.
                        let code = unsafe {
                            $demand(
                                &raw const building,
                                s[0],
                                s[1],
                                &raw const input,
                                s[7],
                                &raw mut got,
                                null_mut(),
                            )
                        };
                        assert_eq!(code, 0, "{line}");
                        same(&[got], &[want], line);
                        continue;
                    }
                    let (want, call): (
                        _,
                        unsafe extern "C" fn(
                            *const RmEnergybasicFiveRoneC<$t>,
                            $t,
                            $t,
                            *const RmEnergybasicFiveRoneCInput<$t>,
                            *mut RmEnergybasicFiveRoneCState<$t>,
                            *mut RmEnergybasicErrorDetail,
                        ) -> i32,
                    ) = if f[0] == "cn" {
                        (
                            iso13790::iso13790_5r1c_step_cn(&core_b, s[0], s[1], &core_i).unwrap(),
                            $cn,
                        )
                    } else {
                        (
                            iso13790::iso13790_5r1c_step_exact(&core_b, s[0], s[1], &core_i)
                                .unwrap(),
                            $exact,
                        )
                    };
                    let mut got = RmEnergybasicFiveRoneCState {
                        mass_end: <$t>::from_f64(0.0),
                        mass_mean: 0.0,
                        surface: 0.0,
                        air: 0.0,
                    };
                    // SAFETY: all pointers are valid for one call.
                    let code = unsafe {
                        call(
                            &raw const building,
                            s[0],
                            s[1],
                            &raw const input,
                            &raw mut got,
                            null_mut(),
                        )
                    };
                    assert_eq!(code, 0, "{line}");
                    same(
                        &[got.mass_end, got.mass_mean, got.surface, got.air],
                        &[want.mass_end, want.mass_mean, want.surface, want.air],
                        line,
                    );
                }
                assert!(rows > 0);
            }

            fn rc_row<const N: usize>(f: &[&str], line: &str) {
                let cap: Vec<$t> = list(f[2]);
                let g_out: Vec<$t> = list(f[3]);
                let g: Vec<$t> = list(f[4]);
                let heat: Vec<$t> = list(f[5]);
                let t_out: $t = list::<$t>(f[6])[0];
                let state: Vec<$t> = list(f[7]);
                let dt: $t = list::<$t>(f[8])[0];
                let net = RcNetwork::<$t, N> {
                    capacitance: core::array::from_fn(|i| cap[i]),
                    g_out: core::array::from_fn(|i| g_out[i]),
                    g: core::array::from_fn(|i| core::array::from_fn(|j| g[i * N + j])),
                };
                let heat_a: [$t; N] = core::array::from_fn(|i| heat[i]);
                let state_a: [$t; N] = core::array::from_fn(|i| state[i]);
                let mut got = vec![<$t>::from_f64(0.0); N];
                let (p, q, r) = (cap.as_ptr(), g_out.as_ptr(), g.as_ptr());
                // SAFETY: every buffer has the length that `n` states.
                let code = unsafe {
                    match f[0] {
                        "steady" => $steady(
                            N,
                            p,
                            q,
                            r,
                            t_out,
                            heat.as_ptr(),
                            got.as_mut_ptr(),
                            null_mut(),
                        ),
                        "tau" => $tau(N, p, q, r, got.as_mut_ptr(), null_mut()),
                        "exact" => $rexact(
                            N,
                            p,
                            q,
                            r,
                            dt,
                            state.as_ptr(),
                            t_out,
                            heat.as_ptr(),
                            got.as_mut_ptr(),
                            null_mut(),
                        ),
                        _ => $rcn(
                            N,
                            p,
                            q,
                            r,
                            dt,
                            state.as_ptr(),
                            t_out,
                            heat.as_ptr(),
                            got.as_mut_ptr(),
                            null_mut(),
                        ),
                    }
                };
                assert_eq!(code, 0, "{line}");
                let want = match f[0] {
                    "steady" => rc_network::rc_network_steady(&net, t_out, &heat_a),
                    "tau" => rc_network::rc_network_time_constants(&net),
                    "exact" => {
                        rc_network::rc_network_step_exact(&net, dt, &state_a, t_out, &heat_a)
                    }
                    _ => rc_network::rc_network_step_cn(&net, dt, &state_a, t_out, &heat_a),
                }
                .unwrap();
                same(&got, &want, line);
            }

            #[test]
            fn rc_network_rows_match_core() {
                let mut rows = 0;
                for line in include_str!("../../tests/data/rc_network.tsv")
                    .lines()
                    .skip(1)
                {
                    // Row layout: kind, case, then the lists of tests/rc_network.rs, with the
                    // node count read from the capacitance list.
                    let f: Vec<_> = line.split('\t').collect();
                    let parts: Vec<_> = f[2].split('|').collect();
                    let n = parts[0].split(';').count();
                    let row = [
                        f[0], f[1], parts[0], parts[1], parts[2], parts[3], parts[4], parts[5],
                        parts[6],
                    ];
                    rows += 1;
                    match n {
                        3 => rc_row::<3>(&row, line),
                        4 => rc_row::<4>(&row, line),
                        5 => rc_row::<5>(&row, line),
                        other => panic!("unexpected node count {other}"),
                    }
                }
                assert!(rows > 0);
            }

            #[test]
            fn rc_network_rejects_bad_calls() {
                let one = [<$t>::from_f64(1.0)];
                let mut out = [<$t>::from_f64(0.0); 1];
                let mut detail = core::mem::MaybeUninit::<RmEnergybasicErrorDetail>::zeroed();
                // SAFETY: the buffers are valid; the null and size cases are checked by the callee.
                unsafe {
                    let code = $tau(
                        9,
                        one.as_ptr(),
                        one.as_ptr(),
                        one.as_ptr(),
                        out.as_mut_ptr(),
                        detail.as_mut_ptr(),
                    );
                    assert_ne!(code, 0);
                    assert_eq!(out[0], 0.0);
                    assert_ne!(
                        $tau(
                            1,
                            null(),
                            one.as_ptr(),
                            one.as_ptr(),
                            out.as_mut_ptr(),
                            null_mut()
                        ),
                        0
                    );
                    assert_ne!(
                        $tau(
                            0,
                            one.as_ptr(),
                            one.as_ptr(),
                            one.as_ptr(),
                            out.as_mut_ptr(),
                            null_mut()
                        ),
                        0
                    );
                }
            }
        }
    };
}

suite!(
    wide,
    f64,
    "",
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
    "_f32",
    rm_energybasic_iso13790_5r1c_step_cn_f32,
    rm_energybasic_iso13790_5r1c_step_exact_f32,
    rm_energybasic_iso13790_5r1c_demand_cn_f32,
    rm_energybasic_iso13790_gain_split_f32,
    rm_energybasic_rc_network_steady_f32,
    rm_energybasic_rc_network_time_constants_f32,
    rm_energybasic_rc_network_step_exact_f32,
    rm_energybasic_rc_network_step_cn_f32
);
