function [value, err] = rc1_heat_for_setpoint(r, c, dt, t0, t_out, t_set)
% RC1_HEAT_FOR_SETPOINT The constant heat input over one time step `dt` that takes the node from `t0` to `t_set` at the end of the step.
% Usage: value = ricemath.energybasic.rc1_heat_for_setpoint(r, c, dt, t0, t_out, t_set)
% The constant heat input over one time step `dt` that takes the node from `t0` to `t_set` at
% the end of the step. Use consistent energy, temperature and time units.
% Inputs: r, c, dt, t0, t_out, t_set; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('rc1_heat_for_setpoint', nargout, r, c, dt, t0, t_out, t_set);
end
