function value = hdd_double_sine(t_min, t_max, t_min_next, base)
% HDD_DOUBLE_SINE Call the checked C library function..
% Usage: value = ricemath.energybasic.hdd_double_sine(t_min, t_max, t_min_next, base)
% Call the checked C library function.
% Inputs: t_min, t_max, t_min_next, base; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_energybasic_call('hdd_double_sine', t_min, t_max, t_min_next, base);
end
