function [value, err] = hdd_double_sine(t_min, t_max, t_min_next, base)
% HDD_DOUBLE_SINE Heating degree days by `0.5 * single(t_min, t_max) + 0.5 * single(t_min_next, t_max)`.
% Usage: value = ricemath.energybasic.hdd_double_sine(t_min, t_max, t_min_next, base)
% Heating degree days by `0.5 * single(t_min, t_max) + 0.5 * single(t_min_next, t_max)`. One
% temperature unit throughout; the result is in degree days.
% Inputs: t_min, t_max, t_min_next, base; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('hdd_double_sine', nargout, t_min, t_max, t_min_next, base);
end
