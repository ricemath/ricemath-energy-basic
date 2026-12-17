function [value, err] = rc_network_time_constants(capacitance, g_out, g)
% RC_NETWORK_TIME_CONSTANTS Time constants of an N-node network..
% Usage: value = ricemath.energybasic.rc_network_time_constants(capacitance, g_out, g)
% Time constants of an N-node network.
% Inputs: capacitance, g_out, g; real arrays, in the consistent units described above.
% Output: buffer as a column; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% capacitance: real vector.
% g_out: real vector.
% g: square matrix with n * n elements (symmetric).
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('rc_network_time_constants', nargout, capacitance, g_out, g);
end
