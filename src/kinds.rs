//! The small shared types: the selectors of the degree-day sum, the two-node network and
//! the result of the power-law fit.
//!
//! Design point C5 (`PLAN.md`). The seed declares them, so that the rows that use them edit
//! only their own module files.

/// The side of the base temperature that a degree-day sum counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DegreeDayKind {
    /// Heating degree days: the temperature below the base.
    Heating,
    /// Cooling degree days: the temperature above the base.
    Cooling,
}

/// The method that turns the minimum and the maximum of one day into degree days.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DailyMethod {
    /// The mean of the minimum and the maximum against the base (module `daily`).
    Mean,
    /// The four-case method of the UK Met Office (module `daily`).
    MetOffice,
    /// The single sine method (module `sine`).
    SingleSine,
}

/// A thermal network of two nodes: the air node and the mass node, each with a heat
/// capacity, joined to each other and to the outside by conductances.
///
/// With `g_mass_out = 0` it is the 2R2C model (outside - air - mass); with all three
/// conductances it is the 3R2C model. The units are the caller's: one energy unit, one
/// temperature unit and one time unit (for example J, K and s: capacities in J/K,
/// conductances in W/K, time steps in s). Design point C9 of `PLAN.md`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TwoNode<T> {
    /// The heat capacity of the air node (finite and greater than 0).
    pub c_air: T,
    /// The heat capacity of the mass node (finite and greater than 0).
    pub c_mass: T,
    /// The conductance between the air node and the outside (finite and at least 0).
    pub g_air_out: T,
    /// The conductance between the air node and the mass node (finite and at least 0).
    pub g_air_mass: T,
    /// The conductance between the mass node and the outside (finite and at least 0).
    pub g_mass_out: T,
}

/// The result of a power-law fit `q = c dp^n` through measured points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PowerLawFit<T> {
    /// The flow coefficient `c` (flow at a pressure difference of 1).
    pub c: T,
    /// The flow exponent `n`.
    pub n: T,
    /// The coefficient of determination of the fit in the logarithms, in `[0, 1]`.
    pub r_squared: T,
}
