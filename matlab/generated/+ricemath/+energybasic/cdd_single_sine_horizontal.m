function [value, err] = cdd_single_sine_horizontal(t_min, t_max, base, upper)
% CDD_SINGLE_SINE_HORIZONTAL Cooling degree days with the temperature capped at `upper` (horizontal cutoff).
% Usage: value = ricemath.energybasic.cdd_single_sine_horizontal(t_min, t_max, base, upper)
% Cooling degree days with the temperature capped at `upper` (horizontal cutoff). One
% temperature unit throughout; the result is in degree days.
% Inputs: t_min, t_max, base, upper; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('cdd_single_sine_horizontal', nargout, t_min, t_max, base, upper);
end
