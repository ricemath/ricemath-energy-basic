//! The 5R1C room model (the model known from ISO 13790), hourly simple method.
//!
//! Three temperature nodes (air, surface, mass), five conductances and one capacitance:
//! supply air - `h_ve` - air - `h_is` - surface; surface - `h_w` - outside;
//! surface - `h_ms` - mass - `h_em` - outside; the mass node holds `c_m`.
//! Only the mass node stores heat, so the air and surface nodes are eliminated and the mass
//! node obeys `c_m dθ/dt = φ - g θ`.
//!
//! The model is known from ISO 13790; this library was made from free papers. Sources: P. Michalak,
//! Energies 15(10):3709 (2022), Eqs. 1 to 11 (network and Crank-Nicolson step; Eq. 11 of the paper has a
//! misprint, the code does not copy it); P. Michalak, Energies 15(11):4175 (2022),
//! <https://doi.org/10.3390/en15114175>, Eqs. 9 to 11 (split of the gains). Both are CC BY 4.0; the
//! formulas are used, not the text. No number of the standard is in the crate: the caller gives the
//! coefficients. The names of the functions stay. Their results do not change.

use crate::error::{Error, Rule, check, finite};
use crate::float::Float;

/// The fixed properties of a building in the 5R1C model (W/K and J/K).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FiveRoneC<T> {
    /// Ventilation conductance, supply air to air node, at least 0.
    pub h_ve: T,
    /// Conductance between air node and surface node, greater than 0.
    pub h_is: T,
    /// Window (light element) conductance, surface node to outside, at least 0.
    pub h_w: T,
    /// Conductance between surface node and mass node, greater than 0.
    pub h_ms: T,
    /// Conductance of the opaque elements, mass node to outside, at least 0.
    pub h_em: T,
    /// Heat capacity of the mass node (J/K), greater than 0.
    pub c_m: T,
}

/// The temperatures and heat flows of one time step, constant over the step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FiveRoneCInput<T> {
    /// Supply air temperature.
    pub t_sup: T,
    /// Outside temperature.
    pub t_ext: T,
    /// Heat flow to the air node (W), including heating (positive) or cooling (negative).
    pub phi_air: T,
    /// Heat flow to the surface node (W).
    pub phi_surface: T,
    /// Heat flow to the mass node (W).
    pub phi_mass: T,
}

/// The temperatures that one step gives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FiveRoneCState<T> {
    /// Mass temperature at the end of the step (the input of the next step).
    pub mass_end: T,
    /// Mass temperature over the step (the mean).
    pub mass_mean: T,
    /// Surface temperature at the mean mass temperature.
    pub surface: T,
    /// Air temperature at the mean mass temperature.
    pub air: T,
}

/// The network after the elimination of the air and surface nodes.
struct Reduced<T> {
    /// `h_is / (h_is + h_ve)`.
    air_share: T,
    /// `h_is + h_ve`.
    air_sum: T,
    /// `h_ms` plus the conductance from the surface node to the air and outside temperatures.
    surface_sum: T,
    /// Heat that drives the surface node, without the mass node.
    drive: T,
    /// Conductance from the mass node to all fixed temperatures.
    g: T,
    /// Net heat into the mass node at the start of the step.
    net: T,
}

fn reduce<T: Float>(
    b: &FiveRoneC<T>,
    dt: T,
    mass: T,
    input: &FiveRoneCInput<T>,
) -> Result<Reduced<T>, Error> {
    check("h_ve", b.h_ve, Rule::NonNegative)?;
    check("h_is", b.h_is, Rule::Positive)?;
    check("h_w", b.h_w, Rule::NonNegative)?;
    check("h_ms", b.h_ms, Rule::Positive)?;
    check("h_em", b.h_em, Rule::NonNegative)?;
    check("c_m", b.c_m, Rule::Positive)?;
    check("dt", dt, Rule::NonNegative)?;
    check("mass", mass, Rule::Finite)?;
    check("t_sup", input.t_sup, Rule::Finite)?;
    check("t_ext", input.t_ext, Rule::Finite)?;
    check("phi_air", input.phi_air, Rule::Finite)?;
    check("phi_surface", input.phi_surface, Rule::Finite)?;
    check("phi_mass", input.phi_mass, Rule::Finite)?;
    let air_sum = b.h_is + b.h_ve;
    let air_share = b.h_is / air_sum;
    let h_tr1 = air_share * b.h_ve;
    let h_tr2 = h_tr1 + b.h_w;
    let surface_sum = h_tr2 + b.h_ms;
    let drive =
        input.phi_surface + b.h_w * input.t_ext + h_tr1 * input.t_sup + air_share * input.phi_air;
    let through = b.h_ms / surface_sum;
    let g = through * h_tr2 + b.h_em;
    let phi = input.phi_mass + b.h_em * input.t_ext + through * drive;
    Ok(Reduced {
        air_share,
        air_sum,
        surface_sum,
        drive,
        g,
        net: phi - g * mass,
    })
}

fn state<T: Float>(
    b: &FiveRoneC<T>,
    input: &FiveRoneCInput<T>,
    r: &Reduced<T>,
    mass_end: T,
    mass_mean: T,
) -> Result<FiveRoneCState<T>, Error> {
    let surface = (b.h_ms * mass_mean + r.drive) / r.surface_sum;
    let air = r.air_share * surface + (b.h_ve * input.t_sup + input.phi_air) / r.air_sum;
    Ok(FiveRoneCState {
        mass_end: finite(mass_end, "overflow")?,
        mass_mean: finite(mass_mean, "overflow")?,
        surface: finite(surface, "overflow")?,
        air: finite(air, "overflow")?,
    })
}

/// One step of the 5R1C model by the Crank-Nicolson scheme (Michalak, Energies 15(10):3709, Eqs. 1 to 11).
///
/// # Usage
///
/// Use this to reproduce the simple hourly method (`dt` = 3600 s). `mass` is the mass
/// temperature at the start. `mass_mean` is the mean of start and end. A very long step
/// (`dt` above `2 c_m / g`) makes the scheme oscillate; then use
/// [`iso13790_5r1c_step_exact`]. All inputs finite; `dt >= 0` (s); see [`FiveRoneC`].
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first bad field or argument; [`Error::NoValue`] means
/// a result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::iso13790::{FiveRoneC, FiveRoneCInput, iso13790_5r1c_step_cn};
/// let b = FiveRoneC { h_ve: 60.0_f64, h_is: 1500.0, h_w: 25.0, h_ms: 1100.0, h_em: 90.0, c_m: 16.5e6 };
/// let input = FiveRoneCInput { t_sup: 20.0, t_ext: 20.0, phi_air: 0.0, phi_surface: 0.0, phi_mass: 0.0 };
/// let out = iso13790_5r1c_step_cn(&b, 3600.0, 20.0, &input).unwrap();
/// assert!((out.air - 20.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`iso13790_5r1c_demand_cn`] gives the heating or cooling power for a set temperature.
///
/// # References
///
/// - Method: `docs/methods/iso13790.md#iso13790_5r1c_step_cn`.
/// - Michalak, P. (2022), Energies 15(10):3709, Eqs. 1 to 11 (Eq. 11 has a misprint; the code does not copy it) (read directly).
pub fn iso13790_5r1c_step_cn<T: Float>(
    building: &FiveRoneC<T>,
    dt: T,
    mass: T,
    input: &FiveRoneCInput<T>,
) -> Result<FiveRoneCState<T>, Error> {
    let r = reduce(building, dt, mass, input)?;
    let change = r.net * (dt / (building.c_m + T::HALF * r.g * dt));
    state(building, input, &r, mass + change, mass + T::HALF * change)
}

/// `(1 - exp(-x)) / x` and `(x - 1 + exp(-x)) / x^2` for `x >= 0`.
fn phi_functions<T: Float>(x: T) -> (T, T) {
    if x < T::ONE {
        // Series of the second function, in Horner form: sum of (-x)^n / (n + 2)!.
        let mut sum = T::ONE;
        for n in (3..=20_u8).rev() {
            sum = T::ONE - x * sum / T::from_f64(f64::from(n));
        }
        let second = T::HALF * sum;
        (T::ONE - x * second, second)
    } else {
        let first = -(-x).exp_m1() / x;
        (first, (T::ONE - first) / x)
    }
}

/// One step of the 5R1C model by the exact solution of the mass node equation.
///
/// # Usage
///
/// Use this for long or unequal time steps with inputs constant over the step. It does not
/// give the numbers of the standard's scheme ([`iso13790_5r1c_step_cn`]). `mass_mean` is the
/// time mean of the exact solution. Inputs and units as for the Crank-Nicolson step.
///
/// # Errors
///
/// As [`iso13790_5r1c_step_cn`].
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::iso13790::{FiveRoneC, FiveRoneCInput, iso13790_5r1c_step_exact};
/// let b = FiveRoneC { h_ve: 60.0_f64, h_is: 1500.0, h_w: 25.0, h_ms: 1100.0, h_em: 90.0, c_m: 16.5e6 };
/// let input = FiveRoneCInput { t_sup: 0.0, t_ext: 0.0, phi_air: 0.0, phi_surface: 0.0, phi_mass: 0.0 };
/// let out = iso13790_5r1c_step_exact(&b, 1e9, 20.0, &input).unwrap();
/// assert!(out.mass_end.abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`crate::two_node_step`] and [`crate::rc_network::rc_network_step_exact`] for networks
/// with more than one capacitance.
///
/// # References
///
/// - Method: `docs/methods/iso13790.md#iso13790_5r1c_step_exact`.
/// - Michalak, P. (2022), Energies 15(10):3709, Eqs. 1 to 11, network; the exact step is derived in the method section (read directly).
pub fn iso13790_5r1c_step_exact<T: Float>(
    building: &FiveRoneC<T>,
    dt: T,
    mass: T,
    input: &FiveRoneCInput<T>,
) -> Result<FiveRoneCState<T>, Error> {
    let r = reduce(building, dt, mass, input)?;
    let ratio = dt / building.c_m;
    let (first, second) = phi_functions(r.g * ratio);
    let change = r.net * ratio;
    state(
        building,
        input,
        &r,
        mass + change * first,
        mass + change * second,
    )
}

/// The extra heat flow to the air node (W) that gives the air temperature `set_air` in a
/// Crank-Nicolson step; positive is heating, negative is cooling.
///
/// # Usage
///
/// Add the result to `input.phi_air` and call [`iso13790_5r1c_step_cn`] to get the state.
/// The air temperature is affine in the power, so the result is exact. It has no power
/// limit and no dead band: compare the free-running air temperature with your set points
/// first, and limit the result to the plant size.
///
/// # Errors
///
/// As [`iso13790_5r1c_step_cn`]; `set_air` must be finite.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::iso13790::{FiveRoneC, FiveRoneCInput, iso13790_5r1c_demand_cn};
/// let b = FiveRoneC { h_ve: 60.0_f64, h_is: 1500.0, h_w: 25.0, h_ms: 1100.0, h_em: 90.0, c_m: 16.5e6 };
/// let input = FiveRoneCInput { t_sup: 20.0, t_ext: 20.0, phi_air: 0.0, phi_surface: 0.0, phi_mass: 0.0 };
/// let power = iso13790_5r1c_demand_cn(&b, 3600.0, 20.0, &input, 20.0).unwrap();
/// assert!(power.abs() < 1e-9);
/// ```
///
/// # See also
///
/// [`crate::rc1_heat_for_setpoint`] for the one-node model.
///
/// # References
///
/// - Method: `docs/methods/iso13790.md#iso13790_5r1c_demand_cn`.
/// - Michalak, P. (2022), Energies 15(10):3709, Eqs. 1 to 11 (read directly).
pub fn iso13790_5r1c_demand_cn<T: Float>(
    building: &FiveRoneC<T>,
    dt: T,
    mass: T,
    input: &FiveRoneCInput<T>,
    set_air: T,
) -> Result<T, Error> {
    let free = iso13790_5r1c_step_cn(building, dt, mass, input)?;
    check("set_air", set_air, Rule::Finite)?;
    let r = reduce(building, dt, mass, input)?;
    let mass_slope = building.h_ms / r.surface_sum * r.air_share * T::HALF * dt
        / (building.c_m + T::HALF * r.g * dt);
    let surface_slope = (building.h_ms * mass_slope + r.air_share) / r.surface_sum;
    let slope = T::ONE / r.air_sum + r.air_share * surface_slope;
    finite((set_air - free.air) / slope, "overflow")
}

/// The split `[air, surface, mass]` of internal and solar gains (W) by the rule of Michalak, Energies 15(11):4175, Eqs. 9 to 11.
///
/// # Usage
///
/// `air = air_fraction * phi_int`; with `rest = (1 - air_fraction) * phi_int + phi_sol`,
/// `mass = a_m / a_t * rest` and
/// `surface = (1 - a_m / a_t - h_w / (h_surface * a_t)) * rest`. The part
/// `h_w / (h_surface * a_t)` of `rest` goes to no node. The caller takes `air_fraction`
/// (0 to 1), the effective mass area `a_m` and the total surface area `a_t` (m2,
/// `0 < a_m <= a_t`) and the surface coefficient `h_surface` (W/(m2 K), > 0) from their
/// source; `h_w` >= 0 (W/K). `h_surface` links the room air to the surface node for the gains; the value
/// for this input is 9.1 (Michalak, Energies 15(11):4175, Eq. 11), not the air-to-surface coefficient 3.45.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first bad argument; [`Error::NoValue`] means a result
/// is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::iso13790::iso13790_gain_split;
/// let split = iso13790_gain_split(100.0_f64, 0.0, 0.5, 1.0, 4.0, 0.0, 8.0).unwrap();
/// assert_eq!(split, [50.0, 37.5, 12.5]);
/// ```
///
/// # See also
///
/// [`FiveRoneCInput`] takes the three heat flows.
///
/// # References
///
/// - Method: `docs/methods/iso13790.md#iso13790_gain_split`.
/// - Michalak, P. (2022), Energies 15(11):4175, Eqs. 9 to 11 (read directly).
pub fn iso13790_gain_split<T: Float>(
    phi_int: T,
    phi_sol: T,
    air_fraction: T,
    a_m: T,
    a_t: T,
    h_w: T,
    h_surface: T,
) -> Result<[T; 3], Error> {
    check("phi_int", phi_int, Rule::Finite)?;
    check("phi_sol", phi_sol, Rule::Finite)?;
    check("air_fraction", air_fraction, Rule::NonNegative)?;
    if air_fraction > T::ONE {
        return Err(Error::InvalidInput {
            name: "air_fraction",
            reason: "must be at most 1",
        });
    }
    check("a_m", a_m, Rule::Positive)?;
    check("a_t", a_t, Rule::Positive)?;
    if a_m > a_t {
        return Err(Error::InvalidInput {
            name: "a_m",
            reason: "must be at most a_t",
        });
    }
    check("h_w", h_w, Rule::NonNegative)?;
    check("h_surface", h_surface, Rule::Positive)?;
    let rest = (T::ONE - air_fraction) * phi_int + phi_sol;
    let mass_part = a_m / a_t;
    let surface_part = T::ONE - mass_part - h_w / (h_surface * a_t);
    Ok([
        finite(air_fraction * phi_int, "overflow")?,
        finite(surface_part * rest, "overflow")?,
        finite(mass_part * rest, "overflow")?,
    ])
}

mod uncertainty;
pub use uncertainty::{iso13790_gain_split_propagate, iso13790_gain_split_u};

pub use crate::hand_forms::{
    FiveRoneCStateU, iso13790_5r1c_demand_cn_u, iso13790_5r1c_step_cn_u, iso13790_5r1c_step_exact_u,
};

#[rustfmt::skip]
#[path = "generated/iso13790.rs"]
mod forms;
pub use forms::*;
