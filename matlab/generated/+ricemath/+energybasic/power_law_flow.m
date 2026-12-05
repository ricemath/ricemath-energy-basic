function [value, err] = power_law_flow(c, n, dp)
% POWER_LAW_FLOW The power-law flow `sign(dp) c |dp|^n`.
% Usage: value = ricemath.energybasic.power_law_flow(c, n, dp)
% The power-law flow `sign(dp) c |dp|^n`. Use consistent units; stack temperatures are absolute.
% Inputs: c, n, dp; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('power_law_flow', nargout, c, n, dp);
end
