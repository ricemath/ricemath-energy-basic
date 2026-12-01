# ricemath-energy-basic

Basic building energy methods in Rust for `f32` and `f64`: degree days of a day (mean method, UK Met
Office method, single and double sine), degree days from hourly temperatures and sums over many
days, the monthly degree days of Erbs, the balance point and the degree-day energy; air infiltration
(Sherman-Grimsrud, the enhanced model, the power law of a leaky envelope, the superposition of stack
and wind flows, the fit of a blower-door test); and small thermal models (1R1C and the two-node
network 2R2C / 3R2C with the exact step). `no_std`, no allocation, no unsafe code, results
bit-identical on every platform (all transcendental math through `libm`).

## Status: release 0.1 prepared, nothing published

Release 0.1 includes all 32 functions. Nothing is published; the crate has `publish = false`.

Every function is checked against an mpmath oracle at 70 digits and a second mpmath route that does
not use the closed form (quadrature, matrix exponential, normal equations), against scipy or numpy
in float64 where they give an independent value, and by properties. Each tolerance is measured for
the stated method.

```rust
use ricemath_energy_basic::{hdd_met_office, rc1_step};

// A day from 5 to 20 degrees against a base of 15.5 degrees.
assert_eq!(hdd_met_office(5.0_f64, 20.0, 15.5).unwrap(), 4.125);
// A node with r = 0.01 K/W and c = 1e6 J/K at 20 degrees, 600 s at 0 degrees outside.
let t = rc1_step(0.01_f64, 1e6, 600.0, 20.0, 0.0, 0.0).unwrap();
assert!(t < 20.0);
```

The crate is unit-neutral: give all inputs in one consistent set of units. Coefficients from
handbooks and standards (stack and wind coefficients, shelter factors, discharge coefficients) are
caller inputs: the crate holds no such table.

## Functions

| Function | Gives | Worst agreement (fixture bounds) |
|---|---|---:|
| `hdd_mean` | See function documentation. | 0.000 |
| `cdd_mean` | See function documentation. | 0.317 |
| `hdd_met_office` | See function documentation. | 0.000 |
| `cdd_met_office` | See function documentation. | 0.317 |
| `hdd_single_sine` | See function documentation. | 0.122 |
| `cdd_single_sine` | See function documentation. | 0.317 |
| `hdd_double_sine` | See function documentation. | 0.095 |
| `cdd_double_sine` | See function documentation. | 0.104 |
| `hdd_hourly` | See function documentation. | 2.139 |
| `cdd_hourly` | See function documentation. | 0.856 |
| `degree_day_sum` | See function documentation. | 0.205 |
| `hdd_monthly_erbs` | See function documentation. | 0.384 |
| `cdd_monthly_erbs` | See function documentation. | 0.388 |
| `balance_point` | See function documentation. | 0.088 |
| `degree_day_energy` | See function documentation. | 0.073 |
| `ua_from_energy` | See function documentation. | 0.180 |
| `sherman_grimsrud_flow` | See function documentation. | 0.307 |
| `enhanced_flow` | See function documentation. | 0.194 |
| `air_changes_per_hour` | See function documentation. | 0.289 |
| `stack_pressure` | See function documentation. | 0.034 |
| `wind_pressure` | See function documentation. | 0.152 |
| `power_law_flow` | See function documentation. | 0.189 |
| `leakage_area` | See function documentation. | 0.235 |
| `superpose_flows` | See function documentation. | 0.391 |
| `power_law_fit` | See function documentation. | 3.389 |
| `rc1_time_constant` | See function documentation. | 0.081 |
| `rc1_steady` | See function documentation. | 0.107 |
| `rc1_step` | See function documentation. | 0.205 |
| `rc1_heat_for_setpoint` | See function documentation. | 0.220 |
| `two_node_steady` | See function documentation. | 0.358 |
| `two_node_time_constants` | See function documentation. | 0.553 |
| `two_node_step` | See function documentation. | 1.988 |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
