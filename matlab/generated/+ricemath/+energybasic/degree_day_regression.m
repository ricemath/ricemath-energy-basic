function [value, err] = degree_day_regression(t_mean, energy, base, kind)
% DEGREE_DAY_REGRESSION Reads matching temperature and energy slices; writes intercept, slope and R squared..
% Usage: value = ricemath.energybasic.degree_day_regression(t_mean, energy, base, kind)
% Reads matching temperature and energy slices; writes intercept, slope and R squared.
% Inputs: t_mean, energy, base, kind; real arrays, in the consistent units described above.
% Output: 3-element column; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% t_mean: real vector.
% energy: real vector.
% base: scalar.
% kind: integer selector.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('degree_day_regression', nargout, t_mean, energy, base, kind);
end
