# COBOL


**Languages:** [Rust](https://github.com/ricemath/ricemath-energy-basic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-energy-basic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-energy-basic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-energy-basic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-energy-basic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-energy-basic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-energy-basic/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-energy-basic/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-energy-basic/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-energy-basic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-energy-basic/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-energy-basic/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-energy-basic/blob/main/vb/README.md)

## In plain words

This page is for a person who writes GnuCOBOL programs. The library does the small sums of a building energy study: degree days, air flow through leaks, the heat a building needs and simple heat models. You give it temperatures, wind speeds, air flows or heat flows. It gives back a number. COBOL calls the C library directly. Each call returns a status code, and 0 means success.

## Install

You need GnuCOBOL 3 or later (`cobc`) and a Rust toolchain. From a clone of the repository:

```sh
git clone https://github.com/ricemath/ricemath-energy-basic
cd ricemath-energy-basic
cargo build --release -p ricemath-energy-basic-capi
```

Link `target/release/libricemath_energy_basic_capi.a` and add the copybook folder `cobol/copy` with `-I`:

```sh
cobc -x -static -I cobol/copy cobol/example/example.cob target/release/libricemath_energy_basic_capi.a -ldl -lpthread -lm -o example
```

## Example

This program counts the heating degree days of one day (lowest 2, highest 10, base 15.5). It then gives a bad day and reads the error kind. The file is `cobol/example/example.cob`.

```cobol
      * Heating degree days of one day: min 2, max 10, base 15.5.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMEBCONS.
       01 T-MIN COMP-2 VALUE 2.
       01 T-MAX COMP-2 VALUE 10.
       01 T-BASE COMP-2 VALUE 15.5.
       01 DEGREE-DAYS COMP-2 VALUE 0.
       01 STATUS-CODE PIC S9(9) COMP-5.
       01 KIND-CODE PIC S9(9) COMP-5.
       01 NO-DETAIL USAGE POINTER VALUE NULL.
       01 SHOWN PIC -9(4).9(4).
       PROCEDURE DIVISION.
           CALL STATIC "rm_energybasic_hdd_mean" USING
               BY VALUE T-MIN T-MAX T-BASE
               BY REFERENCE DEGREE-DAYS
               BY VALUE NO-DETAIL
               RETURNING STATUS-CODE
           IF STATUS-CODE = RM-OK
               MOVE DEGREE-DAYS TO SHOWN
               DISPLAY "degree days: " SHOWN
           ELSE
               DISPLAY "error status: " STATUS-CODE
           END-IF
      * A bad day: the highest value is below the lowest.
           MOVE 12 TO T-MIN
           CALL STATIC "rm_energybasic_hdd_mean" USING
               BY VALUE T-MIN T-MAX T-BASE
               BY REFERENCE DEGREE-DAYS
               BY VALUE NO-DETAIL
               RETURNING STATUS-CODE
           CALL STATIC "rm_energybasic_error_kind" USING
               BY VALUE STATUS-CODE RETURNING KIND-CODE
           IF KIND-CODE = RM-INVALID-INPUT
               DISPLAY "invalid input, status " STATUS-CODE
           END-IF
           STOP RUN.
```

Real output:

```
degree days:  0009.5000
invalid input, status +0000000513
```

## How to read an error

Each call returns a status in `RETURNING STATUS-CODE`. 0 (`RM-OK`) is success. Any other value is an error. Call `rm_energybasic_error_kind` with the status to get the kind: 1 `RM-INVALID-INPUT` (an input is not allowed), 2 `RM-NO-VALUE` (no result exists, for example an overflow), 3 `RM-NULL-POINTER`, 4 `RM-PANIC` or 5 `RM-UNKNOWN-ERROR`. The status is the kind, or the kind plus 256 times (the zero-based position of the bad input plus 1). In the example the status 513 means kind 1 on the second input (`t_max`). Pass `BY VALUE NO-DETAIL` for the last argument, or a `RM-ERROR-DETAIL` record to get the name of the input. An error never crosses the call as an exception.

## Numbers and arrays

Use `COMP-2` for a C `double`, `PIC S9(9) COMP-5` for a C `int32_t`, and `PIC 9(18) COMP-5` for a C `size_t`. An array is `BY REFERENCE` the first element, with its length `BY VALUE`. A result is `BY REFERENCE`. A function with several results (for example the node temperatures of a network) writes a table of `COMP-2` values. A C `float` (the `_f32` functions) is read from the low 32 bits of the register, so a COBOL `COMP-1` does not work: put the IEEE single bits in the low half of a `COMP-2`. `cobol/test/check.cob` shows this.

## Measured inputs and notes

Measured inputs add a standard deviation to each input. `COPY RMEBUDAT` in
WORKING-STORAGE and `COPY RMEBUNC` in the PROCEDURE DIVISION give one entry ending in
`-U` for each function that takes real numbers, for example `HDD-MEAN-U`. The entry calls
the C export `rm_energybasic_<name>_propagate` with the arrays by reference.

The plain call and the `-U` entry side by side:

```cobol
      * plain
           CALL STATIC "rm_energybasic_hdd_mean" USING
               BY VALUE T-MIN T-MAX T-BASE
               BY REFERENCE DEGREE-DAYS BY VALUE NO-DETAIL
               RETURNING STATUS-CODE
      * measured: value and std_dev of each input, in plain-call order
           MOVE T-MIN TO UNC-V(1)
           MOVE T-MAX TO UNC-V(2)
           MOVE T-BASE TO UNC-V(3)
           MOVE 0.5 TO UNC-S(1) UNC-S(2)
           MOVE 0.25 TO UNC-S(3)
           PERFORM HDD-MEAN-U
```

After the call, `UNC-STATUS` is 0 or an error status. The outputs are `UNC-O(k)` (value),
`UNC-OS(k)` (std_dev) and `UNC-ON(k)` (note) for output k. `UNC-G` holds the gradient, one row of
inputs for each output. By default the inputs are not correlated (identity). For a correlation
matrix, fill `UNC-R` row by row and `SET UNC-CORR-PTR TO ADDRESS OF UNC-CORR`. A zero
std_dev makes an input exact. A negative, infinite or NaN std_dev is an error, and
`RM-DETAIL-FIELD` names `std_dev`.

### Read the note

`MOVE UNC-ON(1) TO UNC-NOTE-IN` and `PERFORM NOTE-TEXT-U`. Then `UNC-NOTE-KIND` is 0 (no
note), 1 (`near_limit`: the value is valid, and a two-standard-deviation interval of the
input at zero-based position `UNC-NOTE-INPUT` leaves its range) or 2 (`unavailable`: value
and std_dev are NaN). `UNC-NOTE-TEXT` has the text. `cobol/example/uncertain.cob` shows it.

The plain calls do not change: their signatures, results, errors and dependencies are the
same with or without the `-U` entries.

## Functions

Each function is the C export `rm_energybasic_<name>`. The list of C arguments is the list of the `USING` clause: a number, a length or a flag goes `BY VALUE`, and a pointer goes `BY REFERENCE`. The last argument is `BY VALUE NO-DETAIL` or an error record. The result is `RETURNING STATUS-CODE`. The word `out` is the place of the result.

### ach_from_constant_injection_propagate

**In plain words:** Carries input uncertainties through `ach_from_constant_injection` and returns the complete gradient.

**Not in this language:** the C library has no export of this name.

### ach_from_constant_injection_u

**In plain words:** Carries input uncertainties through `ach_from_constant_injection`.

**Not in this language:** the C library has no export of this name.

### ach_from_decay_propagate

**In plain words:** Carries input uncertainties through `ach_from_decay` and returns the complete gradient.

**Not in this language:** the C library has no export of this name.

### ach_from_decay_u

**In plain words:** Carries input uncertainties through `ach_from_decay`.

**Not in this language:** the C library has no export of this name.

### air_changes_per_hour

**In plain words:** Tells you how many times the air of a building is replaced in one hour, when you know the air flow and the volume. Use it to compare leaks of buildings of different size.
**Inputs:** `flow` (air flow per second, at least 0, for example in m^3/s) and `volume` (volume of the building, greater than 0, same volume unit, for example in m^3).
**Result:** Air changes per hour.
**It fails when:** `flow` or `volume` is not finite, `flow` is below 0, or `volume` is not greater than 0. It also fails when the result is not finite.

**COBOL call:** `CALL STATIC "rm_energybasic_air_changes_per_hour"`. C arguments: `double flow, double volume, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_air_changes_per_hour" USING
               BY VALUE FLOW
               BY VALUE VOLUME
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### air_changes_per_hour_batch

**In plain words:** Runs `air_changes_per_hour` over many inputs in one call.
**Inputs:** `flow` and `volume` (slices of the same length) and `out` (a slice of results, same length).
**Result:** Each lane of `out` holds the result or the error of `air_changes_per_hour`.
**It fails when:** A slice has the wrong length. A lane fails when the scalar function fails.

**Not in this language:** the C library has no export of this name.

### air_changes_per_hour_propagate

**In plain words:** Carries input uncertainties through `air_changes_per_hour` and returns the complete gradient.

**Not in this language:** the C library has no export of this name.

### air_changes_per_hour_u

**In plain words:** Carries input uncertainties through `air_changes_per_hour`.

**Not in this language:** the C library has no export of this name.

### balance_point

**In plain words:** Tells you the outside temperature below which a building needs heat. Use it to choose the base temperature for degree days. You need the wanted indoor temperature, the free heat and the heat loss coefficient.
**Inputs:** `t_set` (wanted indoor temperature, finite), `gains` (mean free heat from people, lights and sun, finite, for example in W) and `ua` (heat loss coefficient, greater than 0, for example in W/K).
**Result:** The balance point, in the temperature unit of `t_set`.
**It fails when:** `t_set` or `gains` is not finite, or `ua` is not finite or not greater than 0. It also fails when the result is not finite.

**COBOL call:** `CALL STATIC "rm_energybasic_balance_point"`. C arguments: `double t_set, double gains, double ua, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_balance_point" USING
               BY VALUE T-SET
               BY VALUE GAINS
               BY VALUE UA
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### balance_point_batch

**In plain words:** Runs `balance_point` over many inputs in one call.
**Inputs:** `t_set`, `gains` and `ua` (slices of the same length) and `out` (a slice of results, same length).
**Result:** Each lane of `out` holds the result or the error of `balance_point`.
**It fails when:** A slice has the wrong length. A lane fails when the scalar function fails.

**Not in this language:** the C library has no export of this name.

### balance_point_propagate

**In plain words:** Carries input uncertainties through `balance_point` and returns the complete gradient.

**Not in this language:** the C library has no export of this name.

### balance_point_u

**In plain words:** Carries input uncertainties through `balance_point`.

**Not in this language:** the C library has no export of this name.

### batch_kernel

**In plain words:** Tells you which kernel the batch functions run: `scalar`, `avx2` or `neon`.
**Inputs:** None.
**Result:** `scalar` when the `simd` feature is disabled or no supported SIMD kernel is available; `neon` when the `simd` feature is enabled and available on AArch64; `avx2` when the `simd` feature is enabled and available on another supported architecture.
**It fails when:** It does not fail.

**Not in this language:** the C library has no export of this name.

### cdd_double_sine

**In plain words:** Tells you how many cooling degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs.
**It fails when:** An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite.

**COBOL call:** `CALL STATIC "rm_energybasic_cdd_double_sine"`. C arguments: `double t_min, double t_max, double t_min_next, double base, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_cdd_double_sine" USING
               BY VALUE T-MIN
               BY VALUE T-MAX
               BY VALUE T-MIN-NEXT
               BY VALUE BASE
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### cdd_double_triangle_propagate

**In plain words:** Carries input uncertainties through `cdd_double_triangle` and returns the complete gradient.

**Not in this language:** the C library has no export of this name.

### cdd_double_triangle_u

**In plain words:** Carries input uncertainties through `cdd_double_triangle`.

**Not in this language:** the C library has no export of this name.

### cdd_hourly

**In plain words:** Tells you how many cooling degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
**Inputs:** `temps` (hourly temperatures, at least one, all finite) and `base` (base temperature, finite). Both are in the same temperature unit.
**Result:** Degree days, in the unit of the inputs. It is the sum of the hourly excesses divided by 24.
**It fails when:** The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold.

**COBOL call:** `CALL STATIC "rm_energybasic_cdd_hourly"`. C arguments: `const double *temps, size_t n, double base, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_cdd_hourly" USING
               BY REFERENCE TEMPS
               BY VALUE N
               BY VALUE BASE
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### cdd_mean

**In plain words:** Tells you how many cooling degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the day is colder than the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.

**COBOL call:** `CALL STATIC "rm_energybasic_cdd_mean"`. C arguments: `double t_min, double t_max, double base, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_cdd_mean" USING
               BY VALUE T-MIN
               BY VALUE T-MAX
               BY VALUE BASE
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### cdd_mean_propagate

**In plain words:** Carries input uncertainties through `cdd_mean` and returns the complete gradient.

**Not in this language:** the C library has no export of this name.

### cdd_mean_u

**In plain words:** Carries input uncertainties through `cdd_mean`.

**Not in this language:** the C library has no export of this name.

### cdd_met_office

**In plain words:** Tells you how many cooling degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or below the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.

**COBOL call:** `CALL STATIC "rm_energybasic_cdd_met_office"`. C arguments: `double t_min, double t_max, double base, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_cdd_met_office" USING
               BY VALUE T-MIN
               BY VALUE T-MAX
               BY VALUE BASE
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### cdd_met_office_propagate

**In plain words:** Carries input uncertainties through `cdd_met_office` and returns the complete gradient.

**Not in this language:** the C library has no export of this name.

### cdd_met_office_u

**In plain words:** Carries input uncertainties through `cdd_met_office`.

**Not in this language:** the C library has no export of this name.

### cdd_monthly_erbs

**In plain words:** Tells you how many cooling degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
**Inputs:** `t_mean` (mean temperature of the month, finite), `sigma` (standard deviation of the daily mean temperatures, greater than 0), `base` (base temperature, finite) and `days` (number of days in the month, greater than 0). The temperatures are in one unit.
**Result:** Degree days for the whole month, in the unit of the temperatures.
**It fails when:** `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold.

**COBOL call:** `CALL STATIC "rm_energybasic_cdd_monthly_erbs"`. C arguments: `double t_mean, double sigma, double base, double days, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_cdd_monthly_erbs" USING
               BY VALUE T-MEAN
               BY VALUE SIGMA
               BY VALUE BASE
               BY VALUE DAYS
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### cdd_single_sine

**In plain words:** Tells you how many cooling degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or above `t_max`.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite.

**COBOL call:** `CALL STATIC "rm_energybasic_cdd_single_sine"`. C arguments: `double t_min, double t_max, double base, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_cdd_single_sine" USING
               BY VALUE T-MIN
               BY VALUE T-MAX
               BY VALUE BASE
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### cdd_single_triangle_propagate

**In plain words:** Carries input uncertainties through `cdd_single_triangle` and returns the complete gradient.

**Not in this language:** the C library has no export of this name.

### cdd_single_triangle_u

**In plain words:** Carries input uncertainties through `cdd_single_triangle`.

**Not in this language:** the C library has no export of this name.

### degree_day_energy

**In plain words:** Tells you how much energy a building needs over a period, when you know its heat loss coefficient and the degree days of the period. Use it to estimate a heating bill.
**Inputs:** `ua` (heat loss coefficient, at least 0, for example in W/K), `degree_days` (degree days of the period, at least 0) and `efficiency` (a plain number greater than 0, for example 0.9; it can be above 1).
**Result:** Energy, in the power unit of `ua` times hours (watt hours for W/K and degree days in kelvin).
**It fails when:** An input is not finite, `ua` or `degree_days` is below 0, or `efficiency` is not greater than 0. It also fails when the result is too large to hold.

**COBOL call:** `CALL STATIC "rm_energybasic_degree_day_energy"`. C arguments: `double ua, double degree_days, double efficiency, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_degree_day_energy" USING
               BY VALUE UA
               BY VALUE DEGREE-DAYS
               BY VALUE EFFICIENCY
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### degree_day_energy_batch

**In plain words:** Runs `degree_day_energy` over many inputs in one call.
**Inputs:** `ua`, `degree_days` and `efficiency` (slices of the same length) and `out` (a slice of results, same length).
**Result:** Each lane of `out` holds the result or the error of `degree_day_energy`.
**It fails when:** A slice has the wrong length. A lane fails when the scalar function fails.

**Not in this language:** the C library has no export of this name.

### degree_day_energy_propagate

**In plain words:** Carries input uncertainties through `degree_day_energy` and returns the complete gradient.

**Not in this language:** the C library has no export of this name.

### degree_day_energy_u

**In plain words:** Carries input uncertainties through `degree_day_energy`.

**Not in this language:** the C library has no export of this name.

### degree_day_sum

**In plain words:** Tells you the total degree days of many days, when you know the lowest and the highest temperature of each day. You choose heating or cooling, and you choose the method for one day. Use it for a month or a year of daily data.
**Inputs:** `days` (a list of pairs `[t_min, t_max]`, at least one pair, `t_max` not below `t_min`), `base` (base temperature), `kind` (`Heating` or `Cooling`) and `method` (`Mean`, `MetOffice` or `SingleSine`). The temperatures are finite and in one unit.
**Result:** The sum of the degree days of all days, in the unit of the inputs.
**It fails when:** The list is empty. It also fails with the error of the daily function for the first day that is not valid. It fails when a sum is too large to hold.

**COBOL call:** `CALL STATIC "rm_energybasic_degree_day_sum"`. C arguments: `const double *days, size_t n, double base, int32_t kind, int32_t method, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_degree_day_sum" USING
               BY REFERENCE DAYS
               BY VALUE N
               BY VALUE BASE
               BY VALUE KIND
               BY VALUE METHOD
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### enhanced_flow

**In plain words:** Tells you the air flow that leaks into a building, when you know its flow coefficient and exponent. It counts both the temperature difference and the wind. Use it after a blower-door fit.
**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients, at least 0) and `shelter` (how much nearby objects slow the wind, at least 0). All are finite.
**Result:** An air flow, in the flow unit of `c`.
**It fails when:** An input is not finite, `n` is not in the range 0 to 1 (0 excluded), or `c`, `wind`, `c_stack`, `c_wind` or `shelter` is below 0. It also fails when the result is not finite.

**COBOL call:** `CALL STATIC "rm_energybasic_enhanced_flow"`. C arguments: `double c, double n, double dt, double wind, double c_stack, double c_wind, double shelter, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_enhanced_flow" USING
               BY VALUE C
               BY VALUE N
               BY VALUE DT
               BY VALUE WIND
               BY VALUE C-STACK
               BY VALUE C-WIND
               BY VALUE SHELTER
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### enhanced_flow_propagate

**In plain words:** Carries input uncertainties through `enhanced_flow` and returns the complete gradient.

**Not in this language:** the C library has no export of this name.

### enhanced_flow_u

**In plain words:** Carries input uncertainties through `enhanced_flow`.

**Not in this language:** the C library has no export of this name.

### hdd_double_sine

**In plain words:** Tells you how many heating degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs.
**It fails when:** An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite.

**COBOL call:** `CALL STATIC "rm_energybasic_hdd_double_sine"`. C arguments: `double t_min, double t_max, double t_min_next, double base, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_hdd_double_sine" USING
               BY VALUE T-MIN
               BY VALUE T-MAX
               BY VALUE T-MIN-NEXT
               BY VALUE BASE
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### hdd_double_triangle_propagate

**In plain words:** Carries input uncertainties through `hdd_double_triangle` and returns the complete gradient.

**Not in this language:** the C library has no export of this name.

### hdd_double_triangle_u

**In plain words:** Carries input uncertainties through `hdd_double_triangle`.

**Not in this language:** the C library has no export of this name.

### hdd_hourly

**In plain words:** Tells you how many heating degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
**Inputs:** `temps` (hourly temperatures, at least one, all finite) and `base` (base temperature, finite). Both are in the same temperature unit.
**Result:** Degree days, in the unit of the inputs. It is the sum of the hourly shortfalls divided by 24.
**It fails when:** The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold.

**COBOL call:** `CALL STATIC "rm_energybasic_hdd_hourly"`. C arguments: `const double *temps, size_t n, double base, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_hdd_hourly" USING
               BY REFERENCE TEMPS
               BY VALUE N
               BY VALUE BASE
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### hdd_mean

**In plain words:** Tells you how many heating degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the day is warmer than the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.

**COBOL call:** `CALL STATIC "rm_energybasic_hdd_mean"`. C arguments: `double t_min, double t_max, double base, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_hdd_mean" USING
               BY VALUE T-MIN
               BY VALUE T-MAX
               BY VALUE BASE
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### hdd_mean_propagate

**In plain words:** Carries input uncertainties through `hdd_mean` and returns the complete gradient.

**Not in this language:** the C library has no export of this name.

### hdd_mean_u

**In plain words:** Carries input uncertainties through `hdd_mean`.

**Not in this language:** the C library has no export of this name.

### hdd_met_office

**In plain words:** Tells you how many heating degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or above the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.

**COBOL call:** `CALL STATIC "rm_energybasic_hdd_met_office"`. C arguments: `double t_min, double t_max, double base, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_hdd_met_office" USING
               BY VALUE T-MIN
               BY VALUE T-MAX
               BY VALUE BASE
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### hdd_met_office_propagate

**In plain words:** Carries input uncertainties through `hdd_met_office` and returns the complete gradient.

**Not in this language:** the C library has no export of this name.

### hdd_met_office_u

**In plain words:** Carries input uncertainties through `hdd_met_office`.

**Not in this language:** the C library has no export of this name.

### hdd_monthly_erbs

**In plain words:** Tells you how many heating degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
**Inputs:** `t_mean` (mean temperature of the month, finite), `sigma` (standard deviation of the daily mean temperatures, greater than 0), `base` (base temperature, finite) and `days` (number of days in the month, greater than 0). The temperatures are in one unit.
**Result:** Degree days for the whole month, in the unit of the temperatures.
**It fails when:** `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold.

**COBOL call:** `CALL STATIC "rm_energybasic_hdd_monthly_erbs"`. C arguments: `double t_mean, double sigma, double base, double days, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_hdd_monthly_erbs" USING
               BY VALUE T-MEAN
               BY VALUE SIGMA
               BY VALUE BASE
               BY VALUE DAYS
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### hdd_single_sine

**In plain words:** Tells you how many heating degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or below `t_min`.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite.

**COBOL call:** `CALL STATIC "rm_energybasic_hdd_single_sine"`. C arguments: `double t_min, double t_max, double base, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_hdd_single_sine" USING
               BY VALUE T-MIN
               BY VALUE T-MAX
               BY VALUE BASE
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### hdd_single_triangle_propagate

**In plain words:** Carries input uncertainties through `hdd_single_triangle` and returns the complete gradient.

**Not in this language:** the C library has no export of this name.

### hdd_single_triangle_u

**In plain words:** Carries input uncertainties through `hdd_single_triangle`.

**Not in this language:** the C library has no export of this name.

### leakage_area

**In plain words:** Tells you the size of one hole that leaks as much air as all the gaps of a building, when you know the coefficient and exponent of the building. Use it to state the leakage of a building as one area.
**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dp_ref` (reference pressure difference, greater than 0, for example 4 Pa), `rho` (air density, greater than 0) and `cd` (discharge coefficient, greater than 0; use 1 for an effective leakage area).
**Result:** An area, in square metres when flows are in m^3/s, pressures in Pa and density in kg/m^3.
**It fails when:** An input is not finite, `c` is below 0, `n` is not in the range 0 to 1 (0 excluded), or `dp_ref`, `rho` or `cd` is not greater than 0. It also fails when the area is too large to hold.

**COBOL call:** `CALL STATIC "rm_energybasic_leakage_area"`. C arguments: `double c, double n, double dp_ref, double rho, double cd, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_leakage_area" USING
               BY VALUE C
               BY VALUE N
               BY VALUE DP-REF
               BY VALUE RHO
               BY VALUE CD
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### power_law_fit

**In plain words:** Finds the flow coefficient and the exponent of a building from blower-door measurements. Use it when you have pairs of pressure difference and air flow. The result also says how well the line fits.
**Inputs:** `dp` (measured pressure differences, at least 2, all finite and greater than 0, not all equal) and `q` (measured flows in the same order, same length, all finite and greater than 0).
**Result:** A `PowerLawFit` with `c` (flow at a pressure difference of 1), `n` (exponent) and `r_squared` (a number from 0 to 1; 1 is a perfect fit).
**It fails when:** There are fewer than 2 points, the lists differ in length, a value is not finite or not greater than 0, or all pressures are equal. It also fails when a result is not finite.

**COBOL call:** `CALL STATIC "rm_energybasic_power_law_fit"`. C arguments: `const double *dp, size_t dp_len, const double *q, size_t q_len, rm_energybasic_fit_result *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_power_law_fit" USING
               BY REFERENCE DP
               BY VALUE DP-LEN
               BY REFERENCE Q
               BY VALUE Q-LEN
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### power_law_flow

**In plain words:** Tells you how much air flows through the leaks of a building at a given pressure difference. You need the coefficient and the exponent of the building. Use it after a blower-door fit.
**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1) and `dp` (pressure difference, finite, can be negative, for example in Pa).
**Result:** The air flow. It has the sign of `dp` and it is 0 when `dp` is 0.
**It fails when:** An input is not finite, `c` is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the flow is too large to hold.

**COBOL call:** `CALL STATIC "rm_energybasic_power_law_flow"`. C arguments: `double c, double n, double dp, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_power_law_flow" USING
               BY VALUE C
               BY VALUE N
               BY VALUE DP
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### rc1_heat_for_setpoint

**In plain words:** Tells you how much heat you must add during one step to bring a room to a wanted temperature at the end of the step. Use it to size a heater for a simple model.
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `c` (heat capacity, greater than 0, for example in J/K), `dt` (length of the step, greater than 0, for example in s), `t0` (start temperature), `t_out` (outside temperature) and `t_set` (wanted temperature at the end). All are finite.
**Result:** A constant heat input, for example in W. A negative value means cooling.
**It fails when:** An input is not finite, or `r`, `c` or `dt` is not greater than 0. It also fails when the heat is too large to hold, for example when `dt` is very small.

**COBOL call:** `CALL STATIC "rm_energybasic_rc1_heat_for_setpoint"`. C arguments: `double r, double c, double dt, double t0, double t_out, double t_set, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_rc1_heat_for_setpoint" USING
               BY VALUE R
               BY VALUE C
               BY VALUE DT
               BY VALUE T0
               BY VALUE T-OUT
               BY VALUE T-SET
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### rc1_steady

**In plain words:** Tells you the temperature that a room reaches in the end, when the outside temperature and the heat input stay the same. Use it to see where a simple model settles.
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `t_out` (outside temperature, finite) and `q` (heat input, finite, for example in W; negative means cooling).
**Result:** A temperature, in the unit of `t_out`.
**It fails when:** `r` is not finite or not greater than 0, or `t_out` or `q` is not finite. It also fails when the result is too large to hold.

**COBOL call:** `CALL STATIC "rm_energybasic_rc1_steady"`. C arguments: `double r, double t_out, double q, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_rc1_steady" USING
               BY VALUE R
               BY VALUE T-OUT
               BY VALUE Q
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### rc1_step

**In plain words:** Tells you the temperature of a room after some time, when the outside temperature and the heat input stay the same. Use it to step a simple model forward in time.
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `c` (heat capacity, greater than 0, for example in J/K), `dt` (length of the step, at least 0, for example in s), `t0` (start temperature), `t_out` (outside temperature) and `q` (heat input, for example in W). All are finite.
**Result:** The temperature at the end of the step, in the unit of `t0`.
**It fails when:** An input is not finite, `r` or `c` is not greater than 0, or `dt` is below 0. It also fails when the result is not finite.

**COBOL call:** `CALL STATIC "rm_energybasic_rc1_step"`. C arguments: `double r, double c, double dt, double t0, double t_out, double q, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_rc1_step" USING
               BY VALUE R
               BY VALUE C
               BY VALUE DT
               BY VALUE T0
               BY VALUE T-OUT
               BY VALUE Q
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### rc1_time_constant

**In plain words:** Tells you how fast a room or a wall reacts to a change in outside temperature. A large value means a slow reaction. Use it to judge how fast a simple building part warms or cools.
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W) and `c` (heat capacity, greater than 0, for example in J/K).
**Result:** A time, in seconds when you use the units above.
**It fails when:** `r` or `c` is not finite or not greater than 0. It also fails when the product is too large to hold.

**COBOL call:** `CALL STATIC "rm_energybasic_rc1_time_constant"`. C arguments: `double r, double c, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_rc1_time_constant" USING
               BY VALUE R
               BY VALUE C
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### sherman_grimsrud_flow

**In plain words:** Tells you the air flow that leaks into a building, when you know its effective leakage area, the indoor-outdoor temperature difference and the wind speed. Use it when you have no blower-door fit.
**Inputs:** `ela` (effective leakage area, at least 0), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients for the stack and the wind effect, at least 0). All are finite and in units that agree with your coefficients.
**Result:** An air flow, in the flow unit of your coefficients.
**It fails when:** An input is not finite, or `ela`, `wind`, `c_stack` or `c_wind` is below 0. It also fails when the result is not finite.

**COBOL call:** `CALL STATIC "rm_energybasic_sherman_grimsrud_flow"`. C arguments: `double ela, double dt, double wind, double c_stack, double c_wind, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_sherman_grimsrud_flow" USING
               BY VALUE ELA
               BY VALUE DT
               BY VALUE WIND
               BY VALUE C-STACK
               BY VALUE C-WIND
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### sherman_grimsrud_flow_propagate

**In plain words:** Carries input uncertainties through `sherman_grimsrud_flow` and returns the complete gradient.

**Not in this language:** the C library has no export of this name.

### sherman_grimsrud_flow_u

**In plain words:** Carries input uncertainties through `sherman_grimsrud_flow`.

**Not in this language:** the C library has no export of this name.

### stack_pressure

**In plain words:** Tells you the pressure that warm air makes when it rises in a building. Use it when you want to know what pushes air through the gaps on a cold day.
**Inputs:** `rho_out` (outside air density, greater than 0, for example in kg/m^3), `g` (gravity, greater than 0, for example 9.81 m/s^2), `height` (height above the neutral level, finite, can be negative, for example in m), `t_in` and `t_out` (inside and outside absolute temperatures, greater than 0, for example in kelvin).
**Result:** A pressure difference, in pascals when you use the units above.
**It fails when:** An input is not finite, or `rho_out`, `g`, `t_in` or `t_out` is not greater than 0. It also fails when the result is too large to hold.

**COBOL call:** `CALL STATIC "rm_energybasic_stack_pressure"`. C arguments: `double rho_out, double g, double height, double t_in, double t_out, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_stack_pressure" USING
               BY VALUE RHO-OUT
               BY VALUE G
               BY VALUE HEIGHT
               BY VALUE T-IN
               BY VALUE T-OUT
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### superpose_flows

**In plain words:** Tells you the total air flow when the stack effect and the wind work together. Use it when you know the flow that each one makes alone.
**Inputs:** `q_stack` (flow from the stack effect, at least 0), `q_wind` (flow from the wind, at least 0, same unit), `n` (flow exponent, greater than 0 and at most 1) and `b` (interaction factor, finite, your own choice).
**Result:** The combined flow, in the unit of the inputs. With no wind it equals `q_stack`.
**It fails when:** An input is not finite, a flow is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the sum inside the power is negative or the result is too large to hold.

**COBOL call:** `CALL STATIC "rm_energybasic_superpose_flows"`. C arguments: `double q_stack, double q_wind, double n, double b, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_superpose_flows" USING
               BY VALUE Q-STACK
               BY VALUE Q-WIND
               BY VALUE N
               BY VALUE B
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### two_node_steady

**In plain words:** Tells you the final temperatures of the air and of the mass in a room, when the outside temperature and the heat inputs stay the same. Use it to see where a two-node model settles.
**Inputs:** `net` (the `TwoNode` value), `t_out` (outside temperature), `q_air` (heat input to the air, for example in W) and `q_mass` (heat input to the mass, for example in W). All are finite.
**Result:** A pair `[air, mass]` of temperatures, in the unit of `t_out`.
**It fails when:** An input is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite.

**COBOL call:** `CALL STATIC "rm_energybasic_two_node_steady"`. C arguments: `const rm_energybasic_two_node *net, double t_out, double q_air, double q_mass, double out[2], rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_two_node_steady" USING
               BY REFERENCE NET
               BY VALUE T-OUT
               BY VALUE Q-AIR
               BY VALUE Q-MASS
               BY VALUE OUT[2]
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### two_node_step

**In plain words:** Tells you the temperatures of the air and of the mass after some time, when the outside temperature and the heat inputs stay the same. Use it to step a two-node model forward in time.
**Inputs:** `net` (the `TwoNode` value), `dt` (length of the step, at least 0, for example in s), `state` (the start temperatures `[air, mass]`), `t_out` (outside temperature), `q_air` and `q_mass` (heat inputs, for example in W). All are finite.
**Result:** A pair `[air, mass]` of temperatures at the end of the step.
**It fails when:** An input is not finite, a capacity is not greater than 0, a conductance is below 0, or `dt` is below 0. It also fails when a node has no path to the outside, or a result is not finite.

**COBOL call:** `CALL STATIC "rm_energybasic_two_node_step"`. C arguments: `const rm_energybasic_two_node *net, double dt, const double state[2], double t_out, double q_air, double q_mass, double out[2], rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_two_node_step" USING
               BY REFERENCE NET
               BY VALUE DT
               BY VALUE STATE[2]
               BY VALUE T-OUT
               BY VALUE Q-AIR
               BY VALUE Q-MASS
               BY VALUE OUT[2]
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### two_node_time_constants

**In plain words:** Tells you how fast a two-node model reacts. It gives one slow time and one fast time. Use it to see how long the air and the mass need to settle.
**Inputs:** `net` (the `TwoNode` value, all fields finite).
**Result:** A pair `[long, short]` of times, in seconds when you use J/K and W/K.
**It fails when:** A field is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite.

**COBOL call:** `CALL STATIC "rm_energybasic_two_node_time_constants"`. C arguments: `const rm_energybasic_two_node *net, double out[2], rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_two_node_time_constants" USING
               BY REFERENCE NET
               BY VALUE OUT[2]
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### ua_from_energy

**In plain words:** Tells you the heat loss coefficient of a building, when you know the energy that it used and the degree days of the same period. Use it to learn about a building from its energy meter.
**Inputs:** `energy` (energy used, at least 0, for example in Wh), `degree_days` (degree days of the same period, greater than 0) and `efficiency` (a plain number greater than 0; it can be above 1).
**Result:** The heat loss coefficient. Wh and kelvin days give W/K.
**It fails when:** An input is not finite, `energy` is below 0, or `degree_days` or `efficiency` is not greater than 0. It also fails when the result is not finite.

**COBOL call:** `CALL STATIC "rm_energybasic_ua_from_energy"`. C arguments: `double energy, double degree_days, double efficiency, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_ua_from_energy" USING
               BY VALUE ENERGY
               BY VALUE DEGREE-DAYS
               BY VALUE EFFICIENCY
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

### ua_from_energy_batch

**In plain words:** Runs `ua_from_energy` over many inputs in one call.
**Inputs:** `energy`, `degree_days` and `efficiency` (slices of the same length) and `out` (a slice of results, same length).
**Result:** Each lane of `out` holds the result or the error of `ua_from_energy`.
**It fails when:** A slice has the wrong length. A lane fails when the scalar function fails.

**Not in this language:** the C library has no export of this name.

### ua_from_energy_propagate

**In plain words:** Carries input uncertainties through `ua_from_energy` and returns the complete gradient.

**Not in this language:** the C library has no export of this name.

### ua_from_energy_u

**In plain words:** Carries input uncertainties through `ua_from_energy`.

**Not in this language:** the C library has no export of this name.

### wind_pressure

**In plain words:** Tells you the pressure that wind puts on a wall. Use it when you want to know what pushes air through the gaps on a windy day.
**Inputs:** `rho` (air density, greater than 0, for example in kg/m^3), `cp` (wind pressure coefficient, a plain number that you choose; it can be negative) and `speed` (wind speed, at least 0, for example in m/s).
**Result:** A pressure difference, in pascals when you use the units above.
**It fails when:** An input is not finite, `rho` is not greater than 0, or `speed` is below 0. It also fails when the result is too large to hold.

**COBOL call:** `CALL STATIC "rm_energybasic_wind_pressure"`. C arguments: `double rho, double cp, double speed, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_wind_pressure" USING
               BY VALUE RHO
               BY VALUE CP
               BY VALUE SPEED
               BY REFERENCE OUT
               BY REFERENCE DETAIL
               RETURNING STATUS-CODE
```

## New in this release

These functions are checked against the reference files in `tests/data/` by `bash cobol/test/run_series.sh`.

### temperature_bins
**In plain words:** Counts hours of hourly temperatures into equal bins of temperature. Use it to turn a year of hourly data into a short table for the bin method.
**Inputs:** `temps` (hourly temperatures), `lowest` (lower edge of the first bin) and `width` (bin width, above 0), all in the same temperature unit. `out` holds the hours of each bin and its length is the number of bins. Hours that already stand in `out` are kept and added to.
**Result:** One hour is added to a bin for each temperature. A temperature below the first bin or above the last one goes into the end bin. The result is in `out`, in hours.
**It fails when:** A temperature or `lowest` is not finite, `width` is not above 0, or a count in `out` is not finite or is negative. An interior edge that overflows gives No Value. `out` is not changed after an error.
**Example:** temperatures -1, 1 and 9 with `lowest` 0 and `width` 1 fill two bins: `out` is 1 and 2 hours (test: `bins.tsv`, 50 rows).

### degree_days_from_bins
**In plain words:** Gives the degree days of a period from a table of bin temperatures and the hours of each bin. It is the bin method for degree days.
**Inputs:** `bin_temps` (one temperature for each bin), `hours` (hours in each bin, 0 or more, the same length), `base` (base temperature) and `kind` (0 heating, 1 cooling).
**Result:** Degree days, in the unit of the temperatures: the sum of hours times the distance from the base, divided by 24.
**It fails when:** A list is empty or the lists differ in length, a value is not finite, or an hour count is negative. An overflow gives No Value.
**Example:** one bin of 10 degrees for 24 hours with base 18 gives 8 heating degree days (test: `bins.tsv`, 46 rows).

### bin_energy
**In plain words:** Gives the heating energy of a building from a table of bin temperatures and hours. Use it for the bin method of a yearly estimate.
**Inputs:** `bin_temps` and `hours` as above, `ua` (heat loss in W/K, 0 or more), `balance` (balance temperature) and `efficiency` (above 0, for example 0.85).
**Result:** Energy in watt hours, when `hours` is in hours and `ua` in W/K: the sum of hours times `ua` times the drop below `balance`, divided by `efficiency`.
**It fails when:** A list is empty or the lists differ in length, a value is not finite, `ua` or an hour count is negative, or `efficiency` is not above 0. An overflow gives No Value.
**Example:** 10 degrees for 24 hours, `ua` 2, `balance` 18 and `efficiency` 0.5 give 768 (test: `bins.tsv`, 53 rows).

### ach_from_decay_series
**In plain words:** Finds the air changes per hour of a room from a series of tracer gas readings that fall with time. It fits a straight line to the logarithm of the readings.
**Inputs:** `times` (hours, rising), `conc` (concentration at each time, same unit as `c_out`, same length as `times`) and `c_out` (outdoor concentration).
**Result:** Air changes per hour (1/h).
**It fails when:** A list has fewer than 2 values, the lists differ in length, a value is not finite, times do not rise, or a reading is not above `c_out`.
**Example:** times 0 and 0.3125 hours, readings 1600 and 1572.2020299400745 ppm and `c_out` 400 give 0.075 air changes per hour (test: `tracer_gas.tsv`, 17 rows).

### degree_day_regression
**In plain words:** Fits a straight line of energy against degree days for one base temperature. The slope is the heat loss for each degree day.
**Inputs:** `t_mean` (mean temperature of each period), `energy` (energy of each period, same length), `base` (base temperature) and `kind` (0 heating, 1 cooling).
**Result:** Three numbers: `intercept` (energy with no degree days), `slope` (energy for each degree day) and `r_squared` (fit, 0 to 1).
**It fails when:** A list has fewer than 2 values or the lists differ in length, a value is not finite, or all degree days are equal (No Value).
**Example:** `t_mean` 5, 10, 20, `energy` 23, 13, 3 and base 15 give intercept 3, slope 2 and r squared 1 (test: `variable_base.tsv`, 74 rows).

### variable_base_fit
**In plain words:** Searches the base temperature that fits the energy data best. It tries `steps` bases from `base_lo` to `base_hi`.
**Inputs:** `t_mean`, `energy` and `kind` as above, `base_lo` and `base_hi` (the search range, `base_lo` below `base_hi`) and `steps` (2 or more).
**Result:** Four numbers: the best `base`, then `intercept`, `slope` and `r_squared` at that base.
**It fails when:** An input is not finite, the range is empty, `steps` is below 2, or no base gives a fit (No Value).
**Example:** `t_mean` 0, 5, 10, 14, 18, 22 and `energy` 33, 23, 13, 5, 3, 3 with the range 5 to 25 in 20 steps give a base near 18 and r squared above 0.9 (test: `variable_base.tsv`).

### neutral_level
**In plain words:** Finds the height of the neutral level of a building: the height where the air pressure inside equals the pressure outside. Below it air flows in. Above it air flows out (or the other way round when it is warmer outside).
**Inputs:** `leaks` (a table of records of three numbers: height `z` in metres, flow coefficient `c`, and flow exponent `n` between 0.5 and 1), `rho_out` (outdoor air density, kg/m3), `g` (gravity, m/s2), `t_in` and `t_out` (temperatures in kelvin).
**Result:** The height of the neutral level in metres, in `out`.
**It fails when:** A leak record, `rho_out`, `g` or a temperature is not allowed or not finite, `n` is outside its range, or `c` is negative. When no neutral level exists, the call gives No Value.
**Example:** `rho_out` 1.2, `g` 9.81, `t_in` 300, `t_out` 280 and two leaks at -3 m (c 0.01, n 0.5) and -1 m (c 0.02, n 0.6) give a level of -1.4680 m (test: `neutral_level.tsv`).

### stack_flows
**In plain words:** Gives the air flow through each leak of a building when only the stack effect (the difference of temperature) drives the air. It also gives the total inflow.
**Inputs:** The same inputs as `neutral_level`, and `out` (a table with one place for each leak).
**Result:** `out` holds the flow of each leak in m3/s (positive means in) and the separate result `inflow` is the total of the flows that go in, in m3/s.
**It fails when:** Same as `neutral_level`. The length of `out` must be the number of leaks.
**Example:** the leaks of the example above, with `t_in` 280 and `t_out` 300 and a third leak at 1 m, give an inflow of 0.03069 m3/s (test: `neutral_level.tsv`).

### rc_network_steady
**In plain words:** Gives the steady temperature of each node in a network of up to 8 nodes, each with a heat store, joined by heat conductances, when heat flows have stayed constant for a long time.
**Inputs:** `n` (number of nodes, 1 to 8), `capacitance` (J/K, one per node), `g_out` (W/K, node to outside, one per node), `g` (W/K, an n by n table in row order, symmetric, zero on the diagonal), `t_out` (outdoor temperature, deg C) and `heat` (W, one per node).
**Result:** `out` holds the steady temperature of each node in deg C.
**It fails when:** `n` is 0 or above 8, an input is not finite, a conductance or capacitance is negative, or no steady state exists (No Value).
**Example:** Three nodes with `t_out` -5 and `heat` 500, 0 and 100 give 4.7203, 4.6737 and 4.4988 deg C (test: `rc_network.tsv`).

### rc_network_time_constants
**In plain words:** Gives the time constants of the network: how fast each mode of the network settles.
**Inputs:** `n`, `capacitance`, `g_out` and `g` as for `rc_network_steady`.
**Result:** `out` holds `n` time constants in seconds, from the largest to the smallest.
**It fails when:** Same as `rc_network_steady`.
**Example:** The five-node network of the test file gives 6743816.34 s as its largest time constant (test: `rc_network.tsv`).

### rc_network_step_exact
**In plain words:** Moves the node temperatures forward by one time step. The step is exact for constant inputs.
**Inputs:** `n`, `capacitance`, `g_out`, `g`, `dt` (s, zero or more), `state` (node temperatures, deg C), `t_out` (deg C) and `heat` (W, one per node).
**Result:** `out` holds the node temperatures after `dt`, in deg C.
**It fails when:** `dt` is negative, or as for `rc_network_steady`.
**Example:** The three-node network of the steady example, from 20, 15 and 10 deg C with `dt` 3600 s, gives 13.2963, 14.5609 and 10.1214 deg C (test: `rc_network.tsv`).

### rc_network_step_cn
**In plain words:** The same step with the Crank-Nicolson method. It is stable for any step and a little less exact than the exact step.
**Inputs:** The same as `rc_network_step_exact`.
**Result:** `out` holds the node temperatures after `dt`, in deg C.
**It fails when:** Same as `rc_network_step_exact`.
**Example:** The same inputs give 10.0469, 14.7017 and 10.1210 deg C (test: `rc_network.tsv`).

### iso13790_5r1c_step_exact
**In plain words:** Moves a building of the ISO 13790 5R1C model forward by one step. The step is exact for constant inputs.
**Inputs:** `building` (a record of six numbers: `h_ve`, `h_is`, `h_w`, `h_ms`, `h_em` in W/K and `c_m` in J/K), `dt` (s), `mass` (the mass temperature at the start, deg C) and `input` (a record of five numbers: `t_sup` and `t_ext` in deg C, `phi_air`, `phi_surface` and `phi_mass` in W).
**Result:** A record of four temperatures in deg C: `mass_end`, `mass_mean`, `surface` and `air`.
**It fails when:** `dt` is negative, a conductance or the capacity is not positive, or an input is not finite.
**Example:** The building of the test file with `dt` 3600 s, `mass` 20 deg C, `t_sup` -5, `t_ext` -5 and the gains 200, 300 and 250 W gives an air temperature of 17.5522 deg C (test: `iso13790.tsv`).

### iso13790_5r1c_step_cn
**In plain words:** The same step with the Crank-Nicolson method.
**Inputs:** The same as `iso13790_5r1c_step_exact`.
**Result:** The same four temperatures. For the example of the exact step the air temperature is 17.5542 deg C.
**It fails when:** Same as `iso13790_5r1c_step_exact`.
**Example:** See the exact step (test: `iso13790.tsv`).

### iso13790_5r1c_demand_cn
**In plain words:** Gives the heat power that keeps the air at a set temperature over one step.
**Inputs:** The same as `iso13790_5r1c_step_exact`, and `set_air` (the wanted air temperature, deg C).
**Result:** The power in W. A positive value is heating. A negative value is cooling.
**It fails when:** Same as `iso13790_5r1c_step_exact`.
**Example:** The example of the exact step with `set_air` 21 deg C gives 2284.33 W (test: `iso13790.tsv`).

### iso13790_gain_split
**In plain words:** Splits the internal and solar heat gains of a room into the three nodes of the ISO 13790 5R1C model: air, surface and mass.
**Inputs:** `phi_int` and `phi_sol` (W), `air_fraction` (0 to 1, the part of the internal gain that goes to the air), `a_m` (effective mass area, m2), `a_t` (total surface area, m2, `a_m` at most `a_t`), `h_w` (W/K, 0 or more) and `h_surface` (W/(m2 K), more than 0). You give all seven as numbers. The library has no default for them.
**Result:** `out` holds three numbers in W: air, surface and mass. A part `h_w / (h_surface * a_t)` of the rest goes to no node.
**It fails when:** An input is not finite, `air_fraction` is outside 0 to 1, `a_m` or `a_t` is not positive, `a_m` is more than `a_t`, `h_w` is negative or `h_surface` is not positive. The call gives a status other than 0 and names the first bad input.
**Example:** `phi_int` 1000, `phi_sol` 0, `air_fraction` 0.25, `a_m` 100, `a_t` 500, `h_w` 0 and `h_surface` 8 give 250, 600 and 150 W (test: `iso13790.tsv`, row `split`, run by `cobol/test/funcs.cob`).

### rc1_simulate
**In plain words:** Runs a one-node model (one resistance, one heat store) over a series of steps and gives the temperature after each step.
**Inputs:** `r` (K/W), `c` (J/K), `dt` (s), `t0` (the start temperature, deg C), `t_out` (a table of outdoor temperatures, deg C, one per step), `q` (a table of heat inputs in W, one per step) and `out` (a table with one place for each step).
**Result:** `out` holds the temperature after each step in deg C.
**It fails when:** An input is not finite, `r`, `c` or `dt` is not positive, the tables have different lengths, or `out` is too short.
**Example:** `r` 0.002, `c` 200000, `dt` 60, `t0` -5, one step with `t_out` 10 and `q` 110 gives -2.8800 deg C (test: `rc1_series.tsv`).

### rc1_heat_for_setpoints
**In plain words:** Gives the heat power that is needed in each step to reach a set temperature at the end of the step.
**Inputs:** `r`, `c`, `dt` and `t0` as for `rc1_simulate`, `t_out` (a table, deg C), `t_set` (a table of set temperatures, deg C) and `out` (a table with one place for each step).
**Result:** `out` holds the power of each step in W. Negative means cooling.
**It fails when:** Same as `rc1_simulate`.
**Example:** The values of the example above with `t_set` -3 give -320.84 W for the step (test: `rc1_series.tsv`).

### two_node_simulate
**In plain words:** Runs a model with an air node and a mass node over a series of steps.
**Inputs:** `net` (a record of five numbers: `c_air` and `c_mass` in J/K, `g_air_out`, `g_air_mass` and `g_mass_out` in W/K), `dt` (s), `state` (the air and mass temperatures at the start, deg C), `t_out`, `q_air` and `q_mass` (tables with one value for each step, deg C and W) and `out` (a table of pairs, air then mass, one pair for each step).
**Result:** `out` holds the air and mass temperature after each step in deg C.
**It fails when:** An input is not finite, `dt` is negative, the tables differ in length, or the network has no path to the outside (No Value).
**Example:** `c_air` 1000000, `c_mass` 10000000, `g_air_out` 100, `g_air_mass` 500, `g_mass_out` 0, `dt` 0.1, `state` 20 and -5, `t_out` -4, no heat gives an air temperature of 19.99851 deg C (test: `rc2_series.tsv`).

### degree_days_hitchin_months
**In plain words:** Adds up the degree days of many months with the Hitchin method. The method gives the degree days of one month from the mean temperature of the month.
**Inputs:** `months` (a table of pairs: the mean temperature in deg C and the number of days), `base` (deg C), `k` (the spread of the day temperatures, in K, above 0) and `kind` (0 heating, 1 cooling).
**Result:** The total degree days in K days.
**It fails when:** An input is not finite, `k` is not above 0, or a month has no days.
**Example:** One month with a mean of -60 deg C, 28 days, base 0 and `k` 0.2 gives 1680.01 K days (test: `hitchin.tsv`).

### cdd_double_sine_horizontal

Cooling degree days with an upper cutoff. Give the daily minimum, maximum, next minimum for the double sine form, base and upper cutoff in the C argument order below. Temperatures use one unit; upper must be greater than base, and minimums must not exceed the maximum. Inputs must be finite.

**COBOL call:** `CALL STATIC "rm_energybasic_cdd_double_sine_horizontal"`. C arguments: `double t_min, double t_max, double t_min_next, double base, double upper, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_cdd_double_sine_horizontal" USING
               BY VALUE T-MIN
               BY VALUE T-MAX
               BY VALUE T-MIN-NEXT
               BY VALUE BASE
               BY VALUE UPPER
               BY REFERENCE OUT
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-CODE
```

### cdd_double_sine_horizontal_u

**In plain words:** Carries input uncertainties through `cdd_double_sine_horizontal`.

Use `COPY RMEBUDAT` and `COPY RMEBUNC`. Move the input values to `UNC-V` and their standard deviations to `UNC-S`, in the order of the plain call. Then `PERFORM CDD-DOUBLE-SINE-HORIZONTAL-U`. This paragraph calls `rm_energybasic_cdd_double_sine_horizontal_propagate`; it gives the measured result in `UNC-O(1)`, `UNC-OS(1)` and `UNC-ON(1)`, and its gradient in `UNC-G`. See [Measured inputs and notes](#measured-inputs-and-notes) for correlation and status handling.

### cdd_double_sine_vertical

Cooling degree days with an upper cutoff. Give the daily minimum, maximum, next minimum for the double sine form, base and upper cutoff in the C argument order below. Temperatures use one unit; upper must be greater than base, and minimums must not exceed the maximum. Inputs must be finite.

**COBOL call:** `CALL STATIC "rm_energybasic_cdd_double_sine_vertical"`. C arguments: `double t_min, double t_max, double t_min_next, double base, double upper, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_cdd_double_sine_vertical" USING
               BY VALUE T-MIN
               BY VALUE T-MAX
               BY VALUE T-MIN-NEXT
               BY VALUE BASE
               BY VALUE UPPER
               BY REFERENCE OUT
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-CODE
```

### cdd_double_sine_vertical_u

**In plain words:** Carries input uncertainties through `cdd_double_sine_vertical`.

Use `COPY RMEBUDAT` and `COPY RMEBUNC`. Move the input values to `UNC-V` and their standard deviations to `UNC-S`, in the order of the plain call. Then `PERFORM CDD-DOUBLE-SINE-VERTICAL-U`. This paragraph calls `rm_energybasic_cdd_double_sine_vertical_propagate`; it gives the measured result in `UNC-O(1)`, `UNC-OS(1)` and `UNC-ON(1)`, and its gradient in `UNC-G`. See [Measured inputs and notes](#measured-inputs-and-notes) for correlation and status handling.

### cdd_monthly_hitchin

Monthly degree days from the mean temperature, base, positive Hitchin coefficient `k` and positive number of days. Inputs must be finite; temperatures use one unit. The result is in degree days.

**COBOL call:** `CALL STATIC "rm_energybasic_cdd_monthly_hitchin"`. C arguments: `double t_mean, double base, double k, double days, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_cdd_monthly_hitchin" USING
               BY VALUE T-MEAN
               BY VALUE BASE
               BY VALUE K
               BY VALUE DAYS
               BY REFERENCE OUT
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-CODE
```

### cdd_monthly_hitchin_u

**In plain words:** Carries input uncertainties through `cdd_monthly_hitchin`.

Use `COPY RMEBUDAT` and `COPY RMEBUNC`. Move the input values to `UNC-V` and their standard deviations to `UNC-S`, in the order of the plain call. Then `PERFORM CDD-MONTHLY-HITCHIN-U`. This paragraph calls `rm_energybasic_cdd_monthly_hitchin_propagate`; it gives the measured result in `UNC-O(1)`, `UNC-OS(1)` and `UNC-ON(1)`, and its gradient in `UNC-G`. See [Measured inputs and notes](#measured-inputs-and-notes) for correlation and status handling.

### cdd_single_sine_horizontal

Cooling degree days with an upper cutoff. Give the daily minimum, maximum, next minimum for the double sine form, base and upper cutoff in the C argument order below. Temperatures use one unit; upper must be greater than base, and minimums must not exceed the maximum. Inputs must be finite.

**COBOL call:** `CALL STATIC "rm_energybasic_cdd_single_sine_horizontal"`. C arguments: `double t_min, double t_max, double base, double upper, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_cdd_single_sine_horizontal" USING
               BY VALUE T-MIN
               BY VALUE T-MAX
               BY VALUE BASE
               BY VALUE UPPER
               BY REFERENCE OUT
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-CODE
```

### cdd_single_sine_horizontal_u

**In plain words:** Carries input uncertainties through `cdd_single_sine_horizontal`.

Use `COPY RMEBUDAT` and `COPY RMEBUNC`. Move the input values to `UNC-V` and their standard deviations to `UNC-S`, in the order of the plain call. Then `PERFORM CDD-SINGLE-SINE-HORIZONTAL-U`. This paragraph calls `rm_energybasic_cdd_single_sine_horizontal_propagate`; it gives the measured result in `UNC-O(1)`, `UNC-OS(1)` and `UNC-ON(1)`, and its gradient in `UNC-G`. See [Measured inputs and notes](#measured-inputs-and-notes) for correlation and status handling.

### cdd_single_sine_vertical

Cooling degree days with an upper cutoff. Give the daily minimum, maximum, next minimum for the double sine form, base and upper cutoff in the C argument order below. Temperatures use one unit; upper must be greater than base, and minimums must not exceed the maximum. Inputs must be finite.

**COBOL call:** `CALL STATIC "rm_energybasic_cdd_single_sine_vertical"`. C arguments: `double t_min, double t_max, double base, double upper, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_cdd_single_sine_vertical" USING
               BY VALUE T-MIN
               BY VALUE T-MAX
               BY VALUE BASE
               BY VALUE UPPER
               BY REFERENCE OUT
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-CODE
```

### cdd_single_sine_vertical_u

**In plain words:** Carries input uncertainties through `cdd_single_sine_vertical`.

Use `COPY RMEBUDAT` and `COPY RMEBUNC`. Move the input values to `UNC-V` and their standard deviations to `UNC-S`, in the order of the plain call. Then `PERFORM CDD-SINGLE-SINE-VERTICAL-U`. This paragraph calls `rm_energybasic_cdd_single_sine_vertical_propagate`; it gives the measured result in `UNC-O(1)`, `UNC-OS(1)` and `UNC-ON(1)`, and its gradient in `UNC-G`. See [Measured inputs and notes](#measured-inputs-and-notes) for correlation and status handling.

### hdd_monthly_hitchin

Monthly degree days from the mean temperature, base, positive Hitchin coefficient `k` and positive number of days. Inputs must be finite; temperatures use one unit. The result is in degree days.

**COBOL call:** `CALL STATIC "rm_energybasic_hdd_monthly_hitchin"`. C arguments: `double t_mean, double base, double k, double days, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_hdd_monthly_hitchin" USING
               BY VALUE T-MEAN
               BY VALUE BASE
               BY VALUE K
               BY VALUE DAYS
               BY REFERENCE OUT
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-CODE
```

### hdd_monthly_hitchin_u

**In plain words:** Carries input uncertainties through `hdd_monthly_hitchin`.

Use `COPY RMEBUDAT` and `COPY RMEBUNC`. Move the input values to `UNC-V` and their standard deviations to `UNC-S`, in the order of the plain call. Then `PERFORM HDD-MONTHLY-HITCHIN-U`. This paragraph calls `rm_energybasic_hdd_monthly_hitchin_propagate`; it gives the measured result in `UNC-O(1)`, `UNC-OS(1)` and `UNC-ON(1)`, and its gradient in `UNC-G`. See [Measured inputs and notes](#measured-inputs-and-notes) for correlation and status handling.

### heating_energy_from_degree_days

**In plain words:** Tells you the heat and the energy of a year, when you know its degree days already.
**Inputs:** `degree_days_year` in K d (0 or more), `ua` in W/K (0 or more) and `efficiency` (above 0).
**Result:** `(heat_kwh, energy_kwh)`.
**It fails when:** An input is not finite or outside its range, or the result is not finite.

**COBOL call:** `CALL STATIC "rm_energybasic_heating_energy_from_degree_days"`. C arguments: `double degree_days_year, double ua, double efficiency, rm_energybasic_heating_degree_days *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC
               "rm_energybasic_heating_energy_from_degree_days" USING
               BY VALUE DEGREE-DAYS-YEAR
               BY VALUE UA
               BY VALUE EFFICIENCY
               BY REFERENCE RM-HEATING-DEGREE-DAYS
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-CODE
```

`COPY RMEBTYPE` declares the result record in C field order. `RM-HEATING-DEGREE-DAYS` holds `RM-HD-HEAT` and `RM-HD-ENERGY`, both `COMP-2` in kWh.

### heating_energy_year

**In plain words:** Tells you the heating energy of a building for a whole year, when you know the mean outside temperature of each month. Use it to get the complete answer in one call.
**Inputs:** twelve monthly mean temperatures in degC (January first), twelve standard deviations of the daily means in K (above 0), `leap_year`, `t_set` in degC, `gains` in W (0 or more), `ua` in W/K (above 0) and `efficiency` (a fraction above 0; 0.9 for a boiler, about 3 for a heat pump).
**Result:** A record with `base_temperature`, `degree_days`, `degree_days_year`, `energy_kwh_months`, `energy_kwh_year`, `heat_kwh_year` and `mean_power_w`.
**It fails when:** An input is not finite or outside its range. The error names the argument; for the arrays it names the month number. Common mistakes: efficiency 90 for 0.9, and `ua` in kW/K.

**COBOL call:** `CALL STATIC "rm_energybasic_heating_energy_year"`. C arguments: `const double *mean_temperatures, size_t mean_temperatures_len, const double *daily_sigmas, size_t daily_sigmas_len, int32_t leap_year, double t_set, double gains, double ua, double efficiency, rm_energybasic_heating_year *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_heating_energy_year" USING
               BY REFERENCE MEAN-TEMPERATURES
               BY VALUE MEAN-TEMPERATURES-LEN
               BY REFERENCE DAILY-SIGMAS
               BY VALUE DAILY-SIGMAS-LEN
               BY VALUE LEAP-YEAR
               BY VALUE T-SET
               BY VALUE GAINS
               BY VALUE UA
               BY VALUE EFFICIENCY
               BY REFERENCE RM-HEATING-YEAR
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-CODE
```

`COPY RMEBTYPE` declares the result record in C field order. `RM-HEATING-YEAR` holds `RM-HY-BASE`, twelve `RM-HY-DD` values, `RM-HY-DD-YEAR`, twelve `RM-HY-ENERGY-MONTH` values, `RM-HY-ENERGY-YEAR`, `RM-HY-HEAT-YEAR` and `RM-HY-MEAN-POWER`. Both input arrays have length 12; `LEAP-YEAR` is a `PIC S9(9) COMP-5` flag (0 or 1).

### version

Returns a pointer to the library's static, NUL-terminated version text. Declare `VERSION-PTR USAGE POINTER`; set the address of a `PIC X(64)` item in the LINKAGE SECTION to this pointer, then read up to `X"00"`. Do not free the text. This call has no status or detail argument.

```cobol
           CALL STATIC "rm_energybasic_version" RETURNING VERSION-PTR
```

### wind_pressure_at_height

Wind pressure at the target height after scaling the reference speed with the power law. `rho` is positive air density; `cp` is a finite pressure coefficient and may be negative. The reference speed and exponent are nonnegative; both heights are positive. All inputs must be finite. With kg/m^3 and m/s the result is in Pa.

**COBOL call:** `CALL STATIC "rm_energybasic_wind_pressure_at_height"`. C arguments: `double rho, double cp, double speed_ref, double z_ref, double z, double alpha, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_wind_pressure_at_height" USING
               BY VALUE RHO
               BY VALUE CP
               BY VALUE SPEED-REF
               BY VALUE Z-REF
               BY VALUE Z
               BY VALUE ALPHA
               BY REFERENCE OUT
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-CODE
```

### wind_pressure_at_height_u

**In plain words:** Carries input uncertainties through `wind_pressure_at_height`.

Use `COPY RMEBUDAT` and `COPY RMEBUNC`. Move the input values to `UNC-V` and their standard deviations to `UNC-S`, in the order of the plain call. Then `PERFORM WIND-PRESSURE-AT-HEIGHT-U`. This paragraph calls `rm_energybasic_wind_pressure_at_height_propagate`; it gives the measured result in `UNC-O(1)`, `UNC-OS(1)` and `UNC-ON(1)`, and its gradient in `UNC-G`. See [Measured inputs and notes](#measured-inputs-and-notes) for correlation and status handling.

### wind_speed_log_law

Wind speed at the target height using the logarithmic profile. Give a nonnegative reference speed and positive heights. The roughness length `z0` must be positive and below both heights. All inputs must be finite; all lengths use one unit. The result has the speed unit of the reference.

**COBOL call:** `CALL STATIC "rm_energybasic_wind_speed_log_law"`. C arguments: `double speed_ref, double z_ref, double z, double z0, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_wind_speed_log_law" USING
               BY VALUE SPEED-REF
               BY VALUE Z-REF
               BY VALUE Z
               BY VALUE Z0
               BY REFERENCE OUT
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-CODE
```

### wind_speed_log_law_u

**In plain words:** Carries input uncertainties through `wind_speed_log_law`.

Use `COPY RMEBUDAT` and `COPY RMEBUNC`. Move the input values to `UNC-V` and their standard deviations to `UNC-S`, in the order of the plain call. Then `PERFORM WIND-SPEED-LOG-LAW-U`. This paragraph calls `rm_energybasic_wind_speed_log_law_propagate`; it gives the measured result in `UNC-O(1)`, `UNC-OS(1)` and `UNC-ON(1)`, and its gradient in `UNC-G`. See [Measured inputs and notes](#measured-inputs-and-notes) for correlation and status handling.

### wind_speed_power_law

Wind speed at the target height using a power law. Give a nonnegative reference speed, positive reference and target heights, and a nonnegative exponent `alpha`. All inputs must be finite; both heights use one unit. The result has the speed unit of the reference.

**COBOL call:** `CALL STATIC "rm_energybasic_wind_speed_power_law"`. C arguments: `double speed_ref, double z_ref, double z, double alpha, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_wind_speed_power_law" USING
               BY VALUE SPEED-REF
               BY VALUE Z-REF
               BY VALUE Z
               BY VALUE ALPHA
               BY REFERENCE OUT
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-CODE
```

### wind_speed_power_law_u

**In plain words:** Carries input uncertainties through `wind_speed_power_law`.

Use `COPY RMEBUDAT` and `COPY RMEBUNC`. Move the input values to `UNC-V` and their standard deviations to `UNC-S`, in the order of the plain call. Then `PERFORM WIND-SPEED-POWER-LAW-U`. This paragraph calls `rm_energybasic_wind_speed_power_law_propagate`; it gives the measured result in `UNC-O(1)`, `UNC-OS(1)` and `UNC-ON(1)`, and its gradient in `UNC-G`. See [Measured inputs and notes](#measured-inputs-and-notes) for correlation and status handling.

### wind_speed_site

Transfers a weather-station speed to a site and height. Give the nonnegative station speed, positive station height and boundary-layer height, nonnegative station exponent, positive site height, nonnegative site exponent and positive site boundary-layer height. All inputs must be finite; all heights use one unit. The result has the speed unit of the station.

**COBOL call:** `CALL STATIC "rm_energybasic_wind_speed_site"`. C arguments: `double speed_met, double z_met, double alpha_met, double delta_met, double z, double alpha, double delta, double *out, rm_energybasic_error_detail *detail`.

```cobol
           CALL STATIC "rm_energybasic_wind_speed_site" USING
               BY VALUE SPEED-MET
               BY VALUE Z-MET
               BY VALUE ALPHA-MET
               BY VALUE DELTA-MET
               BY VALUE Z
               BY VALUE ALPHA
               BY VALUE DELTA
               BY REFERENCE OUT
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-CODE
```

### wind_speed_site_u

**In plain words:** Carries input uncertainties through `wind_speed_site`.

Use `COPY RMEBUDAT` and `COPY RMEBUNC`. Move the input values to `UNC-V` and their standard deviations to `UNC-S`, in the order of the plain call. Then `PERFORM WIND-SPEED-SITE-U`. This paragraph calls `rm_energybasic_wind_speed_site_propagate`; it gives the measured result in `UNC-O(1)`, `UNC-OS(1)` and `UNC-ON(1)`, and its gradient in `UNC-G`. See [Measured inputs and notes](#measured-inputs-and-notes) for correlation and status handling.

## Release notes

- 0.1.2: the first COBOL page.

## Licence

MIT or Apache Licence 2.0, at your option.

## Technical notes

The tests of `cobol/` run in the gate, and the test program reads `nan`, `inf` and lists that start with a negative number.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
