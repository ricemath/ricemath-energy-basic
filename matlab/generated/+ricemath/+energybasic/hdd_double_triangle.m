function [value, err] = hdd_double_triangle(t_min, t_max, t_min_next, base)
% HDD_DOUBLE_TRIANGLE See the core `hdd_double_triangle` contract..
% Usage: value = ricemath.energybasic.hdd_double_triangle(t_min, t_max, t_min_next, base)
% See the core `hdd_double_triangle` contract.
% Inputs: t_min, t_max, t_min_next, base; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('hdd_double_triangle', nargout, t_min, t_max, t_min_next, base);
end
