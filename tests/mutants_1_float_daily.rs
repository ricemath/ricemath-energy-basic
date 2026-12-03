//! Tests that kill mutants of `float`, `daily`, `fit`, `power_law`, `rc1` and `rc2`.
//! Equivalent mutants are listed in `docs/mutants/1-float-daily.md`.

use ricemath_energy_basic::rc1::{rc1_heat_for_setpoints, rc1_simulate};
use ricemath_energy_basic::rc2::two_node_steady;
use ricemath_energy_basic::{
    Error, Float, TwoNode, cdd_mean, hdd_mean, power_law_fit, power_law_flow,
};

#[test]
fn float_sin_cos_is_nan_are_real() {
    assert!((Float::sin(1.0_f64) - 0.841_470_984_807_896_5).abs() < 1e-15);
    assert!((Float::cos(1.0_f64) - 0.540_302_305_868_139_8).abs() < 1e-15);
    assert!((Float::sin(1.0_f32) - 0.841_471_f32).abs() < 1e-6);
    assert!((Float::cos(1.0_f32) - 0.540_302_3_f32).abs() < 1e-6);
    assert!(Float::is_nan(f64::NAN));
    assert!(!Float::is_nan(1.0_f64));
    assert!(Float::is_nan(f32::NAN));
    assert!(!Float::is_nan(1.0_f32));
}

#[test]
fn mean_methods_return_positive_zero_for_a_negative_zero_gap() {
    // mean - base = -0 - 0 = -0: the result must be +0.
    assert_eq!(cdd_mean(-0.0_f64, -0.0, 0.0).unwrap().to_bits(), 0);
    // base - mean = -0 - 0 = -0 when base is -0 and mean is +0.
    assert_eq!(hdd_mean(0.0_f64, 0.0, -0.0).unwrap().to_bits(), 0);
}

#[test]
fn power_law_fit_degenerate_inputs() {
    let all_equal_dp = power_law_fit(&[2.0_f64, 2.0, 2.0], &[1.0, 2.0, 3.0]);
    assert_eq!(
        all_equal_dp,
        Err(Error::NoValue {
            reason: "all dp are equal"
        })
    );
    // Equal flows: the slope is 0 and the fit is exact.
    let fit = power_law_fit(&[1.0_f64, 2.0, 4.0], &[3.0, 3.0, 3.0]).unwrap();
    assert_eq!(fit.r_squared, 1.0);
    assert_eq!(fit.n, 0.0);
    assert!((fit.c - 3.0).abs() < 1e-12);
}

#[test]
fn power_law_fit_r_squared_never_exceeds_one() {
    // Exact power laws: rounding may push the ratio above 1; the result is clamped.
    for k in 1..400_u32 {
        let n = 0.3 + f64::from(k) * 0.001;
        let dp: [f64; 5] = [1.1, 2.3, 4.7, 9.1, 17.3];
        let mut q = [0.0_f64; 5];
        for (flow, &p) in q.iter_mut().zip(&dp) {
            *flow = 0.7 * p.powf(n);
        }
        let fit = power_law_fit(&dp, &q).unwrap();
        assert!(fit.r_squared <= 1.0, "k = {k}: {}", fit.r_squared);
    }
}

#[test]
fn power_law_flow_zero_pressure_is_positive_zero() {
    assert_eq!(power_law_flow(2.0_f64, 0.65, 0.0).unwrap().to_bits(), 0);
    assert_eq!(power_law_flow(2.0_f64, 0.65, -0.0).unwrap().to_bits(), 0);
    assert_eq!(power_law_flow(2.0_f32, 0.65, 0.0).unwrap().to_bits(), 0);
    assert_eq!(power_law_flow(2.0_f64, 0.5, 4.0).unwrap(), 4.0);
    assert_eq!(power_law_flow(2.0_f64, 0.5, -4.0).unwrap(), -4.0);
}

#[test]
fn rc1_accepts_a_longer_output_and_rejects_a_shorter_one() {
    let t_out = [0.0_f64, 0.0];
    let q = [0.0_f64, 0.0];
    let mut long = [-7.0_f64; 3];
    rc1_simulate(1.0, 10.0, 1.0, 20.0, &t_out, &q, &mut long).unwrap();
    assert!(long[0] < 20.0 && long[1] < long[0]);
    assert_eq!(long[2], -7.0);
    let mut short = [-7.0_f64; 1];
    assert!(rc1_simulate(1.0, 10.0, 1.0, 20.0, &t_out, &q, &mut short).is_err());

    let mut long = [-7.0_f64; 3];
    rc1_heat_for_setpoints(1.0, 10.0, 1.0, 20.0, &t_out, &[21.0, 22.0], &mut long).unwrap();
    assert!(long[0] != -7.0 && long[1] != -7.0);
    assert_eq!(long[2], -7.0);
    let mut short = [-7.0_f64; 1];
    assert!(
        rc1_heat_for_setpoints(1.0, 10.0, 1.0, 20.0, &t_out, &[21.0, 22.0], &mut short).is_err()
    );
}

#[test]
fn two_node_without_a_path_outside_has_no_value() {
    let net = TwoNode {
        c_air: 1.0_f64,
        c_mass: 2.0,
        g_air_out: 0.0,
        g_air_mass: 1.0,
        g_mass_out: 0.0,
    };
    assert_eq!(
        two_node_steady(&net, 0.0, 1.0, 1.0),
        Err(Error::NoValue {
            reason: "a node has no path to the outside"
        })
    );
}
