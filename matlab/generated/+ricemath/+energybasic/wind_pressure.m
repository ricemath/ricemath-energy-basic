function [value, err] = wind_pressure(rho, cp, speed)
% WIND_PRESSURE The wind pressure difference `rho cp speed^2 / 2`.
% Usage: value = ricemath.energybasic.wind_pressure(rho, cp, speed)
% The wind pressure difference `rho cp speed^2 / 2`. Use consistent units; stack temperatures
% are absolute.
% Inputs: rho, cp, speed; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('wind_pressure', nargout, rho, cp, speed);
end
