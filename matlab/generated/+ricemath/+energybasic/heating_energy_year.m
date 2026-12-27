function [value, err] = heating_energy_year(mean_temperatures, daily_sigmas, leap_year, t_set, gains, ua, efficiency)
% HEATING_ENERGY_YEAR Heating energy of a building for a year from 12 monthly means and 12 sigmas; writes one record.
% Usage: value = ricemath.energybasic.heating_energy_year(mean_temperatures, daily_sigmas, leap_year, t_set, gains, ua, efficiency)
% Heating energy of a building for a year from 12 monthly means and 12 sigmas; writes one
% record.
% Inputs: mean_temperatures, daily_sigmas, leap_year, t_set, gains, ua, efficiency; real arrays, in the consistent units described above.
% Output: 29-element column in this order:
% base_temperature, degree_days[0], degree_days[1], degree_days[2], degree_days[3],
% degree_days[4], degree_days[5], degree_days[6], degree_days[7], degree_days[8],
% degree_days[9], degree_days[10], degree_days[11], degree_days_year, energy_kwh_months[0],
% energy_kwh_months[1], energy_kwh_months[2], energy_kwh_months[3], energy_kwh_months[4],
% energy_kwh_months[5], energy_kwh_months[6], energy_kwh_months[7], energy_kwh_months[8],
% energy_kwh_months[9], energy_kwh_months[10], energy_kwh_months[11], energy_kwh_year,
% heat_kwh_year, mean_power_w.
% Precision: single if any input is single, otherwise double.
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
