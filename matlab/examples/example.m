% EXAMPLE Compute degree days, energy, air changes and a thermal step.
% Copyright (c) 2026 Kevin J. Rice
hdd = ricemath.energybasic.hdd_met_office(5, 20, 15.5);
fprintf('hdd_met_office %.12g\n', hdd);
energy = ricemath.energybasic.degree_day_energy(100, hdd, 0.9);
fprintf('degree_day_energy %.12g\n', energy);
ach = ricemath.energybasic.air_changes_per_hour(0.05, 300);
fprintf('air_changes_per_hour %.12g\n', ach);
temperature = ricemath.energybasic.rc1_step(0.1, 1000, 60, 20, 0, 200);
fprintf('rc1_step %.12g\n', temperature);
fit = ricemath.energybasic.power_law_fit([4, 16, 64], [4, 8, 16]);
fprintf('power_law_fit %.12g %.12g %.12g\n', fit);
[value, err] = ricemath.energybasic.hdd_mean(10, 5, 18);
fprintf('error status=%.12g kind=%s field=%s reason=%s empty=%.12g\n', ...
        err.status, err.kind_name, err.field, err.reason, isempty(value));
