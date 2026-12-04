function [value, err] = superpose_flows(q_stack, q_wind, n, b)
% SUPERPOSE_FLOWS The superposition `(q_stack^(1/n) + q_wind^(1/n) + b (q_stack q_wind)^(1/(2n)))^n`.
% Usage: value = ricemath.energybasic.superpose_flows(q_stack, q_wind, n, b)
% The superposition `(q_stack^(1/n) + q_wind^(1/n) + b (q_stack q_wind)^(1/(2n)))^n`. Use
% consistent units; stack temperatures are absolute.
% Inputs: q_stack, q_wind, n, b; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('superpose_flows', nargout, q_stack, q_wind, n, b);
end
