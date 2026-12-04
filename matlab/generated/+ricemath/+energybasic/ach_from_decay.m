function [value, err] = ach_from_decay(c0, c1, c_out, dt)
% ACH_FROM_DECAY See the core `ach_from_decay` contract..
% Usage: value = ricemath.energybasic.ach_from_decay(c0, c1, c_out, dt)
% See the core `ach_from_decay` contract.
% Inputs: c0, c1, c_out, dt; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('ach_from_decay', nargout, c0, c1, c_out, dt);
end
