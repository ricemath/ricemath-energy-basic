function [value, err] = iso13790_5r1c_step_exact(building, dt, mass, input)
% ISO13790_5R1C_STEP_EXACT Exact step of the 5R1C mass node; reads one building and one input, writes one state..
% Usage: value = ricemath.energybasic.iso13790_5r1c_step_exact(building, dt, mass, input)
% Exact step of the 5R1C mass node; reads one building and one input, writes one state.
% Inputs: building, dt, mass, input; real arrays, in the consistent units described above.
% Output: 4-element column; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% building: [h_ve h_is h_w h_ms h_em c_m].
% dt: scalar.
% mass: scalar.
% input: [t_sup t_ext phi_air phi_surface phi_mass].
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('iso13790_5r1c_step_exact', nargout, building, dt, mass, input);
end
