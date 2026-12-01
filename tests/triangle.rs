//! Triangle degree-day reference replay and algebraic properties.
use ricemath_energy_basic::daily::{
    cdd_double_triangle, cdd_mean, cdd_single_triangle, hdd_double_triangle, hdd_mean,
    hdd_single_triangle,
};
use ricemath_energy_basic::{Error, Float};

fn properties<T: Float>() -> Result<(), Error> {
    for (lo, hi, next) in [(-10.0, 30.0, 5.0), (10.0, 10.0, 10.0), (1.0, 1.001, 0.999)] {
        let (lo, hi, next) = (T::from_f64(lo), T::from_f64(hi), T::from_f64(next));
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
            if lo == hi {
                assert_eq!(hdd_single_triangle(lo, hi, base)?, hdd_mean(lo, hi, base)?);
                assert_eq!(cdd_single_triangle(lo, hi, base)?, cdd_mean(lo, hi, base)?);
            }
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
