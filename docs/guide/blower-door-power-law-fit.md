# Fit a blower-door power law

Fit blower-door air leakage measurements to `q = c Δpⁿ` with log-log least squares: pressure in Pa and flow in m³/s give `c` in m³/s/Paⁿ and a dimensionless exponent `n`. ASTM E779 and ISO 9972 are cited for fan pressurization test context; this fit does not establish standards compliance.

## Compute a flow coefficient and exponent from test points

Run this body in a function returning `Result<(), Error>`. These synthetic points demonstrate the regression and prediction, not a field test.

```rust
use ricemath_energy_basic::{Error, power_law_fit, power_law_flow};
let pressures = [4.0_f64, 16.0, 64.0]; // Pa, positive magnitudes
let flows = [0.02, 0.04, 0.08]; // m³/s
let fit = power_law_fit(&pressures, &flows)?;
let predicted = power_law_flow(fit.c, fit.n, 25.0)?; // m³/s at 25 Pa
println!(
    "c {}, n {}, log-space R² {}, predicted {predicted} m³/s",
    fit.c, fit.n, fit.r_squared
);
assert!(fit.c > 0.0 && fit.n > 0.0 && fit.n <= 1.0);
assert!(predicted > flows[1] && predicted < flows[2]);
assert!(matches!(
    power_law_fit(&[4.0, 4.0], &[0.02, 0.03]),
    Err(Error::NoValue { .. })
));
Ok::<(), Error>(())
```

## Inputs and units

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `dp` | Pressure, e.g. Pa | At least two finite, positive values | `InvalidInput` named `dp` |
| `q` | Flow, e.g. m³/s | Same length as dp; all finite and positive | `InvalidInput` named `q` |

The matching elements must describe the same measurement. `PowerLawFit` returns `c`, `n`, and `r_squared`. The last two are dimensionless; the units of `c` depend on your pressure and flow units and the fitted exponent.

## Errors and how to handle them

Use `?` or correct the slice named by `Error::InvalidInput { name, reason }`. Equal pressure values give no log-pressure spread and return `Error::NoValue { reason }`; nonfinite regression results also return `NoValue`. Include a fallback arm when matching the non-exhaustive error enum.

## Accuracy in the validation fixtures

| Function | f64 worst | f32 worst |
|---|---|---|
| `power_law_fit` | 3.389 | 1.625 |

The [report](../validation-report.json) measures error divided by epsilon times the fixture scale; [PLAN C8](../../PLAN.md#design-points) defines it. These are fixture results, not a universal relative-error bound or a measurement uncertainty estimate. The [spec](../../spec/fit.yaml) records method citations as `read: none`. Route X compares with numpy log-space regression; Rust properties check exact power laws and flow scaling.

## Pitfalls with regression and f32 limits

Pass positive pressure and flow magnitudes; zero and signed values cannot enter this logarithmic fit. `r_squared` describes log-space residuals, not flow-space residuals. Constant flows return `r_squared = 1` by convention. The regression does not constrain `n`; check `0 < n <= 1` before passing it to flow functions. Closely spaced pressures can lose their spread when rounded to `f32`; use `f64` when needed. Finite inputs can still produce a nonfinite result.

## Related functions and guides

Use the fitted coefficients for [pressure-driven leakage](air-leakage-from-stack-and-wind-pressure.md) or, with compatible caller-supplied coefficients, [enhanced infiltration](infiltration-and-air-changes-per-hour.md). See [all guides](index.md).
