function [value, err] = hdd_monthly_hitchin(t_mean, base, k, days)
% HDD_MONTHLY_HITCHIN See the core `hdd_monthly_hitchin` contract..
% Usage: value = ricemath.energybasic.hdd_monthly_hitchin(t_mean, base, k, days)
% See the core `hdd_monthly_hitchin` contract.
% Inputs: t_mean, base, k, days; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('hdd_monthly_hitchin', nargout, t_mean, base, k, days);
end
