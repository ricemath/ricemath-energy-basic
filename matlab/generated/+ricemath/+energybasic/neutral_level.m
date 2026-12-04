function [value, err] = neutral_level(leaks, rho_out, g, t_in, t_out)
% NEUTRAL_LEVEL See the core `neutral_level` contract; leaks are height/coefficient/exponent triples..
% Usage: value = ricemath.energybasic.neutral_level(leaks, rho_out, g, t_in, t_out)
% See the core `neutral_level` contract; leaks are height/coefficient/exponent triples.
% Inputs: leaks, rho_out, g, t_in, t_out; real arrays, in the consistent units described above.
% Output: 1-element column; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% leaks: flat adjacent [height coefficient exponent] triples.
% rho_out: scalar.
% g: scalar.
% t_in: scalar.
% t_out: scalar.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('neutral_level', nargout, leaks, rho_out, g, t_in, t_out);
end
