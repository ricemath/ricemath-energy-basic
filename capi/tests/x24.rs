//! The C calls of the 5R1C model and of RC networks give the bits of the core.
use ricemath_energy_basic::iso13790::{FiveRoneC, FiveRoneCInput, iso13790_5r1c_step_cn};
use ricemath_energy_basic::rc_network::{RcNetwork, rc_network_step_exact};
use ricemath_energy_basic_capi as capi;

#[test]
fn step_and_network_bits_match_core() {
    let b = [60.0_f64, 1500.0, 25.0, 1100.0, 90.0, 16.5e6];
    let i = [18.0_f64, -3.5, 420.0, 610.0, 230.0];
    let mut out = [0.0_f64; 4];
    let null = core::ptr::null_mut();
    // SAFETY: the buffers have the documented lengths; detail may be null.
    let code = unsafe {
        capi::rm_energybasic_iso13790_5r1c_step_cn(
            b.as_ptr(),
            3600.0,
            19.0,
            i.as_ptr(),
            &raw mut out,
            null,
        )
    };
    let building = FiveRoneC {
        h_ve: 60.0,
        h_is: 1500.0,
        h_w: 25.0,
        h_ms: 1100.0,
        h_em: 90.0,
        c_m: 16.5e6,
    };
    let input = FiveRoneCInput {
        t_sup: 18.0,
        t_ext: -3.5,
        phi_air: 420.0,
        phi_surface: 610.0,
        phi_mass: 230.0,
    };
    let s = iso13790_5r1c_step_cn(&building, 3600.0, 19.0, &input).unwrap();
    assert_eq!(code, 0);
    assert_eq!(
        out.map(f64::to_bits),
        [s.mass_end, s.mass_mean, s.surface, s.air].map(f64::to_bits)
    );

    let net = RcNetwork {
        capacitance: [1.0e5, 2.0e6],
        g_out: [40.0, 0.0],
        g: [[0.0, 300.0], [300.0, 0.0]],
    };
    let g = [0.0, 300.0, 300.0, 0.0];
    let (state, heat) = ([20.0, 15.0], [500.0, 0.0]);
    let mut advanced = [0.0_f64; 2];
    // SAFETY: two nodes: vectors hold 2 values and g holds 4.
    let code = unsafe {
        capi::rm_energybasic_rc_network_step_exact(
            net.capacitance.as_ptr(),
            2,
            net.g_out.as_ptr(),
            g.as_ptr(),
            3600.0,
            state.as_ptr(),
            -5.0,
            heat.as_ptr(),
            advanced.as_mut_ptr(),
            null,
        )
    };
    let expected = rc_network_step_exact(&net, 3600.0, &state, -5.0, &heat).unwrap();
    assert_eq!(code, 0);
    assert_eq!(advanced.map(f64::to_bits), expected.map(f64::to_bits));
}

#[test]
fn bad_node_count_and_building_name_the_argument() {
    let x = [1.0_f64];
    let mut out = [7.0_f64];
    let null = core::ptr::null_mut();
    // SAFETY: the node count is rejected before any buffer is read.
    let code = unsafe {
        capi::rm_energybasic_rc_network_time_constants(
            x.as_ptr(),
            17,
            x.as_ptr(),
            x.as_ptr(),
            out.as_mut_ptr(),
            null,
        )
    };
    assert_eq!(code, 1 + 256 * 2);
    assert_eq!(out, [7.0]);
    let building = [-1.0_f64, 1.0, 0.0, 1.0, 0.0, 1.0];
    let input = [0.0_f64; 5];
    // SAFETY: the buffers have the documented lengths.
    let code = unsafe {
        capi::rm_energybasic_iso13790_5r1c_demand_cn(
            building.as_ptr(),
            1.0,
            0.0,
            input.as_ptr(),
            0.0,
            out.as_mut_ptr(),
            null,
        )
    };
    assert_eq!(code, 1 + 256);
}
