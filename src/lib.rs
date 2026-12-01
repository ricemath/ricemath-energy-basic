//! Basic building energy methods for `f32` and `f64`.
//!
//! Degree days of a day by the mean method, the UK Met Office method and the single and
//! double sine methods; degree days from hourly temperatures, sums over many days, and the
//! monthly degree days of Erbs from a monthly mean and its standard deviation; the balance
//! point and the degree-day energy; air infiltration by the Sherman-Grimsrud model and the
//! enhanced model, the power law of a leaky envelope, the superposition of stack and wind
//! flows and the fit of a blower-door test; and the small thermal models 1R1C and the
//! two-node network (2R2C, 3R2C) with the exact step over a time step.
//!
//! The crate is unit-neutral: give every input in one consistent set of units (the doc of
//! each function says which quantities must agree). Every function checks its inputs and
//! returns a [`Result`] with the crate [`Error`]. The functions are generic over the sealed
//! trait [`Float`].
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the modules [`daily`] and [`rc1`] are written. Each other module holds the
//! description of the functions that a row writes; functions are called by their module
//! path, for example `ricemath_energy_basic::daily::hdd_met_office`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_energy_basic::{hdd_met_office, rc1_step};
//! // A day from 5 to 20 degrees against a base of 15.5: 4.125 degree days.
//! assert_eq!(hdd_met_office(5.0_f64, 20.0, 15.5).unwrap(), 4.125);
//! // A room node (r = 0.01 K/W, c = 1e6 J/K) at 20 degrees cools for 600 s to 0 outside.
//! let t = rc1_step(0.01_f64, 1e6, 600.0, 20.0, 0.0, 0.0).unwrap();
//! assert!((t - 20.0 * (-0.06_f64).exp()).abs() < 1e-12);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod error;
mod float;
mod kinds;

pub mod balance;
pub mod daily;
pub mod fit;
pub mod infiltration;
pub mod monthly;
pub mod power_law;
pub mod rc1;
pub mod rc2;
pub mod series;
pub mod sine;

pub use error::Error;
pub use float::Float;
pub use kinds::{DailyMethod, DegreeDayKind, PowerLawFit, TwoNode};

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use daily::{cdd_mean, cdd_met_office, hdd_mean, hdd_met_office};
pub use rc1::{rc1_heat_for_setpoint, rc1_steady, rc1_step, rc1_time_constant};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION.split('.').count(), 3);
    }
}
