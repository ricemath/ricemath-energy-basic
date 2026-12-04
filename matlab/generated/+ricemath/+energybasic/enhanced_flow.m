function value = enhanced_flow(c, n, dt, wind, c_stack, c_wind, shelter)
% ENHANCED_FLOW Call the checked C library function..
% Usage: value = ricemath.energybasic.enhanced_flow(c, n, dt, wind, c_stack, c_wind, shelter)
% Call the checked C library function.
% Inputs: c, n, dt, wind, c_stack, c_wind, shelter; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_energybasic_call('enhanced_flow', c, n, dt, wind, c_stack, c_wind, shelter);
end
