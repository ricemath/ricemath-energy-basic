function value = cdd_monthly_erbs(t_mean, sigma, base, days)
% CDD_MONTHLY_ERBS Call the checked C library function..
% Usage: value = ricemath.energybasic.cdd_monthly_erbs(t_mean, sigma, base, days)
% Call the checked C library function.
% Inputs: t_mean, sigma, base, days; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_energybasic_call('cdd_monthly_erbs', t_mean, sigma, base, days);
end
