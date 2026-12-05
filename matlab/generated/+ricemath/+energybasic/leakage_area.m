function [value, err] = leakage_area(c, n, dp_ref, rho, cd)
% LEAKAGE_AREA The leakage area `c dp_ref^n sqrt(rho / (2 dp_ref)) / cd` at a reference pressure.
% Usage: value = ricemath.energybasic.leakage_area(c, n, dp_ref, rho, cd)
% The leakage area `c dp_ref^n sqrt(rho / (2 dp_ref)) / cd` at a reference pressure. Use
% consistent units; stack temperatures are absolute.
% Inputs: c, n, dp_ref, rho, cd; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('leakage_area', nargout, c, n, dp_ref, rho, cd);
end
