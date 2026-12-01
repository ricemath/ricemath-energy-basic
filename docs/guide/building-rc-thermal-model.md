# Step a building RC thermal model

Compute building temperature (°C or K) with the exact constant-input step of a 1R1C model or a two-node 2R2C / 3R2C thermal network, plus steady temperatures, time constants (s), and 1R1C setpoint heat (W).

## Compute a temperature step and heat for a setpoint

Run this body in a function returning `Result<(), Error>`. SI inputs use K/W, J/K, W and s; temperatures consistently use °C.

```rust
use ricemath_energy_basic::{
    Error, TwoNode, rc1_heat_for_setpoint, rc1_steady, rc1_step, rc1_time_constant,
    two_node_steady, two_node_step, two_node_time_constants,
};
let (r, c, dt, initial, outside, target) = (0.01_f64, 1.0e6, 3600.0, 20.0, 5.0, 21.0);
let tau = rc1_time_constant(r, c)?;
let heat = rc1_heat_for_setpoint(r, c, dt, initial, outside, target)?;
let temperature = rc1_step(r, c, dt, initial, outside, heat)?;
let steady = rc1_steady(r, outside, heat)?;
let net = TwoNode {
    c_air: c, c_mass: 1.0e7, g_air_out: 1.0 / r, g_air_mass: 50.0, g_mass_out: 0.0,
};
let times = two_node_time_constants(&net)?;
let equilibrium = two_node_steady(&net, outside, heat, 0.0)?;
let state = two_node_step(&net, dt, [initial, initial], outside, heat, 0.0)?;
println!("1R1C tau {tau} s, T {temperature} °C, steady {steady} °C, heat {heat} W");
println!("2R2C times {times:?} s, steady {equilibrium:?} °C, step {state:?} °C");
assert!((temperature - target).abs() <= 8.0 * f64::EPSILON * target.abs());
assert_eq!(rc1_step(r, c, 0.0, initial, outside, heat)?.to_bits(), initial.to_bits());
Ok::<(), Error>(())
```

## Inputs and units

All numeric inputs must be finite. Use one consistent energy, temperature and time system.

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `r` | K/W | > 0 | `InvalidInput` |
| `c`, `c_air`, `c_mass` | J/K | > 0 | `InvalidInput` |
| `g_air_out`, `g_air_mass`, `g_mass_out` | W/K | >= 0 | `InvalidInput` |
| `dt` | s | >= 0; > 0 for setpoint heat | `InvalidInput` |
| `t0`, `state`, `t_out`, `t_set` | °C or K consistently | Any finite temperature | `InvalidInput` |
| `q`, `q_air`, `q_mass` | W | Either sign; negative removes heat | `InvalidInput` |

Two-node states and steady outputs are `[air, mass]`; time constants are `[long, short]`. Set `g_mass_out = 0` for the outside–air–mass 2R2C network, or use all three conductances for 3R2C.

## Errors and how to handle them

Propagate errors with `?`, or correct the first argument named by `Error::InvalidInput { name, reason }`. `Error::NoValue { reason }` reports a nonfinite result or a two-node network with a node that has no path to the outside. Include a fallback arm when matching the non-exhaustive error enum.

## Accuracy in the validation fixtures

| Function | f64 worst | f32 worst |
|---|---|---|
| `rc1_time_constant` | 0.000 | 0.081 |
| `rc1_steady` | 0.107 | 0.063 |
| `rc1_step` | 0.151 | 0.205 |
| `rc1_heat_for_setpoint` | 0.220 | 0.201 |
| `two_node_steady` | 0.358 | 0.169 |
| `two_node_time_constants` | 0.273 | 0.553 |
| `two_node_step` | 1.988 | 1.936 |

The [report](../validation-report.json) measures error divided by epsilon times the fixture scale; [PLAN C8](../../PLAN.md#design-points) defines it. These are fixture results, not a universal relative-error bound or validation against measured buildings. The [1R1C spec](../../spec/rc1.yaml) and [two-node spec](../../spec/rc2.yaml) describe independent ODE and matrix validation routes.

## Pitfalls with time steps and f32 limits

Keep outside temperature and heat inputs constant during each step; split the calculation when they change. Use conductance, the inverse of resistance, in `TwoNode`. The setpoint solver allows negative heat for cooling. A zero-duration step returns the initial state for a valid connected network; setpoint heat requires positive duration. Extreme capacities, conductances or short setpoint steps can produce nonfinite results, especially with `f32`. The crate does not implement the ISO 13790 / ISO 52016 5R1C model.

## Related functions and guides

Use [balance temperature and degree-day energy](balance-temperature-and-degree-day-energy.md) for an energy estimate from accumulated degree days. See [all guides](index.md).
