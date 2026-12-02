//! Hitchin references and algebraic properties for both float types.
use ricemath_energy_basic::monthly::{
    cdd_monthly_hitchin as cdd, degree_days_hitchin_months as sum, hdd_monthly_hitchin as hdd,
};
use ricemath_energy_basic::{DegreeDayKind, Error, Float};

fn replay<T: Float>(text: &str) {
    for row in text.lines().filter(|r| !r.starts_with('#')) {
        let f: Vec<_> = row.split('\t').collect();
        let a: Vec<_> = f[1]
            .split(';')
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let got = if f[0] == "degree_days_hitchin_months" {
            sum(&[[a[0], a[3]]], a[1], a[2], DegreeDayKind::Heating)
        } else if f[0] == "hdd_monthly_hitchin" {
            hdd(a[0], a[1], a[2], a[3])
        } else {
            cdd(a[0], a[1], a[2], a[3])
        };
        match f[2] {
            "ok" => {
                let v: Vec<f64> = f[3..].iter().map(|s| s.parse().unwrap()).collect();
                let bound = v[1] * T::EPSILON.to_f64() * v[2];
                assert!((got.unwrap().to_f64() - v[0]).abs() <= bound, "{row}");
                if v[3].is_finite() {
                    assert!((v[3] - v[0]).abs() <= 1e-5 * v[2]);
                }
            }
            "NoValue" => assert!(matches!(got, Err(Error::NoValue { .. }))),
            name => assert!(matches!(got, Err(Error::InvalidInput { name: n, .. }) if n == name)),
        }
    }
}
#[test]
fn references() {
    replay::<f64>(include_str!("data/hitchin.tsv"));
    replay::<f32>(include_str!("data/hitchin_f32.tsv"));
}
#[test]
fn properties_and_months() {
    for t in [-60.0_f64, -1e-9, 0.0, 1e-9, 60.0] {
        let h = hdd(t, 0.0, 0.71, 30.0).unwrap();
        assert!((h - cdd(t, 0.0, 0.71, 30.0).unwrap() + 30.0 * t).abs() < 1e-12);
        assert!(hdd(t, 1.0, 0.71, 30.0).unwrap() >= h);
    }
    assert_eq!(hdd(0.0_f32, 0.0, 0.71, 30.0).unwrap(), 30.0 / 0.71);
    assert!((hdd(-60.0_f64, 0.0, 3.0, 30.0).unwrap() - 1800.0).abs() < 1e-12);
    let months = [[-4.0, 31.0], [9.0, 28.0], [28.0, 30.0]];
    for kind in [DegreeDayKind::Heating, DegreeDayKind::Cooling] {
        let f = if kind == DegreeDayKind::Heating {
            hdd
        } else {
            cdd
        };
        let expected = months
            .iter()
            .map(|a| f(a[0], 18.0, 0.71, a[1]).unwrap())
            .fold(0.0, |a, b| a + b);
        assert_eq!(sum(&months, 18.0, 0.71, kind), Ok(expected));
        assert!(matches!(
            sum::<f64>(&[], 0.0, 1.0, kind),
            Err(Error::InvalidInput { name: "months", .. })
        ));
        assert!(matches!(
            sum(&[[f64::NAN, 0.0]], f64::NAN, 0.0, kind),
            Err(Error::InvalidInput { name: "t_mean", .. })
        ));
        assert!(
            matches!(
                sum(&[[0.0, 1e308]; 2], 1.0, 1.0, kind),
                Err(Error::NoValue { .. })
            ) || kind == DegreeDayKind::Cooling
        );
    }
}
