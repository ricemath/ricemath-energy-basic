//! Triangle degree-day reference replay and algebraic properties.
use ricemath_energy_basic::daily::{
    cdd_double_triangle, cdd_mean, cdd_single_triangle, hdd_double_triangle, hdd_mean,
    hdd_single_triangle,
};
use ricemath_energy_basic::{Error, Float};

fn replay<T: Float>(data: &str) -> Result<(), Box<dyn core::error::Error>> {
    let mut counts = [[0; 3]; 4];
    for line in data.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<_> = line.split('\t').collect();
        let [name, args, status, oracle, k, scale, x] = fields.as_slice() else {
            return Err("invalid triangle row".into());
        };
        let mut a = [T::ZERO; 4];
        let inputs: Vec<_> = args.split(',').collect();
        assert_eq!(inputs.len(), if name.contains("double") { 4 } else { 3 });
        for (slot, value) in a.iter_mut().zip(inputs) {
            *slot = T::from_f64(value.parse()?);
        }
        let [lo, hi, next_or_base, base] = a;
        let (index, result) = match *name {
            "hdd_single_triangle" => (0, hdd_single_triangle(lo, hi, next_or_base)),
            "cdd_single_triangle" => (1, cdd_single_triangle(lo, hi, next_or_base)),
            "hdd_double_triangle" => (2, hdd_double_triangle(lo, hi, next_or_base, base)),
            "cdd_double_triangle" => (3, cdd_double_triangle(lo, hi, next_or_base, base)),
            _ => return Err("unknown triangle function".into()),
        };
        let count = counts.get_mut(index).ok_or("invalid function index")?;
        let [rows, errors, x_rows] = count;
        *rows += 1;
        if *status == "ok" {
            let y = result?.to_f64();
            let (o, k, scale, x): (f64, f64, f64, f64) =
                (oracle.parse()?, k.parse()?, scale.parse()?, x.parse()?);
            assert!(k >= 16.0 && k.log2().fract() == 0.0);
            assert!(y.is_finite() && scale > 0.0);
            let bound = |factor: f64| {
                factor * o.abs() + a.iter().map(|v| factor * v.to_f64().abs()).sum::<f64>()
            };
            assert!(
                (y - o).abs() <= bound(k * T::EPSILON.to_f64()),
                "{line}: {y}"
            );
            assert!((y - x).abs() <= bound(1e-7 + k * T::EPSILON.to_f64()));
            *x_rows += 1;
        } else {
            *errors += 1;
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
    assert_eq!(
        counts,
        [[56, 13, 43], [56, 13, 43], [60, 17, 43], [60, 17, 43]]
    );
    Ok(())
}

#[test]
fn routes_o_x_f64() -> Result<(), Box<dyn core::error::Error>> {
    replay::<f64>(include_str!("data/triangle.tsv"))
}

#[test]
fn routes_o_x_f32() -> Result<(), Box<dyn core::error::Error>> {
    replay::<f32>(include_str!("data/triangle_f32.tsv"))
}

fn properties<T: Float>() -> Result<(), Error> {
    for (lo, hi, next) in [(-10.0, 30.0, 5.0), (10.0, 10.0, 10.0), (1.0, 1.001, 0.999)] {
        let (lo, hi, next) = (T::from_f64(lo), T::from_f64(hi), T::from_f64(next));
        for edge in [lo, next, hi] {
            let step = T::from_f64(4.0) * T::EPSILON * (T::ONE + edge.abs());
            for (left, right) in [
                (
                    hdd_single_triangle(lo, hi, edge - step)?,
                    hdd_single_triangle(lo, hi, edge + step)?,
                ),
                (
                    cdd_single_triangle(lo, hi, edge - step)?,
                    cdd_single_triangle(lo, hi, edge + step)?,
                ),
                (
                    hdd_double_triangle(lo, hi, next, edge - step)?,
                    hdd_double_triangle(lo, hi, next, edge + step)?,
                ),
                (
                    cdd_double_triangle(lo, hi, next, edge - step)?,
                    cdd_double_triangle(lo, hi, next, edge + step)?,
                ),
            ] {
                let bound =
                    T::from_f64(16.0) * T::EPSILON * (T::ONE + lo.abs() + hi.abs() + next.abs());
                assert!((left - right).abs() <= T::TWO * step + bound);
            }
        }
        for base in [-20.0, 1.0, 10.0, 18.0, 40.0] {
            let base = T::from_f64(base);
            let single = hdd_single_triangle(lo, hi, base)? - cdd_single_triangle(lo, hi, base)?;
            let double =
                hdd_double_triangle(lo, hi, next, base)? - cdd_double_triangle(lo, hi, next, base)?;
            let mean = T::HALF * lo + T::HALF * hi;
            let double_mean = T::HALF * mean + T::HALF * (T::HALF * next + T::HALF * hi);
            let bound =
                T::from_f64(16.0) * T::EPSILON * (base.abs() + lo.abs() + hi.abs() + next.abs());
            assert!((single - (base - mean)).abs() <= bound);
            assert!((double - (base - double_mean)).abs() <= bound);
            assert!(hdd_single_triangle(lo, hi, base)? >= T::ZERO);
            assert!(cdd_single_triangle(lo, hi, base)? >= T::ZERO);
            assert_eq!(
                hdd_double_triangle(lo, hi, lo, base)?,
                hdd_single_triangle(lo, hi, base)?
            );
            assert_eq!(
                cdd_double_triangle(lo, hi, lo, base)?,
                cdd_single_triangle(lo, hi, base)?
            );
            if lo == hi {
                assert_eq!(hdd_single_triangle(lo, hi, base)?, hdd_mean(lo, hi, base)?);
                assert_eq!(cdd_single_triangle(lo, hi, base)?, cdd_mean(lo, hi, base)?);
            }
        }
    }
    for double in [hdd_double_triangle::<T>, cdd_double_triangle::<T>] {
        for next in [T::NAN, T::from_f64(3.0)] {
            assert!(matches!(
                double(T::ZERO, T::TWO, next, T::NAN),
                Err(Error::InvalidInput {
                    name: "t_min_next",
                    ..
                })
            ));
        }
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
