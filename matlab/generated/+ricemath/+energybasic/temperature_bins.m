function value = temperature_bins(temps, lowest, width, hours)
% TEMPERATURE_BINS Calls core `temperature_bins`; output buffers follow core write semantics; lengths count records..
% Usage: value = ricemath.energybasic.temperature_bins(temps, lowest, width, hours)
% Calls core `temperature_bins`; output buffers follow core write semantics; lengths count
% records.
% Inputs: temps, lowest, width, hours; real arrays, in the consistent units described above.
% Output: buffer as a column; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% temps: real vector.
% lowest: scalar.
% width: scalar.
% hours: real vector.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_energybasic_call('temperature_bins', temps, lowest, width, hours);
end
