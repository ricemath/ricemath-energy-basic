function value = degree_day_energy(ua, degree_days, efficiency)
% DEGREE_DAY_ENERGY Call the checked C library function..
% Usage: value = ricemath.energybasic.degree_day_energy(ua, degree_days, efficiency)
% Call the checked C library function.
% Inputs: ua, degree_days, efficiency; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_energybasic_call('degree_day_energy', ua, degree_days, efficiency);
end
