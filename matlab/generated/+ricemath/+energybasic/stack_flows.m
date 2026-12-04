function [value, err] = stack_flows(leaks, rho_out, g, t_in, t_out)
% STACK_FLOWS See the core `stack_flows` contract; mutable slices may be partially written on arithmetic error..
% Usage: value = ricemath.energybasic.stack_flows(leaks, rho_out, g, t_in, t_out)
% See the core `stack_flows` contract; mutable slices may be partially written on arithmetic
% error.
% Inputs: leaks, rho_out, g, t_in, t_out; real arrays, in the consistent units described above.
% Output: buffer as a column (stack flows followed by total inflow); single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% leaks: flat adjacent [height coefficient exponent] triples.
% rho_out: scalar.
% g: scalar.
% t_in: scalar.
% t_out: scalar.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('stack_flows', nargout, leaks, rho_out, g, t_in, t_out);
end
