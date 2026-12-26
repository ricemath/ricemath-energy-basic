# Methods: rc1

Model: `c dT/dt = (t_out - T) / r + q`. Units are the caller's.

## rc1_time_constant

Definition: `tau = r * c`.

## rc1_steady

Derivation. Set `dT/dt = 0`: `(t_out - T) / r + q = 0`, so `T = t_out + r q`.

## rc1_step

Derivation. With `tau = r c` and `t_ss = t_out + r q` the equation is `dT/dt = (t_ss - T) / tau`. For inputs that are
constant over the step the solution is `T(dt) = t_ss + (T0 - t_ss) exp(-dt / tau)`, written
`t1 = t0 + (t_ss - t0) * e` with `e = -exp_m1(-(dt / tau)) = 1 - exp(-dt / tau)`. `exp_m1` avoids cancellation for a small step.
Range: `r`, `c > 0`, `dt >= 0`, others finite.

## rc1_heat_for_setpoint

Derivation. Solve the step equation for the heat: `t_set = t0 + (t_ss - t0) e` gives `t_ss = t0 + (t_set - t0) / e` and
`q = (t_ss - t_out) / r`. Needs `dt > 0`.

## rc1_simulate

Code: check the inputs and the slice lengths; compute `e` once; for each step `steady = t_out_i + r q_i`,
`out_i = start + (steady - start) * e`, and the next `start` is `out_i`. This repeats the `rc1_step` equation.

## rc1_heat_for_setpoints

Code: for each step `steady = start + (set_i - start) / e`, `out_i = (steady - t_out_i) / r`, and the next `start` is
the setpoint `set_i`. This repeats the `rc1_heat_for_setpoint` equation.
