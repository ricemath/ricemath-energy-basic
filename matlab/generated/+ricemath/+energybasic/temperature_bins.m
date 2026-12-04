function [value, err] = temperature_bins(temps, lowest, width, hours)
% TEMPERATURE_BINS See the core `temperature_bins` contract; mutable slices may be partially written on arithmetic error..
% Usage: value = ricemath.energybasic.temperature_bins(temps, lowest, width, hours)
% See the core `temperature_bins` contract; mutable slices may be partially written on
% arithmetic error.
% Inputs: temps, lowest, width, hours; real arrays, in the consistent units described above.
% Output: buffer as a column; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% temps: real vector.
% lowest: scalar.
% width: scalar.
% hours: real vector.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('temperature_bins', nargout, temps, lowest, width, hours);
end
