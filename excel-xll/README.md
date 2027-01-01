# Excel XLL

The XLL calls the C library from 64-bit Excel for Windows. See the
[installation and function reference](../docs/excel-xll.md) for build steps,
units, argument order and error handling.

- `ENERGYBASIC.HEATING_ENERGY_FROM_DEGREE_DAYS(degree_days_year, ua, efficiency)`
  returns one row: heat and energy, both in kWh.
- `ENERGYBASIC.HEATING_ENERGY_YEAR(means, sigmas, leap_year, t_set, gains, ua, efficiency)`
  takes twelve monthly means and sigmas and a leap flag of 0 or 1. It returns
  29 cells: base temperature, twelve monthly degree days, yearly degree days,
  twelve monthly energies, yearly energy, yearly heat and mean power.
- `ENERGYBASIC.VERSION()` returns the C library version text.

The heating replay in `tests/heating.h` reads the generated
`tests/data/whole_task.tsv` reference data. The existing harness runs it along
with registration, invalid-input and version checks.
