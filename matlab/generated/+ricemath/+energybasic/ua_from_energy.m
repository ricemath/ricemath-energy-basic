function value = ua_from_energy(energy, degree_days, efficiency)
% UA_FROM_ENERGY Call the checked C library function..
% Usage: value = ricemath.energybasic.ua_from_energy(energy, degree_days, efficiency)
% Call the checked C library function.
% Inputs: energy, degree_days, efficiency; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_energybasic_call('ua_from_energy', energy, degree_days, efficiency);
end
