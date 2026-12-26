function [value, err] = heating_energy_year(mean_temperatures, daily_sigmas, leap_year, t_set, gains, ua, efficiency)
% HEATING_ENERGY_YEAR Heating energy of a building for a year from 12 monthly means and 12 sigmas; writes one record.
% Usage: value = ricemath.energybasic.heating_energy_year(mean_temperatures, daily_sigmas, leap_year, t_set, gains, ua, efficiency)
% Heating energy of a building for a year from 12 monthly means and 12 sigmas; writes one
% record.
% Inputs: mean_temperatures, daily_sigmas, leap_year, t_set, gains, ua, efficiency; real arrays, in the consistent units described above.
% Output: 1-element column; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% mean_temperatures: real vector.
% daily_sigmas: real vector.
% leap_year: integer selector.
% t_set: scalar.
% gains: scalar.
% ua: scalar.
% efficiency: scalar.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('heating_energy_year', nargout, mean_temperatures, daily_sigmas, leap_year, t_set, gains, ua, efficiency);
end
