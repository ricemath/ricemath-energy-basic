function [value, err] = rc1_steady(r, t_out, q)
% RC1_STEADY The steady temperature `t_out + r q` of the node.
% Usage: value = ricemath.energybasic.rc1_steady(r, t_out, q)
% The steady temperature `t_out + r q` of the node. Use consistent energy, temperature and time
% units.
% Inputs: r, t_out, q; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('rc1_steady', nargout, r, t_out, q);
end
