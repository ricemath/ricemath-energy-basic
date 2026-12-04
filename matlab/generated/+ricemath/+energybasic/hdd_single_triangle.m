function [value, err] = hdd_single_triangle(t_min, t_max, base)
% HDD_SINGLE_TRIANGLE See the core `hdd_single_triangle` contract..
% Usage: value = ricemath.energybasic.hdd_single_triangle(t_min, t_max, base)
% See the core `hdd_single_triangle` contract.
% Inputs: t_min, t_max, base; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('hdd_single_triangle', nargout, t_min, t_max, base);
end
