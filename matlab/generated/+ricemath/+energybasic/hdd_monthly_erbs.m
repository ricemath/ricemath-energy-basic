function [value, err] = hdd_monthly_erbs(t_mean, sigma, base, days)
% HDD_MONTHLY_ERBS The monthly heating degree days of Erbs, `sigma * N^(3/2) * (h / 2 + ln(exp(-a h) + exp(a h)) / (2 a))` with `a = 1.698`, `N = days` and `h = (base - t_mean) / (sigma * sqrt(days))`.
% Usage: value = ricemath.energybasic.hdd_monthly_erbs(t_mean, sigma, base, days)
% The monthly heating degree days of Erbs, `sigma * N^(3/2) * (h / 2 + ln(exp(-a h) + exp(a h))
% / (2 a))` with `a = 1.698`, `N = days` and `h = (base - t_mean) / (sigma * sqrt(days))`. One
% temperature unit throughout; the result is in degree days for the month.
% Inputs: t_mean, sigma, base, days; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('hdd_monthly_erbs', nargout, t_mean, sigma, base, days);
end
