function [value, err] = wind_speed_site(speed_met, z_met, alpha_met, delta_met, z, alpha, delta)
% WIND_SPEED_SITE Returns the core `wind_speed_site` result in caller units..
% Usage: value = ricemath.energybasic.wind_speed_site(speed_met, z_met, alpha_met, delta_met, z, alpha, delta)
% Returns the core `wind_speed_site` result in caller units.
% Inputs: speed_met, z_met, alpha_met, delta_met, z, alpha, delta; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('wind_speed_site', nargout, speed_met, z_met, alpha_met, delta_met, z, alpha, delta);
end
