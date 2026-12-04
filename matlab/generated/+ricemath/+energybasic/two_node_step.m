function value = two_node_step(net, dt, state, t_out, q_air, q_mass)
% TWO_NODE_STEP Reads one network and one state pair [air, mass]; writes one pair [air, mass] after dt..
% Usage: value = ricemath.energybasic.two_node_step(net, dt, state, t_out, q_air, q_mass)
% Reads one network and one state pair [air, mass]; writes one pair [air, mass] after dt.
% Inputs: net, dt, state, t_out, q_air, q_mass; real arrays, in the consistent units described above.
% Output: 2-element column; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_energybasic_call('two_node_step', net, dt, state, t_out, q_air, q_mass);
end
