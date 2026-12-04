function [value, err] = cdd_single_sine(t_min, t_max, base)
% CDD_SINGLE_SINE Cooling degree days: the period mean of `max(mean + amp sin(theta) - base, 0)`.
% Usage: value = ricemath.energybasic.cdd_single_sine(t_min, t_max, base)
% Cooling degree days: the period mean of `max(mean + amp sin(theta) - base, 0)`. One
% temperature unit throughout; the result is in degree days.
% Inputs: t_min, t_max, base; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('cdd_single_sine', nargout, t_min, t_max, base);
end
