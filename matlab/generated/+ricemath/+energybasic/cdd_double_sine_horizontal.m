function [value, err] = cdd_double_sine_horizontal(t_min, t_max, t_min_next, base, upper)
% CDD_DOUBLE_SINE_HORIZONTAL Mean of horizontal cutoffs for `(t_min, t_max)` and `(t_min_next, t_max)`.
% Usage: value = ricemath.energybasic.cdd_double_sine_horizontal(t_min, t_max, t_min_next, base, upper)
% Mean of horizontal cutoffs for `(t_min, t_max)` and `(t_min_next, t_max)`. One temperature
% unit throughout; the result is in degree days.
% Inputs: t_min, t_max, t_min_next, base, upper; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('cdd_double_sine_horizontal', nargout, t_min, t_max, t_min_next, base, upper);
end
