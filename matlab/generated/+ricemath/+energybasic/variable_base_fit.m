function [value, err] = variable_base_fit(t_mean, energy, kind, base_lo, base_hi, steps)
% VARIABLE_BASE_FIT Reads matching temperature and energy slices; writes base, intercept, slope and R squared..
% Usage: value = ricemath.energybasic.variable_base_fit(t_mean, energy, kind, base_lo, base_hi, steps)
% Reads matching temperature and energy slices; writes base, intercept, slope and R squared.
% Inputs: t_mean, energy, kind, base_lo, base_hi, steps; real arrays, in the consistent units described above.
% Output: 4-element column; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% t_mean: real vector.
% energy: real vector.
% kind: integer selector.
% base_lo: scalar.
% base_hi: scalar.
% steps: nonnegative integer.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('variable_base_fit', nargout, t_mean, energy, kind, base_lo, base_hi, steps);
end
