function [value, err] = cdd_single_triangle(t_min, t_max, base)
% CDD_SINGLE_TRIANGLE See the core `cdd_single_triangle` contract..
% Usage: value = ricemath.energybasic.cdd_single_triangle(t_min, t_max, base)
% See the core `cdd_single_triangle` contract.
% Inputs: t_min, t_max, base; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('cdd_single_triangle', nargout, t_min, t_max, base);
end
