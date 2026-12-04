function [value, err] = bin_energy(bin_temps, hours, ua, balance, efficiency)
% BIN_ENERGY See the core `bin_energy` contract; slices have separate lengths..
% Usage: value = ricemath.energybasic.bin_energy(bin_temps, hours, ua, balance, efficiency)
% See the core `bin_energy` contract; slices have separate lengths.
% Inputs: bin_temps, hours, ua, balance, efficiency; real arrays, in the consistent units described above.
% Output: 1-element column; single if any input is single, otherwise double.
% Errors: ricemath:energybasic:<C kind>, with the C field and reason.
% bin_temps: real vector.
% hours: real vector.
% ua: scalar.
% balance: scalar.
% efficiency: scalar.
% Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath_energybasic_call('bin_energy', nargout, bin_temps, hours, ua, balance, efficiency);
end
