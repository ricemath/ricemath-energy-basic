function [value, err] = heating_energy_from_degree_days(degree_days_year, ua, efficiency)
% HEATING_ENERGY_FROM_DEGREE_DAYS Heat and energy of a year from its degree days; writes one record.
% Usage: value = ricemath.energybasic.heating_energy_from_degree_days(degree_days_year, ua, efficiency)
% Heat and energy of a year from its degree days; writes one record.
% Inputs: degree_days_year, ua, efficiency; real arrays, in the consistent units described above.
% Output: 2-element column in this order:
% heat_kwh, energy_kwh.
% Precision: single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% degree_days_year: scalar.
% ua: scalar.
% efficiency: scalar.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('heating_energy_from_degree_days', nargout, degree_days_year, ua, efficiency);
end
