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
//! All modules are written: [`balance`], [`daily`], [`fit`], [`infiltration`], [`monthly`],
//! [`power_law`], [`rc1`], [`rc2`], [`series`] and [`sine`]. Every function is re-exported at
//! the crate root and is also reached by its module path, for example
//! `ricemath_energy_basic::daily::hdd_met_office`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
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
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]

#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

#[cfg(all(test, feature = "std", feature = "simd"))]
extern crate self as ricemath_energy_basic;

mod batch;
mod error;
mod float;
mod kinds;
mod number;
mod propagate;

pub mod balance;
pub mod daily;
pub mod fit;
mod hand_forms;
pub mod infiltration;
pub mod iso13790;
pub mod monthly;
mod numeric_slope;
pub mod power_law;
pub mod rc1;
pub mod rc2;
pub mod rc_network;
pub mod series;
pub mod sine;
pub mod uncertain;
pub mod whole_task;

pub use batch::ua_from_energy_batch;
pub use batch::{BatchError, batch_kernel};
pub use batch::{air_changes_per_hour_batch, balance_point_batch, degree_day_energy_batch};
pub use error::Error;
pub use float::Float;
pub use kinds::{DailyMethod, DegreeDayKind, PowerLawFit, TwoNode};
pub use number::ExactNumber;
pub use uncertain::Fraction;

// Root-level re-exports of the functions of every function module. All modules are written.
pub use balance::{balance_point, degree_day_energy, ua_from_energy};
pub use daily::{cdd_mean, cdd_met_office, hdd_mean, hdd_met_office};
pub use fit::power_law_fit;
pub use infiltration::{air_changes_per_hour, enhanced_flow, sherman_grimsrud_flow};
pub use monthly::{cdd_monthly_erbs, hdd_monthly_erbs};
pub use power_law::{leakage_area, power_law_flow, stack_pressure, superpose_flows, wind_pressure};
pub use rc1::{rc1_heat_for_setpoint, rc1_steady, rc1_step, rc1_time_constant};
pub use rc2::{two_node_steady, two_node_step, two_node_time_constants};
pub use series::{cdd_hourly, degree_day_sum, hdd_hourly};
pub use sine::{cdd_double_sine, cdd_single_sine, hdd_double_sine, hdd_single_sine};

// Number forms of the functions exported above.
pub use balance::{balance_point_ratio, degree_day_energy_ratio, ua_from_energy_ratio};
pub use daily::{cdd_mean_ratio, cdd_met_office_ratio, hdd_mean_ratio, hdd_met_office_ratio};
pub use fit::power_law_fit_ratio;
pub use infiltration::{
    air_changes_per_hour_ratio, enhanced_flow_ratio, sherman_grimsrud_flow_ratio,
};
pub use monthly::{cdd_monthly_erbs_ratio, hdd_monthly_erbs_ratio};
pub use power_law::{
    leakage_area_ratio, power_law_flow_ratio, stack_pressure_ratio, superpose_flows_ratio,
    wind_pressure_ratio,
};
pub use rc1::{
    rc1_heat_for_setpoint_ratio, rc1_steady_ratio, rc1_step_ratio, rc1_time_constant_ratio,
};
pub use rc2::{two_node_steady_ratio, two_node_step_ratio};
pub use series::{cdd_hourly_ratio, degree_day_sum_ratio, hdd_hourly_ratio};
pub use sine::{
    cdd_double_sine_ratio, cdd_single_sine_ratio, hdd_double_sine_ratio, hdd_single_sine_ratio,
};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub use balance::{
    balance_point_propagate, balance_point_u, degree_day_energy_propagate, degree_day_energy_u,
    ua_from_energy_propagate, ua_from_energy_u,
};
pub use daily::{
    cdd_double_triangle_propagate, cdd_double_triangle_u, cdd_mean_propagate, cdd_mean_u,
    cdd_met_office_propagate, cdd_met_office_u, cdd_single_triangle_propagate,
    cdd_single_triangle_u, hdd_double_triangle_propagate, hdd_double_triangle_u,
    hdd_mean_propagate, hdd_mean_u, hdd_met_office_propagate, hdd_met_office_u,
    hdd_single_triangle_propagate, hdd_single_triangle_u,
};
pub use infiltration::{
    ach_from_constant_injection_propagate, ach_from_constant_injection_u, ach_from_decay_propagate,
    ach_from_decay_u, air_changes_per_hour_propagate, air_changes_per_hour_u,
    enhanced_flow_propagate, enhanced_flow_u, sherman_grimsrud_flow_propagate,
    sherman_grimsrud_flow_u,
};

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION.split('.').count(), 3);
    }
}
