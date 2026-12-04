function [value, err] = two_node_simulate(net, dt, state, t_out, q_air, q_mass)
% TWO_NODE_SIMULATE See the core `two_node_simulate` contract; mutable slices may be partially written on arithmetic error..
% Usage: value = ricemath.energybasic.two_node_simulate(net, dt, state, t_out, q_air, q_mass)
% See the core `two_node_simulate` contract; mutable slices may be partially written on
% arithmetic error.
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
