function [value, err] = rc_network_step_cn(capacitance, g_out, g, dt, state, t_out, heat)
% RC_NETWORK_STEP_CN Crank-Nicolson step of an N-node network..
% Usage: value = ricemath.energybasic.rc_network_step_cn(capacitance, g_out, g, dt, state, t_out, heat)
% Crank-Nicolson step of an N-node network.
% Inputs: capacitance, g_out, g, dt, state, t_out, heat; real arrays, in the consistent units described above.
% Output: buffer as a column; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% capacitance: real vector.
% g_out: real vector.
% g: square matrix with n * n elements (symmetric).
% dt: scalar.
% state: real vector.
% t_out: scalar.
% heat: real vector.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('rc_network_step_cn', nargout, capacitance, g_out, g, dt, state, t_out, heat);
end
