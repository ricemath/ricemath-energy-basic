function [value, err] = two_node_simulate(net, dt, state, t_out, q_air, q_mass)
% TWO_NODE_SIMULATE Calls core `two_node_simulate`; output buffers follow core write semantics; lengths count records..
% Usage: value = ricemath.energybasic.two_node_simulate(net, dt, state, t_out, q_air, q_mass)
% Calls core `two_node_simulate`; output buffers follow core write semantics; lengths count
% records.
% Inputs: net, dt, state, t_out, q_air, q_mass; real arrays, in the consistent units described above.
% Output: buffer as a column; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% net: [c_air c_mass g_air_out g_air_mass g_mass_out].
% dt: scalar.
% state: [air mass].
% t_out: real vector.
% q_air: real vector.
% q_mass: real vector.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('two_node_simulate', nargout, net, dt, state, t_out, q_air, q_mass);
end
