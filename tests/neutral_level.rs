//! Independent references and volume-balance properties for neutral levels.
use ricemath_energy_basic::power_law::{neutral_level, stack_flows};
use ricemath_energy_basic::{Error, Float};

fn replay<T: Float>(text: &str) {
    for row in text.lines().filter(|s| !s.starts_with('#')) {
        let f: Vec<_> = row.split('\t').collect();
        let a: Vec<T> = f[1]
            .split(';')
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let leaks: Vec<[T; 3]> = a[4..].chunks_exact(3).map(|v| [v[0], v[1], v[2]]).collect();
        let level = neutral_level(&leaks, a[0], a[1], a[2], a[3]);
        let mut out = vec![T::ZERO; leaks.len()];
        let total = stack_flows(&leaks, a[0], a[1], a[2], a[3], &mut out);
        if f[2] != "ok" {
            for result in [level, total] {
                if let Some(name) = f[2].strip_prefix("InvalidInput:") {
                    assert!(
                        matches!(result, Err(Error::InvalidInput { name: n, .. }) if n == name),
                        "{row}"
                    );
                } else {
                    assert!(matches!(result, Err(Error::NoValue { .. })), "{row}");
                }
            }
            continue;
        }
        let mut got = vec![level.unwrap().to_f64(), total.unwrap().to_f64()];
        got.extend(out.iter().map(|v| v.to_f64()));
        let columns: Vec<Vec<f64>> = f[3..]
            .iter()
            .map(|s| s.split(';').map(|v| v.parse().unwrap()).collect())
            .collect();
        for (i, y) in got.iter().enumerate() {
            let [o, k, scale, x] = [columns[0][i], columns[1][i], columns[2][i], columns[3][i]];
            let bound = k * T::EPSILON.to_f64() * scale;
            assert!(
                (y - o).abs() <= bound,
                "{row}: component {i}: {y} != {o}, bound {bound}"
            );
            assert!((x - o).abs() <= bound, "route X: {row}");
        }
        let bound: f64 = columns[1][2..]
            .iter()
            .zip(&columns[2][2..])
            .map(|(k, s)| k * T::EPSILON.to_f64() * s)
            .sum();
        assert!(out.iter().map(|v| v.to_f64()).sum::<f64>().abs() <= bound);
    }
}

#[test]
fn fixture_routes() {
    replay::<f64>(include_str!("data/neutral_level.tsv"));
    replay::<f32>(include_str!("data/neutral_level_f32.tsv"));
}

fn properties<T: Float>() {
    let leaks = [[0.0, 0.02, 0.65], [4.0, 0.02, 0.65]].map(|v| v.map(T::from_f64));
    let [rho, g, ti, to] = [1.2, 9.81, 300.0, 280.0].map(T::from_f64);
    let h = neutral_level(&leaks, rho, g, ti, to).unwrap();
    assert!((h.to_f64() - 2.0).abs() <= 32.0 * T::EPSILON.to_f64());
    let unequal = [leaks[0], [T::from_f64(7.0), T::from_f64(0.03), leaks[0][2]]];
    let h = neutral_level(&unequal, rho, g, ti, to).unwrap();
    let reverse = neutral_level(&unequal, rho, g, to, ti).unwrap();
    let scaled = unequal.map(|[z, c, n]| [z, c * T::TWO, n]);
    assert!((h - reverse).abs() <= T::from_f64(64.0) * T::EPSILON);
    assert!(
        (h - neutral_level(&scaled, rho, g, ti, to).unwrap()).abs()
            <= T::from_f64(64.0) * T::EPSILON
    );
    let mut q = [T::ZERO; 2];
    let mut r = q;
    stack_flows(&unequal, rho, g, ti, to, &mut q).unwrap();
    stack_flows(&unequal, rho, g, to, ti, &mut r).unwrap();
    for (a, b) in q.iter().zip(r) {
        assert!(*a * b < T::ZERO);
    }
    assert!(matches!(
        stack_flows(&leaks, rho, g, ti, to, &mut []),
        Err(Error::InvalidInput { name: "out", .. })
    ));
}

#[test]
fn route_p_properties() {
    properties::<f64>();
    properties::<f32>();
}
