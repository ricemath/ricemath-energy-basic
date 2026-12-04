function [value, err] = ach_from_decay_series(times, conc, c_out)
% ACH_FROM_DECAY_SERIES Reads matching time and concentration slices; writes the decay rate per time unit..
% Usage: value = ricemath.energybasic.ach_from_decay_series(times, conc, c_out)
% Reads matching time and concentration slices; writes the decay rate per time unit.
% Inputs: times, conc, c_out; real arrays, in the consistent units described above.
% Output: 1-element column; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% times: real vector.
% conc: real vector.
% c_out: scalar.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('ach_from_decay_series', nargout, times, conc, c_out);
end
