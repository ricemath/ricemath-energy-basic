//! The C calls of the 5R1C model and of RC networks give the bits of the core.
//! `wasm/tests/replay.mjs` covers every function of this part through these calls.
use ricemath_energy_basic::rc_network::{RcNetwork, rc_network_step_exact};
use ricemath_energy_basic_capi as capi;

#[test]
fn network_bits_match_core_and_bad_node_count_is_named() {
    let net = RcNetwork {
        capacitance: [1.0e5_f64, 2.0e6],
        g_out: [40.0, 0.0],
        g: [[0.0, 300.0], [300.0, 0.0]],
    };
    let (state, heat) = ([20.0, 15.0], [500.0, 0.0]);
    let mut out = [7.0_f64; 2];
    let mut step = |n| {
        // SAFETY: two nodes: vectors hold 2 values and g holds 4; a larger n is rejected first.
        let code = unsafe {
            capi::rm_energybasic_rc_network_step_exact(
                net.capacitance.as_ptr(),
                n,
                net.g_out.as_ptr(),
                net.g.as_ptr().cast(),
                3600.0,
                state.as_ptr(),
                -5.0,
                heat.as_ptr(),
                out.as_mut_ptr(),
                core::ptr::null_mut(),
            )
        };
        (code, out.map(f64::to_bits))
    };
    assert_eq!(step(17), (1 + 256 * 2, [7.0_f64.to_bits(); 2]));
    let expected = rc_network_step_exact(&net, 3600.0, &state, -5.0, &heat).unwrap();
    assert_eq!(step(2), (0, expected.map(f64::to_bits)));
}
