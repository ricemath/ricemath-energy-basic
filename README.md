# ricemath-energy-basic

Basic building energy methods in Rust for `f32` and `f64`: degree days of a day (mean method, UK Met
Office method, single and double sine), degree days from hourly temperatures and sums over many
days, the monthly degree days of Erbs, the balance point and the degree-day energy; air infiltration
(Sherman-Grimsrud, the enhanced model, the power law of a leaky envelope, the superposition of stack
and wind flows, the fit of a blower-door test); and small thermal models (1R1C and the two-node
network 2R2C / 3R2C with the exact step). `no_std`, no allocation, no unsafe code, results
bit-identical on every platform (all transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API, the daily degree days (mean and Met Office), the one-node
model 1R1C, the oracle fixtures of every planned function and the gate. The SkyBuild factory writes
the other functions row by row (`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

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

The release row fills this table (function, what it gives, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
