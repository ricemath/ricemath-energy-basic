function [value, err] = iso13790_5r1c_demand_cn(building, dt, mass, input, set_air)
% ISO13790_5R1C_DEMAND_CN Heat flow that holds the air at set_air over one Crank-Nicolson step of the 5R1C model..
% Usage: value = ricemath.energybasic.iso13790_5r1c_demand_cn(building, dt, mass, input, set_air)
% Heat flow that holds the air at set_air over one Crank-Nicolson step of the 5R1C model.
% Inputs: building, dt, mass, input, set_air; real arrays, in the consistent units described above.
% Output: 1-element column; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% building: [h_ve h_is h_w h_ms h_em c_m].
% dt: scalar.
% mass: scalar.
% input: [t_sup t_ext phi_air phi_surface phi_mass].
% set_air: scalar.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('iso13790_5r1c_demand_cn', nargout, building, dt, mass, input, set_air);
end
