function [value, err] = air_changes_per_hour(flow, volume)
% AIR_CHANGES_PER_HOUR Returns air changes per hour, `3600 * flow / volume`.
% Usage: value = ricemath.energybasic.air_changes_per_hour(flow, volume)
% Returns air changes per hour, `3600 * flow / volume`. Units must agree with the coefficients;
% flow is volume per second and air changes are per hour.
% Inputs: flow, volume; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('air_changes_per_hour', nargout, flow, volume);
end
