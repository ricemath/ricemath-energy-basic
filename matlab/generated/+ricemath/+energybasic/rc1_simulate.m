function [value, err] = rc1_simulate(r, c, dt, t0, t_out, q)
% RC1_SIMULATE Calls core `rc1_simulate`; output buffers follow core write semantics; lengths count records..
% Usage: value = ricemath.energybasic.rc1_simulate(r, c, dt, t0, t_out, q)
% Calls core `rc1_simulate`; output buffers follow core write semantics; lengths count records.
% Inputs: r, c, dt, t0, t_out, q; real arrays, in the consistent units described above.
% Output: buffer as a column; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% r: scalar.
% c: scalar.
% dt: scalar.
% t0: scalar.
% t_out: real vector.
% q: real vector.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('rc1_simulate', nargout, r, c, dt, t0, t_out, q);
end
