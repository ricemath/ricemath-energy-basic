function [value, err] = ach_from_constant_injection(rate, conc, c_out, volume)
% ACH_FROM_CONSTANT_INJECTION See the core `ach_from_constant_injection` contract..
% Usage: value = ricemath.energybasic.ach_from_constant_injection(rate, conc, c_out, volume)
% See the core `ach_from_constant_injection` contract.
% Inputs: rate, conc, c_out, volume; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('ach_from_constant_injection', nargout, rate, conc, c_out, volume);
end
