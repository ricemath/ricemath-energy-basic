//! Degree-day regression and variable-base fit: reference replay (routes O and X) and
//! noise-free properties (route P).
use ricemath_energy_basic::fit::{degree_day_regression, variable_base_fit};
use ricemath_energy_basic::{DegreeDayKind, Error, Float};

fn list<T: Float>(text: &str) -> Result<Vec<T>, Box<dyn core::error::Error>> {
    text.split(',')
        .map(|v| Ok(T::from_f64(v.parse()?)))
        .collect()
}

fn numbers(text: &str) -> Result<Vec<f64>, Box<dyn core::error::Error>> {
    text.split(',').map(|v| Ok(v.parse()?)).collect()
}

fn replay<T: Float>(data: &str) -> Result<(), Box<dyn core::error::Error>> {
    let mut counts = [[0; 2]; 2];
    for line in data.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<_> = line.split('\t').collect();
        let [name, kind, params, t, e, status, oracle, k, scale, x] = fields.as_slice() else {
            return Err("invalid variable base row".into());
        };
        let kind = match *kind {
            "heating" => DegreeDayKind::Heating,
            "cooling" => DegreeDayKind::Cooling,
            _ => return Err("unknown kind".into()),
        };
        let (t, e, p) = (list::<T>(t)?, list::<T>(e)?, list::<T>(params)?);
        let (index, result): (usize, Result<Vec<T>, Error>) = match *name {
            "degree_day_regression" => (
                0,
                degree_day_regression(&t, &e, p[0], kind).map(|r| r.to_vec()),
            ),
            "variable_base_fit" => {
                let steps: usize = params.rsplit(',').next().ok_or("steps")?.parse()?;
                (
                    1,
                    variable_base_fit(&t, &e, kind, p[0], p[1], steps).map(|r| r.to_vec()),
                )
            }
            _ => return Err("unknown function".into()),
        };
        let count = counts.get_mut(index).ok_or("index")?;
        count[0] += 1;
        if *status == "ok" {
            let y = result?;
            let (o, scale, x) = (numbers(oracle)?, numbers(scale)?, numbers(x)?);
            let k: f64 = k.parse()?;
            assert!(k >= 16.0 && k.log2().fract() == 0.0);
            assert!(y.len() == o.len() && y.len() == x.len() && y.len() == scale.len());
            for (((y, o), s), x) in y.iter().zip(&o).zip(&scale).zip(&x) {
                let y = y.to_f64();
                let bound = k * T::EPSILON.to_f64() * s;
                assert!(y.is_finite() && *s > 0.0);
                assert!((y - o).abs() <= bound, "{line}: {y} {o}");
                assert!((y - x).abs() <= bound + 1e-6 * s, "{line}: {y} {x}");
            }
        } else {
            count[1] += 1;
            if *status == "NoValue" {
                assert!(matches!(result, Err(Error::NoValue { .. })), "{line}");
            } else {
                assert!(
                    matches!(result, Err(Error::InvalidInput { name, .. }) if name == *status),
                    "{line}"
                );
            }
        }
    }
    assert!(counts.iter().all(|c| c[0] >= 30 && c[1] >= 5), "{counts:?}");
    Ok(())
}

#[test]
fn routes_o_x_f64() -> Result<(), Box<dyn core::error::Error>> {
    replay::<f64>(include_str!("data/variable_base.tsv"))
}

#[test]
fn routes_o_x_f32() -> Result<(), Box<dyn core::error::Error>> {
    replay::<f32>(include_str!("data/variable_base_f32.tsv"))
}

fn properties<T: Float>() -> Result<(), Error> {
    for (kind, sign) in [
        (DegreeDayKind::Heating, 1.0),
        (DegreeDayKind::Cooling, -1.0),
    ] {
        let base = T::from_f64(15.0);
        let mut t = Vec::new();
        let mut e = Vec::new();
        for i in 0..41 {
            let temp = f64::from(i) - 5.0;
            t.push(T::from_f64(temp));
            e.push(T::from_f64(3.0 + 2.0 * (sign * (15.0 - temp)).max(0.0)));
        }
        let tol = T::from_f64(1e-4);
        let [a, b, r2] = degree_day_regression(&t, &e, base, kind)?;
        assert!((a - T::from_f64(3.0)).abs() <= tol);
        assert!((b - T::TWO).abs() <= tol);
        assert!((r2 - T::ONE).abs() <= tol);
        let [found, _, slope, r2] =
            variable_base_fit(&t, &e, kind, T::from_f64(5.0), T::from_f64(25.0), 40)?;
        assert!((found - base).abs() <= T::HALF);
        assert!((slope - T::TWO).abs() <= T::from_f64(0.1));
        assert!((r2 - T::ONE).abs() <= T::from_f64(1e-3));
    }
    Ok(())
}

#[test]
fn route_p_f64() -> Result<(), Error> {
    properties::<f64>()
}

#[test]
fn route_p_f32() -> Result<(), Error> {
    properties::<f32>()
}
