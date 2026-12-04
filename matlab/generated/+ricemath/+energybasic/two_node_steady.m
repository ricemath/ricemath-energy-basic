function value = two_node_steady(net, t_out, q_air, q_mass)
% TWO_NODE_STEADY Reads one network; writes one pair [air, mass] of steady temperatures..
% Usage: value = ricemath.energybasic.two_node_steady(net, t_out, q_air, q_mass)
% Reads one network; writes one pair [air, mass] of steady temperatures.
% Inputs: net, t_out, q_air, q_mass; real arrays, in the consistent units described above.
% Output: 2-element column; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_energybasic_call('two_node_steady', net, t_out, q_air, q_mass);
end
