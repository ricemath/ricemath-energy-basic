function [value, err] = wind_pressure_at_height(rho, cp, speed_ref, z_ref, z, alpha)
% WIND_PRESSURE_AT_HEIGHT See the core `wind_pressure_at_height` contract..
% Usage: value = ricemath.energybasic.wind_pressure_at_height(rho, cp, speed_ref, z_ref, z, alpha)
% See the core `wind_pressure_at_height` contract.
% Inputs: rho, cp, speed_ref, z_ref, z, alpha; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('wind_pressure_at_height', nargout, rho, cp, speed_ref, z_ref, z, alpha);
end
