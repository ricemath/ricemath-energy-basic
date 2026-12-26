# Numbers with an uncertainty

Use this page when you measured an input and want to know how sure the result is. You do not need it to use the library. A reader who never opens this page can use every function.

## When to use it

The measured-value types (`Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable`, `Field`) are shared by the ricemath libraries: they come from `ricemath-core` (module `measured`) and this library exports them again at the same paths. A `Measured` value of another ricemath library goes into a `_u` function with no conversion.

Use it when an input has a known error, for example a temperature from a sensor with a stated accuracy. Each measured input is a pair: the value and its `std_dev`. The result then also has a `std_dev`, the deviation that comes from the inputs.

`std_dev` is a standard deviation. It has the unit of its input. For a temperature it is a difference in degrees. A `std_dev` of 0 means the input is exact. If all inputs are exact, the result has `std_dev` 0. A `std_dev` that is negative, infinite or not a number is an error that names `std_dev`.

The functions in scope are listed in [the scope table](../uncertainty-scope.md). The other functions take plain numbers only. See [all functions](../pages/functions.md#uncertain-inputs).

## Without uncertainty nothing changes

The plain call is the same as before. It has the same arguments, the same type, the same error messages and the same result bits. It is no slower. It has no new argument, and you install nothing more.

To go from the plain call to the uncertain call, change each input to one measured number (value, `std_dev`), in the same order. The value of the result is the same as the plain result.

## The same call in each language

The example is the daily heating degree days by the mean method. The minimum is 5, the maximum is 15 and the base is 18. In Rust each input has a `std_dev` of 0.5, and the result has a `std_dev` of 0.612.

Rust. Plain call on the left, uncertain call on the right:

| Plain | Uncertain |
|---|---|
| `hdd_mean(5.0, 15.0, 18.0)?` | `hdd_mean_u(Measured::new(5.0, 0.5)?, Measured::new(15.0, 0.5)?, Measured::new(18.0, 0.5)?)?` |

<!-- output of the example -->
```text
plain: 8
uncertain: 8 +/- 0.6123724356957945
near a corner: 0.5 +/- 0.6123724356957945 (warning: near_limit: base)
error: std_dev is negative, infinite or NaN
```

The output above is the output of a test that runs the same calls. The same call in the other languages (the gate runs the examples of each language page):

| Language | Plain | Uncertain |
|---|---|---|
| Python | `energy.hdd_met_office(5, 20, 15.5)` | the same call with an object that has `nominal` and `std_dev` in place of 5 |
| R | `hdd_met_office(5, 20, 15.5)` | the same call with an `"uncertain"` object in place of 5 |
| JavaScript | `m.f64.hddMean(5, 15, 18)` | `m.f64.hddMean({ value: 5, stdDev: 0.5 }, 15, { value: 18, stdDev: 0.5 })` |
| Java | `EnergyBasic.hddMean(5.0, 15.0, 18.0)` | `EnergyBasic.hddMean(new Measured(5.0, 0.5), new Measured(15.0, 0.5), new Measured(18.0, 0.5))` |
| Perl | `balance_point(18, -100, 50)` | `balance_point(18, -100, { value => 50, std_dev => 1 })` |
| MATLAB | `balance_point(18, -100, 50)` | `balance_point(18, -100, struct('value', 50, 'std_dev', 1))` |
| Excel | `=ENERGYBASIC.HDD_MET_OFFICE(5,20,15.5)` | `=ENERGYBASIC.HDD_MET_OFFICE_U(5,20,15.5,0.5,0.5,0.5)` |
| Fortran | `call hdd_mean(5.0_c_double, 15.0_c_double, 12.0_c_double, plain, status)` | the same call with `measured(value, std_dev)` for each input and a `measured_result` |
| Go | `energybasic.BalancePoint(...)` | `energybasic.BalancePointU(...)` (the suffix `U`) |
| C# | `EnergyBasic.HddMean(5.0, 15.0, 18.0)` | `EnergyBasic.HddMean(new Measured(5.0, 0.5), new Measured(15.0, 0.5), new Measured(18.0, 0.5))` |
| Ada | `B.Balance_Point (21.0, 600.0, 200.0)` | the same call with a `Measured` for each input |
| COBOL | the plain call | the call with the suffix `_u` |

For JavaScript, Perl and MATLAB the inputs count as independent. These languages take no correlation matrix.

## Warnings

When an input plus or minus two standard deviations leaves its range, you get the full result and a warning that names the input. The warning is `near_limit`. It is not a failure, and it is never silent. A nominal value outside the range is an error, as in the plain call.

The same happens near a corner: a place where the formula changes. There the result has the larger `std_dev` of the two sides, and the warning names the input. In Rust the warning is part of the result and shows when you print it:

The third line of the output above shows a warning, for a base close to the mean of the day.

A warning looks like this in each language: Rust prints `(warning: near_limit: base)`. Python gives a `NearLimitWarning`. R gives a warning of class `near_limit`. JavaScript puts `near_limit: <input>` in `warnings` and prints it with `console.warn`. Excel puts the text in the note cell.

## An output that is unavailable

At a jump the formula gives a different value on each side, so no `std_dev` is correct. That output is unavailable, with the reason. The other outputs of the same call are normal. If the function has one output, or no output is left, the call gives an error. You never get a wrong `+/-`. To get a value, move the input away from the jump, or call the plain function.

## Correlated inputs

When two inputs come from one measurement, they are linked. Give the correlation matrix to the `_propagate` form, or use the gradient. The variance is the sum over i and j of g[i] g[j] u[i] u[j] r[i][j]. Here g is the gradient, u the standard deviations and r the correlation matrix. With no matrix, r is the identity matrix: the inputs are independent.

## The method is first order

The `std_dev` comes from the first derivatives of the function at the nominal point. It is exact for a straight line. For a strong curve, or for a `std_dev` that is large against the input, the real spread can differ. Near a corner the warning tells you this.

[Back to the guides](index.md)

## Release notes

This page is new.

**Languages:** [Rust](https://github.com/ricemath/ricemath-energy-basic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-energy-basic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-energy-basic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-energy-basic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-energy-basic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-energy-basic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-energy-basic/blob/main/cobol/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-energy-basic/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-energy-basic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#vb)

Not in this language: ach_from_constant_injection_propagate, ach_from_constant_injection_u, ach_from_decay_propagate, ach_from_decay_u, air_changes_per_hour, air_changes_per_hour_batch, air_changes_per_hour_propagate, air_changes_per_hour_u, balance_point, balance_point_batch, balance_point_propagate, balance_point_u, batch_kernel, cdd_double_sine, cdd_double_triangle_propagate, cdd_double_triangle_u, cdd_hourly, cdd_mean, cdd_mean_propagate, cdd_mean_u, cdd_met_office, cdd_met_office_propagate, cdd_met_office_u, cdd_monthly_erbs, cdd_single_sine, cdd_single_triangle_propagate, cdd_single_triangle_u, degree_day_energy, degree_day_energy_batch, degree_day_energy_propagate, degree_day_energy_u, degree_day_sum, enhanced_flow, enhanced_flow_propagate, enhanced_flow_u, hdd_double_sine, hdd_double_triangle_propagate, hdd_double_triangle_u, hdd_hourly, hdd_mean, hdd_mean_propagate, hdd_mean_u, hdd_met_office, hdd_met_office_propagate, hdd_met_office_u, hdd_monthly_erbs, hdd_single_sine, hdd_single_triangle_propagate, hdd_single_triangle_u, leakage_area, power_law_fit, power_law_flow, rc1_heat_for_setpoint, rc1_steady, rc1_step, rc1_time_constant, sherman_grimsrud_flow, sherman_grimsrud_flow_propagate, sherman_grimsrud_flow_u, stack_pressure, superpose_flows, two_node_steady, two_node_step, two_node_time_constants, ua_from_energy, ua_from_energy_batch, ua_from_energy_propagate, ua_from_energy_u, wind_pressure

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
