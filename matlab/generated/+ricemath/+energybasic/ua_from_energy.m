function [value, err] = ua_from_energy(energy, degree_days, efficiency)
% UA_FROM_ENERGY Returns the heat loss coefficient, `energy * efficiency / (24 * degree_days)`.
% Usage: value = ricemath.energybasic.ua_from_energy(energy, degree_days, efficiency)
% Returns the heat loss coefficient, `energy * efficiency / (24 * degree_days)`. Use consistent
% temperature, power and energy units; one degree day is 24 degree hours.
% Inputs: energy, degree_days, efficiency; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('ua_from_energy', nargout, energy, degree_days, efficiency);
end
