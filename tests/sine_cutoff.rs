//! Upper-cutoff oracle replay and independent properties.
use ricemath_energy_basic::sine::{
    cdd_double_sine_horizontal, cdd_double_sine_vertical, cdd_single_sine,
    cdd_single_sine_horizontal, cdd_single_sine_vertical,
};
use ricemath_energy_basic::{Error, Float};

#[test]
fn cutoff_outside_range() {
    assert_eq!(
        cdd_single_sine_horizontal(10.0_f64, 20.0, 0.0, 30.0),
        cdd_single_sine(10.0, 20.0, 0.0)
    );
    assert_eq!(cdd_single_sine_vertical(10.0_f64, 20.0, 0.0, 5.0), Ok(0.0));
    assert_eq!(
        cdd_double_sine_horizontal(10.0_f32, 20.0, 12.0, 0.0, 5.0),
        Ok(5.0)
    );
    assert_eq!(
        cdd_double_sine_vertical(10.0_f32, 20.0, 12.0, 0.0, 5.0),
        Ok(0.0)
    );
}

fn run<T: Float>(name: &str, args: &[T]) -> Result<T, Error> {
    match (name, args) {
        ("cdd_single_sine_horizontal", &[lo, hi, b, u]) => cdd_single_sine_horizontal(lo, hi, b, u),
        ("cdd_single_sine_vertical", &[lo, hi, b, u]) => cdd_single_sine_vertical(lo, hi, b, u),
        ("cdd_double_sine_horizontal", &[lo, hi, next, b, u]) => {
            cdd_double_sine_horizontal(lo, hi, next, b, u)
        }
        ("cdd_double_sine_vertical", &[lo, hi, next, b, u]) => {
            cdd_double_sine_vertical(lo, hi, next, b, u)
        }
        _ => Err(Error::NoValue {
            reason: "unknown fixture function or arity",
        }),
    }
}

fn replay<T: Float>(text: &str, expected_errors: usize) {
    let mut counts = [0; 4];
    let mut errors = 0;
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<_> = line.split('\t').collect();
        let [name, args, status, oracle, k, scale, x] = fields.as_slice() else {
            assert!(false, "bad fixture row");
            continue;
        };
        let names = [
            "cdd_single_sine_horizontal",
            "cdd_single_sine_vertical",
            "cdd_double_sine_horizontal",
            "cdd_double_sine_vertical",
        ];
        let index = names.iter().position(|n| n == name).unwrap();
        *counts.get_mut(index).unwrap() += 1;
        let args: Vec<T> = args
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let result = run(name, &args);
        if *status != "ok" {
            errors += 1;
            match result {
                Err(Error::InvalidInput { name, .. }) => assert_eq!(name, *status),
                Err(Error::NoValue { .. }) => assert_eq!(*status, "NoValue"),
                _ => assert!(false, "expected error: {line}"),
            }
            continue;
        }
        let y = result.unwrap().to_f64();
        let o: f64 = oracle.parse().unwrap();
        let scale: f64 = scale.parse().unwrap();
        let k: f64 = k.parse().unwrap();
        assert!(
            (y - o).abs() <= k * T::EPSILON.to_f64() * scale,
            "route O: {line}; got {y}"
        );
        let x: f64 = x.parse().unwrap();
        assert!((y - x).abs() <= 8e-5 * scale, "route X: {line}; got {y}");
    }
    assert_eq!(counts, [58, 58, 62, 62]);
    assert_eq!(errors, expected_errors);
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/sine_cutoff.tsv"), 68);
}

#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/sine_cutoff_f32.tsv"), 72);
}

#[test]
fn ordering_continuity_and_double_average() {
    for (lo, hi, next, base) in [(-10.0_f64, 20.0, -5.0, -15.0), (5.0, 25.0, 12.0, 0.0)] {
        for upper in [lo - 1.0, lo, next, (lo + hi) / 2.0, hi, hi + 1.0] {
            for vertical in [false, true] {
                let single: fn(f64, f64, f64, f64) -> Result<f64, Error> = if vertical {
                    cdd_single_sine_vertical
                } else {
                    cdd_single_sine_horizontal
                };
                let double: fn(f64, f64, f64, f64, f64) -> Result<f64, Error> = if vertical {
                    cdd_double_sine_vertical
                } else {
                    cdd_double_sine_horizontal
                };
                let s = single(lo, hi, base, upper).unwrap();
                let d = double(lo, hi, next, base, upper).unwrap();
                let other = single(next, hi, base, upper).unwrap();
                assert!((d - (0.5 * s + 0.5 * other)).abs() <= 1e-12);
                if upper >= hi {
                    assert_eq!(Ok(s), cdd_single_sine(lo, hi, base));
                }
                for boundary in [lo, next, hi] {
                    let at = double(lo, hi, next, base, boundary).unwrap();
                    for offset in [-1e-9, 1e-9] {
                        assert!(
                            (double(lo, hi, next, base, boundary + offset).unwrap() - at).abs()
                                < 1e-3
                        );
                    }
                }
            }
            let h = cdd_double_sine_horizontal(lo, hi, next, base, upper).unwrap();
            let v = cdd_double_sine_vertical(lo, hi, next, base, upper).unwrap();
            assert!(v <= h + 1e-12);
            assert!(v >= -1e-12);
        }
    }
}
