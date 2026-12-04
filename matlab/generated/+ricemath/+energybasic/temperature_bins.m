function [value, err] = temperature_bins(temps, lowest, width, out)
% TEMPERATURE_BINS Calls core `temperature_bins`; output buffers follow core write semantics; lengths count records..
% Usage: value = ricemath.energybasic.temperature_bins(temps, lowest, width, out)
% Calls core `temperature_bins`; output buffers follow core write semantics; lengths count
% records.
% Inputs: temps, lowest, width, out; real arrays, in the consistent units described above.
% Output: buffer as a column; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% temps: real vector.
% lowest: scalar.
% width: scalar.
% out: real vector.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('temperature_bins', nargout, temps, lowest, width, out);
end
