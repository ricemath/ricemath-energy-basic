# Methods: rc_network

Model: `c_i dT_i/dt = g_out_i (t_out - T_i) + sum_j g_ij (T_j - T_i) + q_i`. In matrix form with `u = T - t_out`:
`C du/dt = -K u + q`, where `K` has the diagonal `g_out_i + sum_j g_ij` and off-diagonals `-g_ij`. The code checks that
`N > 0`, capacitances positive, conductances at least 0 and `g` symmetric with a zero diagonal.

## rc_network_steady

Derivation. Set `du/dt = 0`: `K u = q`. The code checks that every node has a path to the outside (else `NoValue`)
and solves the system by Gaussian elimination without pivoting (valid because `K` is symmetric positive definite
when every node reaches the outside), then returns `t_out + u`.

## rc_network_time_constants

Derivation. With `u = C^(-1/2) z` the equation becomes `dz/dt = -S z + C^(-1/2) q` with `S = C^(-1/2) K C^(-1/2)`,
symmetric. The modes decay as `exp(-lambda t)` for the eigenvalues `lambda` of `S`, so the time constants are `1 / lambda`.
The code finds the eigenvalues by cyclic Jacobi rotations (at most 60 sweeps, stopping when no off-diagonal element
exceeds `eps` times the geometric mean of its diagonal elements) and sorts the time constants from the largest down.
A value that is not positive is `NoValue`.

## rc_network_step_exact

Derivation. In the eigenbasis of `S` each mode `z_k` obeys `dz/dt = -lambda z + s` with constant `s`, whose solution is
`z(dt) = exp(-lambda dt) z0 + (1 - exp(-lambda dt)) / lambda * s`. The code computes the start and source of each mode
from the eigenvectors, uses `-exp_m1(-x) / x` for the gain (1 for `lambda = 0`), sums the modes and returns
`t_out + C^(-1/2) * sum`.

## rc_network_step_cn

Derivation. The trapezoid rule for `C du/dt = -K u + q` over `dt` gives `(C + dt K / 2) du = dt (q - K u0)`, with
`u0 = T0 - t_out`, for the change `du` over the step. The code builds this matrix and right side, solves it by Gaussian
elimination and adds `du` to the state.
