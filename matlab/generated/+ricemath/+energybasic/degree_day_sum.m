function [value, err] = degree_day_sum(days, base, kind, method)
% DEGREE_DAY_SUM Reads n daily pairs `[t_min, t_max]`; writes one degree-day sum selected by kind and method..
% Usage: value = ricemath.energybasic.degree_day_sum(days, base, kind, method)
% Reads n daily pairs `[t_min, t_max]`; writes one degree-day sum selected by kind and method.
% Inputs: days, base, kind, method; real arrays, in the consistent units described above.
% Output: 1-element column; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% days: flat adjacent pairs.
% base: scalar.
% kind: integer selector.
% method: integer selector.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('degree_day_sum', nargout, days, base, kind, method);
end
