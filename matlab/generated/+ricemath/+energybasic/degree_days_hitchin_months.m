function [value, err] = degree_days_hitchin_months(months, base, k, kind)
% DEGREE_DAYS_HITCHIN_MONTHS Reads n pairs [mean temperature, days]; writes their Hitchin degree-day sum..
% Usage: value = ricemath.energybasic.degree_days_hitchin_months(months, base, k, kind)
% Reads n pairs [mean temperature, days]; writes their Hitchin degree-day sum.
% Inputs: months, base, k, kind; real arrays, in the consistent units described above.
% Output: 1-element column; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% months: flat adjacent pairs.
% base: scalar.
% k: scalar.
% kind: integer selector.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('degree_days_hitchin_months', nargout, months, base, k, kind);
end
