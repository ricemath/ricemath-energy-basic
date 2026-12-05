function [value, err] = enhanced_flow(c, n, dt, wind, c_stack, c_wind, shelter)
% ENHANCED_FLOW Returns the enhanced flow, `sqrt(qs² + qw²)`, where `qs = c * c_stack * |dt|^n` and `qw = c * c_wind * (shelter * wind)^(2n)`.
% Usage: value = ricemath.energybasic.enhanced_flow(c, n, dt, wind, c_stack, c_wind, shelter)
% Returns the enhanced flow, `sqrt(qs² + qw²)`, where `qs = c * c_stack * |dt|^n` and `qw = c *
% c_wind * (shelter * wind)^(2n)`. Units must agree with the coefficients; flow is volume per
% second and air changes are per hour.
% Inputs: c, n, dt, wind, c_stack, c_wind, shelter; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('enhanced_flow', nargout, c, n, dt, wind, c_stack, c_wind, shelter);
end
