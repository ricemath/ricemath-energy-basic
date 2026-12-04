function [value, err] = stack_pressure(rho_out, g, height, t_in, t_out)
% STACK_PRESSURE The stack pressure difference `rho_out g height (t_in - t_out) / t_in`.
% Usage: value = ricemath.energybasic.stack_pressure(rho_out, g, height, t_in, t_out)
% The stack pressure difference `rho_out g height (t_in - t_out) / t_in`. Use consistent units;
% stack temperatures are absolute.
% Inputs: rho_out, g, height, t_in, t_out; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('stack_pressure', nargout, rho_out, g, height, t_in, t_out);
end
