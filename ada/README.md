# Ada bindings

The native Ada API uses generic packages over `Float` or `Long_Float`.
Existing instances start with `F32_` or `F64_`. Functions return records with
an `Error` field; check `Error.Kind = Ok` before reading values.
See [the Ada guide](../docs/ada.md) for the established packages and examples.

The C header names in [language coverage](../docs/language-coverage.md) map
to package-qualified Ada functions. The RC1 and ISO gain split measured
overloads accept measured inputs and an optional correlation matrix, and
return both deviations and gradients. They provide the `_u` and `_propagate`
forms in one call.

## Heating energy

Instantiate `Ricemath_Energy_Basic.Whole_Task (Long_Float)` as `W`:

- `W.Heating_Energy_Year (Means, Sigmas, Leap_Year, T_Set, Gains, Ua, Efficiency)`
  returns base temperature, monthly and yearly degree days, monthly and yearly
  energy, yearly heat and mean power. `Months` arrays start with January.
- `W.Heating_Energy_From_Degree_Days (Degree_Days_Year, Ua, Efficiency)`
  returns `Heat_Kwh` and `Energy_Kwh`.

Temperatures are degC, sigmas K, degree days K d, gains W and `Ua` W/K.
Efficiency is a positive fraction or heat-pump coefficient of performance.
Means must be finite, sigmas positive, gains nonnegative and `Ua` positive
for the yearly call (zero is permitted for the degree-day call).
Errors name the first invalid input; monthly errors name its month in the reason.
Overflow returns `No_Value`.

The replay in `ada/tests/heating_tests.adb` reads the generated
`tests/data/whole_task.tsv` and checks every output field of both yearly examples
and the degree-day example. `Rc_Tests.Replay` checks the existing RC1 and two-node
functions. Build and run AUnit from the repository root:

```sh
export RICEMATH_ADA_OBJ="$PWD/target/ada"
gprbuild -j2 -p -P ada/tests/ricemath_energy_basic_tests.gpr
target/ada/bin/run_tests
```
