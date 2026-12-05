function [value, err] = degree_day_energy(ua, degree_days, efficiency)
% DEGREE_DAY_ENERGY Returns degree-day energy, `24 * ua * degree_days / efficiency`.
% Usage: value = ricemath.energybasic.degree_day_energy(ua, degree_days, efficiency)
% Returns degree-day energy, `24 * ua * degree_days / efficiency`. Use consistent temperature,
% power and energy units; one degree day is 24 degree hours.
% Inputs: ua, degree_days, efficiency; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('degree_day_energy', nargout, ua, degree_days, efficiency);
end
