//! Generated routes O/X and algebraic route P for temperature bins, in both float types.
use ricemath_energy_basic::series::{
    bin_energy, degree_days_from_bins, hdd_hourly, temperature_bins,
};
use ricemath_energy_basic::{DegreeDayKind, Error, Float};

fn numbers<T: Float>(s: &str) -> Vec<T> {
    s.split(',')
        .filter(|s| !s.is_empty())
        .map(|s| T::from_f64(s.parse().unwrap()))
        .collect()
}

fn replay<T: Float>(data: &str) {
    let mut counts = [0; 3];
    for line in data.lines().filter(|l| !l.starts_with('#')) {
        let [
            function,
            variant,
            args,
            temps,
            hours,
            error,
            oracle,
            scale,
            k,
            x,
        ]: [&str; 10] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let a = numbers::<T>(args);
        let t = numbers::<T>(temps);
        let mut h = numbers::<T>(hours);
        let before = h.clone();
        let kind = if variant == "cooling" {
            DegreeDayKind::Cooling
        } else {
            DegreeDayKind::Heating
        };
        let (index, got) = match function {
            "temperature_bins" => (
                0,
                temperature_bins(&t, a[0], a[1], &mut h).map(|()| h.clone()),
            ),
            "degree_days_from_bins" => (
                1,
                degree_days_from_bins(&t, &h, a[0], kind).map(|v| vec![v]),
            ),
            "bin_energy" => (2, bin_energy(&t, &h, a[0], a[1], a[2]).map(|v| vec![v])),
            _ => panic!("unknown function"),
        };
        counts[index] += 1;
        if error != "-" {
            match got {
                Err(Error::InvalidInput { name, .. }) => {
                    assert_eq!(error, format!("InvalidInput:{name}"));
                }
                Err(Error::NoValue { .. }) => assert_eq!(error, "NoValue"),
                other => panic!("{line}: {other:?}"),
            }
            assert!(
                h.iter()
                    .zip(&before)
                    .all(|(a, b)| a.to_f64().to_bits() == b.to_f64().to_bits())
            );
            continue;
        }
        let got = got.unwrap();
        let o = numbers::<f64>(oracle);
        let x = numbers::<f64>(x);
        let bound = k.parse::<f64>().unwrap() * T::EPSILON.to_f64() * scale.parse::<f64>().unwrap();
        assert_eq!(got.len(), o.len());
        assert_eq!(got.len(), x.len());
        for ((y, o), x) in got.iter().zip(o).zip(x) {
            assert!((y.to_f64() - o).abs() <= bound, "O: {line}: {got:?}");
            assert!(
                (y.to_f64() - x).abs() <= bound + 1e-6 * scale.parse::<f64>().unwrap(),
                "X: {line}"
            );
        }
    }
    assert!(counts.into_iter().all(|n| n >= 40));
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/bins.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/bins_f32.tsv"));
}

fn properties<T: Float>() {
    let temps: Vec<T> = (-24..24).map(|i| T::from_f64(f64::from(i) * 0.5)).collect();
    let hours = vec![T::ONE; temps.len()];
    let base = T::from_f64(8.0);
    let dd = degree_days_from_bins(&temps, &hours, base, DegreeDayKind::Heating).unwrap();
    assert_eq!(dd, hdd_hourly(&temps, base).unwrap());
    let energy = bin_energy(&temps, &hours, T::TWO, base, T::HALF).unwrap();
    assert!((energy - T::from_f64(96.0) * dd).abs() <= T::EPSILON * energy);
    let mut bins = [T::ZERO; 8];
    temperature_bins(&temps, T::ZERO, T::TWO, &mut bins).unwrap();
    assert_eq!(bins.iter().fold(T::ZERO, |a, &b| a + b), T::from_f64(48.0));
}
#[test]
fn route_p() {
    properties::<f64>();
    properties::<f32>();
}
