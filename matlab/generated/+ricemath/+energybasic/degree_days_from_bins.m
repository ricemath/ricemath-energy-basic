function [value, err] = degree_days_from_bins(bin_temps, hours, base, kind)
% DEGREE_DAYS_FROM_BINS Returns the core `degree_days_from_bins` result; lengths count records..
% Usage: value = ricemath.energybasic.degree_days_from_bins(bin_temps, hours, base, kind)
% Returns the core `degree_days_from_bins` result; lengths count records.
% Inputs: bin_temps, hours, base, kind; real arrays, in the consistent units described above.
% Output: 1-element column; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% bin_temps: real vector.
% hours: real vector.
% base: scalar.
% kind: integer selector.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('degree_days_from_bins', nargout, bin_temps, hours, base, kind);
end
