//! Uncertainty forms of the plain scalar calls.
use crate::Float;
use crate::propagate::{Lim, Slope, drive};
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError};

const NAMES: [&str; 7] = [
    "phi_int",
    "phi_sol",
    "air_fraction",
    "a_m",
    "a_t",
    "h_w",
    "h_surface",
];

/// Propagates input standard deviations through [`super::iso13790_gain_split`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order:
/// `phi_int, phi_sol, air_fraction, a_m, a_t, h_w, h_surface`.
/// The three outputs are the air, surface and mass parts of the gains.
/// The nominal results retain the plain bits; uncertainty arithmetic uses f64.
/// Two standard deviations reaching an input limit produce `near_limit`.
/// Exact inputs do not contribute to variance.
/// # Errors
/// Returns plain input errors or invalid uncertainty errors.
/// # Examples
/// ```
/// use ricemath_energy_basic::iso13790::iso13790_gain_split_u;
/// use ricemath_energy_basic::uncertain::Measured;
/// let e = Measured::exact;
/// assert!(iso13790_gain_split_u(e(100.0_f64), e(200.0), e(0.5), e(80.0), e(100.0), e(10.0), e(3.45)).is_ok());
/// ```
/// # See also
/// [`super::iso13790_gain_split`] and [`crate::uncertain::Measured`].
///
/// # References
///
/// - Same method as [`iso13790_gain_split`].
/// - Open gap: same method as `iso13790_gain_split`; only a paid standard; closed by the owner's decision of 2026-12-25.
pub fn iso13790_gain_split_u<T: Float>(
    phi_int: Measured<T>,
    phi_sol: Measured<T>,
    air_fraction: Measured<T>,
    a_m: Measured<T>,
    a_t: Measured<T>,
    h_w: Measured<T>,
    h_surface: Measured<T>,
) -> Result<[Uncertain<T>; 3], UncertainError> {
    let all = [phi_int, phi_sol, air_fraction, a_m, a_t, h_w, h_surface];
    let p = run(
        all.map(Measured::value),
        all.map(Measured::std_dev),
        None,
        false,
    )?;
    Ok(p.map(|p| p.output))
}

/// Propagates input standard deviations through [`super::iso13790_gain_split`].
///
/// # Usage
/// Inputs follow the plain call in the same units and order:
/// `phi_int, phi_sol, air_fraction, a_m, a_t, h_w, h_surface`.
/// One result for each of the three outputs, each with its full gradient.
/// The optional correlation matrix must be symmetric, positive semidefinite, with unit diagonal.
/// All partial derivatives are returned, including those of exact inputs.
/// # Errors
/// Returns plain input errors or invalid uncertainty or correlation errors.
/// # Examples
/// ```
/// use ricemath_energy_basic::iso13790::iso13790_gain_split_propagate;
/// let v = [100.0, 200.0, 0.5, 80.0, 100.0, 10.0, 3.45_f64];
/// assert!(iso13790_gain_split_propagate(v, [0.0; 7], None).is_ok());
/// ```
/// # See also
/// [`super::iso13790_gain_split`] and [`crate::uncertain::Measured`].
///
/// # References
///
/// - Same method as [`iso13790_gain_split`].
/// - Open gap: same method as `iso13790_gain_split`; only a paid standard; closed by the owner's decision of 2026-12-25.
pub fn iso13790_gain_split_propagate<T: Float>(
    values: [T; 7],
    std_dev: [T; 7],
    correlation: Option<[[T; 7]; 7]>,
) -> Result<[Propagated<T, 7>; 3], UncertainError> {
    run(values, std_dev, correlation, true)
}

#[expect(
    clippy::similar_names,
    reason = "names follow the symbols of the formula"
)]
fn run<T: Float>(
    values: [T; 7],
    std_dev: [T; 7],
    correlation: Option<[[T; 7]; 7]>,
    full: bool,
) -> Result<[Propagated<T, 7>; 3], UncertainError> {
    let [pi, ps, af, am, at, hw, hs] = values;
    let value = super::iso13790_gain_split(pi, ps, af, am, at, hw, hs)?;
    let [pi, ps, af, am, at, hw, hs] = values.map(Float::to_f64);
    let rest = (1.0 - af) * pi + ps;
    let d_rest = [1.0 - af, 1.0, -pi, 0.0, 0.0, 0.0, 0.0];
    let mp = am / at;
    let d_mp = [0.0, 0.0, 0.0, 1.0 / at, -am / (at * at), 0.0, 0.0];
    let sp = 1.0 - mp - hw / (hs * at);
    let d_sp = [
        0.0,
        0.0,
        0.0,
        -1.0 / at,
        am / (at * at) + hw / (hs * at * at),
        -1.0 / (hs * at),
        hw / (hs * hs * at),
    ];
    let mut air = [0.0; 7];
    air[0] = af;
    air[2] = pi;
    let mut surface = [0.0; 7];
    let mut mass = [0.0; 7];
    for i in 0..7 {
        let r = d_rest.get(i).copied().unwrap_or(0.0);
        if let Some(s) = surface.get_mut(i) {
            *s = d_sp.get(i).copied().unwrap_or(0.0) * rest + sp * r;
        }
        if let Some(m) = mass.get_mut(i) {
            *m = d_mp.get(i).copied().unwrap_or(0.0) * rest + mp * r;
        }
    }
    let limits = [
        Lim::FREE,
        Lim::FREE,
        Lim::between(0.0, false, 1.0, false),
        Lim::between(0.0, true, at, false),
        Lim::above(am, false),
        Lim::NONNEG,
        Lim::POS,
    ];
    let one = |k: usize, g: [f64; 7]| {
        drive(
            value.get(k).copied().unwrap_or(T::NAN),
            values_t(values),
            std_dev,
            correlation,
            NAMES,
            limits,
            Slope::Smooth(g),
            full,
        )
    };
    Ok([one(0, air)?, one(1, surface)?, one(2, mass)?])
}
fn values_t<T: Float>(v: [T; 7]) -> [T; 7] {
    v
}
