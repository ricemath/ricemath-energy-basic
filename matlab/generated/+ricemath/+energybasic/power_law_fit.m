function [value, err] = power_law_fit(dp, q)
% POWER_LAW_FIT Reads `dp_len` pressures and `q_len` flows in matching order; writes one fit struct..
% Usage: value = ricemath.energybasic.power_law_fit(dp, q)
% Reads `dp_len` pressures and `q_len` flows in matching order; writes one fit struct.
% Inputs: dp, q; real arrays, in the consistent units described above.
% Output: 3-element column; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% dp: real vector.
% q: real vector.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('power_law_fit', nargout, dp, q);
end
