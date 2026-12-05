function value = version()
% VERSION Return the C library version.
% Usage: value = ricemath.energybasic.version()
% Inputs: none. Output: version text.
% Errors: gateway availability errors.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_energybasic_mex('version');
end
