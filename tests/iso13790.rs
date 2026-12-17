//! Given/When/Then: the ISO 13790 5R1C functions agree with the mpmath values of
//! `tools/oracle/gen_x24.py` (`tests/data/iso13790.tsv`).
use ricemath_energy_basic::iso13790::{
    FiveRoneC, FiveRoneCInput, iso13790_5r1c_demand_cn, iso13790_5r1c_step_cn,
    iso13790_5r1c_step_exact, iso13790_gain_split,
};
use ricemath_energy_basic::{Error, Float};

fn list<T: Float>(field: &str) -> Vec<T> {
    field
        .split(';')
        .map(|v| T::from_f64(v.parse().unwrap()))
        .collect()
}

fn close<T: Float>(got: T, want: T, tol: f64, line: &str) {
    let (got, want) = (got.to_f64(), want.to_f64());
    assert!(
        (got - want).abs() <= tol * want.abs().max(1.0),
        "{got} != {want}: {line}"
    );
}

fn replay<T: Float>(tol: f64) {
    let mut rows = 0;
    for line in include_str!("data/iso13790.tsv").lines().skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        rows += 1;
        if f[0] == "split" {
            let a: Vec<T> = list(f[2]);
            let want: Vec<T> = list(f[3]);
            let got = iso13790_gain_split(a[0], a[1], a[2], a[3], a[4], a[5], a[6]).unwrap();
            for (g, w) in got.into_iter().zip(want) {
                close(g, w, tol, line);
            }
            continue;
        }
        let b: Vec<T> = list(f[1]);
        let s: Vec<T> = list(f[2]);
        let want: Vec<T> = list(f[3]);
        let building = FiveRoneC {
            h_ve: b[0],
            h_is: b[1],
            h_w: b[2],
            h_ms: b[3],
            h_em: b[4],
            c_m: b[5],
        };
        let input = FiveRoneCInput {
            t_sup: s[2],
            t_ext: s[3],
            phi_air: s[4],
            phi_surface: s[5],
            phi_mass: s[6],
        };
        if f[0] == "demand" {
            let got = iso13790_5r1c_demand_cn(&building, s[0], s[1], &input, s[7]).unwrap();
            // The power is a small difference of large terms; scale by the conductance.
            let scale = (b[0].to_f64() + b[1].to_f64()) * 20.0;
            let error = (got.to_f64() - want[0].to_f64()).abs();
            assert!(error <= tol * scale, "{error}: {line}");
            continue;
        }
        let step = if f[0] == "cn" {
            iso13790_5r1c_step_cn
        } else {
            iso13790_5r1c_step_exact
        };
        let got = step(&building, s[0], s[1], &input).unwrap();
        let got = [got.mass_end, got.mass_mean, got.surface, got.air];
        for (g, w) in got.into_iter().zip(want) {
            close(g, w, tol, line);
        }
    }
    assert_eq!(rows, 62);
}

#[test]
fn replay_f64() {
    replay::<f64>(1e-12);
}

#[test]
fn replay_f32() {
    replay::<f32>(1e-4);
}

#[test]
fn demand_reaches_set_point_and_bad_inputs_are_named() {
    let building = FiveRoneC {
        h_ve: 60.0_f64,
        h_is: 1500.0,
        h_w: 25.0,
        h_ms: 1100.0,
        h_em: 90.0,
        c_m: 16.5e6,
    };
    let mut input = FiveRoneCInput {
        t_sup: -5.0,
        t_ext: -5.0,
        phi_air: 200.0,
        phi_surface: 0.0,
        phi_mass: 0.0,
    };
    let power = iso13790_5r1c_demand_cn(&building, 3600.0, 18.0, &input, 21.0).unwrap();
    input.phi_air += power;
    let got = iso13790_5r1c_step_cn(&building, 3600.0, 18.0, &input).unwrap();
    assert!((got.air - 21.0).abs() < 1e-10);
    let same = iso13790_5r1c_step_exact(&building, 0.0, 18.0, &input).unwrap();
    assert_eq!((same.mass_end, same.mass_mean), (18.0, 18.0));
    let named = |result: Result<_, Error>, want: &str| {
        assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == want));
    };
    named(iso13790_5r1c_step_cn(&building, -1.0, 18.0, &input), "dt");
    named(
        iso13790_5r1c_step_cn(&building, 1.0, f64::NAN, &input),
        "mass",
    );
    let bad = FiveRoneC {
        h_is: 0.0,
        ..building
    };
    named(iso13790_5r1c_step_exact(&bad, 1.0, 18.0, &input), "h_is");
    assert!(matches!(
        iso13790_gain_split(1.0_f64, 1.0, 1.5, 1.0, 2.0, 0.0, 9.0),
        Err(Error::InvalidInput {
            name: "air_fraction",
            ..
        })
    ));
    assert!(matches!(
        iso13790_gain_split(1.0_f64, 1.0, 0.5, 3.0, 2.0, 0.0, 9.0),
        Err(Error::InvalidInput { name: "a_m", .. })
    ));
}
