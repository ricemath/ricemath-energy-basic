function [value, err] = iso13790_gain_split(phi_int, phi_sol, air_fraction, a_m, a_t, h_w, h_surface)
% ISO13790_GAIN_SPLIT Splits internal and solar gains into the air, surface and mass shares..
% Usage: value = ricemath.energybasic.iso13790_gain_split(phi_int, phi_sol, air_fraction, a_m, a_t, h_w, h_surface)
% Splits internal and solar gains into the air, surface and mass shares.
% Inputs: phi_int, phi_sol, air_fraction, a_m, a_t, h_w, h_surface; real arrays, in the consistent units described above.
% Output: 3-element column; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% phi_int: scalar.
% phi_sol: scalar.
% air_fraction: scalar.
% a_m: scalar.
% a_t: scalar.
% h_w: scalar.
% h_surface: scalar.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('iso13790_gain_split', nargout, phi_int, phi_sol, air_fraction, a_m, a_t, h_w, h_surface);
end
