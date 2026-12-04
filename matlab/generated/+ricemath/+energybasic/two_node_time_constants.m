function [value, err] = two_node_time_constants(net)
% TWO_NODE_TIME_CONSTANTS Reads one network; writes one pair [long, short] of time constants..
% Usage: value = ricemath.energybasic.two_node_time_constants(net)
% Reads one network; writes one pair [long, short] of time constants.
% Inputs: net; real arrays, in the consistent units described above.
% Output: 2-element column; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% net: [c_air c_mass g_air_out g_air_mass g_mass_out].
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('two_node_time_constants', nargout, net);
end
