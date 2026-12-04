function [value, err] = rc1_step(r, c, dt, t0, t_out, q)
% RC1_STEP The node temperature after one time step `dt` from `t0`, with `t_out` and `q` constant over the step: `t_ss + (t0 - t_ss) exp(-dt / (r c))`.
% Usage: value = ricemath.energybasic.rc1_step(r, c, dt, t0, t_out, q)
% The node temperature after one time step `dt` from `t0`, with `t_out` and `q` constant over
% the step: `t_ss + (t0 - t_ss) exp(-dt / (r c))`. Use consistent energy, temperature and time
% units.
% Inputs: r, c, dt, t0, t_out, q; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('rc1_step', nargout, r, c, dt, t0, t_out, q);
end
