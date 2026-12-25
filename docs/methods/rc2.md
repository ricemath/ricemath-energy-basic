# Methods: rc2

Model `dx/dt = A x + b` for `x = [Ta, Tm]` (air, mass):
`c_air dTa/dt = g_ao (t_out - Ta) + g_am (Tm - Ta) + q_air`, `c_mass dTm/dt = g_am (Ta - Tm) + g_mo (t_out - Tm) + q_mass`.
`A` has `a11 = -(g_ao + g_am) / c_air`, `a12 = g_am / c_air`, `a21 = g_am / c_mass`, `a22 = -(g_am + g_mo) / c_mass`.
`det = g_ao g_am + g_ao g_mo + g_am g_mo`; `det <= 0` is `NoValue`.

## two_node_steady

Derivation. Set `dx/dt = 0` and write `x = t_out + u`. Then `K u = q` with `K = [[g_ao + g_am, -g_am], [-g_am, g_am + g_mo]]`,
whose determinant is `det`. Cramer's rule gives `u_air = ((g_am + g_mo) q_air + g_am q_mass) / det` and
`u_mass = (g_am q_air + (g_ao + g_am) q_mass) / det`.

## two_node_time_constants

Derivation. The modes of `dx/dt = A x` decay as `exp(lambda t)` for the eigenvalues of `A`. With `d = a11 - a22` and
`s = sqrt(d^2 + 4 a12 a21)`, `lambda_fast = (a11 + a22 - s) / 2` and `lambda_slow = det / (c_air c_mass) / lambda_fast`
(the product of the eigenvalues is the determinant of `A`). The time constants are `[-1 / lambda_slow, -1 / lambda_fast]`;
the code forms the long one as `-lambda_fast * (c_air c_mass / det)`, equal by the same product rule.

## two_node_step

Derivation. With `y = x - x_ss` the equation is `dy/dt = A y`, so `y(dt) = exp(A dt) y0`. For a 2 by 2 matrix with
eigenvalues `l1` (slow) and `l2` (fast), Sylvester's formula gives
`exp(A dt) = exp(l1 dt) I + (exp(l1 dt) - exp(l2 dt)) / ((l1 - l2) dt) * (A dt - l1 dt I)`, and `l1 - l2 = s`.
The code puts `mu1 = l1 dt`, `mu2 = l2 dt`, `delta = s dt`, `e1 = exp_m1(mu1)`, `dd = (exp(mu1) - exp(mu2)) / delta`
(`exp(mu2)` when `delta = 0`; `exp(mu2) * exp_m1(delta) / delta` when `delta < 1`, the same value without cancellation),
`z = dt * A y0`, and returns `state + e1 y0 + dd (z - mu1 y0)`. Range: parameters and `dt >= 0`, finite state and inputs.

## two_node_simulate

Code: check all inputs and lengths, run the whole series once to catch an error before writing, then run it again and
write the `[air, mass]` state after each step into `out`. Each step is the `two_node_step` equation with that step's
`t_out`, `q_air` and `q_mass`.
