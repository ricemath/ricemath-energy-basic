function [value, err] = hdd_met_office(t_min, t_max, base)
% HDD_MET_OFFICE The heating degree days of one day by the four-case method of the UK Met Office.
% Usage: value = ricemath.energybasic.hdd_met_office(t_min, t_max, base)
% The heating degree days of one day by the four-case method of the UK Met Office. One
% temperature unit throughout; the result is in degree days.
% Inputs: t_min, t_max, base; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('hdd_met_office', nargout, t_min, t_max, base);
end
