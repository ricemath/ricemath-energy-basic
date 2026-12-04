function [value, err] = rc1_heat_for_setpoints(r, c, dt, t0, t_out, t_set)
% RC1_HEAT_FOR_SETPOINTS See the core `rc1_heat_for_setpoints` contract; mutable slices may be partially written on arithmetic error..
% Usage: value = ricemath.energybasic.rc1_heat_for_setpoints(r, c, dt, t0, t_out, t_set)
% See the core `rc1_heat_for_setpoints` contract; mutable slices may be partially written on
% arithmetic error.
% Inputs: r, c, dt, t0, t_out, t_set; real arrays, in the consistent units described above.
% Output: buffer as a column; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% r: scalar.
% c: scalar.
% dt: scalar.
% t0: scalar.
% t_out: real vector.
% t_set: real vector.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('rc1_heat_for_setpoints', nargout, r, c, dt, t0, t_out, t_set);
end
