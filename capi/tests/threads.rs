//! Serial and concurrent calls must return identical status, output bits, and details.
#![cfg(test)]

use core::ptr;
use ricemath_energy_basic_capi::{
    RmEnergybasicErrorDetail, RmEnergybasicTwoNode, rm_energybasic_hdd_mean,
    rm_energybasic_rc1_step, rm_energybasic_superpose_flows, rm_energybasic_two_node_step,
};

fn dirty_detail() -> RmEnergybasicErrorDetail {
    RmEnergybasicErrorDetail {
        code: -1,
        set: u32::MAX,
        expected: 11,
        found: 22,
        index: 33,
        expected_value: 44.0,
        found_value: 55.0,
        field: [90; 32],
        reason: [90; 128],
    }
}

fn network(k: usize, v: f64) -> RmEnergybasicTwoNode<f64> {
    RmEnergybasicTwoNode {
        c_air: if k == 3 { 0.0 } else { 1e6 + v },
        c_mass: 2e7 + v,
        g_air_out: if k == 7 { 0.0 } else { 100.0 },
        g_air_mass: if k == 7 { 0.0 } else { 500.0 },
        g_mass_out: if k == 7 { 0.0 } else { 20.0 },
    }
}

fn call(k: usize) -> (i32, Vec<u64>, RmEnergybasicErrorDetail) {
    let v = f64::from(u32::try_from(k).unwrap_or_default());
    let mut out = [123.0_f64; 2];
    let mut detail = dirty_detail();
    let net = network(k, v);
    let state = [20.0 + v, if k == 11 { f64::NAN } else { 19.0 }];
    let state_ptr = if k == 15 {
        ptr::null()
    } else {
        &raw const state
    };
    let output = if k == 4 {
        ptr::null_mut()
    } else {
        out.as_mut_ptr()
    };
    let d = &raw mut detail;
    let code = match k % 4 {
        0 => {
            // SAFETY: output is null or points to writable local storage, disjoint from detail.
            unsafe {
                rm_energybasic_hdd_mean(
                    5.0 + v,
                    if k == 0 { 0.0 } else { 15.0 + v },
                    18.0,
                    output,
                    d,
                )
            }
        }
        1 => {
            // SAFETY: output and detail point to disjoint writable local storage.
            unsafe {
                rm_energybasic_rc1_step(
                    0.01,
                    2e6,
                    if k == 1 { -1.0 } else { 3600.0 + v },
                    20.0,
                    5.0,
                    1500.0,
                    output,
                    d,
                )
            }
        }
        2 => {
            // SAFETY: output and detail point to disjoint writable local storage.
            unsafe {
                rm_energybasic_superpose_flows(
                    if k == 2 { -1.0 } else { 0.03 + v },
                    0.04,
                    0.65,
                    -0.3,
                    output,
                    d,
                )
            }
        }
        _ => {
            // SAFETY: net and state are readable (or state is null); outputs are disjoint local storage.
            unsafe {
                rm_energybasic_two_node_step(
                    &raw const net,
                    3600.0 + v,
                    state_ptr,
                    5.0,
                    1000.0,
                    200.0,
                    &raw mut out,
                    d,
                )
            }
        }
    };
    let len = if k % 4 == 3 { 2 } else { 1 };
    (
        code,
        out.into_iter().take(len).map(f64::to_bits).collect(),
        detail,
    )
}

#[test]
fn concurrent_calls_match_serial() {
    let reference: Vec<_> = (0..64).map(call).collect();
    let errors = [
        (0, 513),
        (1, 769),
        (2, 257),
        (3, 257),
        (4, 1027),
        (7, 2),
        (11, 769),
        (15, 771),
    ];
    assert_eq!(reference.len(), 64);
    for (k, (code, bits, detail)) in reference.iter().enumerate() {
        let expected = errors
            .iter()
            .find(|&&(index, _)| index == k)
            .map_or(0, |&(_, code)| code);
        assert_eq!(*code, expected, "call {k}");
        assert_eq!(detail.code, expected, "call {k}");
        if expected != 0 {
            assert!(bits.iter().all(|&bit| bit == 123.0_f64.to_bits()));
        }
    }
    std::thread::scope(|scope| {
        for start in 0..4 {
            let reference = &reference;
            scope.spawn(move || {
                for _ in 0..3 {
                    for offset in 0..64 {
                        let k = (offset + start) % 64;
                        assert_eq!(Some(&call(k)), reference.get(k), "call {k}");
                    }
                }
            });
        }
    });
}
