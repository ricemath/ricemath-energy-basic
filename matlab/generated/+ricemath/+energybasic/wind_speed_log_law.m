function [value, err] = wind_speed_log_law(speed_ref, z_ref, z, z0)
% WIND_SPEED_LOG_LAW Returns the core `wind_speed_log_law` result in caller units..
% Usage: value = ricemath.energybasic.wind_speed_log_law(speed_ref, z_ref, z, z0)
% Returns the core `wind_speed_log_law` result in caller units.
% Inputs: speed_ref, z_ref, z, z0; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('wind_speed_log_law', nargout, speed_ref, z_ref, z, z0);
end
