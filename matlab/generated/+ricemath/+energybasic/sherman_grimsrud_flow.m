function [value, err] = sherman_grimsrud_flow(ela, dt, wind, c_stack, c_wind)
% SHERMAN_GRIMSRUD_FLOW Returns the Sherman-Grimsrud flow, `ela * sqrt(c_stack * |dt| + c_wind * wind²)`.
% Usage: value = ricemath.energybasic.sherman_grimsrud_flow(ela, dt, wind, c_stack, c_wind)
% Returns the Sherman-Grimsrud flow, `ela * sqrt(c_stack * |dt| + c_wind * wind²)`. Units must
% agree with the coefficients; flow is volume per second and air changes are per hour.
% Inputs: ela, dt, wind, c_stack, c_wind; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('sherman_grimsrud_flow', nargout, ela, dt, wind, c_stack, c_wind);
end
