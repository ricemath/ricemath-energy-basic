function [value, err] = wind_speed_power_law(speed_ref, z_ref, z, alpha)
% WIND_SPEED_POWER_LAW Returns the core `wind_speed_power_law` result in caller units..
% Usage: value = ricemath.energybasic.wind_speed_power_law(speed_ref, z_ref, z, alpha)
% Returns the core `wind_speed_power_law` result in caller units.
% Inputs: speed_ref, z_ref, z, alpha; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('wind_speed_power_law', nargout, speed_ref, z_ref, z, alpha);
end
