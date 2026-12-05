function [value, err] = rc1_time_constant(r, c)
% RC1_TIME_CONSTANT The time constant `r c` of the node.
% Usage: value = ricemath.energybasic.rc1_time_constant(r, c)
% The time constant `r c` of the node. Use consistent energy, temperature and time units.
% Inputs: r, c; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('rc1_time_constant', nargout, r, c);
end
