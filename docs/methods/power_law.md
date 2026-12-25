# Methods: power_law

Units are the caller's (for example SI). `height` is from the neutral pressure plane. `t_in`, `t_out` are absolute.

## stack_pressure

Derivation. At equal static pressure the ideal gas law gives `rho_in = rho_out * t_out / t_in`. The hydrostatic
pressure difference across a wall at `height` is `(rho_out - rho_in) g height = rho_out g height (t_in - t_out) / t_in`.
The code computes `rho_out * g * height * ((t_in - t_out) / t_in)`. Range: `rho_out`, `g`, `t_in`, `t_out` positive,
`height` finite.

## wind_pressure

Definition of the dynamic pressure with a pressure coefficient `cp`: `0.5 * rho * cp * speed^2`.
Range: `rho > 0`, `cp` finite, `speed >= 0`.

## wind_speed_power_law

Definition of the power-law profile: `speed = speed_ref * (z / z_ref)^alpha`; `alpha` is a caller input.

## wind_speed_log_law

Definition of the logarithmic profile: `speed = speed_ref * ln(z / z0) / ln(z_ref / z0)`, with `z0` below both heights.

## wind_speed_site

Derivation. Apply the power law from the met height to the top of the met boundary layer, then from the top of the site
boundary layer to the site height: `speed_met * (delta_met / z_met)^alpha_met * (z / delta)^alpha`.

## wind_pressure_at_height

The code calls `wind_speed_power_law` to get the speed at `z`, then forms `0.5 * rho * cp * speed^2` as in `wind_pressure`.

## power_law_flow

Definition of the power-law flow: `0` for `dp = 0`, else `c * |dp|^n` with the sign of `dp`.

## leakage_area

Derivation. The orifice equation is `Q = Cd A sqrt(2 dp / rho)`. Put `Q = c dp_ref^n` at the reference pressure and
solve for `A`: `A = c * dp_ref^n * sqrt(rho / (2 dp_ref)) / Cd`. The code computes exactly this.

## superpose_flows

Code: `inv = 1 / n`, `inner = q_stack^inv + q_wind^inv + b * (q_stack q_wind)^(inv / 2)`, result `inner^n`; `inner < 0`
is `NoValue`. The formula is published in Walker and Wilson (1998); the work was not read, so this function is an open gap.

## neutral_level

Derivation. The neutral level `h` is where the sum of the flows through all openings is zero (mass balance of the
air). The pressure at an opening at height `z` is `stack_pressure(z - h)`, which falls as `h` rises. So the net flow
falls as `h` rises when `t_in > t_out` (and rises when `t_in < t_out`). The code runs a bisection on `[lo, hi]` (the
lowest and highest opening): `mid = lo/2 + hi/2`; if the sign of the sum equals the sign of `t_in - t_out` it sets
`lo = mid`, else `hi = mid`. It stops when `hi - lo <= 4 eps (|lo| + |hi|)` or after 200 steps and returns the middle.
`NoValue` when `t_in = t_out`, all openings are at one height or no opening has `c > 0`.

## stack_flows

The code finds `h` with `neutral_level`, writes the flow of each opening (`power_law_flow` of the stack pressure at
`z - h`) into `out`, and returns the sum of the magnitudes of the negative (inflow) values. `out` must hold every opening.
