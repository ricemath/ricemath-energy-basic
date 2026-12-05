function [value, err] = hdd_hourly(temps, base)
% HDD_HOURLY Reads n hourly temperatures in time order; writes one heating degree-day sum..
% Usage: value = ricemath.energybasic.hdd_hourly(temps, base)
% Reads n hourly temperatures in time order; writes one heating degree-day sum.
% Inputs: temps, base; real arrays, in the consistent units described above.
% Output: 1-element column; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% temps: real vector.
% base: scalar.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('hdd_hourly', nargout, temps, base);
end
