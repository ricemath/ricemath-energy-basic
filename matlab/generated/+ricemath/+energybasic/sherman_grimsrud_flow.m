function value = sherman_grimsrud_flow(ela, dt, wind, c_stack, c_wind)
% SHERMAN_GRIMSRUD_FLOW Call the checked C library function..
% Usage: value = ricemath.energybasic.sherman_grimsrud_flow(ela, dt, wind, c_stack, c_wind)
% Call the checked C library function.
% Inputs: ela, dt, wind, c_stack, c_wind; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_energybasic_call('sherman_grimsrud_flow', ela, dt, wind, c_stack, c_wind);
end
