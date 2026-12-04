function value = air_changes_per_hour(flow, volume)
% AIR_CHANGES_PER_HOUR Call the checked C library function..
% Usage: value = ricemath.energybasic.air_changes_per_hour(flow, volume)
% Call the checked C library function.
% Inputs: flow, volume; real arrays, in the consistent units described above.
% Output: broadcast shape; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_energybasic_call('air_changes_per_hour', flow, volume);
end
